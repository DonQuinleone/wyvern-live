# Feature inventory: video, lighting and other cues

QLab is a product of Figure 53; this list is written from its public manual, and Wyvern Live is not affiliated with them.

## Video cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Video cue | Plays a video or still image file target; needs a file and a stage to work. | Yes | Films and stills, on one display or in a window | https://qlab.app/docs/v5/video/video-cues/ |
| Still image duration | A still runs indefinitely until stopped, unless given a finite duration. | Partly | Runs until stopped; a length needs a Stop cue | https://qlab.app/docs/v5/video/video-cues/ |
| Moving image codecs | MPEG-1/2/4, H.263/264/265, ProRes 422 family and 4444/XQ, Photo-JPEG, DV/DVCPRO variants, Hap, Hap Alpha, Hap Q. | Partly | Whatever the system webview decodes | https://qlab.app/docs/v5/video/video-cues/ |
| Containers and stills | mov and mp4 recommended. Most still formats work (PNG, JPG advised); PSD and PDF unsupported. | Yes | MP4, MOV, M4V, WebM; PNG, JPEG, WebP, SVG | https://qlab.app/docs/v5/video/video-cues/ |
| Alpha channel | Transparent video needs premultiplied alpha to composite correctly. | Partly | Depends on the system webview; not verified | https://qlab.app/docs/v5/video/video-cues/ |
| Mixed frame rates | Sources of any frame rate play, including several different rates on one stage, without matching the output. | Yes | Played by the system webview | https://qlab.app/docs/v5/video/introduction-to-video/ |
| Any source resolution | No need to match media resolution to stage; smaller content is surrounded by black, larger content extends off the stage. | Partly | Always scaled to fit or fill; no one-to-one size | https://qlab.app/docs/v5/video/introduction-to-video/ |
| I/O: file target | Shows path; set by double-click or Finder drag; buttons clear the target (file kept) or reveal it in Finder. | Partly | File button; no reveal or clear | https://qlab.app/docs/v5/video/video-cues/ |
| I/O: format readout | Shows video codec, pixel dimensions and frame rate; audio codec, channel count and sample rate. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Audio track selection | For files with multiple tracks, a menu picks the audio track, showing codec, channels, layout (if in metadata) and sample rate. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Clock choice | Follow video clock (smoothest picture, audio sync not guaranteed) or audio clock (synchronous with same patch, occasional skipped or repeated frame). | Partly | Picture always follows the audio clock | https://qlab.app/docs/v5/video/video-cues/ |
| Video clock selection rule | Multi-output stage uses the highest refresh rate output; ties favour physical over NDI/Syphon, then effectively random. | Not needed |  | https://qlab.app/docs/v5/video/video-cues/ |
| Stage assignment | Exactly one stage per cue; (unpatched) means the cue will not play. Menu can open stage settings or create a new stage with route. | Partly | One display for the whole show | https://qlab.app/docs/v5/video/video-cues/ |
| Stage monitor and editor | Monitor button opens the stage's monitor window; Edit opens the stage editor; true pixel dimensions shown, not Retina points. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Audio output patch | Separate patch for the file's audio; (unpatched) stops the cue playing. Shows device sample rate, offers edit or new patch. | Partly | Film sound goes to the show's outputs through the cue's levels grid | https://qlab.app/docs/v5/video/video-cues/ |
| Hold at end | Checked: last frame stays and cue remains active until stopped. Unchecked: cue stops after last frame. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Time and loops | Same waveform, slice and loop controls as Audio cues. | Yes | Same waveform and loop controls as audio | https://qlab.app/docs/v5/video/video-cues/ |
| Audio tabs | Levels, Objects, Trim and Audio FX tabs appear only if the file has audio, behaving as for Audio cues. | Yes | Levels appear when the file has sound | https://qlab.app/docs/v5/video/video-cues/ |
| Channel layout naming | Audio channel layout metadata names mixer inputs; names are editable in QLab without altering the file. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Broken: file problems | No target, missing file, file in Trash, unreadable, incompatible codec, or width/height over 16,000 px. | Partly | Missing, or cannot be shown | https://qlab.app/docs/v5/video/video-cues/ |
| Broken: output problems | No stage, incomplete stage, audio present but no patch, faulty patch, NDI device with no audio channels, missing Audio Unit. | Partly | Missing outputs are reported; a missing display is not, and a window is used | https://qlab.app/docs/v5/video/video-cues/ |
| Broken: all slices zero | A sliced cue where every slice has play count 0 is flagged broken. | Not needed |  | https://qlab.app/docs/v5/video/video-cues/ |
| Broken: licence | Custom geometry, blend modes, video or audio effects and timecode triggers need a video licence. | Not needed |  | https://qlab.app/docs/v5/video/video-cues/ |

## Geometry

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Geometry mode | Each cue is either Fill Stage or Custom. Camera and Text cues share the same Geometry tab. | Partly | Fit or Fill only | https://qlab.app/docs/v5/video/video-cues/ |
| Fill Stage: Fit | Scales uniformly to show the whole image; unused areas stay transparent (not black), showing lower layers. | Yes | Fit | https://qlab.app/docs/v5/video/video-cues/ |
| Fill Stage: Fill | Scales uniformly to cover every stage pixel; overflow is cropped off. | Yes | Fill | https://qlab.app/docs/v5/video/video-cues/ |
| Fill Stage: Stretch | Scales width and height independently to cover the stage exactly. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Opacity | 0% to 100%, with reset. Does not alter the media's own alpha. | Yes | Opacity field | https://qlab.app/docs/v5/video/video-cues/ |
| Smooth scaling | Checkbox: antialiased scaling when on, nearest-neighbour when off. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Layer | 1001 levels: bottom, 1 to 999, top. Same-layer cues stack by start order, latest on top. | Partly | Later starts are on top; no layer setting | https://qlab.app/docs/v5/video/video-cues/ |
| Custom: natural size | Cue displays at its native pixel dimensions; tab shows a thumbnail on a box representing the stage. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Crop | Pixels trimmed from top, bottom, left and right edges, with reset. Cannot be faded (use Shutter or Window effect). | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Translation | Pixels from stage centre; positive is right and up. Drag thumbnail or type; reset button. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Scale | Multiplier of natural size (1.0 = native); aspect lock can be opened; scroll on thumbnail adjusts; reset button. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| 3D rotation | X, Y, Z drag or typed values using quaternions; the numbers show only the current adjustment, not an absolute orientation. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Anchor point | Centre of rotation, translation and scale; default (0,0) is cue centre; draggable cross, reset button. | No |  | https://qlab.app/docs/v5/video/video-cues/ |

## Video effects

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Effect stack | Add several live effects per cue from a menu; rendered in list order, in real time. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Effect controls | Selected effect shows text fields, sliders and colour swatches; Set Default Parameters resets only that effect. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Remove effect | Each effect has its own remove button. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Linear key for transparency | A linear key effect can turn green or blue screen backgrounds into alpha, e.g. for keyed output. | No |  | https://qlab.app/docs/v5/video/video-output/ |

## Blend modes

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Per-cue blend mode | Set on the Video FX tab; combines the cue with lower-layer cues per pixel and channel on a 0.0 to 1.0 scale. | No |  | https://qlab.app/docs/v5/video/video-cues/ |
| Darken | Takes the darker value per channel. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Multiply | Multiplies foreground and background. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Color Burn | Inverts background, divides by foreground, inverts result. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Linear Burn | Sum of layers minus 1. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Lighten | Takes the brighter value per channel. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Screen | Inverts both, multiplies, inverts. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Color Dodge | Background divided by inverted foreground. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Linear Dodge | Adds the two layers; lowers contrast. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Overlay | Multiply or Screen chosen by background: above 0.5 lightens, below darkens, 0.5 neutral. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Soft Light | Interpolation between Multiply and Screen; like Overlay with a different curve. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Hard Light | Inverse of Overlay: foreground above 0.5 lightens, below darkens, 0.5 neutral. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Pin Light | Darken below 0.5, Lighten above 0.5; fewer mid-tones, strong contrast. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Difference | Absolute value of background minus foreground. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Exclusion | Like Difference with less contrast; mid-tones pull towards grey. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Subtract | Background minus foreground, floored at 0. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Divide | Divides the layers; dark foreground brightens, bright foreground has little effect. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Hue | Foreground hue with background brightness and saturation. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Saturation | Foreground saturation with background brightness and hue. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Color | Foreground hue and saturation with background brightness. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Luminosity | Foreground brightness with background hue and saturation. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Addition Compositing | Like Linear Dodge but brighter. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Maximum Compositing | Between Linear Dodge and Addition Compositing in contrast. | No |  | https://qlab.app/docs/v5/video/blend-modes/ |
| Source Atop Compositing | Foreground shown only where background has pixels (key and fill behaviour). | No |  | https://qlab.app/docs/v5/video/blend-modes/ |

## Stages and output patches

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Signal path | Cue, stage, region, output route, device. Routes insulate cues and stages from hardware swaps. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Unlicensed video | Single device only, chosen in one global menu that applies to every cue. | Not needed |  | https://qlab.app/docs/v5/video/video-output/ |
| Automatic stages | New workspace creates a stage per connected display. | Partly | Connected displays are offered in Settings | https://qlab.app/docs/v5/video/video-output/ |
| Stage list | Columns: name, resolution, devices, Edit, Monitor, delete (undoable). OSC control needs OSC-safe names. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Stage resolution | Any size up to 16384 x 16384. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| New stage options | Empty (1920 x 1080, no regions), from a route, from part of an output, multi-output wizard, new NDI or Syphon output. Shortcut Cmd-N. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Multi-output stage wizard | Asks projector count, resolution and physical layout, then builds a configured stage. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Stage layer | Stages sharing a device stack by stage layer, overriding cue layers. Equal layers are ordered alphabetically. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Keep rendering between cues | Running cues paint a black stage background; with no cues the desktop shows. Option holds black until quit or panic. | Yes | The screen stays black while the show has any video cue | https://qlab.app/docs/v5/video/video-output/ |
| Stage resize | Resize with options to keep aspect ratio and to scale regions or not. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Stage mask | Greyscale image: black hides, white shows. Other images are converted and scaled (scaling costs performance). Feathering and holes possible. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Mask live reload | Mask file is watched and reloaded on change; no built-in mask editor; remove button. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Regions | Lettered (A, B...) with colour and thumbnail; each assigned to one output route; add, draw, move, delete; may overlap. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Region geometry | Size, lower-left (editable) and upper-right (read-only) relative to stage centre; regions cannot leave the stage. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Canvas snapping | Edges, centrelines and region edges are magnetic; Cmd disables. Selectable canvas zoom; unassigned regions dotted. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Region keyboard nudges | Arrows move 1 px, Shift 10 px; Option resizes 1 px, Option-Shift 10 px. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Edge blending | Per-side feather with auto option for overlaps keeping constant brightness; manual widths; stage-wide blend gamma; blend areas hatched. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Alignment grid | Per-region monochrome grid; show or hide all, export PNG, white-on-black or inverse, optionally disable edge blends while shown. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Alignment guides | Stage or route checkbox draws coloured border, centrelines, corner marks and labels on the full, unwarped route raster. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Warping | Per region: drag control points, edges or whole region; values for region centre and selected point. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Mesh splits | Control point density per axis, 1 to 32 in powers of two. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Warp reset | Size on Stage or Size of Route; both reset splits to 1. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Warp types | Perspective (default, continuous), Linear, or Bezier (16 points per split). Applies to all regions sharing a route. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Linked control points | Exactly coincident points of different regions can be linked (drawn as diamonds) and unlinked. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Warping modifiers | Shift fine-tunes, Cmd disables snapping, Option-drag moves region by a point; W A S D select points, arrows nudge 1 px (Shift 10). | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Warp guidelines | Editor-only 4 x 4 grid over route (configurable) that control points snap to. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Output routes | List with name, resolution, device and use menus, guides checkbox, Edit, delete (undoable); missing devices shown italic '(missing)'. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| New route options | From a device, new NDI output, new Syphon output, or partial screen device. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Route dimensions | 1 x 1 to 30,000 x 30,000; Set from Device copies device size. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Route rotation and mirror | 90 degree rotation steps; rear projection mirrors horizontally. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Route scaling mode | Center (1:1, crop or black), Fit (letterbox), Stretch, Fill (crop) when route and device sizes differ. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Partial outputs | A route can use part of a device, e.g. behind display splitters, treating it as a whole device. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Output device types | Mac displays, Blackmagic outputs, NDI, Syphon; AirPlay unsupported. List shows name, resolution, refresh or audio info. | Partly | Computer displays only | https://qlab.app/docs/v5/video/video-output/ |
| Blackmagic outputs | Each output is a separate device; choose resolution/frame-rate mode; device name read-only and renaming needs a QLab restart. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Blackmagic keying | None (default), external key/fill pair, or internal keying over a live input. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Blackmagic pixel format | BGRA (required for keying) or Y'CbCr (some high resolutions and rates). | No |  | https://qlab.app/docs/v5/video/video-output/ |

## NDI and Syphon

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| NDI and Syphon outputs | Any number as virtual devices with editable name, resolution and frame rate; delete is undoable. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| Virtual outputs stay alive | Once sending, NDI and Syphon outputs persist until the workspace closes, even after panic or hardStop. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| NDI output audio | NDI device can carry configurable audio channels; an audio patch may use it, optionally. | No |  | https://qlab.app/docs/v5/video/video-output/ |
| NDI input | NDI sources are selectable in video input patches, named DEVICE (SOURCE); embedded audio channel count selectable per cue. | No |  | https://qlab.app/docs/v5/video/using-ndi/ |
| NDI ports | mDNS 5353, messaging TCP 5960, streams counting up from 5961; QLab follows this. | No |  | https://qlab.app/docs/v5/video/using-ndi/ |
| Syphon input | Any Syphon source on the Mac can feed Camera cues. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |

## Camera cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Camera cue | Shows live video with the same routing, geometry and effects as Video cues; runs until stopped unless given a duration. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Embedded live audio | Each Camera cue contains a Mic cue; audio may come from the same or a different device. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Video sources | UVC and IIDC cameras, Blackmagic capture, Syphon, NDI. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Permissions | macOS camera and microphone permission required; lack of either breaks the cue. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Video input patch | Choose patch or (unpatched, will not play); monitor button shows live input; create or edit patches. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Audio input patch | Optional; (unpatched) means no audio. NDI video forces NDI's own audio, with no patch. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Input channel range | Channel count 1 to 24 (limited by device) and first input number. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Audio tabs | Levels, Objects, Trim, Audio FX appear only if audio is used. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |
| Broken conditions | No permission, missing or faulty input patch, stage or audio patch, too few inputs, NDI without audio channels, missing effect, no video licence. | No |  | https://qlab.app/docs/v5/video/camera-cues/ |

## Text cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Text cue | Renders styled text to an image (PNG) when started, with all Video cue geometry and effects. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Rich text | Font, size, style, text colour and text background colour per selection; mixed styles in one cue. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Alignment | Left, centre, justified, right; one setting for all text in the cue. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Width | Auto-fits text by default; settable width, height always automatic (add blank lines to pad). Rendered size shown; pixel ruler. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Line spacing | Adjustable numeric value. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Transparent default background | Editor shows black with white default text; running alone it appears over black. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Editor preview zoom | Scales editor display only, not output. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Missing font | Cue breaks and uses a temporary default; saving then adopts that default permanently. | No |  | https://qlab.app/docs/v5/video/text-cues/ |
| Broken: invalid size | Font size, scale, width and effects giving an invalid image break the cue; also no or incomplete stage, or no licence. | No |  | https://qlab.app/docs/v5/video/text-cues/ |

## Fading video

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Fade cue for visuals | Fades geometry, opacity, effect parameters and rate of Video, Camera or Text cues; tabs shown depend on target type. | Partly | Opacity only | https://qlab.app/docs/v5/video/fading-video/ |
| Cue or patch target | Fade cue can target a cue or a workspace patch. | Partly | Cues only | https://qlab.app/docs/v5/video/fading-video/ |
| Functional requirement | Needs a target, a duration and at least one active parameter. | Yes | Target, time and at least one setting | https://qlab.app/docs/v5/video/fading-video/ |
| Per-parameter activation | Each parameter has a checkbox (off by default) and reset button; only checked ones change. | Yes | Tick box per setting | https://qlab.app/docs/v5/video/fading-video/ |
| Set from target | Geometry from Target (Ctrl-Opt-Cmd-V, paste-properties sheet) and Video FX from Target copy current values. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Fade opacity | Whole numbers 0% to 100%. | Yes | Opacity in a Fade cue | https://qlab.app/docs/v5/video/fading-video/ |
| Fade translation and scale | Typed or by dragging/scrolling a preview thumbnail; scale axes linked or separate. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Fade rotation | Default 3D quaternion, never more than 180 degrees per axis; or single-axis mode with a chosen number of degrees. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Fade effect parameters | All parameters of all effects on the target are listed; any number can be faded together. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Fade playback rate | Fade rate to 0.03 to 33 times; no effect on Camera or Text cues. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Stop target when done | Optional: target stops when the fade completes. | Yes | Then: Stop | https://qlab.app/docs/v5/video/fading-video/ |
| Curve shapes | S-Curve (default, template-set), Custom (smooth points), Parametric (Intensity), Linear (sharp points). | Partly | Five presets, no editable points | https://qlab.app/docs/v5/video/fading-video/ |
| Rising and falling curves | Separate curves for increasing and decreasing values, lockable to mirror; Delete removes a point; reset button. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Preview | Button toggles live fade preview. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Relative fades | Scale and opacity multiply (0.9 thrice gives 72.9%); translation and rotation add; cue icon changes. | Partly | Opacity changes add rather than multiply | https://qlab.app/docs/v5/video/fading-video/ |
| Absolute supersedes relative | Absolute fades override values left by earlier relative fades. | Yes | Go to replaces the current value | https://qlab.app/docs/v5/video/fading-video/ |
| Revert Fade Action | Shift-Cmd-R restores target values from before that fade ran, only for values not since changed by others. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| 2D path mode | Fades two parameters along a drawn path (translation by default; any pair of translation, rotation, scale axes). Disables other tabs. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Path drawing tools | Select (box multi-select, numeric edit), draw points or freehand (Option inserts mid-path), circle (Option: centre and radius). | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Path transforms | Flip vertical or horizontal, rotate 90 degrees, reverse direction. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Path canvas | Settable width/height (default stage size, not limits), axis origin placement, zoom and pan; start, end and live markers. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Merge percentage | If target is off the path start, it blends onto the path by this fraction of duration; dotted line previews. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Smooth path | Curved or straight segments between points. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Loop path | Repeats until stopped; jumps from end to start if they differ. Reset Points restores template path. | No |  | https://qlab.app/docs/v5/video/fading-video/ |
| Broken fade | Missing target, no active parameter, missing effect, or licence (video for geometry/effects; audio or video for rate, patch, audio FX fades). | Yes | No target or nothing to fade is reported | https://qlab.app/docs/v5/video/fading-video/ |

## Light cues

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Light cue | Stores lighting commands applied over a duration and curve; no target; can touch any number of parameters. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Unrecorded means untouched | Instruments not in a cue keep their current level, so results depend on run order. Untouched lights start at 0. | No |  | https://qlab.app/docs/v5/lighting/introduction-to-lighting/ |
| Command line | Type commands in the Levels tab to add them to the cue. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Add Command menu | Lists instruments and groups; those already in the cue are greyed out. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Order matters | Commands are interpreted top to bottom; new ones append at the bottom. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Safe Sort | Sorts commands alphabetically but leaves any whose move would change the result. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Slider view | Sliders with yellow current-value marks, drag to reorder; colour and pan/tilt controls appear beside. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Tile view | Tiles with brightness outline; drag or type; rows selectable; no reordering; hover to delete. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Text view | Edit commands as plain text; invalid commands visible only here. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Inspector edits are blind | Changes to a cue do not reach the stage until it is run. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Collate previous cues | Option: acts as if all earlier Light cues in the list had run, giving the same look from anywhere. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Curves | Custom (default), Linear, S-Curve (fixed), Parametric (Intensity); separate rising and falling; reset button. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Duration field | Editable in the Curve tab, mirrors cue duration. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |
| Broken light cue | Invalid command, no referenced instrument patched, broken definition, or USB DMX device disconnected. | No |  | https://qlab.app/docs/v5/lighting/light-cues/ |

## Light patch and instruments

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Art-Net output | Art-Net version 3 over Ethernet or Wi-Fi. | No |  | https://qlab.app/docs/v5/lighting/introduction-to-lighting/ |
| USB DMX | Enttec DMX USB Pro and Mk2, DMXking ultraDMX and eDMX models, Yarilo DMX PRO. | No |  | https://qlab.app/docs/v5/lighting/introduction-to-lighting/ |
| Instruments | One per physical DMX device, each with parameters from a definition; per-workspace patch. | No |  | https://qlab.app/docs/v5/lighting/introduction-to-lighting/ |
| New Instrument | Cmd-N popover: quantity, definition and other options. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Naming | Unique names of letters, numbers, spaces; numeric by default. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Light groups | Cmd-G; contain instruments or other groups; optionally include selection. Every instrument is in a default 'all' group. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Patch table | Sorted by name, expandable to parameters or members; status, name, address, output, note; optional definition and groups columns. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Addressing | Enter start address; unique per universe per device. Conflicts are accepted but mark instruments broken. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Free address limit | Without a licence, instruments beyond 16 addresses are broken. | Not needed |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Art-Net addressing | Universe (from 0), Sub-Net, Net; all nodes share one address space. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| USB universes | Each USB device has its own universes starting at 0. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Unpatched | Output None leaves instrument unpatched and hidden from the Dashboard. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Auto-patch | Selected or all: choose device and start address; assigns sequentially, overwriting addresses only. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Patch menu | Unpatch all or selected; select all or all unpatched; delete selected with Cmd-Delete. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Workspace definitions | Used definitions are embedded in the workspace (and global library), persisting until deleted; in-use ones cannot be deleted. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Definition management | New, duplicate, delete, save to library, update from library (same name, different parameters), filter, grouped by manufacturer. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Definition contents | Unique name, manufacturer, at least one ordered parameter; optional virtual parameters and default parameter. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Parameter attributes | Name (unique; letters, numbers, spaces), 16-bit (two adjacent addresses, 0 to 65535), percent display, home value. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Default parameter | Receives commands naming no parameter; usually intensity; may be changed or set to none. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| RGB virtual parameter | At least red, green, blue, plus optional extra emitters; several allowed for multi-cell fixtures. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| CMY and HSI virtual parameters | CMY gives a subtractive picker; HSI covers HSI or HSV fixtures. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Pan/Tilt virtual parameter | Joint pan and tilt pad. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| One-to-Many virtual parameter | One control driving several parameters, including other virtual ones (e.g. master intensity). | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Dashboard MIDI mapping | A tab maps incoming MIDI to instrument parameters for control surfaces. | No |  | https://qlab.app/docs/v5/lighting/light-patch-editor/ |
| Light Library window | Global library edited like workspace definitions; user definitions are JSON .qlablight files in ~/Library/Application Support/QLab/LightLibrary. | No |  | https://qlab.app/docs/v5/lighting/light-library/ |
| Stock definitions | Shipped inside the app: generic dimmer, iris, RGB/RGBW/RGBAW, scroller, variable white (several in 8/16-bit), plus many manufacturers. | No |  | https://qlab.app/docs/v5/lighting/light-library/ |
| Definition import | Since 5.6, double-clicking a .qlablight offers import to the front workspace or global library. | No |  | https://qlab.app/docs/v5/lighting/light-library/ |

## Dashboard

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Live tab | Shows and edits live levels; changes go to hardware immediately; running cues animate. Window menu or Shift-Cmd-D. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Editing methods | Command line, drag sliders/tiles, double-click or drag value fields. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Over Time | Fades a typed command over a given time; field resets to 0 after each use. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| All or Used | All patched items, or only those recorded in cues or manually changed. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Slider and tile views | Sliders sorted by name with Shift-click multi-drag; tiles split into groups, single- and multi-parameter instruments. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Precision | Sliders/tiles snap to whole numbers; decimals only in fields for percent parameters (more places for 16-bit); Shift drags finer. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Modified indication | Adjusted controls turn yellow, handle points in direction of last change; group rows mark differing member levels. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Parameter disclosure | Multi-parameter items show the default parameter, expandable to all; groups expose all members' parameters. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Additive colour picker | Triangle pad plus per-emitter sliders and a percentage slider scaling all; two-finger swipe, Shift for fine. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Subtractive and HSI pickers | Inverted CMY triangle; circular HSI whose intensity slider drives the real intensity parameter. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Pan/tilt pad | Pan horizontal, tilt vertical, gridlines every 10%. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Sidebar extra sliders | Right-click sidebar to show default and other parameter sliders. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Latest Light cue | Shows the most recently run Light cue. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Revert Changes | Cmd-R returns manual changes to last set levels over the panic duration; undo/redo also available. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Clear All | Drops manual changes and sends every parameter to home (usually blackout). | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Record All | To latest, selected or new cue; captures every parameter, untouched ones at home (blocking cue). | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Update latest or selected | Cmd-U / Shift-Cmd-U: writes only modified values, overwriting or adding commands. Needs modified values. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Update originating cues | Opt-Cmd-U: writes each modified value into the cue that set it; button shows how many cues. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| New cue with changes | Records only modified levels (tracking cue); Cmd-N in Dashboard. New cue with all: Shift-Cmd-N. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| New cue placement | Inserted after selection, or at end of current list or cart. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Park | Freezes an instrument or parameter's output against cues and Dashboard; parked value not recordable; still editable; striped, with marker. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Unpark | Applies the current value immediately; park and unpark both ask for confirmation. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Subcontrollers | A numbered Light cue flagged as subcontroller gets a slider proportionally scaling its parameters. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| HTP and LTP | Subcontroller versus cue: highest wins. Among Dashboard controls and subcontrollers themselves: latest wins. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Audition tab | Auditioned Light cues run here, with no DMX output; dark blue background. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| Reset from Live | Audition tab replaces Clear All with a copy of the live state. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |
| DMX Status window | Shows one universe's values and allows manual per-address setting; not recordable. | No |  | https://qlab.app/docs/v5/lighting/light-dashboard/ |

## Command language

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Basic syntax | name = value, or name.parameter = value, for instruments or groups; spaces optional. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Omitted parameter | Uses the definition's default parameter. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Group parameter | Applies to members having that parameter; others ignored. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Percent and DMX | Percent parameters accept decimals, rounded to the nearest DMX step (10.7 becomes 10.59); others use raw 0 to 255. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| pass | Explicitly excludes an instrument or group from the cue, e.g. overriding an earlier group command. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| home | Sets instrument or parameter to its definition home value. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| History | Up arrow recalls earlier command lines. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Ranges | '1 - 3' or '10, 12, 14' expand into separate commands. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Ad-hoc groups | Bracketed range stays one command and behaves like a group. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Pull from cue | 'x = cue A' takes values from cue A at run time (whole instrument or one parameter); no effect if not recorded there. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Linked pulls | Editing the source updates pulling cues at next run; Expand copies values and breaks the link. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |
| Proportional pull | 'cue A * .5' scales the pulled value. | No |  | https://qlab.app/docs/v5/lighting/lighting-command-language/ |

## Start

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Start cue | Starts its target, or resumes it if paused. Does not move the playhead. | Yes | Start cue; resumes a paused target | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| Broken transport cue | Any transport cue (Start, Stop, Pause, Load, Reset) with no cue target is broken. | Yes | Reported, except that a Stop with no target stops everything | https://qlab.app/docs/v5/other-cues/transport-cues/ |

## Stop

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Stop cue | Stops its target without moving the playhead. | Yes | Stop cue with a fade time | https://qlab.app/docs/v5/other-cues/transport-cues/ |

## Pause

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Pause cue | Pauses its target without moving the playhead; requires any licence (broken without). | Yes | Pause cue; a Start cue resumes | https://qlab.app/docs/v5/other-cues/transport-cues/ |

## Load

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Load cue | Prepares the target to start with minimum latency, reading file data ahead; usually unnecessary. | Yes | Not needed by the operator: cues are read ahead automatically | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| Load a sequence | Loading all sequence members cuts the delay before many simultaneous heavy cues start, since all must be ready. | Yes | Automatic read-ahead | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| Load to time | Time field (Load Time tab) prepares target to start part-way; following cues in a sequence follow that time. | No |  | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| Negative load time | Counts back from the end of the cue or sequence, where possible (-10 = ten seconds before end). | No |  | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| Prefilled Load cue | Creating a Load cue while a time-loaded cue is selected targets it and copies its load time. | No |  | https://qlab.app/docs/v5/other-cues/transport-cues/ |

## Reset

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Reset cue | Stops target and discards temporary changes made since the workspace opened. | No |  | https://qlab.app/docs/v5/other-cues/transport-cues/ |
| What is reverted | Fade parameter changes, Target cue retargets, before/after-action cue colours, and OSC changes whose address includes 'temp'. | No |  | https://qlab.app/docs/v5/other-cues/transport-cues/ |

## Devamp

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Devamp cue | Targets an Audio or Video cue; watches the running target and acts at the next slice or cue end. Requires any licence. | Yes | Leave loop cue | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Devamp current slice | At the end of the current slice, leaves its loop and continues into the next slice. | Yes | Leaves the current loop at the end of the pass | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Devamp looping cue | Ignores slices and acts at the cue's end; a looping cue then just stops. | Yes | Loop the whole region, then leave it | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Start next cue | Option: following cue starts exactly at the devamp moment; post-wait computed from playback position. | Yes | Set the next cue to After previous; the Leave loop cue lasts until the boundary | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Stop target | Enabled only with Start next: target stops at the boundary instead of continuing, handing over to the next cue. | Yes | Then: Stop | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Repeated devamps | Each Devamp run un-loops whichever slice is looping then; use several for several vamps. | Yes | One Leave loop cue per loop | https://qlab.app/docs/v5/other-cues/devamp-cues/ |
| Broken devamp | No target or no licence. | Yes | No target, or a target that cannot loop | https://qlab.app/docs/v5/other-cues/devamp-cues/ |

## GoTo

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| GoTo cue | Moves the playhead to its target, which becomes standing by; next GO starts it. Does not start it itself. | Yes | Go to cue | https://qlab.app/docs/v5/other-cues/goto-cues/ |
| Broken GoTo | Only when it has no target. | Yes | Reported as no target | https://qlab.app/docs/v5/other-cues/goto-cues/ |

## Target

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Target cue | Gives another cue a new target, chosen by cue number on a Cue Number tab. Requires any licence. | No |  | https://qlab.app/docs/v5/other-cues/target-cues/ |
| Temporary only | Not saved and does not mark workspace unsaved; original target returns on reopen or on reset of cue or workspace. | No |  | https://qlab.app/docs/v5/other-cues/target-cues/ |
| Restrictions | Retargeted cue must accept cue targets; Fade cues cannot be retargeted; the new target needs a cue number. | No |  | https://qlab.app/docs/v5/other-cues/target-cues/ |
| Broken Target cue | No target, no new target number, or no licence. | No |  | https://qlab.app/docs/v5/other-cues/target-cues/ |

## Arm

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Arm cue | Arms its target cue; requires any licence; only Basics and Triggers tabs. | Yes | Arm cue | https://qlab.app/docs/v5/other-cues/arm-and-disarm-cues/ |
| Broken Arm cue | No target or no licence. | Yes | No target is reported | https://qlab.app/docs/v5/other-cues/arm-and-disarm-cues/ |

## Disarm

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Disarm cue | Disarms its target cue; requires any licence; only Basics and Triggers tabs. | Yes | Disarm cue | https://qlab.app/docs/v5/other-cues/arm-and-disarm-cues/ |
| Broken Disarm cue | No target or no licence. | Yes | No target is reported | https://qlab.app/docs/v5/other-cues/arm-and-disarm-cues/ |

## Wait

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Wait cue | Only elapses; post-wait is set equal to duration automatically, for auto-continue or auto-follow timing. | Yes | Wait cue; use After previous to chain from it | https://qlab.app/docs/v5/other-cues/wait-cues/ |
| Never broken | Wait cues should never show as broken. | Yes | Never reported | https://qlab.app/docs/v5/other-cues/wait-cues/ |

## Memo

| Feature | What it does | Covered | How | Source |
|---|---|---|---|---|
| Memo cue | No effect when started; holds operator notes in name or notes, or separates cues. | Yes | Memo cue | https://qlab.app/docs/v5/other-cues/memo-cues/ |
| Never broken | Memo cues should never show as broken. | Yes | Never reported | https://qlab.app/docs/v5/other-cues/memo-cues/ |

## Not clear from the manual

- Devamp: what happens if the target is not running, is paused, or is in its last or a non-looping slice when the Devamp runs.
- Devamp: whether the normal continue mode still applies, and how 'Stop target' behaves in 'looping cue' mode.
- Start on an already running target; Stop, Pause and Start on groups, lists or idle targets; whether a Stop cue fades or cuts.
- Load: behaviour on a running or paused target, how long a cue stays loaded, and what happens if the load time exceeds the duration.
- Reset: whether it also clears loaded state or playheads, or affects light levels.
- GoTo: behaviour when the target is in another cue list or cart, or is disarmed or broken.
- Target: the page says Target cues cannot 'target a Fade cue'; read here as not being able to retarget a Fade cue.
- Arm and Disarm: whether the change is temporary or saved with the workspace, and whether Reset undoes it.
- Video effect names and parameters are in the Parameter Reference, outside these pages.
- Stage layer range and default are not given. The alphabetical tie-break is shown only by an example ('Mary' above 'Abraham'), which puts later names on top.
- Blend mode Divide is described as foreground divided by background, the reverse of the usual convention.
- Text cue: default font and size, line spacing range, and wrapping behaviour when a width is set.
- Lighting virtual parameters are said to have four types, but five are listed.
- The Park example on the Dashboard page gives inconsistent fan values (parked at 160, later 'remains at 16').
- Subcontroller arithmetic (scaling of 16-bit or non-zero-home parameters) and initial slider position.
- Pull from cue: handling of missing or renumbered source cues, and chains of pulls.
- Collate: how it treats carts, groups or disarmed earlier cues.
- What happens when two running Light cues fade the same parameter.
