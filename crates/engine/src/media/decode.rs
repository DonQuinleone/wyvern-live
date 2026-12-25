use std::fs::File;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, bail};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler, WindowFunction};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use super::MediaError;
use super::edit::Edit;

/// A file's sound, ready to be read packet by packet.
struct Opened {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    edit: Edit,
}

fn open(path: &Path) -> Result<Opened, MediaError> {
    let file = File::open(path).with_context(|| path.display().to_string())?;
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            MediaSourceStream::new(Box::new(file), Default::default()),
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .context("not a kind of file that can be played")?;
    let track = format
        .default_track(TrackType::Audio)
        .or_else(|| format.first_track(TrackType::Audio))
        .ok_or(MediaError::NoAudio)?;
    let id = track.id;
    let codec = track.codec_params.as_ref().and_then(|p| p.audio());
    let decoder = symphonia::default::get_codecs()
        .make_audio_decoder(
            codec.context("the sound's format is unknown")?,
            &AudioDecoderOptions::default(),
        )
        .context("the sound's format cannot be played")?;
    let edit = match format.format_info().short_name {
        "isomp4" => Edit::read(path, id).unwrap_or_default(),
        _ => Edit::default(),
    };
    Ok(Opened {
        format,
        decoder,
        track: id,
        edit,
    })
}

/// What a file holds, as far as can be told without decoding it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub channels: u16,
    /// Not every file says.
    pub seconds: Option<f64>,
}

pub fn probe(path: &Path) -> Result<Probe, MediaError> {
    let mut opened = open(path)?;
    let track = opened.format.tracks().iter().find(|t| t.id == opened.track);
    let track = track.context("the sound has gone")?;
    let params = opened.decoder.codec_params();
    let stated = params.channels.as_ref().map(|c| c.count());
    let whole = match (track.num_frames, params.sample_rate) {
        (Some(frames), Some(rate)) if rate > 0 => Some(frames as f64 / f64::from(rate)),
        _ => track
            .time_base
            .zip(track.duration)
            .and_then(|(base, long)| base.calc_duration(long))
            .map(|t| t.as_secs_f64()),
    };
    let edit = &opened.edit;
    let kept = match edit.length {
        Some(length) => Some(length.seconds()),
        None => whole.map(|w| (w - edit.skip.seconds()).max(0.0)),
    };
    let seconds = kept.map(|s| s + edit.lead.seconds());
    let channels = match stated {
        Some(n) if n > 0 => n,
        // Some files only say in the sound itself.
        _ => loop {
            let packet = opened.format.next_packet().context("reading the file")?;
            let packet = packet.context("the file has no sound in it")?;
            if packet.track_id == opened.track {
                let sound = opened
                    .decoder
                    .decode(&packet)
                    .context("decoding the sound")?;
                break sound.spec().channels().count();
            }
        },
    };
    Ok(Probe {
        channels: channels as u16,
        seconds,
    })
}

/// Writes the file's sound to `out` at `rate`, and returns its channels and frames.
pub fn decode(path: &Path, rate: u32, out: &mut impl Write) -> Result<(u16, u64), MediaError> {
    let Opened {
        mut format,
        mut decoder,
        track,
        edit,
    } = open(path)?;
    let mut sink: Option<Sink> = None;
    let mut samples: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            // A file cut short plays as far as it goes.
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(anyhow::Error::from(e).context("reading the file").into()),
        };
        if packet.track_id != track {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(sound) => {
                let (from, channels) = (sound.spec().rate(), sound.spec().channels().count());
                if sound.frames() == 0 {
                    continue;
                }
                sound.copy_to_vec_interleaved(&mut samples);
                let sink = match &mut sink {
                    Some(sink) => sink,
                    none => none.insert(Sink::new(from, rate, channels, &edit)?),
                };
                if (from, channels) != (sink.from, sink.channels) {
                    return Err(anyhow::anyhow!("the sound changes format part way").into());
                }
                for s in &mut samples {
                    if !s.is_finite() {
                        *s = 0.0;
                    }
                }
                sink.push(&samples, out)?;
            }
            // Silence for a damaged packet keeps what follows it in time.
            Err(Error::DecodeError(_)) => {
                if let Some(sink) = &mut sink {
                    samples.fill(0.0);
                    sink.push(&samples, out)?;
                }
            }
            Err(e) => return Err(anyhow::Error::from(e).context("decoding the sound").into()),
        }
    }
    let Some(sink) = sink else {
        return Err(anyhow::anyhow!("the file has no sound in it").into());
    };
    let channels = sink.channels as u16;
    Ok((channels, sink.finish(out)?))
}

/// Trims what the file says to trim, converts the rate, and writes.
struct Sink {
    from: u32,
    channels: usize,
    lead: u64,
    skip: u64,
    left: u64,
    resample: Option<Resample>,
    written: u64,
}

impl Sink {
    fn new(from: u32, to: u32, channels: usize, edit: &Edit) -> anyhow::Result<Self> {
        if from == 0 || channels == 0 || channels > u16::MAX.into() {
            bail!("the sound has no rate or no channels");
        }
        Ok(Self {
            from,
            channels,
            lead: edit.lead.frames(from),
            skip: edit.skip.frames(from),
            left: edit.length.map_or(u64::MAX, |l| l.frames(from)),
            resample: (from != to)
                .then(|| Resample::new(from, to, channels))
                .transpose()?,
            written: 0,
        })
    }

    fn push(&mut self, samples: &[f32], out: &mut impl Write) -> anyhow::Result<()> {
        while self.lead > 0 {
            let silence = vec![0.0; 1024 * self.channels];
            let n = self.lead.min(1024);
            self.write(&silence[..n as usize * self.channels], out)?;
            self.lead -= n;
        }
        let frames = (samples.len() / self.channels) as u64;
        let skip = self.skip.min(frames);
        self.skip -= skip;
        let keep = (frames - skip).min(self.left);
        self.left -= keep;
        self.write(
            &samples[skip as usize * self.channels..][..keep as usize * self.channels],
            out,
        )
    }

    fn write(&mut self, samples: &[f32], out: &mut impl Write) -> anyhow::Result<()> {
        match &mut self.resample {
            Some(resample) => resample.push(samples, out),
            None => {
                out.write_all(bytemuck::cast_slice(samples))?;
                self.written += samples.len() as u64;
                Ok(())
            }
        }
    }

    fn finish(self, out: &mut impl Write) -> anyhow::Result<u64> {
        match self.resample {
            Some(resample) => resample.finish(out),
            None => Ok(self.written / self.channels as u64),
        }
    }
}

struct Resample {
    fft: Fft<f32>,
    ratio: (u64, u64),
    channels: usize,
    input: Vec<f32>,
    output: Vec<f32>,
    /// Frames still to drop from the start, which are the converter's own delay.
    delay: usize,
    read: u64,
    written: u64,
}

impl Resample {
    fn new(from: u32, to: u32, channels: usize) -> anyhow::Result<Self> {
        let fft = Fft::new_custom(
            from as usize,
            to as usize,
            2048,
            2,
            channels,
            WindowFunction::BlackmanHarris2,
            FixedSync::Both,
        )?;
        Ok(Self {
            ratio: (from.into(), to.into()),
            channels,
            input: Vec::new(),
            output: vec![0.0; fft.output_frames_max() * channels],
            delay: fft.output_delay(),
            read: 0,
            written: 0,
            fft,
        })
    }

    fn push(&mut self, samples: &[f32], out: &mut impl Write) -> anyhow::Result<()> {
        self.read += (samples.len() / self.channels) as u64;
        self.input.extend_from_slice(samples);
        self.convert(u64::MAX, out)
    }

    /// Converts every whole chunk waiting, until `total` frames are written.
    fn convert(&mut self, total: u64, out: &mut impl Write) -> anyhow::Result<()> {
        let chunk = self.fft.input_frames_next();
        let mut used = 0;
        while self.input.len() - used >= chunk * self.channels {
            let input = InterleavedSlice::new(&self.input[used..], self.channels, chunk)?;
            let room = self.output.len() / self.channels;
            let mut output = InterleavedSlice::new_mut(&mut self.output, self.channels, room)?;
            let (_, made) = self.fft.process_into_buffer(&input, &mut output, None)?;
            used += chunk * self.channels;
            let drop = self.delay.min(made);
            self.delay -= drop;
            let keep = ((made - drop) as u64).min(total - self.written) as usize;
            let sound = &self.output[drop * self.channels..][..keep * self.channels];
            out.write_all(bytemuck::cast_slice(sound))?;
            self.written += keep as u64;
        }
        self.input.drain(..used);
        Ok(())
    }

    fn finish(mut self, out: &mut impl Write) -> anyhow::Result<u64> {
        let (from, to) = self.ratio;
        let total = (self.read * to + from / 2) / from;
        let chunk = self.fft.input_frames_next() * self.channels;
        while self.written < total {
            self.input.resize(chunk, 0.0);
            self.convert(total, out)?;
        }
        Ok(total)
    }
}
