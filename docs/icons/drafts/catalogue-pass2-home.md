# The icon catalogue, pass 2: the home worlds

A second, deeper pass over worlds 5 to 10, following `brief.md`. **92 new icons** (catalogue 619 + existing 256 + these 92 = 967). No name repeats one in `catalogue.md` or `existing-256.tsv`; that was checked with a script. Same columns as the catalogue; names in backticks in "pairs with" are among the 256.

| # | World | Asked | Given |
|---|---|---|---|
| 5 | Design and vector | ~25 | 25 |
| 6 | Colour, paint and photo | ~15 | 16 |
| 7 | Video and motion editing | ~15 | 15 |
| 8 | Audio and music production | ~15 | 15 |
| 9 | 3D | ~10 | 10 |
| 10 | Code, development and git | ~15 | 11 |

## 5. Design and vector (25)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| prototype | The Prototype tab in a design tool's right panel, and the connection noodle drawn between two frames | prototype, connection, noodle, link frames, interaction | two rounded squares side by side, a curved arrow arching over the gap from the top of the left one to the top of the right one | flow-start, smart-animate, present |
| flow-start | Flow starting point marker on a frame (Figma "Add starting point"), and the flows list in prototype mode | flow, starting point, start, entry | a circle holding a small solid play triangle at the left, a short straight line from it into a rounded square at the right | prototype |
| smart-animate | Animation type "Smart animate" in the interaction details (Keynote's Magic Move) | smart animate, magic move, morph, tween | a small dashed rounded square at bottom-left, a larger solid rounded square at top-right, a curved arrow from the small one to the large one | prototype, ease-in-out |
| overlay-open | Action "Open overlay" in the prototype interaction menu, and overlay settings | overlay, modal, popup, open overlay | a large rounded frame whose inside is hatched with diagonal lines, a smaller clear rounded frame centred over it | prototype |
| scroll-overflow | Overflow scrolling setting of a frame in prototype mode (vertical, horizontal, both) | scroll, overflow, scrolling content | a tall narrow frame, a dashed sheet carrying on below its bottom edge, a small down arrow inside the frame | prototype |
| token | Apply variable / design token: the binding button beside a fill, radius or spacing field in the inspector | variable, token, design token, bind | a pair of curly braces with a filled circle between them | `braces`, style |
| style | Apply style (the four-dot button beside a fill, text or effect property), Styles section of the panel | style, shared style, text style, colour style | four small circles in a 2 by 2 grid, the top-left one filled | token |
| instance-detach | Detach instance (Ctrl+Alt+B): break an instance off its main component | detach, unlink, break instance | the instance diamond cut down its middle, the two halves pulled a little apart | instance, component |
| instance-swap | Swap instance menu in the inspector of a selected instance | swap, replace component, instance swap | the instance diamond, two small arrows chasing in a circle around it | instance |
| angle | Rotation field in the transform section of the inspector | rotation, angle, degrees | two lines from a point at bottom-left, one flat and one rising at 45°, a small arc between them | rotate-cw |
| row-grid | Layout grid of type Rows on a frame | layout grid, rows, baseline grid | a rounded frame with three filled horizontal bands separated by gaps | column-grid |
| size-fixed | "Fixed width / height" in the resizing menu of auto layout | fixed, fixed size, set width | a rounded box with a straight line under it, short upright ticks at both ends of the line, no arrowheads | size-hug, size-fill |
| auto-layout-grid | Auto layout direction "Grid" (Figma's grid layout, CSS grid in web builders) | grid layout, auto layout grid, rows and columns | a frame holding a 2 by 2 grid of boxes, a small right arrow below it and a small down arrow at its right | auto-layout-h, auto-layout-v, auto-layout-wrap |
| absolute-position | "Ignore auto layout" / absolute position toggle on a child of an auto-layout frame | absolute, ignore layout, float, position | a frame with three stacked bars on its left, a small filled square overlapping its top-right corner | auto-layout-v |
| tidy-up | Tidy up (Ctrl+Alt+T): snap a loose selection into an even grid | tidy up, arrange grid, clean up spacing | four small rounded squares in a 2 by 2 grid, the top-right one tilted and offset, a short arrow pulling it into line | `distribute`, distribute-v |
| shape-star | Star tool in the shape tools menu (Figma, Illustrator, Affinity) | star tool, star shape, points | a five-point star outline with soft corners, a small square handle at its top point and one at an inner corner | shape-polygon, `star` |
| shape-arrow | Arrow tool (Shift+L) in the shape tools menu | arrow tool, connector, line arrow | a diagonal line from bottom-left to top-right ending in a filled triangular head, a small square handle at its start | shape-line |
| pen-curvature | Curvature pen / Curvature tool in the pen group (Illustrator, Photoshop) | curvature, smooth pen, curve tool | the pen nib, a small smooth arc over its top right | pen-tool, pen-add, pen-remove |
| isolate | Isolation mode (Illustrator, Affinity) on a group, and local view in a 3D app | isolate, isolation mode, focus, local view | a small filled square in the centre inside a dashed circle, three small hollow shapes outside the circle | frame-selected |
| section | Section tool (Shift+S) in the frame tool menu, sections in the layers list | section, area, group frames | a dashed rounded frame holding a small solid frame, a short label line above the dashed frame's top-left | frame |
| select-same | Select matching layers, Select → Same → Fill colour | select same, select matching, similar | two small circles, each inside its own dashed corner brackets, and a small square with no brackets | `select` |
| blend-steps | Blend tool (W) / Object → Blend → Make (Illustrator, Affinity) | blend, steps, interpolate shapes | a small filled circle at bottom-left and a small filled square at top-right, two outlined in-between shapes on the diagonal between them | smart-animate |
| blur-background | Effect type "Background blur" in the effects list (frosted glass) | background blur, frosted, glass, backdrop | a rounded square in front of three horizontal lines; inside the square the lines turn dotted | blur, shadow-drop, shadow-inner |
| rasterize | Rasterize layer / Rasterize selection: turn vectors into pixels | rasterize, flatten to pixels, bitmap | a smooth curve with two square nodes at the top, a short arrow down, a stair-stepped line at the bottom | image-trace |
| image-trace | Image Trace / Vectorize: turn a bitmap into paths | trace, vectorize, auto trace | a small picture frame with a sun dot, its mountain drawn as a bezier curve with two square nodes | rasterize, `image` |

## 6. Colour, paint and photo (16)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| white-balance | White balance menu and its picker in the Basic / Light panel (Lightroom, Camera Raw, Capture One) | white balance, WB, temperature, tint | a rounded square holding the letters WB | exposure, `thermometer` |
| colour-grade | Colour grading wheels: shadows, midtones, highlights (Lightroom Color Grading, Resolve primaries) | colour grading, wheels, split toning, lift gamma gain | three small circles in a row, each with a dot set off its centre in a different direction | `colour-wheel`, saturation |
| invert | Invert adjustment (Ctrl+I), invert mask | invert, negative, reverse colours | a circle, its left half filled with a small hollow circle inside it, its right half empty with a small filled circle inside it | contrast |
| quick-select | Quick Selection tool (W) in Photoshop's selection group | quick select, brush select, paint selection | a round brush tip with a dashed circle around it, a short dashed trail behind it | lasso, select-subject |
| lasso-magnetic | Magnetic Lasso, third tool in the lasso group | magnetic lasso, edge snap | the lasso loop with a small horseshoe magnet at the end of its tail | lasso, lasso-polygon, `magnet` |
| refine-edge | Select and Mask / Refine edge button in the selection options bar | refine edge, select and mask, hair, edge | a dashed circle, short hair-like strokes sprouting along its right side | layer-mask |
| sponge | Sponge tool (saturate / desaturate) in the dodge group | sponge, saturate, desaturate | a rounded block seen at a slant, four small holes on its face | dodge, burn |
| patch-tool | Patch tool in the healing group: drag a selection onto a clean area | patch, repair area, content aware move | a dashed blob at left, an arrow to a solid copy of the blob at right | healing, clone-stamp |
| generative-fill | Generative Fill / Generative Remove in the contextual task bar (Photoshop, Lightroom) | generative fill, ai fill, remove, content aware | a dashed rectangle with a sparkle inside it | select-subject, `sparkles` |
| red-eye | Red eye correction tool in Lightroom's tool strip and Photoshop's healing group | red eye, pet eye, eye fix | an eye shape with a small crosshair over its pupil | healing, `eye` |
| preset | Presets panel (Lightroom), Styles (Capture One), filter presets in a photo app | preset, look, filter, style | a small picture frame with a mountain line, a slider track under it with its knob near the right | `sliders` |
| lut | Colour lookup / LUT picker (Photoshop Color Lookup, Resolve LUT browser) | LUT, look up table, cube, look | a cube whose front face is split into a 2 by 2 grid, one cell filled | colour-grade, material |
| clipping | Show highlight and shadow clipping (J) on a histogram | clipping, clipped highlights, blown out, crushed | a rounded square with a small filled triangle in its top-left corner and another in its top-right corner | histogram |
| smart-object | Convert to Smart Object; the badge on a layer thumbnail | smart object, linked, embedded, non destructive | a rounded square with a small page (folded corner) in its lower-right corner | layer-add |
| gradient-reflected | Reflected gradient type (Photoshop's five gradient types) | reflected gradient, mirror gradient | a rounded square, solid at a vertical centre band, fading in bands to empty at the left and right edges | gradient-linear, gradient-diamond |
| symmetry | Paint symmetry in the brush options bar (Photoshop, Affinity), sculpt mirror in Blender | symmetry, mirror paint, mirror x | a vertical dashed axis, the same curved stroke on each side of it, mirrored | `flip-h`, mirror-3d |

## 7. Video and motion editing (15)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| null-object | Layer → New → Null Object (After Effects), null in Fusion and Blender | null, empty, controller | an empty square outline with a small square anchor box on its top-left corner | anchor-point, pick-whip |
| pick-whip | The parent pick whip in the timeline's parent column (After Effects) | parent, pick whip, link layer | a small spiral at bottom-left, a straight line from its centre to a small square at top-right | null-object |
| roto-brush | Roto Brush (After Effects), Magic Mask (Resolve) | roto, rotoscope, magic mask, isolate subject | a head-and-shoulders outline with a small brush crossing its lower right | chroma-key, select-subject |
| timecode | The timecode field, "Go to timecode", or the burn-in timecode effect | timecode, TC, SMPTE, time | a rounded rectangle holding two pairs of short vertical bars separated by a colon | playhead |
| lift | Lift (;) under the program monitor: removes a range and leaves the gap | lift, remove leave gap | a row of three clip blocks, the middle one raised above the row, a dashed gap where it was | ripple-delete (Extract) |
| match-frame | Match frame (F): find the source frame of the clip under the playhead | match frame, reveal source, find source | a small film frame at left and one at right, an equals sign between them | frame-prev, frame-next |
| lower-third | Lower thirds in a titles or graphics template browser | lower third, name title, caption bar | a wide frame with a short thick bar and a thinner line below it, both in its lower-left quarter | title |
| edit-j-cut | J-cut: the audio starts before the video (Final Cut, Resolve, Premiere split edit) | J cut, split edit, audio leads | a video block above an audio block, the audio block starting further left, both ending on one line | edit-l-cut, clips-linked |
| edit-l-cut | L-cut: the audio carries on after the video ends | L cut, split edit, audio trails | a video block above an audio block, the audio block running further right, both starting on one line | edit-j-cut |
| edit-replace | Replace edit button in the timeline toolbar (Resolve's third edit button) | replace, swap clip | a row of three clip blocks, the middle one filled, two small curved arrows swapping above it | edit-insert, edit-overwrite |
| edit-append | Append to end (E in Final Cut, Resolve "Append at end") | append, add to end | a row of two clip blocks, a third block at the right end with a left arrow inside it | edit-insert |
| edit-place-top | Place on top: drop the clip on the first free track above | place on top, connect, overlay edit | two lanes, a long clip on the lower one, a short clip on the upper one with a small down chevron | edit-overwrite |
| track-select | Track Select Forward tool (A): select every clip from here to the end | track select, select forward | on a short lane, a solid arrowhead pointing right with an outlined arrowhead behind it | `select` |
| marker-range | Duration marker on a clip or timeline | duration marker, range marker, region | a long flat bar whose left end is the downward-pointing marker shape | timeline-marker |
| tracker-planar | Planar tracker (Resolve, Mocha) | planar, plane track, surface track | a tilted parallelogram with a dot at each corner, a short dotted trail leaving it | tracker |

## 8. Audio and music production (15)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| input-monitor | The input monitoring button on a track header (Logic's I, Ableton In/Auto) | monitor, input monitoring, hear input | a speaker cone facing right, a short arrow coming into its back from the left | `speaker`, `record` |
| audio-to-midi | Convert audio to MIDI (melody, harmony, drums) | audio to MIDI, convert, extract notes | a small waveform at left, an arrow, three small note blocks at right | track-audio, track-midi |
| groove | Groove pool / swing amount on a clip (Ableton, Logic, Bitwig) | groove, swing, shuffle, feel | four short vertical note bars, spaced long gap then short gap, over a gently wavy line | quantize |
| sampler | Sampler / Simpler instrument in a device browser | sampler, simpler, sample, instrument | a rounded rectangle holding a waveform, a strip of small keys under it | `keys`, drum-pads |
| transpose | Transpose field of a clip or region | transpose, pitch, semitones | a music note with a small up arrow above and a small down arrow below beside it | `music` |
| reverb | Reverb category in the effects browser, or a reverb device | reverb, room, hall, space | a filled shape: a vertical edge at the left and a curve falling smoothly to the baseline at the right | delay |
| delay | Delay / echo category in the effects browser, or a delay device | delay, echo, repeats | four circles in a row, the first filled and largest, each next one smaller and hollow | reverb |
| distortion | Distortion / saturation category in the effects browser | distortion, drive, saturation, overdrive | a wave that starts as a smooth sine at the left and turns into a jagged zigzag at the right | `sine` |
| lfo | LFO modulator in a synth or device chain (Bitwig modulators, Ableton LFO) | LFO, modulation, modulator | a short sine wave at top-left, an arrow from it to a ring knob with a pointer at bottom-right | `knob`, `sine` |
| limiter | Limiter device, usually last on the master | limiter, ceiling, maximizer | a flat bar near the top with a small down arrow on it, a row of waveform bars of even height below it | compressor |
| chord | Chord track, chord tool or chord device in the MIDI editor | chord, harmony, triad | three note heads stacked on one shared stem | `music`, arpeggiator |
| takes | Take lanes / take folder for comping | takes, comping, take folder, lanes | three stacked thin lanes, one segment filled on each, staggered so they join end to end | track-audio |
| punch-in | Autopunch in/out button in the control bar | punch in, punch out, autopunch | a small filled circle between two vertical bars, each with a short foot turned inward | `record`, loop-region |
| capture-midi | Capture MIDI / Capture last take | capture, retrospective record, recall | three small note bars inside a dashed box, a curved arrow coming back into the box from the right | track-midi |
| clip-launcher | Session view / clip launcher grid (Ableton, Bitwig) | session, clip launcher, scenes, slots | a 3 by 2 grid of small rounded slots, a small play triangle to the right of the top row | drum-pads |

## 9. 3D (10)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| wrench | The modifier properties tab (Blender), tools settings | modifier, wrench, tool, properties | an open-ended wrench on a diagonal | array, subdivision |
| mirror-3d | Mirror modifier / symmetrize | mirror, symmetrize, mirror modifier | the left half of a cube outline, a dashed vertical plane, the right half drawn dashed | symmetry, `flip-h` |
| solidify | Solidify modifier: give a surface thickness | solidify, thickness, shell | a curved sheet with a parallel copy below it, joined at both ends | extrude |
| remesh | Remesh / voxel remesh (Ctrl+R in sculpt mode) | remesh, voxel, retopology, even mesh | a rounded blob outline filled with an even square grid | mesh, subdivision |
| normals | Recalculate normals (Shift+N), face-normals overlay | normals, face direction, flip normals | a flat parallelogram face with a short arrow standing up from its centre | plane, mesh-face |
| particles | Particle properties tab, particle system on an object | particles, emitter, hair, scatter | a small flat disc at the bottom, five dots flying up from it in a spray | physics |
| physics | Physics properties tab, rigid body or cloth | physics, rigid body, simulation, collision | a filled ball at top-left, a dashed bouncing arc down to a ground line | particles |
| sculpt-grab | Grab brush (G) in sculpt mode | grab, pull, move brush | a surface line pulled up into a smooth peak, a brush circle at the peak, a small up arrow inside it | sculpt |
| sculpt-smooth | Smooth brush (Shift held) in sculpt mode | smooth, relax, soften | a surface line bumpy at the left and smooth at the right, a brush circle above the join | sculpt |
| sculpt-crease | Crease brush in sculpt mode | crease, groove, cut line | a surface line with a sharp V groove in its middle, a brush circle above the groove | sculpt, sculpt-smooth |

## 10. Code, development and git (11)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| coverage | "Run with coverage" in a test explorer, coverage bars in the gutter | coverage, test coverage, lines covered | a page of three code lines, a thick bar along its left edge, the top two thirds filled | `flask` |
| debug-continue | Continue (F5) in the debug toolbar | continue, resume | a short vertical bar, an outlined play triangle right after it | step-over, step-into, step-out |
| notebook | Notebooks (.ipynb) and the kernel picker in an editor | notebook, jupyter, cells, kernel | a rounded page holding two stacked rounded cells, each with a short marker bar on its left | `code` |
| lint | Linter status in the status bar, lint problems in a file | lint, linter, squiggle, problems | two short code lines, a wavy squiggle under the lower one | `warning` |
| git-cherry-pick | Cherry-pick a commit onto the current branch | cherry pick, apply commit | two parallel vertical lines, a ring on the left one, a curved arrow carrying it to a ring on the right one | git-commit |
| git-rebase | Rebase the current branch | rebase, replay, move branch | a vertical line, a branch of two rings lifted off its middle and set on its top by a curved arrow | git-merge |
| git-squash | Squash commits / "Squash and merge" | squash, combine commits, fixup | three small rings at the left, lines converging into one larger ring at the right | git-commit, git-merge |
| git-blame | Toggle blame annotations in the editor | blame, annotate, who changed | three short code lines, a small head and shoulders at the left of the middle one | git-graph |
| references | Find all references (Shift+F12), the references count above a function | references, usages, callers | a small filled square at the left, three thin lines fanning from it to three short code lines at the right | function |
| hammer | The Build button in an IDE toolbar (Xcode, build tasks, cargo build) | build, compile, make | a hammer on a diagonal, its head at top-right | rocket, pipeline |
| folders | Open workspace (multi-root), several folders in a picker | folders, workspace, multiple folders | two folders offset, the front one hiding part of the back one | `folder`, files |

## Notes per world

**5. Design and vector.** Taken: the prototype panel (connection, flow start, smart animate, overlay, scrolling), variables and styles (`token`, `style`), the instance actions Figma shows every day (detach, swap), the missing members of whole families (`row-grid` beside `column-grid`; `size-fixed` beside hug and fill; `auto-layout-grid` beside v, h, wrap; `shape-star` and `shape-arrow` to finish Figma's shape menu; `pen-curvature` to finish Illustrator's pen group; `blur-background` beside the two shadows and `blur`), and the raster/vector bridge (`rasterize`, `image-trace`). Left out: plugins (`puzzle` and `plugin` draw them), export formats (the `file-*` family already has image, vector, pdf), rulers and measure (`ruler`, `guides`, `dimension`), "symbols" (they are `component`), clip content (would draw the same as `mask`), outline mode (`x-ray` and `shading-wireframe` read the same), the Scale tool K (too close to `resize`), the On-tap trigger (would draw the same as `tap-tempo`), and Dev Mode / annotations (code and chat icons cover them).

**6. Colour, paint and photo.** Taken: adjustments not yet in (`white-balance`, `colour-grade`, `invert`, `lut`), the rest of the selection group (`quick-select`, `lasso-magnetic`, `refine-edge`), the rest of the retouch groups (`sponge` for the dodge group, `patch-tool` and `red-eye` for the healing group, `generative-fill`), the develop panel (`preset`, `clipping`), `smart-object`, the fifth Photoshop gradient (`gradient-reflected`), and `symmetry`. Sixteen, one over, because both retouch groups are now whole. Left out: Magic Wand (`wand` is it), hue (`colour-wheel`), black and white (draws as `contrast`), dehaze (`haze`), select inverse (draws as `layer-mask`), auto tone (one more sparkle badge, no new picture), mesh gradient (too close to `warp`), image and canvas size (`resize`, `crop`).

**7. Video and motion editing.** Taken: After Effects' nulls and parenting (`null-object`, `pick-whip`), `roto-brush`, `timecode`, `lower-third`, Premiere's `lift` (Extract is already drawn as `ripple-delete`) and `match-frame`, the split edits (`edit-j-cut`, `edit-l-cut`), the rest of the edit buttons so the family is whole (`edit-replace`, `edit-append`, `edit-place-top`), `track-select`, `marker-range` beside `timeline-marker`, and `tracker-planar` beside `tracker`. Left out: precompose (`clip-compound` already says nest and pre-compose), Shy and other AE-only switches, reverse clip (would draw as `frame-prev`), zebra (draws as `pattern`), node editor (`flow`), adjustment layer (draws as `contrast`), grab still (`camera`).

**8. Audio and music production.** Taken: `input-monitor`, `audio-to-midi`, `groove`, `sampler`, `transpose`, the effect categories of a device browser (`reverb`, `delay`, `distortion`, `limiter`, `lfo` for modulation; filter and EQ are already the `eq-*` family, dynamics is `compressor`), `chord`, `takes`, `punch-in`, `capture-midi`, `clip-launcher`. Left out: record arm (`record` with the Square variant is that button), warp markers (`time-stretch` already draws a warp marker on a waveform), sends and sidechain (in already), freeze track (`bounce` covers freeze), phase invert Ø (it is the Slashed variant of a circle, same as `blocked`), scale mode (would draw as `arpeggiator`), spectrum analyser (draws as `histogram`).

**9. 3D.** Taken: the modifier tab (`wrench`) and the modifiers not yet in (`mirror-3d`, `solidify`, `remesh`), `normals`, `particles`, `physics`, and three sculpt brushes beside `sculpt` (`sculpt-grab`, `sculpt-smooth`, `sculpt-crease`). UV is covered by `uv-unwrap`; Blender's sun and spot lights by `sun` and `spotlight`. Left out: mark seam (would draw as `mesh-edge`), plain-axes empty (would draw as `move-3d` without heads), merge vertices (`arrows-merge`), lattice (too close to `warp`), shader nodes (`flow`), bake and geometry nodes (no clear picture of their own).

**10. Code, development and git.** Eleven, four under, because most of VS Code's views already have an icon: Explorer `files`, Search `search`, Source Control `branch`, Run and Debug `debug`, Extensions `puzzle`, Testing `flask`, Settings Sync `cloud-sync`, Ports `plug`, Problems `error` and `warning`, Output `terminal`, Outline `list-tree`. Taken: `coverage`, `debug-continue` (the one debug-toolbar button not yet drawn), `notebook`, `lint`, the git actions not yet in (`git-cherry-pick`, `git-rebase`, `git-squash`, `git-blame`), `references`, `hammer` for build, and `folders` for a multi-root workspace. Left out: call stack (would draw as `render-queue`), milestone (would draw as `mark-in`), SCM added / removed / modified badges (the Square variants of `plus`, `minus` and the Badged variant), clone (a `repo` with a badge arrow, nothing new to draw), stage and unstage (`plus`, `minus`), env vars and secrets (`variable`, `key`), more symbol kinds (no clear picture beyond what `symbol-*` has).

## Borderline

- `isolate`: design (isolation mode) and 3D (local view); kept in 5.
- `symmetry`: paint and 3D sculpt; kept in 6, pairs with `mirror-3d`.
- `colour-grade`, `lut`: photo and video (Resolve); kept in 6.
- `rasterize`: design and photo; kept in 5.
- `wrench`: 3D modifier tab, but a generic "tools" icon too; kept in 9.
- `folders`: files world as well; kept in 10 for the workspace, the merger may move it to 3.
