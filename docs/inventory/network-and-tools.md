# Feature inventory: network and tools

QLab is a product of Figure 53; this list is written from its public manual, and Wyvern Live is not affiliated with them.

## Network cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Message types | Sends OSC, plain text or hex code to other devices, software or QLab itself, over TCP or UDP. | Partly | OSC over UDP only | https://qlab.app/docs/v5/networking/network-cues/ |
| Licence | Needs any licence; unlicensed cues are flagged as licence required. | Not needed |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Patch selection | Cue picks a workspace network patch or "(unpatched)", which will not play. Menu can open network settings or create a new patch. | Partly | Host and port typed in the cue | https://qlab.app/docs/v5/networking/network-cues/ |
| Multiple destinations | A patch with several destinations sends each message to all at once (e.g. primary and backup). | Yes | One cue per destination, set With previous | https://qlab.app/docs/v5/networking/network-cues/ |
| Send button | Test-sends the message; same as previewing the cue. | Yes | Preview the cue | https://qlab.app/docs/v5/networking/network-cues/ |
| OSC text syntax | One text field, one command: space-separated arguments, quoted strings keep spaces, digits are integers, digits with a decimal point are floats. | Yes | Address and Values fields: integers, decimals, quoted text | https://qlab.app/docs/v5/networking/network-cues/ |
| OSC 1.1 types | \T true, \F false, \I impulse, \N null. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Decimal separator | On comma-decimal locales, QLab silently sends a full stop. | Not needed |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Fade modes | Menu: No Fade (default without duration), Resend (default with duration), 1D Fade, 2D Fade. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Resend | Repeats the message for the cue's duration at a chosen rate, from 1 to 120 messages per second. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| 1D fade | Replaces the #v# token with a value faded From to To along an editable curve; floats (six decimals) or integers. Token may also sit in the address. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| 1D curve shape | Custom or linear curve, with reset to default. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| 2D fade | Replaces #x# and #y# tokens with the position along a drawn path; integers or floats. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| 2D path tools | Select, box-select, draw (option inserts mid-path, double-click ends), circle (option draws from centre), flip, rotate 90 degrees, reverse, numeric point editing, help list. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| 2D canvas settings | Width and height set value range; axis origin at centre (default) or a corner, display only; zoom (pinch, option-scroll) and pan. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Smooth and loop | Smooth path curves between points. Loop repeats until stopped; values jump if start and end differ. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Reset points | Restores the path shape defined by the cue template. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Live preview while drawing | With live preview on, dragging the path transmits messages immediately. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Plain text messages | ASCII only; no duration, fade or resend. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Hex code messages | Digits 0-9 and letters A-F only; no duration, fade or resend. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Device descriptions | Patch can use a built-in device library; inspector then shows menus, fields, checkboxes, sliders and 1D/2D fades for that device's commands. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Device library coverage | Dozens of targets, including QLab 5, ETC Eos, grandMA3, DiGiCo, Yamaha, Behringer/Midas, d&b DS100, L-ISA, disguise, Millumin, Companion, Videohub, PJLink, VISCA. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| QLab device description | Enter a cue number and pick a command; extra fields appear when the command needs arguments. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Per-patch template defaults | The cue template remembers separate Settings-tab defaults for each patch, applied when a cue is switched to that patch. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| OSC queries | #/address# inside a message is replaced by the queried live value at send time. | No |  | https://qlab.app/docs/v5/scripting/osc-queries/ |
| Continuous queries | With a duration, the query is re-evaluated and resent for as long as the cue runs. | No |  | https://qlab.app/docs/v5/scripting/osc-queries/ |
| Query rescaling | Level queries accept min and max arguments to rescale the result (e.g. liveAverageLevel to 0-100). | No |  | https://qlab.app/docs/v5/scripting/osc-queries/ |
| Localhost loopback | Destination "localhost" routes back into QLab without leaving the app; 127.0.0.1 reaches other software on the Mac. | Yes | Send to 127.0.0.1 on the show's own OSC port while listening | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Background image warning | Non-breaking warning if a 2D fade background image is missing; replace or remove it. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Broken states | No patch, incomplete patch, missing message, missing parameter values, invalid OSC, invalid hex, licence required. | Partly | Empty destination or bad address is reported; send failures show a notice | https://qlab.app/docs/v5/networking/network-cues/ |
| Output-disabled warnings | Non-breaking warning when external or local network output is overridden off. | No |  | https://qlab.app/docs/v5/networking/network-cues/ |
| Network patch fields | Name, type (OSC, plain text, device description), TCP/UDP, interface (or automatic), IP or mDNS name, port, optional QLab passcode per destination. | Partly | Host and port only | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Patch management | Unlimited patches (cmd-N adds); reorder, option-drag duplicate, drag to another workspace or Finder; multi-select. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Default patch | A new blank workspace has one patch that sends OSC to itself. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |

## OSC in

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Transports and port | UDP and TCP on port 53000 by default; TCP uses double-END SLIP framing. Workspace port configurable 1-65535; application still listens on 53000. | Partly | UDP only, port set in Settings, 53010 by default | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Reply port (UDP) | Replies go to port 53001 by default regardless of listening port; per client change with /udpReplyPort (0 resets to 53001). | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Plain text port | UDP 53535 (configurable per workspace) interprets text as OSC; no replies are sent. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Multiple workspaces | Every open workspace on a port receives the message; separate by port or prefix /workspace/{id or name}. | Not needed |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| OSC access switch | Per-workspace checkbox; when off, OSC and plain text have no effect on the workspace. | Yes | Listen toggle | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Permission scopes | View (read), Edit (create, delete, change cues and settings), Control (playhead, start, stop). | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| No Passcode row | Permissions for clients without a passcode; all unchecked by default, so they cannot connect. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Passcodes | New workspace has one random four-digit passcode with full access; any number may be added, each with own scopes. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Connect command | /workspace/{id}/connect {passcode} returns ok, badpass or error; repeated wrong attempts are increasingly delayed. Passcode must precede other commands. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Application messages and passcodes | If every workspace needs a passcode, connect to one first; /version and /workspaces are always accepted. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| UDP client timeout | UDP clients are dropped after 61 s of silence and must reauthenticate; /forgetMeNot or /udpKeepAlive true prevents it. TCP clients stay. | Not needed |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Heartbeat and disconnect | /workspace/{id}/thump returns "thump"; /disconnect ends the session. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Reply format | /reply{address} with a JSON string: address, status (ok, error, denied), data, and workspace_id when workspace-specific. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Which messages reply | Actions such as /go and /panic do not reply unless /alwaysReply is non-zero. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Custom reply format | /replyFormat with tokens #workspace_id#, #address#, #status#, #data#; empty string restores default. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Large replies | Some replies exceed a UDP datagram, so TCP is needed. | Not needed |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Status updates | /updates 1 pushes /update/workspace/{id}, .../cue_id/{id}, .../cueList/{id}/playbackPosition {cue_id} and .../disconnect; allowed at any permission level. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Cue addressing | /cue/{number}/..., /cue_id/{id}/..., /cue/selected, /cue/playhead (alias playbackPosition), /cue/active (running or paused). | Partly | /cue/{number}/ only | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Wildcards | OSC patterns: ? one character, * any run, [abc], [a-z], [!abc], {a,b}. Numbers with spaces or non-ASCII cannot be addressed. | No |  | https://qlab.app/docs/v5/networking/using-osc/ |
| Boolean coercion | Accepts OSC booleans, numbers (0 false, else true), strings starting n/f/0 false or y/t/1-9 true. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Toggle booleans | Any boolean method accepts argument "toggle" or a /toggle suffix (QLab 5.2+). | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Increment and decrement | Many cue properties accept /+ and /- with a delta (argument, or in the address from 5.5); option lists wrap round. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Live variants | A trailing /live changes the running value only: not saved, not undoable, cleared by reset. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Duplicate message filter | Identical OSC messages within an interval (default 0.1 s) are discarded. | Partly | Ignore GO for covers repeated GOs only | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Custom workspace OSC controls | Any incoming OSC message can be bound to built-in workspace commands, typed or captured; needs OSC access on. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Port conflicts | Warns if a port cannot be bound; from 5.6 a reset button retries and a disconnection warning shows. | Partly | A notice if the port cannot be bound; no retry button | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| OSC input logging | Logs tab can record every OSC message received. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |

## OSC dictionary: method groups

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Application | /version, /workspaces, /workingDirectory, /fontNames, /fontFamiliesAndStyles, /alwaysReply, /replyFormat, /udpReplyPort, /updates, /disconnect. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Application: overrides and windows | /overrides/{type}Enabled and /overrides/toggle{Type} for DMX, MIDI, MSC, SysEx, external and local network, timecode; /overrideWindow, /timecodeWindow. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Transport: go | /go, /go "number" (string only), /auditionGo; /cue/{n}/go moves the playhead then GOes. Workspace methods take an optional /workspace/{id} prefix. | Partly | /go only | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Transport: all cues | /pause, /resume, /stop (effect tails continue), /hardStop, /panic (second panic hard stops), /panicInTime s, /reset. | Partly | /stop, /pause, /resume | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Transport: one cue | /cue/{n}/ start, stop, hardStop, pause, hardPause, resume, togglePause, panic, panicInTime, load, loadAt, loadActionAt, loadFileAt, reset. | Partly | /cue/{number}/ start, stop, pause, resume | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Transport: preview variants | /cue/{n}/preview, auditionPreview, auditionGo, startAndAutoloadNext, loadAndSetPlayhead. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Start by argument | /cue/start {number} and /cue_id/start {id}. | Yes | /cue/{number}/start | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Playhead | /playhead/{number} (alias /playbackPosition), /playheadID/{id}, /playhead/next, previous, nextSequence, previousSequence, active, selected, none. | Partly | /next and /previous | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Selection | /select/{number}, /select_id/{id}, /select/next, /select/previous; /selectedCues reads it. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Workspace queries | /cueLists, /selectedCues, /runningCues, /runningOrPausedCues, /currentCueList, /currentCueListID, /basePath, /doubleGoWindowRemaining. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Workspace editing | /new {type}, /move/{id} {index} {parent}, /delete/{number}, /delete_id, /delete/selected, /delete/active, /renumber start increment prefix suffix, /save, /undo, /redo. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Workspace modes | /showMode, /toggleEditShowMode, /fullScreen, /liveFadePreview, /alwaysAudition, /auditionMonitors, /lightDashboard. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Light dashboard | /dashboard/ setLight, clear, revert, mode, nextMode, newCueWithAll, newCueWithChanges, record and update variants, undo, redo. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Cue status | /cue/{n}/ isRunning, isPaused, isLoaded, isBroken, isWarning, isPanicking, isAuditioning, isOverridden, isActionRunning, isTailingOut, isCrossfadingOut, isNextInPlaylist. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Cue progress | /cue/{n}/ preWaitElapsed, actionElapsed, postWaitElapsed and percent forms; maxTimeInCueSequence. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Common cue properties | /cue/{n}/ number, name, notes, armed, flagged, colorName, secondColorName, useSecondColor, preWait, postWait, duration, continueMode (0 none, 1 auto-continue, 2 auto-follow). | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Other common properties | autoLoad, skipIfDisarmed, fileTarget, cueTargetNumber/ID, temp target and duration, targetMode, patchTargetID, duckOthers/Level/Time, fadeAndStopOthers, secondTriggerAction, secondTriggerOnRelease, timecodeTrigger. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Read-only cue information | type, uniqueID, displayName, defaultName, listName, parent, children, cartPosition, hasFileTargets, hasCueTargets, allowsEditingDuration. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Batch query | /cue/{n}/valuesForKeys and valuesForKeysWithArguments take a JSON array of keys. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Second-trigger values | 0 nothing, 1 panic, 2 stop, 3 hard stop, 4 hard stop and restart, 5 devamp, 6 playlist next, 7 previous (6 and 7 playlist groups only). | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Group, list, cart | Mode, playlist options, shuffle, collapse/expand, playhead, cart size and moves, timecode sync settings. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Audio, Mic and Video audio | Levels, gangs, mutes, solos, patches, rate, pitch, start/end, play counts, slices, object audio. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Video, Camera, Text | Geometry, opacity, layer, blend mode, stage, crop, effects, clock type; camera input patch; text content and format. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Light, Fade, Devamp, Reset | Light command editing and collate/prune; fade mode, per-parameter enables, path; devamp options; reset target mode. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Network, MIDI, file, timecode, script | Patch selection by name, number or ID; message and fade fields; MSC fields; rate; framerate and LTC channel; script source and compile. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Workspace settings | /settings/... for audio maps (filters, marks, objects), patches, volume limits, minGoTime, lock playhead, stages, routes, patch lists and per-section undo/redo. | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |
| Show control subscription | /listen and /ignore (see Show control broadcast). | No |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |

## MIDI cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Message types | Voice message, MIDI Show Control or SysEx. No target; no duration unless fading. | Partly | Voice messages only | https://qlab.app/docs/v5/networking/midi-cues/ |
| Licence | Any licence. | Not needed |  | https://qlab.app/docs/v5/networking/midi-cues/ |
| Patch selection | MIDI patch, "(unpatched)" (will not play), open settings, or new patch with device. | Partly | Port by name, or the first port | https://qlab.app/docs/v5/networking/midi-cues/ |
| Send Message button | Test-sends the message. | Yes | Preview the cue | https://qlab.app/docs/v5/networking/midi-cues/ |
| Voice commands | Note On, Note Off, Program Change, Control Change, Key Pressure, Channel Pressure, Pitch Bend; each with a channel. | Partly | Note, control change, program change (velocity 0 releases); no pressure or pitch bend | https://qlab.app/docs/v5/networking/midi-cues/ |
| Voice fades | CC, key and channel pressure and pitch bend fade over a duration from an explicit start value to an end value, custom or linear curve. | No |  | https://qlab.app/docs/v5/networking/midi-cues/ |
| SysEx | Hex text field; leading F0 and closing F7 are added automatically. | No |  | https://qlab.app/docs/v5/networking/midi-cues/ |
| Broken states | No patch, incomplete patch, bad SysEx length, invalid SysEx characters, licence required. | Partly | A missing port shows a notice when the cue runs | https://qlab.app/docs/v5/networking/midi-cues/ |
| MIDI patches | Unlimited, named; cmd-N adds, reorder, duplicate, copy between workspaces; new workspace gets one per existing MIDI output. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |

## MSC

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| MSC cue fields | Command format, command, device ID (127 all-call), Q number, Q list, Q path. | No |  | https://qlab.app/docs/v5/networking/midi-cues/ |
| MSC command indices | Scripting uses numbers: GO 1, STOP 2, RESUME 3, TIMED_GO 4, LOAD 5, SET 6, FIRE 7, ALL_OFF 8, RESTORE 9, RESET 10, GO_OFF 11, extended 16-30. | No |  | https://qlab.app/docs/v5/scripting/parameter-reference/ |
| MSC format indices | All Types 127, Lighting 1, Sound 16, Machinery 32, Video 48, Projection 64, Process Control 80, Pyro 96, plus subtypes. | No |  | https://qlab.app/docs/v5/scripting/parameter-reference/ |
| MSC input enable | Per-workspace checkbox; device ID 0-126; also answers ID 127. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| Accepted categories | Responds to Sound, Lighting and Video (General) only. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC GO | Without number: GO on standby cue and advance. With number: start that cue; playhead not moved. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| MSC STOP (means pause) | With number pauses that cue; without, pauses "selected cues" per MIDI page but all per settings page. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC RESUME | Without number resumes all paused; with number that cue. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC LOAD | With number loads that cue; without, loads selected cues (MIDI page) or standing-by cue (settings page). | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC ALL_OFF | Stops everything; settings page calls it Panic. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| MSC STANDBY and SEQUENCE | Plus/minus move playhead by one cue or by one cue sequence. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC RESET | Without number: stops all, playhead to top, reverts temporary changes. With number: stop and revert that cue (MIDI page only). | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MSC cue number matching | Numbers are exact strings (1, 01 and 1.0 differ); cue list and cue path fields are ignored. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |

## Workspace MIDI control

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Listening channel | One channel 1-16 or Any, across all connected MIDI devices. | Yes | Each control takes a channel or any, from every input | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| Musical MIDI enable | Checkbox; maps workspace commands to Note On, Note Off, Program Change or Control Change. | Partly | Note, control or program; no note off | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Byte matching | Byte 2 accepts 0-127, >, < or "any"; ignored for Program Change. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Capture | Capture button waits for the next compatible message and binds it; click again to cancel. | No |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| Note-off pitfall | "any" velocity on Note On double-triggers devices that send velocity 0 for release. | Not needed |  | https://qlab.app/docs/v5/networking/using-midi-and-msc/ |
| MIDI cue triggers | Voice messages can start individual cues (Triggers tab), on the workspace channel or their own. | Yes | MIDI trigger per cue | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Light Dashboard MIDI | Maps MIDI to instrument, group, subcontroller or "selected" parameters; optional feedback output; own channel setting. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| MIDI input logging | Logs tab records received MIDI. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |

## MIDI file cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Playback | Plays a standard MIDI file, Type 0 or 1 (not 2), to one MIDI patch; any number of tracks, all 16 channels. | No |  | https://qlab.app/docs/v5/networking/midi-file-cues/ |
| Playback rate | Multiplier on all file tempi (0.5 is half speed). | No |  | https://qlab.app/docs/v5/networking/midi-file-cues/ |
| Clock | Timed by the computer clock, not audio or video devices. | No |  | https://qlab.app/docs/v5/networking/midi-file-cues/ |
| Loopback | An IAC bus destination lets the file trigger other cues or other apps. | No |  | https://qlab.app/docs/v5/networking/midi-file-cues/ |
| Broken states | No file, missing, invalid, file in Trash, no or incomplete patch, licence required. | No |  | https://qlab.app/docs/v5/networking/midi-file-cues/ |

## Timecode cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Generation | MTC or LTC; multiple independent streams at once; any licence. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| MTC output | Uses a MIDI patch; no channel. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| LTC output | Audio output patch plus cue output number, which defaults to 0 (invalid) until deliberately set. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| Framerates | 23.976, 24, 24.975, 25, 29.97 drop and non-drop, 30 drop and non-drop. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| Clocking | LTC follows the audio device clock (no drift); MTC follows the computer clock. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| Start and end time | Start frame and optional end frame linked to duration; with a duration the cue stops itself, otherwise runs until stopped. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |
| Broken states | No or incomplete MIDI patch, no or faulty audio patch, invalid output channel, licence required. | No |  | https://qlab.app/docs/v5/networking/timecode-cues/ |

## Timecode sync and triggers

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Per list or cart sync | Enable incoming timecode on a list or cart: LTC or MTC, input channel, SMPTE format. | No |  | https://qlab.app/docs/v5/networking/using-timecode/ |
| On start | Optionally start cues whose trigger times precede the first incoming frame. | No |  | https://qlab.app/docs/v5/networking/using-timecode/ |
| On stop | Triggered cues stop, pause or keep running. | No |  | https://qlab.app/docs/v5/networking/using-timecode/ |
| Freewheel | 0-2 s window in which dropouts are ignored. | No |  | https://qlab.app/docs/v5/networking/using-timecode/ |
| Cue timecode trigger | Per cue, as h:m:s:frames or real time h:m:s:milliseconds. | No |  | https://qlab.app/docs/v5/networking/using-timecode/ |
| Chasing | Triggered cues can start mid-way and jump forwards or back with incoming timecode; lists can start earlier cues after jumps. | No |  | https://qlab.app/docs/v5/general/new-in-qlab-5/ |
| Timecode window | Lists synced lists with format, input and incoming time, plus all running outgoing streams; empty when none. | No |  | https://qlab.app/docs/v5/tools/timecode-status-window/ |
| Large timecode display | Resizable readout for incoming or outgoing; shows the most recently started stream. | No |  | https://qlab.app/docs/v5/tools/timecode-status-window/ |
| Freewheel indicator | Countdown disc: red (will stop), yellow (will pause), grey (do nothing). | No |  | https://qlab.app/docs/v5/tools/timecode-status-window/ |

## Collaboration

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Primary and remotes | Several Macs edit one workspace on the primary over LAN or VPN, discovered by Bonjour; cues always run on the primary. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Permissions | View (plus flags and notes), Edit (cues and settings, no transport), Control (transport and playhead, no editing). | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Connecting | Launcher button, File menu or shift-cmd-K lists available workspaces. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Approval | Optional prompt on the primary: accept with default or chosen permissions, or reject; approved remotes reconnect silently. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Access table | Default permissions row, then each remote by name, Machine ID and IP; edit or remove. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Allow switch | Turning collaboration off refuses connections and disconnects current collaborators. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Show Mode restriction | Option to force all collaborators to view-only while in Show Mode. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Remote appearance | Purple title bar with "Remote", purple GO border, footer shows permissions and primary details. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Selection indicators | Extra cue-list column shows coloured dots for others' selections; inspector tabs show who is viewing. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Playhead sharing | Selection is independent by default; playhead is shared per list. Click status column or press L to move it; remotes may lock playhead to selection. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Conflicts | Last edit wins. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Undo | Per-user undo for lists and carts; Light Dashboard and each settings area share one history. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| No undo for structure | Creating, deleting and moving cues cannot be undone while collaborating; an explanatory message appears. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Remote file targets | Remote browser shows only files in or below the saved workspace's folder that suit the cue type. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Remote audio effects | Editable from 5.4 if installed on both Macs; otherwise visible but not adjustable. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Error messages | Access Denied, Action Rejected, Change Rejected, Connection Rejected, View Permission Disabled. | No |  | https://qlab.app/docs/v5/networking/collaboration/ |

## Show control broadcast

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Scope | Optional per workspace; reports status by MSC and OSC. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| MSC destinations | Enable checkbox plus any number of destinations, each a MIDI patch, command format and device ID; cmd-N adds. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| MSC mapping | GO sends GO with cue number; Panic All, Stop All, HardStop All send ALL_OFF; Reset All sends RESET. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| OSC subscribe | /listen and /ignore start and stop all messages; subscription is lost when the workspace closes. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Scoped subscribe | /listen/{event}[/{number, name, uniqueID or type}], likewise /ignore; combinable. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Cue events | /qlab/event/workspace/{go, auditionGo, cue/start, cue/stop, playhead} with number, name, uniqueID, type, plus four single-argument variants. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Workspace events | pauseAll, resumeAll, panicAll, stopAll, hardStopAll, resetAll, without arguments. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Start versus go | GO reports "go"; other starts, including preview and Start-cue targets, report "cue/start". | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Stop reporting | cue/stop fires for manual, cue-driven and natural endings. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Message format | /eventFormat with #workspace_id#, #address#, #status#, #data#; per client; only single-argument messages are then sent; empty resets, no argument queries. | No |  | https://qlab.app/docs/v5/networking/show-control-broadcast/ |
| Plain OSC | Broadcasts are ordinary OSC, not JSON replies. | Not needed |  | https://qlab.app/docs/v5/scripting/osc-dictionary-v5/ |

## Remote and Stream Deck

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| QLab Remote app | iOS 15+ app for QLab 3 to 5; finds workspaces by Bonjour or IP; ports 53000 and 53001; works over USB. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote read-only mode | Free tier: watch, edit notes and flags only. | Not needed |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote paid tiers | Show Control & Editing (run, edit, stage geometry) and Light Tools (keypad, instrument check) are separate purchases. | Not needed |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote login | QLab 5 workspaces always show a passcode keypad with "No passcode" option; encrypted connection. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote main view | GO, standby, notes, reset/pause/resume/panic all; swipe to move playhead or edit; long-press to reorder. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote carts and lists | Switch lists and carts, tap cart cues to start, Active Cues list. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote workspace actions | Toolbox, save, undo, redo, lock playhead, read-only toggle, edit stages, load to time, resizable or hideable transport. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote light tools | Keypad with command line and optional fade time, record/update/revert; instrument check at 10, 50 or 100 percent. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote cue editing | Basic properties of all cues, plus some audio, video and light settings; audio output maps need 5.5. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Remote hardware keys | Space GO, V preview, option variants audition, escape or backtick panic, cmd-T load to time, others. | No |  | https://qlab.app/docs/v5/networking/qlab-remote/ |
| Stream Deck plugin | Official plugin talks OSC, default 127.0.0.1:53000, per-action address and port; can target other Macs. | Partly | No plugin; any generic OSC button can send the addresses | https://qlab.app/docs/v5/networking/stream-deck/ |
| Stream Deck passcode limit | Plugin cannot send a passcode, so No Passcode permissions must be enabled. | Not needed |  | https://qlab.app/docs/v5/networking/stream-deck/ |
| Stream Deck transport keys | GO, audition GO, panic, pause, resume, reset; selected cue preview, panic, hard stop, pause/resume, load; start a numbered cue (wildcards allowed). | Partly | GO, stop all, pause, resume and numbered cue start over OSC | https://qlab.app/docs/v5/networking/stream-deck/ |
| Stream Deck editing keys | Move selection or playhead, create cue, continue mode, colours, flag, auto-load, arm, timecode capture, slice marker, rate, level, mute/solo, geometry. | Partly | Playhead next and previous only | https://qlab.app/docs/v5/networking/stream-deck/ |
| Stream Deck workspace keys | Toggle playhead lock, live fade preview, show mode, fullscreen, audition windows, dashboard, override window and overrides; custom OSC. | No |  | https://qlab.app/docs/v5/networking/stream-deck/ |
| Stream Deck dials | Selection, playhead, load to time, durations and waits, start/end, rate, level, geometry; press changes step size. | No |  | https://qlab.app/docs/v5/networking/stream-deck/ |

## Script cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| AppleScript execution | Runs AppleScript; any licence; new cues start with the template's script. | No |  | https://qlab.app/docs/v5/scripting/script-cues/ |
| Compile | Compile Script button shows errors; all scripts compile on workspace open unless control-option is held. | No |  | https://qlab.app/docs/v5/scripting/script-cues/ |
| Separate process | "Run in separate process" on by default so long scripts do not block QLab; off gives tighter timing. | No |  | https://qlab.app/docs/v5/scripting/script-cues/ |
| Broken states | Empty script, AppleScript error, not compiled, licence required. | No |  | https://qlab.app/docs/v5/scripting/script-cues/ |
| AppleScript dictionary: commands | About 60 commands: transport, playhead and selection movement, make/move/delete, levels, gangs, mute/solo, light editing, undo/redo/save. | No |  | https://qlab.app/docs/v5/scripting/applescript-dictionary-v5/ |
| AppleScript dictionary: objects | Classes for application, workspace, cue and cue types, cue list, light dashboard, override controller; enumerations and records for settable values. | No |  | https://qlab.app/docs/v5/scripting/applescript-dictionary-v5/ |
| External scripting | Addressable from other apps as com.figure53.qlab.5, by front or named workspace. | No |  | https://qlab.app/docs/v5/scripting/examples/ |

## Workspace status and warnings

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Six tabs | Warnings, Logs, Triggers, Art-Net, Video Metrics, Info. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Warning kinds | Broken cues, flagged cues, non-breaking, breaking and disconnection warnings. | Partly | Broken cues only | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Broken cues in sequences | A broken cue does not play but its waits, duration and continue still run so the sequence survives. | Partly | Delay and following cues still run; the broken cue takes no time | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Warning actions | Inspect Cue or jump to the relevant setting; Open Help opens the manual page. | Partly | Choosing a problem selects the cue | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Hide warnings | Per-warning hide, "Show hidden" reveals; header notes hidden items. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Logs | Toggle cue triggers (including double-GO blocks), MIDI input, OSC input, OSC output; text filter; checkbox state saved with workspace (5.5). | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Triggers tab | Sortable table of all cue triggers and workspace controls with Edit buttons. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Art-Net tab | Lists discovered Art-Net devices when the workspace has a light instrument. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Video metrics | FPS, target, render time; orange below 90 percent of target, red below 80. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |
| Info tab | Copyable workspace ID and Mac Machine ID. | No |  | https://qlab.app/docs/v5/tools/workspace-status-window/ |

## Auditioning

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Audition outputs | Seven categories: audio, video, MIDI, MTC, LTC, network, light; each unchanged, none, or alternate patch. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |
| Video and light redirect | Video can go to audition windows; light to the Dashboard Audition tab, not DMX. Alternate video patch needs a video licence. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |
| Audition GO and preview | Option-space and option-V: play standby sequence or selected cues through audition outputs; preview skips pre-waits and continues, keeps playhead. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |
| Interrupting audition | A normal start of an auditioning cue stops and restarts it on normal outputs; other normal cues are unaffected. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |
| Always audition | GO and preview become audition versions; GO button turns blue "Audition"; footer says Audition. Shift-cmd-A. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |
| Always audition exemptions | Does not affect workspace MIDI/MSC/OSC controls or OSC and AppleScript commands. | No |  | https://qlab.app/docs/v5/tools/auditioning-cues/ |

## Override controls

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Override window | Shift-cmd-O; suspend input and output separately for musical MIDI, MSC, SysEx, external network, local network, timecode, and DMX (output only). | No |  | https://qlab.app/docs/v5/tools/override-controls/ |
| Global scope | Overrides apply to all open workspaces. | No |  | https://qlab.app/docs/v5/tools/override-controls/ |
| Indicators | Red footer text for input overrides; red circle status icon on cues whose output is blocked. | No |  | https://qlab.app/docs/v5/tools/override-controls/ |

## Find

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Find tool | Cmd-F searches names, numbers, audio/video target file names, notes, Text, Network and Script contents, within one list or cart. | Partly | Numbers, names, file names and notes in the current list | https://qlab.app/docs/v5/tools/find/ |
| Toolbar cycling | The shortcut shows the tool, then focuses it, then closes it. | Partly | Cmd+F opens, Esc closes | https://qlab.app/docs/v5/tools/find/ |
| Navigation | Previous/next arrows (shift-cmd-G, cmd-G), Select Found selects all, Done clears. | Partly | Filters the list instead; no next, previous or select all | https://qlab.app/docs/v5/tools/find/ |
| Found playhead | If a found cue is standing by, the playhead is drawn black. | Not needed |  | https://qlab.app/docs/v5/tools/find/ |

## Paste cue properties

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Paste properties | Copy a cue, select targets, shift-cmd-V: categorised checklist showing only categories relevant to the selection. | No |  | https://qlab.app/docs/v5/tools/paste-cue-properties/ |
| Keyboard use | Arrows and space to choose, return applies, escape cancels. | No |  | https://qlab.app/docs/v5/tools/paste-cue-properties/ |
| Presets | Single-key presets toggle checkbox sets; P recalls the last used. | No |  | https://qlab.app/docs/v5/tools/paste-cue-properties/ |
| Default preset | A chosen default preset is pre-ticked each time. | No |  | https://qlab.app/docs/v5/tools/paste-cue-properties/ |

## Tools menu

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Load to Time | Cmd-T; type or slide to load the standby cue or sequence to a time; negative counts back from the end; cycles show, focus, close. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Renumber | Cmd-R: start, increment (decimals allowed), optional prefix and suffix; skips numbers already in use. | Partly | Cmd+R with first and step | https://qlab.app/docs/v5/tools/tools-menu/ |
| Delete numbers | Cmd-D clears selected cue numbers without affecting targets. | Partly | Clear the number field one cue at a time | https://qlab.app/docs/v5/tools/tools-menu/ |
| Jump to targets | Moves selection to the targets of selected cues. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Record cue sequence | Records manual firing into a Timeline or Start First group of Start cues with matching waits, below the selection; originals untouched. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Live fade preview | Fade and 2D Network edits apply immediately while the target plays; per workspace from 5.4. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Highlight related cues | Grey highlight on cues targeting or targeted by the selection. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Desktop backgrounds | Black out all screens' desktops and restore the saved ones. | Partly | The screen window covers the chosen display only | https://qlab.app/docs/v5/tools/tools-menu/ |
| Shuffle | Shuffles cue order in a Playlist group. | Partly | Shuffle option randomises playing order, not the list | https://qlab.app/docs/v5/tools/tools-menu/ |
| Target file actions | Open in external editor, reveal in Finder, open file target search. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Quick paste | Paste audio levels or integrated fade shape without the sheet. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Fade from target | Set parameters (sheet), audio levels (shift-cmd-T) or video geometry (control-option-cmd-V) from the target. | Partly | A ticked level starts at the target's level | https://qlab.app/docs/v5/tools/tools-menu/ |
| Revert Fade Action | Shift-cmd-R undoes only the changes that fade made to its target. | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| Context menus | Tools menu changes for Light Dashboard and light patch (unpatch, auto-patch, select all). | No |  | https://qlab.app/docs/v5/tools/tools-menu/ |
| File target search | Search a folder and subfolders for missing targets by name; choose among multiple matches; tick which cues to relink. | No |  | https://qlab.app/docs/v5/tools/file-target-search/ |

## Launcher and monitor windows

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Launcher | Version, web links, Open, New, Connect, Licenses buttons. | No |  | https://qlab.app/docs/v5/tools/launcher-window/ |
| Recents and templates | Recent workspaces (reveal in Finder) and templates tabs; Manage deletes, renames or sets default template. | No |  | https://qlab.app/docs/v5/tools/launcher-window/ |
| Launcher behaviour | Closes on opening a workspace, returns when the last closes; not shown if launched by opening a file. | Not needed |  | https://qlab.app/docs/v5/tools/launcher-window/ |
| Monitor windows | Float checkbox and clone button on all. | No |  | https://qlab.app/docs/v5/tools/monitor-windows/ |
| Output monitor | Live copy of a video stage. | No |  | https://qlab.app/docs/v5/tools/monitor-windows/ |
| Input monitor | Live view of a video input patch. | No |  | https://qlab.app/docs/v5/tools/monitor-windows/ |
| Audition monitors | Per-stage windows for redirected audition video; open automatically when needed. | No |  | https://qlab.app/docs/v5/tools/monitor-windows/ |
| Map monitor | Live audio map with objects; cue objects shown only while playing. | No |  | https://qlab.app/docs/v5/tools/monitor-windows/ |

## Application preferences

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Collaboration name | Name shown when connecting as a remote; defaults to account user name. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| At launch | Launcher, restore recent workspaces, new blank, new from default template, or nothing. | Partly | Opens the named file or a new show, and offers recovery | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Update checks | Optional prompt for updates; never downloads automatically; silent when offline. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Usage data | Checkbox that currently does nothing. | Not needed |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Show Mode protections | Optionally block App Nap, sleep, cmd-Tab and Mission Control. | Partly | Keeps the computer and displays awake | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Autosave interval | 5-600 s, application-wide. | Partly | Fixed-interval recovery copy, not adjustable | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Media playback log | CSV log of audio and video playback for rights reporting. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Workspace-open cue prompt | Optionally confirm before running an open cue; control-option on open skips it. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Debug logging | Levels 0 (default) to 3 in the system log. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Audio buffer | Per-device buffer size, default 512 samples; lists rates and channel counts. | Yes | Buffer in Settings, 64 to 1024 samples | https://qlab.app/docs/v5/general/qlab-preferences/ |
| Art-Net interface | Choose interface (default Automatic) and optional broadcast mode. | No |  | https://qlab.app/docs/v5/general/qlab-preferences/ |

## Keyboard shortcuts

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Editable per workspace | Controls, Keyboard tab assigns or removes shortcuts; up/down arrows cannot be used; clashes not prevented. | No |  | https://qlab.app/docs/v5/fundamentals/workspace-settings/ |
| Fixed escape | Escape panics all, double press hard stops; not reassignable. | Yes | Esc stops all, again at once | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Transport keys | Space GO, V preview, option-space and option-V audition, L load and move playhead, S panic selected (double tap hard stops), P pause/resume, [ pause all, ] resume all. | Partly | Space, V, P and Esc; no load, per-cue stop or audition | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Inspector field keys | N number, Q name, O notes, T target, option-T target type, E pre-wait, D duration, W post-wait, C continue mode, F flag. | No |  | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| File and edit keys | Standard macOS set, plus shift-cmd-N template, shift-cmd-K connect, cmd-comma settings, shift-cmd-V paste properties. | Partly | New, open, save, undo, settings | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Cue creation keys | Cmd-1 to 9 and 0 make cue types; reassigned by reordering the toolbox. | No |  | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| View keys | Shift-cmd-F full screen, cmd-I inspector, cmd-K toolbox, cmd-L lists, cmd-B warnings, cmd-J select cue, shift-cmd-[ and ] edit/show mode. | Partly | Show mode and text size | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Playhead and selection keys | Cmd-up/down select; shift-cmd-J and shift-cmd-arrows move playhead; = and - by sequence; option-cmd-arrows move cues. | Partly | Arrows select, Enter stands by, Alt+arrows move cues | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Window keys | Shift-cmd-W status, shift-cmd-O overrides, shift-cmd-D Light Dashboard. | No |  | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Light Dashboard keys | New cue with changes or all, update latest/selected/originating, revert; these co-opt standard keys. | No |  | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |
| Editor keys | > and < expand/collapse groups; waveform I/O/M and zoom; fade curve and timeline nudging; 2D canvas modifiers. | Partly | Arrows open groups, move waveform handles and timeline bars | https://qlab.app/docs/v5/general/keyboard-shortcuts/ |

## Licence-gated features

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Licence types | Audio, video and lighting; any one also unlocks MIDI, network, show control, scripting and workflow features. | Not needed |  | https://qlab.app/docs/v5/general/licenses/ |
| Any-licence features | Network, MIDI, MIDI file, timecode, script, devamp, target, pause, arm/disarm cues; timecode triggers; broadcast; backups; media log; unlimited lists and carts. | Not needed |  | https://qlab.app/docs/v5/general/features/ |
| Free-tier remote control | The feature chart's row for OSC, MIDI, MSC and iOS control lost its ticks; see open questions. | Not needed |  | https://qlab.app/docs/v5/general/features/ |
| Tier limits | Free: 2 audio outputs, 2 channels per file, 1 single-output stage, 16 DMX addresses. Audio: 128 outputs, 24 channels. Video: unlimited stages. | Not needed |  | https://qlab.app/docs/v5/general/features/ |
| Collaboration licensing | Licensed remotes always connect; unlicensed remotes get view only, except one per primary licence gets full access. All behave per the primary's licences. | Not needed |  | https://qlab.app/docs/v5/networking/collaboration/ |
| Demo mode | All features for 60 minutes; copying cues and settings in is disabled; ends on expiry or reopen. | Not needed |  | https://qlab.app/docs/v5/general/features/ |
| Licence forms | Standard (two Macs, perpetual), rent-to-own (dated, credit accrues), site (10+), educational discounts. | Not needed |  | https://qlab.app/docs/v5/general/licenses/ |
| Installation | Account sign-in, offline activation file via Machine ID, or USB drive; no internet needed to run; remote deactivation. | Not needed |  | https://qlab.app/docs/v5/general/licenses/ |

## Not clear from the manual

- The list of commands that can be bound under Controls (Workspace MIDI and OSC) is in a table that did not survive as text. Named elsewhere: GO, Pause All, Panic, Load, playhead to next and previous cue sequence. Default bindings, if any, are not stated.
- MSC GO with a cue number: the MIDI page says only that the cue starts; the settings page adds that the playhead does not move.
- MSC STOP and LOAD without a number: selected cues (MIDI page) against all cues or the standing-by cue (settings page).
- MSC ALL_OFF: "stop all playing cues" against "Panic". RESET with a cue number appears on one page only.
- OSC access: the Remote page says OSC is on by default; settings say passcode-less access is off by default.
- Jump to targets is option-cmd-J on the Tools menu page but shift-cmd-J on the shortcuts page, which also gives shift-cmd-J to Move playhead to cue.
- Network patch transport: the settings page offers TCP or UDP; the new-features page says plain text and hex go by UDP.
- Duplicate OSC interval: whether it applies per client or globally, and whether it covers plain-text input, is not said.
- Resend rates: only the 1 to 120 per second range is given, not the menu steps or default.
- Feature chart tick marks were lost in text extraction, so free-tier availability of remote control and several other rows cannot be read from it.
- Permission columns in the OSC dictionary lost their symbols, so per-method view/edit/control access is only partly known.
- Audition options permitted per output type lost their tick marks.
- Stream Deck: the scale dial reset is given as 0 and the level bump text refers to rate; both look like manual errors.
- MSC broadcast behaviour for individual cue stops is not listed.
- Timecode lookback and jump-handling options are documented on the cue list page, outside this set.
