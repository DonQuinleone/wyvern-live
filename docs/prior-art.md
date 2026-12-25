# Prior art: open source show controllers

Surveyed on 24 December 2026 from public GitHub pages, the public API and project files. Nothing was cloned or run, so no behaviour is verified first hand. The search was short and is not exhaustive.

## Comparison

| | Linux Show Player | Inkue | Deckboy | SimpleCue | LivePlay | QPlayer |
|---|---|---|---|---|---|---|
| Platforms shipped | Linux | macOS, Windows, Linux | macOS, Windows, Linux | macOS, Windows, Linux | macOS, Windows, Linux | Windows |
| Licence | GPL-3.0 | GPL-3.0-or-later | GPL-3.0 | MIT source, AGPLv3 binaries | AGPL-3.0 | GPL-3.0 |
| Toolkit and audio | Python, PyQt5, GStreamer | Rust, Tauri 2, React, cpal, symphonia, libmpv | C++, SDL3, FFmpeg | C++20, JUCE 8 | C++ server with miniaudio, Electron and Nuxt UI | C#, WPF, NAudio |
| Focus | Theatre audio | Full show control | Video playback | Theatre audio | Audio playlist, carts and mixer | Theatre audio |

## Features

Yes, Partly, or No (absent or not found in the project's documents).

| Feature | Linux Show Player | Inkue | Deckboy | SimpleCue | LivePlay | QPlayer |
|---|---|---|---|---|---|---|
| Cue list and GO | Yes | Yes | Yes | Yes | Yes | Yes |
| Groups | Partly | Yes | Yes | No | Yes | No |
| Pre-wait and post-wait | Yes | Yes | Yes | Partly | No | Partly |
| Auto-continue and auto-follow | Yes | Yes | Yes | Yes | Partly | Partly |
| Fade cues and curves | Yes | Yes | Yes | Partly | Partly | Yes |
| Routing matrix | No | Partly | Yes | Yes | Yes | No |
| Vamp and devamp | Partly | Yes | Partly | Yes | No | No |
| OSC | Yes | Yes | Yes | Yes | Partly (out only) | Yes |
| MIDI | Yes | Yes | Yes | Yes | Yes | No |
| Show lock mode | No | Partly | No | No | Partly | No |
| Stop all | Yes | Yes | Yes | Yes | Yes | Yes |
| Video | No | Yes | Yes | No | No | Partly |
| Lighting | No | Yes | Yes | Partly (input triggers) | No | No |
| Timecode | Yes (out) | Yes | Yes | No | Partly (LTC out) | Partly |

## Projects

### Linux Show Player

A cue player for theatre audio, written in Python on GStreamer and developed and tested for GNU/Linux. It is the longest established project here, with a repository dating from January 2015 and Flatpak builds for x86_64 and aarch64. <https://github.com/FrancescoCeruti/linux-show-player>

### Inkue

A show controller in Rust, Tauri 2 and React with audio, video, image, camera, text, mic, light, MIDI, OSC, timecode and script cues, undo, autosave recovery and a QLab workspace importer. It has been released for macOS, Windows and Linux since June 2026. <https://github.com/FonograF/Inkue>

### Deckboy

A video mixer and playout desk in C++ with show control, including effects, streaming, recording, NDI, SDI, fade and devamp cues, a crosspoint matrix, MIDI Show Control and timecode. It is released for macOS, Windows and Linux. <https://github.com/Utopian-Academy/Deckboy>

### SimpleCue

An audio-only cue player in C++ and JUCE, with sample-accurate linked cues, atomic saves and DMX input triggers. It has been released for macOS, Windows and Linux since July 2026. <https://github.com/stoatworks-labs/simplecue>

### LivePlay

A playlist, cart and mixing console application with a C++ audio server and an Electron interface, released for macOS, Windows and Linux since November 2025. <https://github.com/tdoukinitsas/liveplay>

### QPlayer

A theatre audio cue player for Windows, written in C# with WPF and NAudio. <https://github.com/space928/QPlayer>, <https://qplayer.eu/>

### Others seen

Found by search and not surveyed in depth: <https://github.com/diego-costanzo/BlindCUE>, <https://github.com/eliamarinen/fineQ>, <https://github.com/jeshua/endless_cues> and <https://github.com/eeeeeta/sqa>.

## Lessons

1. Treat the audio path as the product: a real-time-safe callback, links scheduled to the sample, a deliberate choice between memory and disk, and defined behaviour when a device disappears or changes its buffer.
2. Test the artefact that ships, on each architecture and on the oldest supported operating system, and sign and notarise from the first release.
3. Never risk the show file: atomic save, autosave recovery, a versioned format that refuses newer files, and undo.
4. Keep the engine independent of the interface, and prototype video output on every target platform before relying on a webview for it.
5. Be narrow and verifiable rather than broad: publish what has been tested on real rigs, run soak and latency measurements, and design accessibility in from the start.
