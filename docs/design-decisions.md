# Design decisions

Every look in Photophore is chosen by Sagi from rendered options. This file records what was chosen, when, and from which sheet. Sheets are in `../squircle-ui/renders/`.

## Decided

| # | Date | Question | Options shown | Chosen | Sheet |
|---|---|---|---|---|---|
| 1 | 2026-12-06 | Name | Photophore, Velella, Iridophore, Frustule | **Photophore**; later the same day he asked to call the kit **Photophore UI** (the crate stays `photophore`) | n/a |
| 2 | 2026-12-06 | Overall direction | A Soft, B Flyer, C Console, D Paper, E Neon, F Clay | **A Soft**; F Clay close but not exact | `styles/sheet.png` |
| 3 | 2026-12-06 | How depth is made | 1 Soft, 2 Satin, 3 Deep clay, 4 Clay, 5 Soft light, 6 Warm clay | All six fit. **Three finishes: Soft (default), Satin, Clay**, each dark and light | `styles2/sheet.png` |
| 4 | 2026-12-06 | What draws him | physical depth, soft shapes, quiet and clean, colour and warmth | **Soft shapes; quiet and clean** | n/a |
| 5 | 2026-12-06 | Softness of shapes | a Crisp 0.55, b Soft 1.0, c Softer 1.5, d Round | **b Soft** as default; the other three stay available | `styles3/sheet.png` |
| 6 | 2026-12-06 | The kit's face colour | p Blue, q Sage, r Violet, s Mono | **Blue** | `styles4/sheet.png` |
| 7 | 2026-12-06 | Further ready sets | the same four, and his own asks | **Violet, Mono, Yellow, Bordeaux, Turquoise, Pastel** (Sage not picked) | `styles4/sheet.png` |
| 8 | 2026-12-06 | The four asked-for sets as rendered | t Yellow, u Bordeaux, v Turquoise, w Pastel | **All four as they are** | `styles5/sheet.png` |
| 9 | 2026-12-06 | Character of motion | A Snappy, B Bouncy, C Calm, D Crisp | **Snappy** as default; **Bouncy** and **Crisp** stay available; Calm dropped | `motion/motion-characters.mp4` |
| 10 | 2026-12-06 | The colour sets, again | his own nine colours, then three more, then without turquoise | **Eleven colours and Mono replace rows 6 to 8.** Red ee6055, Green 60d394, Yellow ffd97d, Rose d88c9a, Pink f7d6e0, Blue, Mint d3f8e2, Lilac e4c1f9, Banana ede7b1, Sky a9def9, Purple 8e7dbe | `styles6/sheet_dark.png`, `styles6/sheet_light.png` |
| 11 | 2026-12-06 | The palette's order | 1 Wheel, 2 Deep to light, 3 Families | **Wheel**, from the main blue: Blue, Purple, Lilac, Pink, Rose, Red, Yellow, Banana, Green, Mint, Sky | `styles6/palette_orders.png`, `styles7/palette_final.png` |
| 12 | 2026-12-06 | The main blue | exactly 4281a4 (white text 4.3 : 1), or a hair deeper | **3e7da0** (white text 4.5 : 1) | `styles6/sheet_dark.png` boards 1 and 10 |
| 13 | 2026-12-06 | Pale colours on a light page | deeper by day, as given, or second colours only | **Deeper by day**; by night exactly as given | `styles6/sheet_light.png` |
| 14 | 2026-12-06 | How much deeper | as given, Gentle 1.6 : 1, Clear 2.2 : 1, Full rule 3 : 1 | **Gentle, 1.6 : 1** | `styles7/light_depths.png` |
| 15 | 2026-12-06 | Mono | keep, or only the colours | **Keep Mono** | n/a |
| 16 | 2026-12-06 | More components and scope | sixteen groups offered | **All sixteen**, and he added: families of bars and loading wheels; a site on GitHub Pages that markets the kit and shows every component and the whole design world, dynamic and beautiful | n/a |
| 17 | 2026-12-06 | Icon style | 1 Fine line, 2 Line, 3 Duotone, 4 Solid | **Fine line** as default, **Solid** as an option. He then asked for rounder icons, less sharp at ends and corners, and for a serious selection, each icon designed for its purpose and approved by him one by one | `icons/sheet.png` |
| 18 | 2026-12-06 | Buttons | 1 Solid, 2 Sheen, 3 Tonal, 4 Outline, 5 Pill | **Solid**: flat colour on a soft shadow; the second button is a raised surface; quiet buttons are bare text; corners are the kit's squircle | `buttons/sheet.png` |
| 19 | 2026-12-06 | Switch, checkbox, radio | 1 Round, 2 Squircle, 3 Slim, 4 Inset, 5 Marked | **Inset**: the track is a hollow in the page and the knob a raised piece in it; the empty checkbox and radio are hollows too | `switches/sheet.png` |
| 20 | 2026-12-06 | Text field | 1 Well, 2 Raised, 3 Line, 4 Filled, 5 Floating | **Well**: a hollow in the page, the label above it, an accent edge in focus | `fields/sheet.png` |
| 21 | 2026-12-06 | Slider | 1 Inset, 2 Thin, 3 Bar, 4 Cap, 5 Ring | **Bar**: a tall hollow that fills like a bar, with a small handle inside the fill; no knob stands out of it | `sliders/sheet.png` |
| 22 | 2026-12-06 | Card | 1 Raised, 2 Flat, 3 Outline, 4 Hollow, 5 Floating | **Raised**: a surface above the page on a soft shadow | `cards/sheet.png` |
| 23 | 2026-12-06 | The sheen that crosses a progress bar | 1 Soft, 2 Slanted, 3 Glint | **Soft**: a wide, even band of light; it crosses in about a second and rests for about a second | `loaders/sheen.mp4` |
| 24 | 2026-12-06 | The kit's loading wheel | eight wheels: Arc, Chase, Dots, Pulse, Squircle, Bars, Orbit, Breath | **Bars**, "dynamic and beautiful". The other seven are out unless he asks for one back | `loaders/loaders.mp4` |
| 25 | 2026-12-06 | Progress bars | six: Fill, Tall, Sweep, Shimmer, Steps, Ring | He liked all six and left the choice to Claude. **All six stay**, each for its own case: Fill and Tall for a known amount (thin and tall), Sweep for no known end, Shimmer (the Soft sheen of row 23 over a fill) for a known amount that is still working, Steps for a known number of steps, Ring where there is no room for a bar | `loaders/loaders.mp4` |
| 26 | 2026-12-06 | How the bars loader moves | 1 Wave, 2 Meter, 3 Mirror, 4 Steps, 5 Beat, 6 Stretch | **Wave**: four bars, one wave passing through them, four times in four seconds | `loaders/bars.mp4` |
| 27 | 2026-12-06 | The choice between a few: segmented control and tabs | 1 Raised, 2 Block, 3 Pills, 4 Line, 5 Buttons | **Raised** as the main one (a hollow track, the chosen one a raised piece in it), **Block** as an option (the chosen one a block of the accent, as in the slider) | `tabs/sheet.png` |
| 28 | 2026-12-06 | Menus: the row under the pointer | 1 Wash, 2 Accent, 3 Hollow, 4 Tint | **Wash**: a faint wash of the text colour; the accent stays for what is chosen (its check) and for actions | `menus/sheet.png` |
| 29 | 2026-12-06 | Dialogs: the layout | 1 Centred, 2 Leading, 3 Tray, 4 Sheet | **Leading**: an icon and the title from the leading side, the words under them, small buttons at the far end | `dialogs/sheet.png` |
| 30 | 2026-12-06 | Toasts | 1 Card, 2 Ink, 3 Tone, 4 Edge | **Card**: a raised card; only the icon carries the colour of what happened | `toasts/sheet.png` |
| 31 | 2026-12-06 | Badges, counts and tags | 1 Tint, 2 Solid, 3 Outline, 4 Dot | **Solid**: the colour itself, with white or dark text on it, whichever reads better; a plain one is dark grey by day and light grey by night | `badges/sheet.png` |
| 32 | 2026-12-06 | Tooltip | A Card, B Ink | **Ink**: the page's colours turned round, a small point toward what it explains | `badges/sheet.png`, board 5 |
| 33 | 2026-12-06 | Sidebar | 1 Plain, 2 Hollow, 3 Card, 4 Tint | ~~Hollow~~, replaced by row 37: **Plain**, part of the page, set off by a line; the chosen row is a raised piece; folded, it is a rail of the same rows as icons | `sidebars/sheet.png` |
| 34 | 2026-12-06 | Table | 1 Lines, 2 Cards, 3 Stripes, 4 Hollow | **Lines** as the main one (a fine line between rows, the chosen row tinted), **Hollow** as an option (the table sunk into the page, the chosen row raised in it) for short lists inside a card or a panel | `tables/sheet.png` |
| 35 | 2026-12-06 | Toolbar | 1 Plain, 2 Hollow, 3 Floating, 4 Trays | **Floating**: the bar of the page and the bar of tools are raised cards that float over the work | `toolbars/sheet.png` |
| 36 | 2026-12-06 | Command palette | 1 Field, 2 Bare, 3 Tiles | **Bare**: what you type is written large on the panel itself, with a line under it; results are washed rows with plain icons; key hints at the foot | `palettes/sheet.png` |
| 37 | 2026-12-06 | Inspector, and the sidebar again | the inspector as 1 Plain, 2 Hollow, 3 Cards, 4 Floating; then a whole window with the two columns as A Hollow and Plain, B both Hollow, C both Plain | **C: both columns Plain.** The inspector and the sidebar are part of the page, set off from the work by a fine line. This replaces the Hollow sidebar of row 33; its chosen row stays a raised piece | `windows/sheet_b_c.png` |
| 38 | 2026-12-06 | Date picker: the chosen day | 1 Block, 2 Disc, 3 Raised | **Block**: a block of the accent with the kit's corner; a range is a quiet band of the accent between its two ends | `dates/sheet.png` |
| 39 | 2026-12-06 | Avatars: the shape of a person | 1 Disc, 2 Squircle | **Disc** | `people/sheet.png` |
| 40 | 2026-12-06 | More layers of colour | one sheet: every colour in ten steps of lightness, at three strengths (as given, muted, vivid) | **Approved as shown.** Each of the eleven colours has steps 50 to 900, even to the eye, with the colour as he gave it kept exactly at its own step; and each ramp exists muted (55%) and vivid (140%) | `tones/sheet.png` |
| 41 | 2026-12-06 | Blob avatars: how bold the face is, and how the body sits in the disc | the face at A 1, B 1.3, C 1.6 times; the body centred, or large and low | **C, 1.6 times, and the body enlarged so that it runs out of the bottom of the disc**, as a portrait does (he first said B and centred, then changed his mind) | `avatars/faces.png`, then `avatars/sheet.png` |
| 42 | 2026-12-06 | Charts | 1 Solid, 2 Soft, 3 Hollow | **Solid for bars** (full colour with the kit's corner, on fine grid lines; the one under the pointer at full strength, the rest lighter) and **Soft for lines** (a soft fill under every line) | `charts/sheet.png` |
| 43 | 2026-12-06 | Node graph | 1 Card, 2 Band, 3 Pill | **Band**: a node is a raised card with its title on a band of its kind's colour, and a row for each thing going in or out | `nodes/sheet.png` |
| 44 | 2026-12-06 | Glass: where it lives | A a finish any floating surface can take, B only its own pieces, C not in the first version | **A as the main way, and the others too.** Glass is a finish that can be chosen for whatever it suits: every floating surface (toolbar, menus, dialogs, toasts, command palette) can take it in place of the raised card, and its own pieces (the lens, the glass tab bar) are in the kit as well. It comes with its motion and its liquid feel, and it is a choice, like the other finishes | `glass/sheet.png` |
| 45 | 2026-12-07 | Skeleton (waiting for content) | 1 Wash, 2 Pulse, 3 Hollow, 4 Lines | **Wash**: blocks in a soft grey, one slow band of light crossing all of them together | `photophore/crates/photophore-gallery/options/skeleton_*.png` |
| 46 | 2026-12-07 | Success and failure | 1 Mark, 2 Tint, 3 Shake | **Mark**: a button's label becomes a check (or a cross on red) for 1.2 s; a field gets a green or red edge and a note under it | `photophore/crates/photophore-gallery/options/states_*.png` |
| 47 | 2026-12-07 | Sheet | 1 Side, 2 Bottom, 3 Inset | **Inset**: a floating card from the reading end, 12 points off every edge, over the dimmed page | `photophore/crates/photophore-gallery/options/sheet_*.png` |
| 48 | 2026-12-07 | Popover | 1 Card with a point, 2 Card, 3 Ink | **Card with a point**: a raised card with a small point toward what opened it | `photophore/crates/photophore-gallery/options/popover_*.png` |
| 49 | 2026-12-07 | Menu bar | 1 Plain, 2 Floating, 3 Hollow | **Plain**: words on the page over a fine line; the open one washed | `photophore/crates/photophore-gallery/options/menubar_*.png` |
| 50 | 2026-12-07 | Combobox | 1 Field, 2 Search in the list, 3 Bare | **Search in the list**: closed it is a Select; open, the list has a search field at its top | `photophore/crates/photophore-gallery/options/combobox_*.png` |
| 51 | 2026-12-07 | Stepper | 1 Ends, 2 Stack, 3 Beside | **Ends**: minus and plus inside the Well, one at each end, the number in the middle | `photophore/crates/photophore-gallery/options/stepper_*.png` |
| 52 | 2026-12-07 | Range slider | 1 Bar, 2 Bar with values, 3 Thin | **Bar with values**: the Bar with two handles and the fill between; while a handle is dragged its value stands over it in Ink | `photophore/crates/photophore-gallery/options/range_*.png` |
| 53 | 2026-12-07 | Tag field | 1 Solid, 2 Soft, 3 Under | **Solid**: chips in the accent inside the Well, the typing after them | `photophore/crates/photophore-gallery/options/tags_*.png` |
| 54 | 2026-12-07 | File drop | 1 Dashed, 2 Well, 3 The page | **Dashed**: a dashed hollow with an icon; a file over it turns the dashes to the accent | `photophore/crates/photophore-gallery/options/drop_*.png` |
| 55 | 2026-12-07 | Shortcut recorder | 1 Chips, 2 Keycaps, 3 Plain | **Keycaps**: the keys as small raised keycaps in a Well | `photophore/crates/photophore-gallery/options/shortcut_*.png` |
| 56 | 2026-12-07 | Window frame | 1 Plain, 2 Unified, 3 Floating | **Unified**: no title strip; the page's toolbar is the title bar (the Mac's buttons at the left in any language; Windows' mirrored in a right-to-left app) | `photophore/crates/photophore-gallery/options/frame_*.png` |
| 57 | 2026-12-07 | Toolbar, again (after seeing the whole window built) | Plain, Floating | **Plain is the default**: the bar of the page and the bar of tools are part of the page, a fine line under each, across the work. Floating (row 35) stays in the kit as the option. His words: "נראלי אני קצת מתחרט על הקטע שזה מרחף כחלק מהסט plain אשמח גם שתעדכן בעיצוב ברירת מחדל את זה שיהיה" | `crates/photophore-gallery/tests/snapshots/gallery_window_*.png` |
| 58 | 2026-12-07 | Stepper, again (after seeing it built) | Ends, Stack | **Stack is the default**: small up and down chevrons at the far end of the Well, behind a thin line, the number at the start. Ends stays an option (`StepperLook::Ends`). Built 48 high, not the board's 44, so each half takes 24 to the pointer. His words: "האמת שהחיצים של הפלוס מינוס אפשר לעשות יותר קומפקטי כמו הצעה b נראלי שהייתה לתיבה הזאת?" | `crates/photophore/tests/snapshots/number_*.png` |

Rows 6, 7 and 8 are superseded by row 10: the engine-made Blue, Violet, Yellow, Bordeaux, Turquoise and Pastel sets are gone.

## Standing rules

- Soft shapes, quiet and clean. Not tied to the iOS look.
- A wide, dynamic range: every combination of set, finish, softness and mode works, and the palette engine builds a set from any hue.
- The system is in English, with full support for other languages.
- Colour rules: text against a surface 7 : 1; what is written on an accent 4.5 : 1 (white or dark, whichever reads better); an accent against the page at least 1.6 : 1 (this was 3 : 1 until he chose Gentle).
- Before the work is split between agents, the look of every component is chosen by him.

## Scope, as chosen (rows in the phase plan of the spec)

Navigation: tabs, sidebar, toolbar; menus (menu bar, context menu, dropdown); command palette; tree and breadcrumbs.
Overlays and input: dialog, sheet, popover; select, combobox, search field; number field, stepper, range slider; text area, tag input, date and time picker, file drop, shortcut recorder.
Information: inspector; table and long list; charts and number tiles; badges, avatars, empty states.
Feedback: toast, progress bars, loading wheels and their families, skeleton.
Around: ready-made screens; the gallery in a browser; a starter template and example apps; the kit's own window frame; a marketing site on GitHub Pages; later, the film for Reddit.
Earlier picks: ready materials, animated icons, screen transitions, gestures, small feedback, audio and light controls, timeline and curves, node graph and docking, 3D and colour pickers, agent skills with a check, smart layout.

## The site on GitHub Pages: what he asked for

Beyond marketing the kit and showing every component (row 16), on 2026-12-06 he asked for two things on the site, in the way of shadcn's own site:

- **A builder for the install command.** The visitor plays with the pack's settings and options (colour set, finish, softness, motion, type, icon weight, and the look of a component where the kit offers more than one) and sees the effect at once on the different kinds of component. Then one button copies the command that brings the kit into a project with those choices.
- **A button that copies a prompt for an agent**, with everything an agent needs to install the kit and work with it: the command, the choices made, where the skills are, and the rules of the kit.

Open, for the phase that builds the site: how one command carries the choices. Claude's proposal, not yet put to him as options: `cargo add photophore`, plus one line of Rust the builder writes (`Theme::from_code("...")`, a short code that names every choice), so nothing has to be installed beyond the crate; the same code goes into the agent's prompt. The builder itself is the kit running in the browser (the web gallery of the scope), so what the visitor sees is the real thing.

## Icon review

Each icon is approved by him on a review page: https://claude.ai/artifact/EL4gnCV7XSLMxSBFAyGo2x (artifact slug `6bf034a8-73af-47e4-a693-c47972f50ae1`). He marks an icon good or not good, with reasons and a note; the marks are stored in the artifact's database, collection `icons`, one document per icon name. Batch 1 is 36 icons, defined in `../squircle-ui/src/icon_set.rs`; the page is built by `../squircle-ui/scripts/01_build_icon_review.py`.

Round 1 (2026-12-06): 34 of 36 approved. Turned down: `heart` ("its bottom is broken; watch for other icons that are not really round") and `link` ("the solid one looks odd", too thin or too thick).

What changed for round 2:
- The corner easing was wrong for shapes drawn in many small steps: it could only round inside one short segment, so their points stayed sharp. It now walks along the path from each corner and joins with an arc of a circle. `tests/icons.rs` measures the tightest bend of every icon and fails on a sharp point.
- `heart` is redrawn from two round lobes, as `heart-a` (classic, rounded point) and `heart-b` (fuller). `link` is redrawn as `link-a` (two halves and a bar, more air), `link-b` (the same on the diagonal) and `link-c` (two hooks passing through each other, no bar). He picks one of each on the page.
- Eight approved icons came out visibly rounder from the fix and carry an "updated" tag on the page: filter, bell, star, eye, moon, play, edit, bolt.

Round 2 (2026-12-06): he chose `heart-a` (the classic one) and turned down `heart-b`. He approved both `link-a` (level) and `link-b` (on the diagonal) and left `link-c` (hooks) unmarked. The set keeps one of each: `heart` is heart-a, and `link` is link-b. Taking the diagonal one was Claude's call between his two approvals, because that is how a link is usually drawn; link-a is one line away in `icon_set.rs` history if he prefers it. None of the eight updated icons was turned down. The old `heart` and `link` marks in the database were set to good to match. 36 icons are approved.

Round 3 (2026-12-06): 42 new icons are on the page in four groups marked as new: navigation and layout (arrow-left, arrow-up, arrow-down, chevron-left, chevron-up, chevrons-vertical, external, undo, redo, expand, sidebar, grid, list, grip), state and messages (info, help, success, error, warning), things (settings, mail, chat, globe, bookmark, tag, cloud, key, shield, pin, flag, layers, cube, drop), media and tools (mic, volume, music, camera, code, terminal, chart, send, share). His marks on them are saved with `batch` 3.

Round 3 results (2026-12-06): 41 of 42 approved. Turned down: `send` ("dated, it hurt my eye"). 77 icons are approved; the approved batch moved into the standing groups (two new ones: navigation and layout, state and messages).

Round 4 (2026-12-06): `send` is redrawn three ways at the top of the page: `send-a` (a paper plane on the diagonal, with its fold), `send-b` (an arrow up in a circle), `send-c` (the plane on the diagonal, clean, no fold). His marks arrive with `batch` 4.

Round 4 result: he chose `send-b`, the arrow up in a circle; it is `send` now. 78 icons are approved.

From here (his word, 2026-12-06): icons are made in quantity and shown to him as sheets in the conversation, a block at a time; he approves a block by its letter and names the numbers he turns down. He also asked for new things that may be missing, more versions of icons, options, and ideas that make the pack beautiful, new and widely useful. Sheets are made by `../squircle-ui/scripts/03_icon_block_sheet.py` into `../squircle-ui/renders/icons/blocks/`.

The idea added for that: three things that can be done to any icon, in code, so one drawing gives four icons. `slashed` (switched off: a line across it, with a clear path under the line), `badged` (something new: a dot at the upper right in a clear place), `contained` (in a circle or in the kit's square; when solid the container is filled and the icon is cut out). They are functions in `icon_set.rs`, and belong in the kit's API as modifiers of an icon.

His word on the blocks (2026-12-06): M, A, B and C approved, except `users` ("looks broken") and `scissors` ("looks odd"), and "the paperclip and a few more look oddly thick". Both were redrawn three ways and he chose `users` as two people, one behind the other, and `scissors` on the diagonal. 148 icons are approved.

What the thick ones led to: in the solid style a stroke was 2.3 everywhere, and where two strokes run side by side closely (the paperclip's legs) they closed the gap between them. `solid_stroke` in `icon_set.rs` now measures how near the strokes of an icon run beside each other for a real stretch and lightens the solid stroke to keep the gap open (never under 1.6). The paperclip was also redrawn with more air between its legs. `tests/icons.rs` prints which icons are lightened.

He also said block B is short of icons, and of the first try at more of them that "many came out inaccurate and look odd". Block E, more of doing and editing, was drawn again with more care and waits for his word (28): bold, italic, underline, heading, align-right, justify, checklist, indent, quote, flip-h, flip-v, select, resize, eraser, eyedropper, ruler, magnet, history, check-all, print, align-top, align-bottom, distribute, bezier, shapes, cursor, sort-down, sort-up. Taken out until they can be drawn well: brush, cursor-text. What went wrong the first time, to avoid again: a letter built from closed outlines that doubled its own lines (bold); marks that read as something else (quote as 66, a spotlight as a tripod, a brush as a trowel); odd four-point shapes where a plain triangle says it (flip); covers used where a plain filled square was meant (bezier).

Block E approved (2026-12-06): 176 icons are approved.

Block D, things and places, shown 2026-12-06 and waiting for his word (25): cart, bag, card, wallet, gift, ticket, map, compass, smartphone, laptop, monitor, book, trophy, umbrella, coffee, building, target, hourglass, alarm, anchor, infinity, leaf, smile, thermometer, rain.

Block D approved (2026-12-06), after three were redrawn two ways each and he chose: `coffee` as a straight mug with a round bottom, `leaf` with a sharp tip, a round base and a stalk, `gift` as it was (the lid is its band). 201 icons are approved.

Block F approved (2026-12-06): 223 icons are approved. He asked how the timeline could be better; of three ways he chose clips on three tracks with a playhead that passes behind them. What made it work: clips are covers, so the playhead is hidden where it crosses one, and it stands clear of the clips it does not cross.

Block G, the stage in depth, approved (2026-12-06) after four were redrawn two ways each: the laser and the truss at his word, the strobe and the crossfader because Claude had named them as its weakest. He chose `laser` as a fan of beams from one point, `truss` as a dense length with end plates, `strobe` as a wide lamp flashing every way, `crossfader` as a slot and a cap. 241 icons are approved.

Block H, weather, people and a few more, approved as shown (2026-12-06): snow, flame, sunrise, cloud-sun, tree, mountain, waves, crown, dice, frown, meh, accessibility, id-card, user-circle, medal. 256 icons are approved.

Blocks to come (letters are given when a block is shown): weather, people and the rest (flame, snow, wind, sunrise, puzzle, dice, crown, rocket, hand, thumbs up). More ideas for the pack itself: animated icons that draw themselves or change state (play to pause, menu to close, check drawing in); a third weight, duotone, where a body gets a faint fill; a 16 px cut of the busiest icons; mirrored versions that follow right-to-left.

## Open rounds

- Typography: from six pairings (`../squircle-ui/renders/type/sheet.png`) he kept two on 2026-12-06: Manrope + Assistant and DM Sans + Assistant. The two were shown side by side by night and by day (`../squircle-ui/renders/type2/sheet.png`) and he chose **Manrope for Latin, Assistant for Hebrew** (both variable, OFL; files in `../squircle-ui/assets/fonts/downloaded/`). Closed.
- Icons: his word on block H, then what a serious set still lacks.
- Buttons: closed, row 18. The sheet also carried Claude's own calls, which he saw and did not object to: a switched-off button is grey whatever its role; a pressed button shrinks to 97%; the focus ring is 2 px, 3.5 px out; heights are 30, 38, 44 and 48. Drawn by `../squircle-ui/src/buttons_board.rs`.
- Switches: closed, row 19. Claude's own calls that he saw on the sheet: in a right-to-left row the switch is mirrored (on is toward the left); a pressed knob stretches toward the other side; sizes are 36 by 22, 46 by 28 and 56 by 34. Drawn by `../squircle-ui/src/switch_board.rs`.
- Text field: closed, row 20. Claude's own calls that he saw: the field is 44 high; an error is a red edge with a line of text and a warning icon under it. Drawn by `../squircle-ui/src/field_board.rs`.
- The language so far: what you press is raised (buttons, knobs); what you fill or slide in is a hollow (fields, tracks, empty boxes).
- Slider: closed, row 21. Claude's own calls that he saw: a held slider shows its value in a small dark plate above it; a range is one filled block with a handle at each end; standing up, the same bar is a fader. Drawn by `../squircle-ui/src/slider_board.rs`.
- Card: closed, row 22. Claude's own call that he saw: a chosen card has a 2 px accent edge. Drawn by `../squircle-ui/src/card_board.rs`.
- Loaders and progress (shown 2026-12-06, waiting for his word on which enter the kit): a film of one loop, night above day, `../squircle-ui/renders/loaders/loaders.mp4` (a still of it: `loaders/still.png`). Eight loading wheels: 1 Arc, 2 Chase, 3 Dots, 4 Pulse, 5 Squircle, 6 Bars, 7 Orbit, 8 Breath. Six progress bars, in the way of the Bar slider (a hollow that fills): 9 Fill, 10 Tall, 11 Sweep, 12 Shimmer, 13 Steps, 14 Ring. This round is a family, not one pick: he says which stay. Drawn by `../squircle-ui/src/loaders_board.rs`; filmed by `FRAMES=<dir> cargo test --release --test controls film_loaders`, then `ffmpeg -stream_loop 2 -framerate 30 -i <dir>/%05d.png -c:v libx264 -pix_fmt yuv420p -crf 18 loaders.mp4`.
- Sheen, loading wheel and progress bars: closed, rows 23 to 25.
- How the bars loader moves: closed, row 26. `bars` in `../squircle-ui/src/loaders_board.rs`, kind 0, is the drawing to build from.
- The choice between a few: closed, row 27. He asked what Claude thinks of Raised as the main one with Block as an option, and Claude agreed, with one rule to write into the kit's guidance: Raised is the quiet default and keeps the accent for actions; Block is for a choice that is the main thing on its screen (a mode, a filter), and does not sit beside a primary button, where two blocks of the accent would compete. Drawn by `../squircle-ui/src/tabs_board.rs`.
- Menus: closed, row 28. Claude's own calls that he saw: the panel floats higher than a card; a shortcut reads left to right in any language; a dangerous row is red text, and under the pointer it keeps the wash. Drawn by `../squircle-ui/src/menu_board.rs`.
- Dialogs: closed, row 29. Claude's own calls that he saw: a dialog is the same surface as a card and floats on a wide shadow over a dimmed page; the answer that goes on stands at the far end, which in Hebrew is the left; a dangerous answer is the red button. Drawn by `../squircle-ui/src/dialog_board.rs`.
- Toasts: closed, row 30. Claude's own calls that he saw: four kinds (info, success, warning, error) with the palette's Green, Yellow and Red beside the accent, lighter by night and deeper by day; the set's own icons; an action is quiet text at the far end, before the close mark; a job shows a thin progress line along the bottom. Drawn by `../squircle-ui/src/toast_board.rs`.
- Badges and the tooltip: closed, rows 31 and 32. Claude had recommended Tint for the badges; he chose Solid, the louder one, so status is the one place where his quiet kit speaks up. Claude's own call that he saw: a count on an icon is always solid red in a clear ring. Drawn by `../squircle-ui/src/badge_board.rs`.
- Sidebar: closed, row 33. Claude's own calls that he saw: rows are 36 high with the kit's corner; the row under the pointer is washed, as in the menus; counts are solid badges. Drawn by `../squircle-ui/src/sidebar_board.rs`.
- Table: closed, row 34. The reason for two, as Claude put it and he agreed: fine lines read fastest in a table full of data, and a hollow table beside the hollow sidebar would be two hollows side by side; Hollow suits a short list inside a card. Drawn by `../squircle-ui/src/table_board.rs`.
- Toolbar: closed, row 35. Claude had recommended Trays; he chose Floating. In it the chosen tool is tinted with the accent and the row under the pointer is washed. Drawn by `../squircle-ui/src/toolbar_board.rs`.
- Command palette: closed, row 36. Drawn by `../squircle-ui/src/palette_board.rs`.
- Inspector (shown 2026-12-06, waiting for his pick): the panel of properties of whatever is chosen, four looks on `../squircle-ui/renders/inspectors/sheet.png`, each beside a canvas with a thing chosen in it: 1 Plain (part of the page, fine lines between sections), 2 Hollow (a column sunk into the page, as the sidebar is), 3 Cards (every section a raised card), 4 Floating (one raised card over the work, as the toolbar is). Inside, everything is as already chosen: small Well number fields, the palette as swatches with a hex field, the Bar slider, Inset switches, the Raised segmented control; sections fold by a chevron. Drawn by `../squircle-ui/src/inspector_board.rs`.
- Inspector and sidebar: closed, row 37. How it went: he first said Plain "because I treat it like the side menu", though his sidebar was Hollow; shown a whole window he said both Hollow, then asked to see both Plain, and chose that. The rule of hollow and raised now lives inside the columns (fields, switches, the chosen row), not in the columns themselves. The whole-window board is `../squircle-ui/src/window_board.rs` (`render_windows`): use it to check any later choice against everything else.
- Date and time: closed, row 38. Claude's own calls that he saw: today has a quiet ring; the time is two small Wells with a Raised AM and PM; in Hebrew the week runs from the right and starts on Sunday. Drawn by `../squircle-ui/src/date_board.rs`.
- Avatars: closed, row 39. He said nothing against the board of derived pieces (breadcrumbs, tree, empty state); they stand as drawn. Drawn by `../squircle-ui/src/people_board.rs`.
- The avatar engine (his ask, 2026-12-06): beside initials, the kit should help developers who need ready sets of avatars: a varied, dynamic set of cute, minimal blob characters in SVG, to choose from or to get at random, and easy to make many more of. In his words: blobs of different shapes, some with sunglasses, some with a hat, some smiling, some focused, different expressions, maybe something worn, and a hue. First build, waiting for his word: `../squircle-ui/src/avatar_set.rs`. One number makes one character, always the same one, so a name or an id can be turned into a face that stays with it (`seed_of`). A character is a body of one of eight shapes, one of seven pairs of eyes, one of six mouths, sometimes cheeks, sometimes one of eight things worn (sunglasses, glasses, cap, beanie, headphones, sprout, crown, bow), and three colours from his palette (body, behind, worn). Sixty of them and ten made from names: `../squircle-ui/renders/avatars/sheet.png` (`cargo test --release --test icons write_avatars`, then `qlmanage` as in the icon sheets). His word on the first sheet: the direction is right, but the faces were too thin for the size avatars are seen at. Settled in row 41; the sheet now shows sixty characters, ten from names, and a row at 88, 40 and 24 points. Approved (2026-12-06), with one fix he asked for and that is done: a hat never comes down onto the eyes; where the head is low it is worn higher.
- More layers of colour: closed, row 40. `../squircle-ui/scripts/04_tone_ramps.py` holds the method (OKLCH lightness steps, hue kept, strength eased toward white and black and held inside what a screen can show); the kit's palette engine is to do the same in Rust, for the eleven colours and for any hue a developer gives.
- Sample content in every board uses made-up people (Maya, Noam, דנה לוי): the boards may be shown outside, so no real names or addresses go into them.
- Charts: closed, row 42. Claude had recommended Hollow for bars; he chose Solid. Number tiles stand as drawn: the figure, how it moved as a solid badge, its last days as a small line. Drawn by `../squircle-ui/src/chart_board.rs`.
- Node graph: closed, row 43. He asked for one fix, done: the dashes of a wire being pulled were uneven (they were cut by steps along the curve, not by length); they are now even, six long with a gap of five, measured along the wire. Drawn by `../squircle-ui/src/node_board.rs`.
- Glass: closed, row 44. In his words: the main option, but the others as well; usable in all sorts of ways where it suits, with its animation and its liquidity; something one can choose. Still owed to him as pictures: the components he chose, drawn in glass (needs the demo's GPU pass, `../squircle-ui/src/bin/glass/`, brought into the option boards or into the kit itself).
- After these, from the scope: badges and tags, tooltip, then the larger pieces (sidebar, toolbar, table, inspector, command palette). Every still round is rendered by `../squircle-ui/tests/controls.rs` and composed by `../squircle-ui/scripts/02_compose_sheet.py`.
