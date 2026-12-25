# User guide

- [A first show](#a-first-show)
- [The window](#the-window)
- [What starts a cue](#what-starts-a-cue)
- [Groups](#groups)
- [Sound](#sound)
- [Fades](#fades)
- [Films and stills](#films-and-stills)
- [Other cues](#other-cues)
- [Running a show](#running-a-show)
- [Triggers and remote control](#triggers-and-remote-control)
- [Settings](#settings)
- [Files](#files)
- [Keys](#keys)

## A first show

1. Drag sound files onto the window, or choose Add cue, then Audio.
2. Press Space, or GO. The first cue plays and the next one stands by.
3. Press Esc to fade everything out. Press it again to cut the sound at once.
4. Save with ⌘S, or Ctrl+S on Linux.

## The window

![The main window, dark](images/macos-dark.png)

The strip across the top always shows what GO will do: the cue standing by, then every cue that the same GO will start and how long after it.

The list has one row for each cue. An amber row with a triangle is standing by. Green rows are running, with a bar for how far they have got. The blue outline is the selection, which is what the inspector on the right shows; selecting a cue does not make it stand by. To make a cue stand by, double-click it, press Enter, or click at its left edge.

A bracket at the left joins all the cues that one GO starts.

Running, below the list, has a button to pause or stop each running cue.

A yellow triangle at the top counts the problems in the show, such as missing files. Click it to list them, and click one to go to that cue.

With large text or a narrow window, the inspector takes the place of the list. The button beside Settings switches between them.

## What starts a cue

Every cue says for itself what starts it.

| When | It starts |
|---|---|
| On GO | when it is standing by and you press GO |
| With 5 | at the same moment as cue 5, the one before it |
| After 5 | when cue 5 finishes by itself |

Delay holds it back by a further time. Because the timing belongs to the cue, it moves with it.

If running decides what happens when a cue that is already playing is started again: it carries on, restarts, or stops.

A cue that is not armed is passed over: what follows it still happens, but it does nothing itself.

### Pre-wait, post-wait and continue

Settings, Cue timing, shows the same timing as three settings instead, for anyone used to them. Pre-wait is the delay. Continue says whether the next cue starts with this one (auto-continue) or after it (auto-follow), and post-wait is the time in between. Only the view changes, so a show can be opened either way.

## Groups

Select cues and press ⌘G to put them in a group. The group's Play setting says what happens inside.

| Play | What happens |
|---|---|
| Timeline | All start with the group, each after its own delay. Drag the bars in the inspector to move them. |
| Playlist | One plays after another, optionally shuffled, repeated or crossfaded. |
| Step through | GO goes through the cues one at a time, as if there were no group. |
| Sequence | The first starts, with whatever follows it. The next GO goes on past the group. |
| Random | One plays, chosen so that all have a turn before any repeats. |

A fade, stop or pause that targets a group acts on everything in it.

## Sound

WAV, AIFF, FLAC, MP3, AAC (M4A) and Ogg Vorbis files play. Files at another sample rate are converted when they are added.

From and To choose the part that plays. Type a time, or drag the ends of the waveform.

**Loops and vamps.** Add loop marks a part that repeats. ∞ means until it is told to go on; type a number to play it that many times. A Leave loop cue lets the loop finish its current pass and then plays on, without a gap. Turn on Stop in that cue to end there instead. A file can have several loops, one after another.

**Levels.** Main is the level of the whole cue. The grid below sends each channel of the file to each output: a number is a level in decibels, and an empty box is silent. New stereo cues go to the first two outputs.

**Outputs** are the show's own names for where sound goes, such as Main L, Sub or Rear. Set them once in Settings:

- Simple gives each output one channel of the sound device.
- Patch grid sends any output to any number of channels, each at its own level.

Taking the show to another rig then means changing the outputs, not the cues.

## Fades

A fade changes the levels of another cue while it plays. Choose the target, tick the levels to change, and set where they go. Levels that are not ticked stay as they are, so two fades can work on different levels of one cue at the same time.

The grey figure is the level the target starts from. Go to sets the level reached. Change by moves whatever the level is at that moment up or down.

Turn on Then: Stop to end the target when the fade is over, which is how to fade out.

## Films and stills

A Video cue shows a film or a still, on the display chosen in Settings or in a window for rehearsal. A film's sound is routed like any other. A still stays until something stops it.

Fit shows all of the picture. Fill covers the screen and crops what does not fit. When several are showing, the one started last is on top; use a fade on its opacity to dissolve between them.

## Other cues

| Cue | What it does |
|---|---|
| Start, Stop, Pause | Acts on its target. Stop can take a time to fade, and with no target it stops everything. |
| Leave loop | Lets its target out of the loop it is in. |
| Go to | Makes its target stand by. |
| Arm, Disarm | Turns its target on or off until the show is next opened. |
| Wait | Nothing, for a time. Useful in a playlist, or before an After. |
| OSC | Sends a message. Values are separated by spaces, and text with spaces goes in quotes. |
| MIDI | Sends a note, a controller or a program change. |
| Memo | Nothing. A note to yourself. |

## Running a show

Turn on Show at the top, or press ⇧⌘L. Nothing can be edited, the text for the cue standing by is larger and includes its notes, and the side shows what is running with its time left and the level of each output. The computer is kept awake.

If the sound device disappears, the show keeps its time in silence and carries on when the device returns.

To stop an accidental second GO, set Ignore GO for in Settings to a second or so.

## Triggers and remote control

Also by, in the inspector, lets a key or a MIDI message start a cue without touching what is standing by.

MIDI controls, in Settings, run the whole show: GO, Stop all, Pause all, Resume all, and moving to the next or previous cue.

With OSC on, the show answers these messages by UDP. A first value of 0 is ignored, so a button that also sends its release works.

| Message | |
|---|---|
| `/go` `/stop` `/pause` `/resume` | The whole show |
| `/next` `/previous` | Moves what is standing by |
| `/cue/12/start` `/cue/12/stop` `/cue/12/pause` `/cue/12/resume` | Cue number 12 |

It listens to this computer only, unless you choose The network. Anyone on that network can then run your show.

## Settings

Sound, outputs, picture, timing, OSC and MIDI belong to the show and are saved with it. Theme, text size and cue timing belong to the computer.

A smaller buffer answers GO sooner. A larger one is safer on a slow computer.

## Files

A show is one small file. It names its sound and picture files by their place beside it, so keep them in the same folder and move the folder whole.

Opening another show or quitting asks first if cues are running, and then if anything is unsaved. Changes that are not saved are kept every few seconds. After a crash, Wyvern Live offers to recover them.

## Keys

On Linux, use Ctrl for ⌘.

| Key | |
|---|---|
| Space | GO, everywhere except while typing |
| Esc | Stop all; again to cut |
| P | Pause or resume all |
| ↑ ↓ | Select; with ⇧ to extend; with ⌥ to move the cues |
| ← → | Close or open a group |
| Enter | Make the selected cue stand by |
| V | Preview the selected cue by itself |
| Delete | Delete the selected cues |
| ⌘D, ⌘G, ⇧⌘G, ⌘R | Duplicate, group, ungroup, renumber |
| ⌘Z, ⇧⌘Z | Undo, redo |
| ⌘F | Find |
| ⇧⌘L | Show mode |
| ⌘+, ⌘−, ⌘0 | Larger, smaller, usual text |
| ⌘, | Settings |

Tab moves between controls. Because Space is GO, press Enter to use the button or switch that has the focus. In a field for a time or a level, ↑ and ↓ change it, with ⌥ for fine steps; Enter accepts it and Esc puts it back.
