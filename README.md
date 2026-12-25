# Wyvern Live

A show controller for theatre and concerts, on macOS and Linux. It holds sound, films, fades, OSC and MIDI in lists of cues, and one key plays the next.

![The main window](docs/guide/images/linux-light.png)

Early development. Nothing here is ready for a real show yet.

- [User guide](docs/guide/README.md)
- [What it covers, feature by feature](docs/inventory/README.md)
- [Architecture](docs/architecture.md)
- [Measurements](docs/proofs.md)
- [Backlog](docs/backlog.md)

## Building

It needs a recent stable Rust (built with 1.100), Node 26 and pnpm 10. On Linux it also needs the development packages of WebKitGTK 4.1, ALSA and D-Bus.

```bash
cd app && pnpm install && pnpm tauri build
```

Released under the [MIT licence](LICENSE).
