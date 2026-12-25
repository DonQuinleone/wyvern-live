# Architecture

```mermaid
flowchart LR
  window["Window (Svelte)"] -- calls --> control
  osc[OSC and MIDI in] --> control
  control["crates/control<br/>one thread owns the show"] --> show["crates/show<br/>cues and sequencer"]
  show -- "actions, each at a frame" --> control
  control --> engine["crates/engine<br/>sound"]
  control --> screen["crates/screen<br/>pictures"]
  control --> out[OSC and MIDI out]
  engine -- clock --> control
```

**Time is counted in frames of the sound engine.** Everything else follows that clock, so a cue that starts another does so to the sample, however busy the window is.

**`crates/show`** holds a show and the rules for running it. The sequencer has no threads, files or clock: it is told the time and answers with actions such as "start this voice at frame 48,000". That is what the tests drive. It is run a twentieth of a second ahead of the engine, so whatever follows a cue is always known before it is due. An operator's GO acts at once.

**`crates/engine`** plays sound. The audio thread takes commands from a queue and never allocates, locks, waits or touches the disk; a debug build stops if it allocates. Each file is decoded and converted to the device's rate once, into a cache that is read through memory with its beginning held ready, so GO does not wait for the disk. When the device goes, a timer keeps the clock running and the show carries on in silence until it returns.

**`crates/control`** joins these. One thread owns the show, the sequencer and the engine; everything else sends it work and never waits on the disk or the network from there. The window sees a document, which changes with editing, and a status, which changes about 30 times a second while something runs.

**`crates/screen`** shows pictures on macOS with AVFoundation, started at the exact moment the engine will play the frame. A page playing the same film could not be kept in step: see [the measurements](proofs.md). Linux still uses such a page (`app/src/screen.ts`), with its films served over the loopback address because WebKitGTK cannot seek in them otherwise.

**`app`** is the window, in Svelte, inside Tauri. Every action is one typed call, listed in `crates/control/src/api.rs`. The page can also run in a browser against the real show:

```bash
cargo run -p wyvern-live-control --example bridge -- --silent show.wyvernlive
```

```bash
cd app && pnpm dev
```

## Files

A show is JSON, with media named relative to it. Saving writes a new file and then swaps it in, so a crash never leaves half a show.
