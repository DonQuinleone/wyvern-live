# Feature inventory: fundamentals and audio

QLab is a product of Figure 53; this list is written from its public manual, and Wyvern Live is not affiliated with them.

## Cue common properties

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Cue types | Group, Audio, Mic, Video, Camera, Text, Light, Fade, Network, MIDI, MIDI File, Timecode, Start, Stop, Pause, Load, Reset, Devamp, GoTo, Target, Arm, Disarm, Wait, Memo, Script. | Partly | Audio, video, fade, group, start, stop, pause, leave loop, go to, arm, disarm, wait, OSC, MIDI, memo; no mic, camera, text, light, MIDI file, timecode, load, reset, target or script | https://qlab.app/docs/v5/fundamentals/cues/ |
| Wait and Memo cues | Wait does nothing but takes time in sequences. Memo does nothing at all and serves as an in-list note. | Yes | Wait and Memo cues | https://qlab.app/docs/v5/fundamentals/cues/ |
| Toolbar creation | Click a cue type icon to create it, or drag the icon into the cue list. Toolbox supports double-click and drag too. | Partly | Add cue menu; a cue type cannot be dragged into the list | https://qlab.app/docs/v5/fundamentals/cues/ |
| Menu and key creation | Create from Cues menu; ⌘-number shortcuts cover the first ten cue types in toolbox order. | Partly | Add cue menu only; no key per cue type | https://qlab.app/docs/v5/fundamentals/cues/ |
| File drag creation | Dragging audio or video files, or a folder of them, from Finder into the list creates matching cues. | Partly | Dropped files become audio or video cues; folders are not expanded | https://qlab.app/docs/v5/fundamentals/cues/ |
| Option-drag copy | Option-dragging a cue in the list creates a copy. | Yes | Duplicate cues (Cmd+D), then drag | https://qlab.app/docs/v5/fundamentals/cues/ |
| Targets required | Target-needing cues do not work without one. A cue has at most one target at a time. | Yes | One target per cue; a missing one is reported as a problem | https://qlab.app/docs/v5/fundamentals/cues/ |
| File targets | Audio, Video, MIDI File take a file, set by Target column button, T key, Basics double-click, or Finder drop onto cue or field. | Yes | File button in the inspector, or drop files to make new cues | https://qlab.app/docs/v5/fundamentals/cues/ |
| Missing or trashed file | Cue becomes broken if its target file is deleted, missing, in the Trash or unreadable. | Yes | Reported as a problem; files are checked again when the window gains focus | https://qlab.app/docs/v5/audio/audio-cues/ |
| Cue targets | Set by typing target number, T key, Basics field, or dragging either cue onto the other. | Yes | Target menu in the inspector | https://qlab.app/docs/v5/fundamentals/cues/ |
| Targeting on creation, selection | No selection: new targeting cue has no target. One selected: it targets that cue. | Yes | A new cue targets the one selected cue where that makes sense | https://qlab.app/docs/v5/fundamentals/cues/ |
| Multi-selection creation prompt | Choose one targeted cue after each selected, all after the last, or one only. Number keys pick, Enter takes default, Esc creates none; last choice becomes default. | No |  | https://qlab.app/docs/v5/fundamentals/cues/ |
| Patch and map targets | Fade and Reset cues may target an audio output patch or audio map, affecting every cue using it. Chosen via Cue/Patch/Map menu; ⌥T cycles target type. | No |  | https://qlab.app/docs/v5/fundamentals/cues/ |
| Cue number | Free unique text (letters, emoji) or empty; "1", "1.0", "1.00" differ. Changing it breaks no targets. Reordering never renumbers. Key N. | Partly | Free text, targets do not depend on it; duplicates are not prevented and there is no key | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Renumber selected | Tools menu or ⌘R: start number, increment, optional prefix and suffix; numbers already used elsewhere are skipped. | Partly | Cmd+R with first and step; no prefix or suffix, and numbers in use are not skipped | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Cue name | Free text, may be empty or duplicated. Key Q. | Yes | Name field in the inspector | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Default names | Audio/Video/MIDI File: file name. Text: its text. Network/MIDI: message. Timecode: start frame. Wait: "wait" plus duration. | Partly | File name for audio and video; other cues show their type, not their message or time | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Default names, targeting cues | Start, Stop etc: type plus target name. Fade: "fade X", or "fade and stop X" when stop-when-done. | Partly | Type plus target number or name; a fade and stop is not named differently | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Default names, Light | One command: the command itself. Several: "fade N lights", N being instruments with commands. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Name propagation | Renaming a target updates cues still on default names; custom names stay. Clearing a name restores the default. Default names are styled differently. | Partly | Default names follow the target and return when cleared; not styled differently | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Duration | Time to complete excluding pre-wait and post-wait; editable only for some types (key D). Instantaneous cues show none. | Yes | Length column; editable through the fields of the cue type | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Time precision | Stored to 0.001 s; displayed usually to 0.01 or 0.1 s. | Yes | Fields take milliseconds, the list shows tenths | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Time entry | Accepts seconds, m:s or h:m:s with decimals to ms; reformatted automatically (100 becomes 01:40.00; 65:02.5 becomes 1:05:02.5). | Yes | Seconds, m:s or h:m:s | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Numeric entry | Integer fields silently drop decimals; float fields accept whole numbers. | Not needed |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Decibel entry | A level typed without sign is taken as negative (12 becomes -12); positive needs "+". | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Notes | Rich text with emoji and images; shown and editable in masthead when cue stands by; searchable by Find. Key O. | Partly | Plain text, shown under the standing-by cue in show mode and searched by Find | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Cue colour | Twenty colours (8 basic, 12 extended) highlight the row; no behavioural effect. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second colour | Optional colour shown after first start; persists until workspace reopen, cue reset, or workspace reset. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Flag | Shows flag in status column or cart cell and lists cue in Warnings. Groups containing flagged cues show a hollow flag. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Auto-load | Per cue: cue is loaded automatically after the previous cue is played. | Yes | Automatic: every file and start point is read ahead | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Arm and disarm | Armed by default. Disarmed cues skip their action but keep pre-wait, post-wait and continue behaviour. Shown with diagonal hatching. | Yes | Armed toggle; delays and following cues still run, and the row is dimmed | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Skip if disarmed | Disarmed cue is treated as non-existent, altering sequences. No effect while armed. Shown with wavy-line hatching. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Already-running start | By default a running cue ignores further start commands. | Yes | If running: Carry on is the default | https://qlab.app/docs/v5/fundamentals/cues/ |
| Default action length | Audio/Video: the media length unless trimmed or looped. Fade: 5 s unless the Fade template says otherwise. | Yes | File length with trim and loops; fades default to 5 s | https://qlab.app/docs/v5/fundamentals/cues/ |
| Batch editing | Editing a shared property in inspector, context menu or shortcut sets all selected to the same value. Not every property is batchable. | Partly | Start setting, delay and armed only | https://qlab.app/docs/v5/fundamentals/cues/ |
| Batch inspector tabs | Only tabs with batchable properties appear; mixed types show Basics and Triggers only. | Yes | With several cues selected the inspector shows only shared settings | https://qlab.app/docs/v5/fundamentals/cues/ |
| Single edit within selection | Editing a cell with the mouse in the list changes only that cue, even if several are selected. | Not needed |  | https://qlab.app/docs/v5/fundamentals/cues/ |
| Broken cue | Red X status with tooltip reason; cannot be played; listed in Workspace Status Warnings. | Yes | Reason shown on the row and in the problems list | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Non-breaking warning | Yellow triangle for problems unlikely to affect the show; listed in Warnings. | Partly | One problem level; dropouts and device trouble show in the top bar | https://qlab.app/docs/v5/fundamentals/workspace/ |

## Triggers

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Independent triggers | Hotkey, MIDI, wall clock and timecode triggers, each with a tickbox, combinable; start the cue wherever the playhead is. | Partly | Key and MIDI, any number per cue; no wall clock or timecode | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Hotkey trigger | Any key or modifier combination; click field and type; clear button. | Partly | Single keys only, no modifier combinations | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Hotkey exclusions | Not Esc, up/down arrows, lone modifiers, or keys already assigned in workspace keyboard settings. Left/right arrows allowed. | Yes | Keys that already have a job cannot be chosen | https://qlab.app/docs/v5/fundamentals/inspector/ |
| MIDI trigger | MIDI voice message, typed or captured; bytes accept ">", "<" or "any"; channel may be any. | Partly | Note, control or program with channel or any; no capture or value matching | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Wall clock trigger | Starts at a time of day (h, m, s; AM/PM or 24 h), on chosen weekdays (default every day), while the workspace is open. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Wall clock entry quirk | Two fields are read as minutes:seconds, so "10:30" means 00:10:30. | Not needed |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Timecode trigger | Entered as h:m:s:frames or h:m:s.decimals; Capture grabs current incoming frame. Needs timecode enabled on the enclosing list or cart. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Timecode trigger arming | A trigger set while timecode is running is inactive until timecode stops and restarts. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Fade and stop others | On start, fades and stops other cues over a set time. | Partly | A Stop cue for everything has a fade time, but in the same GO it also cancels cues not yet begun, so the new cue can only follow it | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Scope: peers | Other cues at the same hierarchy level (same Group, or same list/cart). | Partly | A Stop cue can target one group; there is no "peers" scope | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Scope: list or cart, all | List/cart: every other cue in that list or cart. All: every other cue in the workspace. | Partly | A Stop cue can stop everything; no per-list scope | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Duck or boost others | While running, other audio cues in the same list/cart change by a set dB over a set time; negative ducks, positive boosts; label follows sign. | Partly | Relative Fade cues, one per target; nothing automatic | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Duck timing | Duck/boost begins after the cue's pre-wait. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger: nothing (default) | Any start signal received while running is ignored. | Yes | If running: Carry on | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger: panic / stop | Panic fades out and stops; stop stops. | Partly | If running: Stop, which is immediate with no fade | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger: hard stop | Stops and also cuts audio effect tails immediately. | Yes | If running: Stop; there are no effect tails | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger: hard stop and restart | Hard stops then restarts at once. | Yes | If running: Restart | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger: devamp | Exits the current loop at the end of the iteration; does nothing if the cue cannot devamp at that moment. | Partly | A separate Leave loop cue with its own trigger | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger scope | Applies to every start source: GO, OSC, AppleScript, all triggers. | Yes | Applies to GO, keys, MIDI, OSC and Start cues | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Second trigger on release | For hotkey, MIDI or cart starts: releasing counts as a second trigger, giving press-and-hold sampler behaviour. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Cue list triggers | Lists and carts have triggers; firing a list's trigger equals pressing GO on that list. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Triggers in inactive lists | Cue triggers work in all lists and carts, active or not. | Yes | Key and MIDI triggers work in every list | https://qlab.app/docs/v5/fundamentals/cue-lists/ |

## Continue modes and timing

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Pre-wait | Delay between start command and action. Key E. | Yes | Delay, or Pre-wait in the three-setting view | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Post-wait | Only meaningful with auto-continue: delay before next cue starts, counted from when this cue's action begins (same time as duration). Key W. | Yes | Post-wait in the three-setting view | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Do not continue | Default: starting the cue starts nothing else. | Yes | On GO, or Do not continue | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Auto-continue | Starting the cue also starts the next one, after this cue's post-wait (default 0, so simultaneous). Straight-arrow icon. | Yes | With previous, or Auto-continue | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Auto-follow | Next cue starts when this cue completes. Flagged-arrow icon. | Yes | After previous, or Auto-follow | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Auto-follow post-wait display | Post-wait column shows the cue's duration, read only. | Partly | Length column shows the duration; post-wait stays editable and is added after it | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Editing continue mode | Basics menu, Continue column click, key C, or context menu Edit > Continue Mode. | Yes | Inspector only | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Disarmed in sequence | Pre-waits, post-waits and follows still run; only the action is skipped. | Yes | Delays and follows run; a disarmed cue takes no time | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |

## Cue sequences and ways of starting

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Cue sequence | Cues started by one command, built from auto-continue, auto-follow or a Timeline Group. | Yes | With previous, After previous or a timeline group | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| GO on a sequence | Sequence plays fully; playhead jumps to the first cue after the whole sequence. | Yes | Playhead moves to the next cue that waits for GO | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Trigger start | Hotkey, MIDI, timecode or wall clock start: sequence plays; playhead does not move. | Yes | Triggers leave the playhead alone | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Audition GO | Like GO, playhead advances, but outputs follow Audition settings. | No |  | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Preview | Only that cue plays; no continue or follow fires; playhead does not move. Key V; button becomes pause while playing. | Yes | Preview button or V | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |
| Audition preview | Preview routed through Audition settings; no sequence, no playhead move. | No |  | https://qlab.app/docs/v5/fundamentals/cue-sequences/ |

## Group cues and their modes

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Group contents and nesting | Holds any cue type, including Groups. Behaviour set by one of five modes in Mode tab. | Yes | Any cues, nested; five modes | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Create group | ⌘0; with two or more cues selected, they are placed inside. | Yes | Cmd+G | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Collapse and expand | Disclosure triangle per group; "<" collapses all, ">" expands all. No behavioural effect. | Partly | Per group; no collapse or expand all | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Mode appearance | Timeline green square; Playlist orange square; Start First And Enter blue rounded; Start First blue square; Start Random purple square. Icons differ by mode. | Yes | The mode is named on the row | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline mode | All children start together, each honouring its pre-wait; child order irrelevant. GO moves playhead past the group. | Yes | Timeline group | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline child continues forbidden | A child set to auto-continue or auto-follow makes the group broken. | Not needed |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist mode | GO starts first child and moves playhead past the group; children play one at a time in order. | Yes | Playlist group | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist forced continue | Children are automatically auto-continue with non-editable post-wait equal to their duration. | Yes | Automatic | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist auto-shuffle | Order randomised on each load or start; shuffled numbers and names italic; order not saved; unticking restores true order. | Partly | Shuffle on each start; the playing order is not shown | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist loop | After last child finishes, restarts first. Last child shows a U-turn continue icon. | Yes | Repeat | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist loop constraint | A looping playlist with only zero-duration children is broken, children included, until one has duration. | Partly | Not flagged; a playlist of zero-length cues stops instead of spinning | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist crossfade | Crossfades successive children; affects only main audio level and video opacity. Has a set duration. | Yes | Crossfade time for sound and picture | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Crossfade too-short child | A child shorter than the crossfade duration is broken. | Yes | Reported as a problem | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Crossfade curves | Separate shape menus for fade-out (yellow) and fade-in (blue), drawn together; selected curve solid, other dotted. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Crossfade curve editing | Drag corner points to set each curve's start and end times; custom and linear shapes allow added points. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Crossfade point values | Selected point's time is typeable; interior points also have a percentage (100% = cue's set level/opacity, 0% = silence/transparent). | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist second trigger: next | GO on the playing playlist starts the following child, crossfading if set, wrapping to first if looping. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Playlist second trigger: previous | Starts the preceding child, with the same crossfade and loop rules. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Start First And Enter | GO starts first child; playhead moves to the next child inside; after the last, to the cue after the group. Same as no group. | Yes | Step through mode | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Start First | GO starts first child; playhead skips past the group. Other children run only if chained by continue or follow, independently of the playhead. | Yes | Sequence mode | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Start Random | GO starts a random child that is armed and not playing; playhead moves past the group. | Yes | Random mode | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Random round robin | Every armed child plays once before any repeats. Memory resets when the workspace is reopened. | Yes | Every armed cue has a turn before any repeats | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Broken propagation | A group with any broken child is broken. | Partly | The broken child is listed; the group row is not marked | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline tab | Visual editor, one row per child in group order, showing type icon, number, name, colour. | Partly | One bar per cue with number and name, in the inspector | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline slices and curves | Audio/video slices drawn repeated per play count with grey repeat bar; infinite drawn once with infinity sign; count 0 hidden; integrated fades drawn. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline drag | Dragging a cue changes its pre-wait. Snaps to starts, ends and slices of others, and to the playback line; ⌘ disables snapping. | Partly | Dragging a bar changes its delay; no snapping | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Snap to one lane | Dragging over another cue's lane shows only that cue's guides. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline nudge | ⌥←/→ changes selected pre-waits by 0.1 s; ⇧⌥←/→ by 0.01 s. | Yes | Arrow keys on a bar, Alt for finer steps | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline trim | Dragging a left edge changes start time and pre-wait together; right edge changes end time. Duration changes. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline slip | ⌥-drag an audio/video cue shifts start and end times, keeping pre-wait and duration; only unsliced cues. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Row height scale | Drag a cue's bottom edge to resize its row; visual only. ⌥-vertical scroll or ⇧⌘- / ⇧⌘= scales the whole view. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline pin | Pin selected cues to the top for comparison; button toggles; ⌘-click multi-selects. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |
| Timeline zoom and preview | Buttons for preview and zoom; pinch, ⌥-horizontal scroll, ⌘- / ⌘= zoom. | No |  | https://qlab.app/docs/v5/fundamentals/group-cues/ |

## Cue lists, playhead and active cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Multiple cue lists | Unlimited; new workspace has one "Main Cue List" that receives new cues. | Yes | Tabs; a new show has Main | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Manage lists | Sidebar New List button; delete with Delete menu or ⌘⌫, removing all its cues; undoable. | Yes | Add button, and Delete list in the inspector; undoable | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| List number and name | Lists and carts have cue-like numbers and names. | Partly | Name only | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Active list | Only one list or cart is shown/active per main window; masthead tools, workspace MIDI/OSC controls and playhead keys act on it. | Yes | GO and playhead keys act on the list shown | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Inactive lists still live | Triggers, "all" commands such as Panic All and Pause All, and non-active-specific OSC/AppleScript work everywhere. | Yes | Triggers, Pause all and Stop all work everywhere | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Targeting lists | A Start cue targeting a list equals GO on it; a Fade targeting a list fades everything playing in it. Cross-list cue targets work. | Partly | Cues can target cues in other lists, not a list itself | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Playhead | Marks the standing-by cue; each list has its own. GO starts it and advances to the next cue or past the sequence. | Yes | One per list | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Move playhead by click | Clicking the status column of another cue stands it by. | Yes | Click the first column, or double-click the row | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Playhead and selection | Independent by default; "Lock playhead to selection" makes either move both. | Partly | Independent; no lock option | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Playhead stepping | By one cue or by one sequence, up or down (MSC STANDBY+/-, SEQUENCE+/-; configurable keys). | Partly | By sequence through MIDI or OSC next and previous; no single-cue step or keys | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Status icons | Playing green triangle; paused yellow bars; loaded yellow disc; override suppression red slashed circle; auditioning bracketed hollow triangle; crossfading double slope; flag. | Partly | Standing by, progress, paused and disarmed; no loaded or crossfade icon | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Tail-out status | A stopped cue whose effects still sound shows a yellow slope until the tail ends; path held open a little longer. | Not needed |  | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Cue list columns | Status, type icon, number, name, target, pre-wait, duration, post-wait, continue mode; most editable in place. | Partly | Number, kind, name, does, starts and length; not editable in place | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Target column display | File cues show a chooser button; cue targets show number (name if unnumbered), "?" if missing; non-targeting cues blank. | Partly | Does column names the file or target | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Secondary list windows | Open a list/cart in its own window: no toolbar or inspector, footer only picks list; editable by shortcuts and context menu in edit mode. | No |  | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Sidebar reset | Hard stops everything, clears temporary changes, returns each list's playhead to first cue and loads it; does not run the workspace-open cue. | No |  | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Temporary changes | Changes made by Target cues, Devamp cues and live OSC are temporary and cleared by reset. | Partly | Arming done by cues and faded levels are not saved; there is no reset | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Pause all and resume all | Sidebar buttons for every running or paused cue in the workspace; pause lights yellow, resume green when applicable. | Yes | Button and P key | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Panic all | Fades and stops all running cues over the panic duration. | Yes | Stop all over a set time | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Active cues list | Running and paused cues with number, name, elapsed, remaining, colour, progress bar (green playing, yellow paused), pause/resume and panic per row. | Partly | Running panel; per-cue stop is immediate, no cue colour | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Scrub active cue | Drag the progress bar's leading edge to scrub forwards or back. | No |  | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Active cue ordering | By start order; newest at bottom by default, optionally top. | Partly | Start order, newest last; no option | https://qlab.app/docs/v5/fundamentals/workspace/ |

## Carts

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Cue cart | Grid of cues with no playhead or order; cues can be fired repeatedly in any order. Unlimited carts. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Cart restrictions | No Group cues; no auto-continue or auto-follow. A Start cue may launch a sequence in a list. | Not needed |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Cart firing | GO becomes "Preview" and starts the selected cue(s); each cell has a play button; space and V work. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Start a cart | Starting a cart itself loads all its cues. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Grid size | Rows and columns 1x1 to 15x15; cannot shrink below what the placed cues need. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Undersized cart warning | If forced too small by script or OSC, the cart shows a warning. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Cart cell size | Three display sizes set in workspace settings. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |
| Cart in show mode | Masthead hidden in show mode and in secondary windows. | No |  | https://qlab.app/docs/v5/fundamentals/cue-carts/ |

## Timecode on lists

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Per-list timecode sync | Tickbox to sync a list or cart to incoming timecode (licensed); source MTC (MIDI device) or LTC (audio device and input channel); frame format selectable. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Timecode status | Inline indicator ("waiting..." when none) and a status window. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| On start: none preceding | Only triggers at or after the first frame fire; cues whose duration should still be running start part-way in. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| On start: lookback | Also fire triggers from the last minute, last hour, last X seconds, or all preceding. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Lookback exclusion | Cues whose duration would end before the lookback time are never started. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| On stop | Timecode-triggered cues pause, stop or keep running. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |
| Freewheel | For pause/stop, dropouts shorter than 0 to 2 s are ignored. | No |  | https://qlab.app/docs/v5/fundamentals/cue-lists/ |

## Inspector

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Inspector | Tabbed panel under the list; ⌘I toggles; resizable and collapsible; disabled in show mode. | Partly | Panel beside the list, hidden in show mode; not resizable | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Contextual tabs | Basics and Triggers for every cue, list and cart; other tabs by type. Lists add Timecode, carts add Grid Size. | Yes | Sections by cue type instead of tabs | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Pop-out inspector | Main inspector can float out and back; shows workspace and cue name and selection count. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Secondary inspectors | ⇧⌘I, View menu or context menu; one window per selected cue; stays on its cue until changed via footer menu; Float and Clone options. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Routing dog-ears | Levels and Objects tabs mark when any input routes above -inf; main level ignored. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Collaboration tab hints | Coloured underline on tabs a collaborator is viewing. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Basics target controls | Clear button; reveal file in Finder, or jump selection to target cue; "(not applicable)" for non-targeting types. | Partly | Target can be set to None; no reveal or jump | https://qlab.app/docs/v5/fundamentals/inspector/ |

## Workspace window, modes and footer

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Title bar | Workspace name and visible list/cart name; unsaved dot in close button; close prompts to save. | Yes | Show name, unsaved mark, asks to save; list tabs name the list | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Masthead | GO button, standby display, notes, toolbar; resizable, collapsible, toggle from View menu or footer. | Partly | GO, standing-by cue and what follows; notes only in show mode, not resizable | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Standby display | Shows standing-by cue as "number • name". | Yes | Number and name | https://qlab.app/docs/v5/fundamentals/workspace/ |
| GO button states | Green border when a cue stands by; red during double-GO protection; label Preview for carts, Audition when always auditioning. | Partly | Disabled with nothing standing by; no sign of GO protection | https://qlab.app/docs/v5/fundamentals/workspace/ |
| GO shortcut | Space by default, reassignable; always operates the button whatever its label. | Partly | Space, not reassignable | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Edit and show modes | Footer toggle. Show mode disables inspector, toolbar, toolbox, Load to Time, Find, adding/deleting/moving cues and property editing by mouse or keys. | Yes | Edit and Show switch; editing is refused while locked | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Show mode exceptions | Quit, open, close, save, Esc, AppleScript/OSC edits and workspace settings still work. | Partly | Save, quit and Esc work; New, Open and show settings are refused | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Show mode close confirmation | Closing or quitting in show mode asks for confirmation. | Partly | Asks only when there are unsaved changes | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Cue count | Footer shows numbers of cues and of lists/carts; also demo, audition and override messages. | No |  | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Footer buttons | Toolbox, masthead, settings, sidebar, inspector; a warnings button appears only when something is broken or warned. | Partly | Settings, and a problems button when there are problems, in the top bar | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Sidebar | Right side, ⌘L; tabs for lists/carts and active cues; four global buttons on top. | Partly | List tabs and a Running panel; no toggle | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Toolbox | Left strip, ⌘K; cue types reorderable, which reorders Cues menu and ⌘-number mapping but not toolbar. | Partly | Add cue menu; not reorderable | https://qlab.app/docs/v5/fundamentals/workspace/ |
| Find and Load to Time | Tools shown in the toolbar area of the masthead for the active list. | Partly | Find only | https://qlab.app/docs/v5/fundamentals/cue-lists/ |

## Workspace settings: general, display, controls

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Per-workspace settings | ⌘, ; settings travel with the workspace file. | Yes | Settings (Cmd+,) are saved in the show file | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Import settings | From a settings file, another open workspace or defaults, with section checkboxes (A toggles all, C clears); replaces existing. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Export settings | Selected sections to a settings file; drag a section to Finder or another workspace's window. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Patch list import | Dropping a settings file on a patch list appends its patches without replacing. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Double-GO protection | Minimum seconds between GOs (0 allowed); early GOs are discarded and flash red. | Yes | Ignore GO for; no red flash | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Double-GO scope | Covers button, GO key and workspace MIDI/MSC/OSC GO; not individual cue triggers or AppleScript. | Yes | GO button, key, MIDI and OSC GO; not cue triggers | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Require key up | GO key must be released before it can GO again. | Yes | Always: a held Space gives one GO | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Panic duration | Fade-out time for panic; a second panic during the fade stops everything immediately. | Yes | Stop all over; a second stop is immediate | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Escape key | Single press always panics; double press always hard stops; not reassignable. | Yes | Once fades, again stops at once | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Open-workspace cue | Optionally starts a numbered cue on open; playhead stays at top. ⌃⌥ while opening suppresses; optional prompt. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Close-workspace cue | On close, dialogue offers: run the cue, close without, or cancel. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Auto-numbering | New cues numbered by increment; inserting between numbers fills gaps (2,4 gives 3; 2,3 gives 2.5). OSC, AppleScript and pasted cues are not numbered. | Partly | New cues take the next free whole or decimal number; no increment setting | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Auto-load for new cues | Workspace default; existing cues unaffected. | Not needed |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Row and cart display size | Small, medium, large, separately for lists and carts. | Partly | Text size for the whole window | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Custom keyboard shortcuts | Core control and editing commands rebindable or removable; conflicts not prevented; up/down arrows unusable. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Workspace MIDI/MSC control | Channel or any; MSC GO, GO n (no playhead move), STOP (pause), RESUME, LOAD, ALL_OFF (panic), STANDBY, SEQUENCE, RESET; device ID plus 127. | Partly | MIDI for GO, stop, pause, resume, next, previous; no MSC | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| MIDI voice controls | Map Note On/Off, Program or Control Change to workspace commands; capture; byte 2 ranges. | Partly | Note, control or program; no capture, note off or value ranges | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| OSC control mapping | Assign or capture arbitrary incoming OSC messages to workspace commands. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Audition settings | Per output type: unchanged, none, alternate patch; video also audition window, light also dashboard audition tab. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Override indicator | Overrides suppress output classes; shown per cue and in footer. | No |  | https://qlab.app/docs/v5/fundamentals/workspace/ |

## Workspace settings: templates, collaboration, network, MIDI

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Cue templates | Per-type defaults (any inspector property, including name, notes, target, levels) applied to new cues. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Collaboration access | Allow/disallow remotes; optional approval prompt; per-remote view/edit permissions remembered; disconnect or forget. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Show mode remotes view-only | Option restricts all collaborators while in show mode. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Network patches | Any number; OSC, plain text or device-definition types; multiple destinations; TCP/UDP, interface, IP or mDNS, port, passcode. Default patch targets QLab itself. | Partly | Host and port typed in each OSC cue; UDP only | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| OSC access and passcodes | Toggle; per passcode (4 digits) view/edit/control rights; no-passcode access off by default; one random full-access passcode in new workspaces. | Partly | Listen on or off, this computer or the network; no passcodes | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Listening ports | OSC 53000 (also always bound), UDP replies 53001, plain text 53535; conflicts warned with rebind button. | Partly | One UDP port, 53010 by default; a failure to bind is reported | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| MIDI patches and MSC broadcast | Named MIDI output patches; broadcast destinations with patch, message format and device ID to mirror cue starts/stops. | Partly | Each MIDI cue picks a port by name; no broadcast | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Video, light, input patch settings | Video stages, routes, devices, input patches; light patch, definitions, dashboard MIDI. Covered in other parts. | Partly | Display choice only | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |

## Templates and file handling

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Workspace templates | Save As Template captures settings, cues, lists and carts; same name asks to replace. | Partly | Save a show and reuse it with Save as | https://qlab.app/docs/v5/fundamentals/workspace-templates/ |
| New from template | ⌘⇧N opens chooser; new workspace is an exact copy. | Partly | Open the saved show, then Save as | https://qlab.app/docs/v5/fundamentals/workspace-templates/ |
| Template manager | Set default (used by ⌘N), rename, delete, export, reveal folder; incompatible files listed as invalid. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-templates/ |
| Save with project folder (default) | Creates a folder holding the workspace, media in audio/video/midi subfolders, and backups. | Partly | Media inside the show's folder is stored as relative paths; nothing is copied | https://qlab.app/docs/v5/fundamentals/managing-workspaces/ |
| Save options | Workspace only, or customise project folder and media copying separately. | Partly | Show file only | https://qlab.app/docs/v5/fundamentals/managing-workspaces/ |
| Copy on target | New file targets are copied into the project folder; an identical existing copy is reused. On by default. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Collect media on demand | File menu command copies all media into the project folder. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Uncopyable assets | Fonts and AudioUnits are not collected. | Not needed |  | https://qlab.app/docs/v5/fundamentals/managing-workspaces/ |
| Automatic backups | Timestamped copies after a quiet delay (5 to 600 s), at least every 10 min of continuous work; never overwrites the workspace; only after first manual save. | Partly | Crash recovery copy every few seconds; no timestamped backups | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Backup before save | On manual save, keeps the previous saved state; at most one per minute. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Backup rotation | Keeps up to 20 from the last hour, one per hour for the last day, one per day beyond. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Backups folder | Reveal button and size display. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Undo | Edits, including list, cart, mark and map object deletion, can be undone. | Yes | 200 steps, with redo | https://qlab.app/docs/v5/fundamentals/cue-lists/ |

## Audio cues: files, I/O and playback

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Audio formats | Any Core Audio non-DRM file (AIFF, WAV, CAF, AAC, MP4, M4A, MP3); MP3 has unpredictable start latency. | Partly | WAV, AIFF, FLAC, MP3, AAC, ALAC, M4A, Ogg Vorbis; no CAF or Opus | https://qlab.app/docs/v5/audio/audio-cues/ |
| Video files as audio | Audio cue may target a video file and uses only its sound. | Partly | A video cue at 0% opacity plays only its sound; an audio cue cannot choose a video file | https://qlab.app/docs/v5/audio/audio-cues/ |
| Channel count | Up to 24 file channels; unlicensed, first 2. | Yes | Every file channel has a row in the levels grid; up to 64 outputs | https://qlab.app/docs/v5/audio/audio-cues/ |
| Rates and depths | 8 to 192 kHz, 8 to 32 bit, converted on the fly to the device. | Yes | Converted to the device rate when loaded | https://qlab.app/docs/v5/audio/audio-cues/ |
| I/O tab | File target with clear and reveal; format readout (type, codec, channels, rate); output patch menu; patch device channels and rate. | Partly | File choice and waveform; no format readout or patch | https://qlab.app/docs/v5/audio/audio-cues/ |
| Output patch menu | Choose a patch, "(unpatched)" (will not play), open settings, or create a patch from a device; Edit opens editor. | Partly | One device per show, chosen in Settings; no patch per cue | https://qlab.app/docs/v5/audio/audio-cues/ |
| Sync behaviour | Cues on one patch started together stay sample-accurate; pre-waits use system clock; different devices drift. | Yes | One device, so cues started together are sample accurate | https://qlab.app/docs/v5/audio/introduction-to-audio/ |
| Preview and reset in waveform | Preview without advancing or continuing; reset stops and clears temporary properties. | Partly | Preview button; no reset | https://qlab.app/docs/v5/audio/audio-cues/ |
| Broken: audio causes | No file, missing file, trashed, unreadable, no patch, faulty patch, missing AudioUnit, all slice counts 0, licence needed. | Partly | No file, missing or unreadable file, missing output; device trouble shows in the top bar | https://qlab.app/docs/v5/audio/audio-cues/ |
| Objects without licence | Not broken; a warning, and the rest of the cue plays. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |

## Time, loops, slices and integrated fade

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Start time | Default 0; type, drag marker, or ⇧I at clicked or paused position. | Yes | From field or waveform handle | https://qlab.app/docs/v5/audio/audio-cues/ |
| End time | Default end of file; type, drag marker, or ⇧O. | Yes | To field or waveform handle | https://qlab.app/docs/v5/audio/audio-cues/ |
| Region crop | Drag-select in waveform then ⇧I and ⇧O trims to the selection. | Yes | Drag the From and To handles | https://qlab.app/docs/v5/audio/audio-cues/ |
| Play count | Whole number, default 1; repeats the cue's file region. | Yes | A loop over the whole region with a count | https://qlab.app/docs/v5/audio/audio-cues/ |
| Infinite loop | Loops until stopped or devamped. | Yes | Loop with an infinite count | https://qlab.app/docs/v5/audio/audio-cues/ |
| Waveform menu | View summed (default) or single channel; open file in an external editor. | Partly | Summed view only | https://qlab.app/docs/v5/audio/audio-cues/ |
| Waveform zoom | Buttons, pinch, ⌥-scroll or wheel. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Add slice | Button or M at click point; with a selection, markers at both edges. | Partly | Add loop marks a section; no markers at a point | https://qlab.app/docs/v5/audio/audio-cues/ |
| Slice play count | Per slice, default 1; a letter means infinite; 0 skips seamlessly and darkens. At least one slice must be above 0. | Partly | Count or infinite per loop; a section cannot be skipped | https://qlab.app/docs/v5/audio/audio-cues/ |
| Edit slice markers | Drag or type position; minimum spacing 0.05 s. | Yes | Drag loop handles or type times | https://qlab.app/docs/v5/audio/audio-cues/ |
| Delete slices | ⌫ or drag handle out; Delete All removes all; file markers untouched. | Yes | Remove button per loop | https://qlab.app/docs/v5/audio/audio-cues/ |
| Imported file markers | AIFF/WAV markers become slice markers; those closer than 0.05 s are discarded. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Devamp interaction | A Devamp cue (or second trigger) exits a looping slice or cue at the loop's end. | Yes | Leave loop cue | https://qlab.app/docs/v5/audio/audio-cues/ |
| Rate | 0.03 to 33, default 1; type or drag; changes pitch like tape (0.5 is an octave down). | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Preserve pitch | Changes speed without pitch; costs more CPU. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Integrated fade | Toggle; yellow volume envelope over the waveform with click-and-drag control points. | Partly | Fade in and fade out times only | https://qlab.app/docs/v5/audio/audio-cues/ |
| Envelope shape | Custom (smooth) or linear (sharp corners). | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Lock fade to start/end | On: envelope stretches to the trimmed region. Off: stays tied to the file's natural timeline. | Partly | Fades always follow the trimmed region | https://qlab.app/docs/v5/audio/audio-cues/ |
| Envelope keyboard editing | ←/→ select points; ⌥-arrows move; ⇧⌥-arrows move finely. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Envelope live edits | Edits during playback are heard only after restart. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |

## Audio levels matrix, trim and gangs

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Matrix structure | Main level, input (row) levels, output (column) levels and crosspoints; dB gains add along the path; 0 is unity. | Partly | Main and crosspoints per cue, levels per output feed; no row or column faders | https://qlab.app/docs/v5/audio/introduction-to-audio/ |
| Matrix size | Rows = file (or mic) channels; columns = patch cue outputs. | Yes | File channels by named outputs | https://qlab.app/docs/v5/audio/audio-cues/ |
| Blank means silent | Empty control is -inf. | Yes | Empty cell is silent | https://qlab.app/docs/v5/audio/audio-cues/ |
| Level editing | Type or vertical drag; drag stops at 0 dB, typing may exceed it up to the workspace maximum. Changes are live. | Yes | Type or arrow keys, slider for main; changes are live | https://qlab.app/docs/v5/audio/audio-cues/ |
| Unassigned output colour | Fader handle yellow if the cue output reaches a device output, grey if not. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Set default levels | Copies levels from the Audio cue template. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Set all silent | All levels to -inf. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Input names | Per-cue names for rows, shared by Levels and Objects tabs and channel menu. | Partly | Mono, Left, Right or numbers; not editable | https://qlab.app/docs/v5/audio/audio-cues/ |
| Main level shared | One main level shown in Levels and Objects tabs; otherwise the two mixers are independent and can be used together. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Gang assignment | Assign mode: type any same text into fields to group them; ganged fields get matching background colour. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Gang movement | Dragging one moves all by the same dB amount; at limits, clamped members lag, and reunited members move together. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Gangs per mixer | Gangs are not shared between Levels and Objects mixers. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Edit patch button | Opens the output patch editor from Levels. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Trim tab | Extra post-fader offsets for main, cue outputs and objects; not controllable by fades, MIDI, OSC or automation. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Trim on map objects | Affects only this cue's contribution to that map object. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Workspace maximum level | Ceiling for all level controls and fades/scripts; default +12 dB, settable from -30 upwards. | Partly | Fixed at +12 dB | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Workspace minimum level | Floor treated as -inf; default -60 dB, range -180 to -40. | Partly | Fixed at -60 dB | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |

## Audio effects

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Cue AudioUnits | Add installed effect AudioUnits (must report tail time) to a cue; editor window opens automatically; Edit reopens (licensed). | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Effect order | Applied in list order; drag to reorder. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Bypass and remove | Checkbox in list or "Enabled" in editor bypasses; button removes. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Channel mismatch | File channels must match the unit; otherwise it may pass through, mute or misbehave. | Not needed |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Effect tails | Stop lets effects ring out; hard stop cuts them. | No |  | https://qlab.app/docs/v5/fundamentals/inspector/ |
| Output effects | Effects on cue outputs and device outputs in the patch; Fade cues cannot adjust them. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |

## Output patches and input patches

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Output patches | Any number; every audio-generating cue uses one. New workspace gets one per connected output device. | Partly | One set of named outputs on one device | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Patch list operations | Add (⌘N), delete, drag reorder, ⌥-drag duplicate, drag to another workspace or Finder, multi-select. | Partly | Add and remove outputs | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Patch editor header | Patch name, cue output count (1 to 128), audio device; Done commits (editor is licensed). | Partly | Device, buffer and up to 64 named outputs | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Cue output names | Rename outputs (⌥Return for second line); shown under matrix faders; default is the number. | Yes | Output names | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Cue output effects | AudioUnit chain per cue output, left to right, unlimited; can group an output with the next for stereo units. | No |  | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Patch routing matrix | Any cue output to any combination of device outputs with per-crosspoint levels; patch main level. | Partly | Patch grid with a level per crosspoint; no patch main level | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Device output tab | Levels and effects per device output; not renameable. | No |  | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Copy or reset patch settings | Menu copies from another patch or restores defaults, per editor tab. | No |  | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Default routing | Cue output N to device output N at unity. | Yes | Outputs start on their own channels | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Patch warnings | No device, device missing, device without outputs. | Partly | No device or lost device, and missing channels | https://qlab.app/docs/v5/audio/audio-output-patch-editor/ |
| Audio input patches | Any number, one per input device by default; same list operations. Used by Mic and Camera cues. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |

## Audio maps and object audio

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Object audio model | Map (2D space), marks (position to output levels), objects (positioned inputs). Object position determines its routing. Coexists with channel mixer. | No |  | https://qlab.app/docs/v5/audio/object-audio/ |
| Cue objects and map objects | Cue objects belong to one cue and exist only while it is loaded, playing or paused; map objects are shared and accept any cue's audio. | No |  | https://qlab.app/docs/v5/audio/object-audio/ |
| Map list | Any number; add, delete, reorder, duplicate, copy, export like patches. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Map name and size | Default 1000 x 1000 unitless; no limits; objects may go outside. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Map licence | Without licence, maps can be viewed but not edited. | Not needed |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Background image | Drag in; offered resize of map to image pixels; image resizable; invert option. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Marks | Name, position, per-output levels; add by button or right-click; rename, reorder, delete (undoable). | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Mark gravity | Influence weight 0.1 to 5, default 1. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Mark shadow | 0° (default) to 90°; how strongly the mark hides more distant marks behind it. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Distance weighting | Nearer marks influence an object more; fully hidden marks have little or no influence. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Filters | Lines dividing the map; an object only hears marks on its side. Position, angle, width (gradualness), draggable or typed. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Filter pass-through | Per cue output checkboxes exempt outputs from the block. Marks within the filter's width are unaffected. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Hide marks | Toggle mark icons outside the Marks tab; behaviour unchanged. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Audition patch | Choose an output patch to label inspector outputs and hear the test object; no stored link. Without one, 128 numbered outputs. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Heatmap | Per cue output level across the map: white above 0 dB, 21 steps 0 to -60, black for -inf. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Option-hover | Shows live output levels as if an object sat at the pointer. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Test object | Chosen audio file as a movable green object starting at centre and -inf; play/pause; needs audition patch. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Map objects | Default double-letter names; position, spread, colour; add by button or right-click. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Spread | Default 0 (point). Above 0, each output takes the loudest level found within the spread area. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Object colour | Cue colour palette; uncoloured drawn yellow, filled when selected, grey when not selectable. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Reset map objects | Returns objects moved by fades to home positions. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Monitor window | Live view of map and all objects. | No |  | https://qlab.app/docs/v5/audio/audio-map-editor/ |
| Objects tab: cue objects | Add/delete unlimited cue objects, default names A, B, C; renameable. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Objects matrix | Input rows routed to cue objects (listed first) and map objects, with all matrix behaviours. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |
| Cue object canvas | Drag or type cue object positions; map objects visible but fixed; spread, colour, zoom controls. | No |  | https://qlab.app/docs/v5/audio/audio-cues/ |

## Mic cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Mic cue | Plays live input with the same routing and effects as audio cues; runs until stopped unless given a finite duration. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |
| Input selection | Input patch or "(unpatched)" (passes no audio); channel count 1 to 24 (limited by device) and first input channel. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |
| Cross-device input/output | Input and output may be different devices, drift kept within about the sum of buffer sizes. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |
| Shared tabs | Levels, Objects, Trim, Audio FX behave as for Audio cues. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |
| Mic permission | Needs macOS microphone access; otherwise broken. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |
| Mic broken causes | Too few input channels, missing effect, missing or faulty input/output patch, no licence. | No |  | https://qlab.app/docs/v5/audio/mic-cues/ |

## Fades of audio and curves

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Fade cue | Changes values over its duration on a Group, Audio, Mic, Video, Camera or Text cue, list, output patch or map. | Partly | Audio, video and group targets; no lists or patches | https://qlab.app/docs/v5/audio/fading-audio/ |
| Contextual fade tabs | Tabs shown depend on target type. | Yes | Controls depend on the target | https://qlab.app/docs/v5/audio/fading-audio/ |
| Active parameters | Only activated controls (yellow) fade; click toggles. A fade with none active, or no target, is broken. | Yes | Tick box per level; nothing to fade is reported | https://qlab.app/docs/v5/audio/fading-audio/ |
| Level values | Typing at or below minimum limit, or non-numeric text, activates the control at -inf. | Yes | Tick the level and type -inf or off | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade matrix | Mirrors target cue's matrix and input names, or the patch's routing matrix. | Partly | Lists the target's routes and can add others | https://qlab.app/docs/v5/audio/fading-audio/ |
| Set levels from target | Opens paste-properties with Audio preselected to copy target's levels; ⇧⌘T does it without the sheet. | Yes | A ticked level starts at the target's level | https://qlab.app/docs/v5/audio/fading-audio/ |
| Set all silent levels | Clears all activations, returning the fade to a no-change state. | Yes | Untick each level | https://qlab.app/docs/v5/audio/fading-audio/ |
| Stop target when done | Optionally stops the target when the fade completes; otherwise it keeps running. | Yes | Then: Stop | https://qlab.app/docs/v5/audio/fading-audio/ |
| Absolute fade (default) | Parameters end at the set values whatever their starting point; overrides earlier relative fades. | Yes | Go to | https://qlab.app/docs/v5/audio/fading-audio/ |
| Relative fade | Adds or subtracts the values from current ones; repeats accumulate, clamped at workspace maximum. Distinct icon. | Yes | Change by | https://qlab.app/docs/v5/audio/fading-audio/ |
| Concurrent fades | Fades on one target with different active controls run independently, with own durations and curves. | Yes | Fades of different levels run independently | https://qlab.app/docs/v5/audio/fading-audio/ |
| Live meters | Target's meters show the changing levels; its control values do not move. | Partly | Output meters in show mode only | https://qlab.app/docs/v5/audio/fading-audio/ |
| S-curve | Default ease-in/ease-out shape (default comes from the Fade template). | Yes | Default shape | https://qlab.app/docs/v5/audio/fading-audio/ |
| Custom curve | Draggable points bend a smooth curve; delete key removes; reset to default; lock mirrors rising and falling curves. | Partly | Five preset shapes; no editable points | https://qlab.app/docs/v5/audio/fading-audio/ |
| Linear curve | As custom but straight segments with sharp corners. | Partly | Straight line only | https://qlab.app/docs/v5/audio/fading-audio/ |
| Parametric curve | Mathematical shape with an Intensity field. | Partly | Slow start and fast start presets | https://qlab.app/docs/v5/audio/fading-audio/ |
| Rising and falling curves | Separate curves for values going up and going down; same type, individually shaped for custom/linear. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Audio domain | Slider (console-like), decibel or linear scale for interpolating levels; affects only active audio fading. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Equal power and equal gain | Parametric curve in linear domain gives equal power; linear curve in linear domain gives equal gain. | Partly | Equal power curve; no equal gain | https://qlab.app/docs/v5/audio/fading-audio/ |
| Live fade preview | On by default; edits are applied to the running target immediately. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade object levels | Objects tab fades object matrix levels. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade object spread | Spread can be faded with or without movement. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Draw movement path | Object follows a path over the fade; green start, red end, yellow points, direction carets. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Path tools | Select and edit points; draw by click or freehand (⌥ inserts mid-path); double-click finishes. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Circle tool | Two clicks: start point then diameter; ⌥: centre then radius. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Path transforms | Flip vertical/horizontal, rotate selection by 90°, reverse direction; reset to template default. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Smooth path | Off: straight segments; on: curved through points. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Loop path | Fade repeats until stopped; jumps from end to start if they differ. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Merge | 0% snaps object to path start; N% spends first N% of duration converging onto the path, then follows it exactly. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Position indicators | Canvas shows live position (cue must be loaded or running for cue targets) and saved home position. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade audio effects | Tick an effect to morph its whole state from current to the fade's state; no per-parameter selection. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Set effect from target | Copies target's effect state into the fade; otherwise the unit's factory defaults are used. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade rate | Tickbox fades target's playback rate to a value (0.03 to 33), for Audio or Video targets. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Revert fade | ⇧⌘R after running restores only the levels that fade changed, leaving later unrelated changes. | No |  | https://qlab.app/docs/v5/audio/fading-audio/ |
| Fade broken causes | Missing target, nothing to fade, missing effect, licence needed (objects, rate, effects, patches). | Yes | No target, nothing to fade or target cannot fade are reported | https://qlab.app/docs/v5/audio/fading-audio/ |

## Not clear from the manual

- Post-wait origin with a pre-wait: it is said to start "when the cue is started" (sequences page) and alongside the duration (inspector page), which differ once pre-wait is non-zero. The auto-follow example implies follow fires after pre-wait plus duration.
- Whether auto-load fires when the previous cue is played or only when the playhead arrives, and whether "previous" means list order.
- Skip if disarmed: whether the skipped cue's own waits and continue mode vanish entirely, and what happens to a preceding auto-continue.
- Start First And Enter: playhead behaviour when children form sequences, or when the group is nested or triggered by hotkey.
- Start First And Enter: what GO does with a pre-wait or continue mode set on the group itself.
- Auto-follow on a Group: what counts as completion for each mode, especially looping playlists and Start Random.
- Start Random: behaviour when all children are playing or disarmed, and how shuffle memory treats children added later.
- Playlist: default crossfade duration and curve, behaviour of "previous" on the first child without loop, and how child pre-waits interact with forced continue.
- Playlist loop: whether shuffle reorders on each loop pass.
- Timeline groups: group duration definition, and how pausing or scrubbing interacts with pre-waits.
- Second trigger on release for cart cells: whether mouse release counts.
- Duck/boost: how multiple duckers combine, and whether the level is restored over the same time at the end.
- Fade and stop others: curve used, and effect on cues still in pre-wait.
- Panic: curve used, and treatment of cues in pre-wait or post-wait.
- Pause: whether waits and pending continues freeze.
- GO on a broken or disarmed standing-by cue: whether the playhead still advances.
- Playhead at the end of a list: whether it disappears, stays or wraps.
- Relative versus absolute fade collisions: what "supersede" means while both run; which of two absolute fades on one parameter wins.
- Parametric curve intensity range and formula; slider domain mapping; decibel domain behaviour at -inf.
- Object routing formula (distance falloff, gravity, shadow, filter width) is only described qualitatively.
- Gang behaviour after clamping is described loosely: whether original offsets are restored or lost.
- Integrated fade envelope range, and whether it repeats with each loop or slice.
- Maximum volume limit has no stated upper bound.
- Rate maximum/minimum interaction with Preserve pitch and with slices.
- Backup delay: preference range is given as 5 to 600 s, but its default is not stated.
- Gating of GO key when "key up" and the double-GO timer are both active is not detailed.
