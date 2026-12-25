# Measurements

Taken on 25 December 2026 on an Apple silicon MacBook Pro through its own speakers, unless it says otherwise. A figure is what the program can measure about itself: nothing here was heard by a microphone or seen by a camera.

## Sound, macOS

```bash
cargo run --release -p wyvern-live-engine --example sound_proof -- --seconds 20
```

64 stereo files play at once from disk to 8 outputs, each fading, and every sample is compared with what it should be. The device ran at 44.1 kHz in blocks of 128 frames, which leaves 2,902 µs to make each one.

| 20 seconds each | Alone | With 14 busy threads |
|---|---|---|
| Blocks late | 0 of 7,489 | 0 of 7,431 |
| Sound not read from disk in time | 0 | 0 |
| Dropouts reported by the device | 0 | 0 |
| Slowest block | 175 µs | 132 µs |
| Wrong samples | 0 of 7,654,560 | 0 of 7,592,096 |

## From GO to sound, macOS

200 starts at random moments, in milliseconds.

| | Median | 99% within | Longest |
|---|---|---|---|
| Command sent, to the sound being made | 1.50 | 3.06 | 3.06 |
| Command sent, to its being heard, by the device's own account | 6.75 | 8.30 | 8.32 |

This leaves out the time from the key to the command, and whatever the device does not own up to.

## Films, macOS

```bash
cargo run --release -p wyvern-live-screen --example film_proof -- show.wyvernlive go@1 pause@8 resume@9 go@14 go@18 stop@24 end@26
```

How far the player was from the sound, sampled 50 times a second, in a small window.

| | Samples | Median | 95% within | Furthest |
|---|---|---|---|---|
| 1080p film with a soundtrack, paused once | 1,100 | 0.01 ms | 0.03 ms | 0.04 ms |
| 720p film in an endless loop | 599 | 0.00 ms | 0.01 ms | 0.02 ms |

Two frames were dropped, at the moment a still was loaded over the two films. The film's clock was measured, not the light from the display, whose own delay is not allowed for.

A page playing the same film with a `video` element started 330 to 440 ms late, and stalled for about 480 ms whenever its speed was corrected. That is why macOS has a player of its own.

## Linux

Built, linted, tested and run in a Debian 13 container on the same computer (arm64), with a virtual display, software rendering and a virtual sound device. It has not run on a real Linux computer, and never on x86-64.

| | |
|---|---|
| Tests | All pass, but for two left out, which need a real device or FFmpeg |
| 64 voices, 256 frames, machine otherwise idle | No wrong samples; one block late in 15 seconds in one run, none in the others |
| The same with every processor busy | 1 to 4 dropouts in each run |
| GO to heard, by the device's own account | 8.2 ms median, 10.4 ms for 99% |
| 1080p film behind its sound | 25 ms, steady, in a clean run. When the virtual device lost 99 ms of sound the film was out by up to 330 ms and took five seconds to recover; it now jumps back into place beyond 250 ms, which has not been measured |

The container could not be shown to give the sound thread the priority that a desktop gives, so the dropouts say little about a real computer either way.

## Not measured

- More than two device channels, or a professional interface.
- Unplugging a device while it plays. A test stands in for it.
- A second display or a projector, films larger than 1080p, ProRes and HEVC.
- Hours of running.
