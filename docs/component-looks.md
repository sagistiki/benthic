# The chosen looks, in numbers

Read out of the option boards Sagi chose from (`../squircle-ui/src/*_board.rs`) on 2026-12-06, for building the components of phase 1d. The boards were drawn with neutral grey tokens; the kit draws with its own tokens (`Tokens`: bg, surface, raised, well, line, text, muted, accent, on_accent) and its own finishes (`surface()`), so the rules below are read as rules on tokens, not as hex values. "Night / day" values that differ are blended in the kit by `look.night`. The decisions themselves are in `design-decisions.md`, rows 18 to 44.

## Shared helpers on the boards

- `mix(a, b, t)`: a byte-wise lerp of sRGB values (the kit's `palette::mix`).
- `squircle(rect, radius)`: a superellipse corner of power 3.3 spanning 1.5287 × radius, falling toward a circle when squeezed (the kit's `shape::outline`).
- `round(rect)`: a full stadium, or a circle when square.
- `hairline(points, top, bottom)`: a 1 px closed stroke coloured from `top` at the top of its bounds to `bottom` at the bottom, on `rect.shrink(0.5)`.
  - Raised surface: night white α30 → white α6; day black α10 → black α26.
  - Raised piece inside a hollow (chosen segment, toolbar tool): night white α34 → α8; day black α8 → α24.
  - Filled primary button: white α52 → black α34.
- `shadow(rect, radius, lift, strength)`: two layers. Tight: offset (0, 1), blur 3, black α 0.22·strength. Wide: offset (0, 4 + 8·lift), blur 12 + 20·lift, black α (0.20 + 0.12·lift)·strength. Strength 1.0 by night; 0.42 (surfaces, buttons) or 0.5 (pieces in hollows, knobs, tooltip) by day. Lifts used: 0 (knob, chosen segment), 0.10 (button at rest), 0.30 (card), 0.42 (button hover), 0.50 (tooltip), 0.60 (floating toolbar), 0.90 (menu).
- `hollow_edge`: the edge of every Inset hollow (switch track, checkbox, radio, slider, segmented track, progress track), on `rect.shrink(0.5)`: a 1 px stroke in `mix(line, muted, 0.5 night / 0.3 day)`, plus a hairline from black α120 (night) or α34 (day) at the top to transparent at the bottom.
- Focus ring: 2.0 px at `expand(3.5)` (outline radius grows by 3.5), in night `mix(accent, white, 0.35)`, day `accent`.
- Faces: Body = weight 400, Strong = weight 620.
- Fixed colours: red #ee6055, green #60d394, yellow #ffd97d, dark ink #1c1c1e.

## Buttons: Solid (row 18)

- Heights: Small 30, Medium 38, default 44, Large 48. Radius h·0.30. Pressed: the rect shrinks to 0.97 about its centre.
- Label: size clamp(h·0.33, 12.5, 15.5), Strong. Icon: round(h·0.46). Icon to label gap 7; centred as one group; the icon leads (on the reading-start side), or trails when asked.
- Roles: Primary = filled with the accent; Danger = filled with red; Secondary = a raised surface; Quiet = no plate.
- Text on a filled plate: white or dark ink, whichever has more contrast (the kit: `on_accent` for the accent).
- Filled plate: hover `mix(c, white, 0.10 night / 0.14 day)`, pressed `mix(c, black, 0.14)`. Hairline white α52 → black α34. Disabled: fill `mix(bg, text, 0.09)`, label `mix(muted, fill, 0.35)`, no shadow, no hairline.
- Secondary: fill surface; hover night raised / day `mix(surface, bg, 0.45)`; pressed `mix(surface, black, 0.22 night / 0.07 day)`; standard raised hairline; text colour text. Disabled: label `mix(text, bg, 0.55)`, no shadow (the board keeps the plate).
- Quiet: hover wash `mix(bg, text, 0.07)`, pressed `mix(bg, text, 0.12)`; label and icon in accent-tinted text: night `mix(accent, white, 0.48)`, day `mix(accent, black, 0.28)`.
- Shadow: lift 0.10 at rest and in focus, 0.42 on hover, none pressed or disabled.
- Focus: the ring on `outline(rect.expand(3.5), (h + 7)·0.30)`.
- Busy: a spinner in the icon slot, radius mark/2 − 2: a full circle at 30 % of the label colour and a 110° arc from −90°, both 1.8 px.
- Icon buttons: square (30, 38, 44, 48), the same roles and rules, icon round(h·0.46).

## Switch, checkbox, radio: Inset (row 19)

Switch:
- Sizes 36×22, 46×28 (default), 56×34. Track a full stadium.
- Track: off well; on `mix(accent, black, 0.10)`; disabled `mix(bg, text, 0.17 on / 0.09 off)`. Hover: on `mix(c, white, 0.11)`; off night `mix(c, white, 0.11)`, day `mix(c, black, 0.07)`. Hollow edge when not disabled, on and off.
- Knob: padding 4, diameter h − 8; pressed it stretches to 1.28 × its width toward the other side. Position: on (and not RTL) at the right; RTL mirrors.
- Knob colour: white; night and off `mix(raised, white, 0.36)`; disabled `mix(bg, text, 0.34 night / 0.24 day)`. Shadow at lift 0 (strength 1 night / 0.5 day). Edge: night hairline white α60 → black α30; day 1 px `mix(line, muted, 0.35)`.
- Order: track, hollow edge, focus ring (`round(rect.expand(3.5))`), knob shadow, knob, knob edge. The knob moves with the Bouncy-like spring of the theme's character (touch).

Checkbox:
- Sizes 18 / 22 / 26. Outline radius size·0.30.
- Empty: well + hollow edge; disabled `mix(bg, text, 0.13)`, no edge. No hover on an empty box.
- Checked or mixed: accent, hover `mix(accent, white, 0.12)`; white mark (the kit: on_accent). Disabled: fill dead, mark `mix(muted, dead, 0.3)`.
- Check mark: a polyline through centre + size·(−0.24, 0.02), (−0.07, 0.19), (0.25, −0.17), width max(size·0.095, 1.8), round caps. Mixed: a line from (−0.22, 0) to (0.22, 0).
- Focus ring on `outline(rect.expand(3.5), (size + 7)·0.30)`.

Radio:
- Sizes 18 / 22 / 26. Off: well circle + hollow edge. On: accent circle, a dot shadow (offset 0,2, blur 6, black α70), a white dot of radius r·0.42. Disabled as the checkbox. Focus ring at r + 3.5.
- Label 13.5 Body, 9 after the circle; muted when disabled.

## Slider: Bar (row 21)

- Track: 28 thick (32 while held), radius 9 fixed, well, hollow edge; disabled `mix(bg, text, 0.06)`.
- Fill: inset 3, radius 6.5, accent (hover `mix(accent, white, 0.10)`, disabled `mix(bg, text, 0.22)`); its shortest span is thick − 6 so it is never a sliver.
- Handle: a white pill 3 wide, thick − 16 tall (12 at rest, 16 held), its centre 9 back from the fill's end; disabled `mix(bg, text, 0.4)`. No knob outside the bar.
- Ticks: dots of radius 1.5, white at 75 % inside the fill, muted at 70 % outside.
- Focus: the ring around the whole bar, `outline(track.expand(3.5), 11)`.
- Held: a value plate 38×24, radius 8, fill text, text 12 Strong in bg, 32 above the value end.
- RTL: starts at the right and fills leftward. Vertical (fader): the same along the other axis.

## Segmented control and tabs: Raised (main), Block (option) (row 27)

- Track: outline radius h·0.30, well, hollow edge. Padding 3, no gap. Cells (width − 6)/n; in RTL item 0 is at the right.
- Cell outline radius cell height·0.30.
- Ink: text when chosen or hovered, muted otherwise, `mix(muted, bg, 0.5)` disabled.
- Raised, chosen: fill night raised / day white (the kit: Raised role), shadow at lift 0 (strength 1 / 0.5), hairline night white α34 → α8, day black α8 → α24.
- Block, chosen: accent, ink on_accent, no shadow, no edge.
- Hover on a cell not chosen: `mix(well, text, 0.07)`.
- Focus: the ring drawn inside the cell, on `outline(cell.shrink(1))`.
- Label clamp(h·0.33, 12, 14.5) from the track height; chosen label Strong, the others Body. Icon round(h·0.44), gap 6, centred; RTL puts the icon to the label's right.
- Heights: 40 default, 30 small, 34 in an inspector. The chosen marker slides with a spring (Snappy); label colours blend by nearness.
- Block is for a choice that is the main thing on its screen, never beside a primary button.

## Badges and counts: Solid (row 31)

- Full pill. Heights 24 standard, 20 small (counts, tables), 22 people, 28 tags. Text 11 when h < 22, else 12, Strong. Padding h·0.42. Icon round(h·0.58), gap 4.
- Tones: Plain (fill `mix(bg, text, 0.78)`), Accent, Good #60d394, Care #ffd97d, Bad #ee6055. Text white or dark ink, whichever reads more.
- Close mark (a removable tag): the close icon at 0.82 of the icon size, ink at 75 %, adding mark + 3 to the width.
- A count on an icon: always solid red #ee6055, dark ink text 10.5 Strong, 18×18 (1 sign), 24 (2), 30 (3+), centred at the icon centre + (11, −9) for a 24 icon, with a 2 pt ring of the page colour round it.

## Tooltip: Ink (row 32)

- The page's colours turned round: fill text, words bg, faint `mix(bg, text, 0.4)`.
- 30 tall; width 12 + text + 12 (+ 34 for a key hint). Radius 9. Shadow at lift 0.5 (strength 1 / 0.5). No hairline.
- Placed 8 below its anchor, centred on it, with a point 12 wide and 6 tall toward the anchor.
- Text 12.5 Body. Key hint: a 28×18 chip, radius 5.5, fill `mix(fill, words, 0.14)`, a command icon 10.5 and the key 11 Strong in faint.

## Sheen: Soft (row 23)

- A band 144 wide, upright, peak white α0.30 with a sin² profile across it, dimmed toward both ends of the fill so it never shows past a round corner; clipped to the filled part.
- It crosses in 1.1 s, rests 0.9 s (a 2 s cycle); skipped when the fill is shorter than 1.5 × its height. Drawn on progress fills only.

## Divider (no option round; the uses drawn on the boards)

- Inside cards and lists: 1 px line at 70 %, inset 18. Menu groups: 1 px line at 80 %, inset 12, in a 9 pt slot. Column edges and header rules: 1 px full line. A vertical rule between tool groups: 1 px line, 20 tall.

## Chip (no option round; the closest drawn pieces)

- Removable tags are Solid badges 28 tall with a close mark; "add" is a Plain badge with a plus icon.
- Key chips: 28×18 r5.5 (tooltip), 30×20 r6 fill `mix(behind, text, 0.09)` (command palette).

## Text field: Well (row 20, built in 1b)

- Focus edge 1.5 accent (night `mix(accent, white, 0.28)`), radius h·0.30, padding 14, label above 12 Strong muted 21 above the field. Rest edge 1 px `mix(line, muted, 0.45 night / 0.3 day)` and a top hairline black α110 / α30. Disabled fill `mix(bg, text, 0.05)`, no edge.

## Menus: Wash (row 28, built in 2a)

- Panel: padding 5, radius 14, a floating surface at lift 0.9; fill `mix(surface, raised, 0.5)` by night, `surface` by day. Width: the widest row (10 + 26 with an icon + label 13.5 Body + 24 + trail + 10) + 10, at least 180, at most the window less 16.
- Rows 34, radius 9.5; a separator adds 9 with a 1-point line in `line` at 80 %, inset 12.
- The active row (pointer or keyboard): `mix(fill, text, 0.08)`.
- Icon 17 from the start side 10 in, label 26 after it; icon `muted`, or the row's ink when danger or active.
- End side, 10 in: shortcut = command icon 12.5 + letter 12 Body in `muted`, left to right in any language; check 16 in accent text (night `mix(accent, white, 0.48)`, day `mix(accent, black, 0.25)`); submenu chevron 14 `muted` (`chevron-left` in RTL).
- Disabled ink `mix(muted, fill, 0.5)`; danger ink night `mix(red, white, 0.18)`, day `mix(red, black, 0.25)`.
- A submenu opens toward the reading end, its first row level with its row, 4 away.

## Dialogs: Leading (row 29, built in 2a)

- Panel: the card's surface, radius 22, padding 20, a floating surface at lift 1.4, over a scrim of black α150 by night and α96 by day; centred, `min(420, window − 32)` wide.
- Head 26: the icon 20 at the start side, in the hue's text colour (danger night `mix(red, white, 0.18)`, day `mix(red, black, 0.22)`; otherwise night `mix(accent, white, 0.48)`, day `mix(accent, black, 0.22)`); the title 17 Strong 28 in from the start.
- Then 8, the words 13.5 Body `muted`, 19 a line, wrapped at spaces; a content piece 14 under them.
- Then 20, the buttons, Medium (38), at least 86 wide, 12 apart (the board had 10; 12 is on the scale), at the far end: the answer that goes on at the very end (Primary, or Danger), the cancel (Secondary) beside it. In Hebrew the far end is the left.

## Sidebar: Plain (rows 33, 37, built in 2b)

- 236 wide (a rail of 62 folded), on the page's ground; a 1-point `line` at the edge toward the work (the right, or the left in Hebrew). Padding 12 (9 folded).
- Top, 16 down: the app's mark 30 × 30, radius 9, the accent with its icon 17 in `on_accent`; the name 15 Strong 10 after it; the fold button (`sidebar` 17 `muted`, a 30 × 30 hit area) at the far end. Folded, the mark opens it again.
- Sections: title 11 Strong `muted` 8 in (folded: a 1-point line); rows begin 22 below.
- Rows 36 high, 38 apart, radius 10.5; icon 18 centred 19 in, label 13.5 at 38 in (Strong when chosen), cut at its far end. Chosen: a raised piece (white by day, `raised` by night). Under the pointer: `mix(bg, text, 0.07)`. 12 more before the next section.
- Count: a solid badge 19 high, `12 + 7 × digits` wide, 10 from the end, fill `mix(bg, text, 0.78)`, the number 11 Strong in `bg`.
- The footer stands 16 from the bottom.

## Toolbar: Plain by default (row 57), Floating as the option (row 35); built in 2b

- Plain: part of the page (its ground `bg`), a 1-point `line` along its bottom, across the work; 52 high for the bar of the page, 46 for a bar of tools; its pieces 24 in from each end (the board's 26, on the scale).
- Floating: a raised floating card (lift 0.6), radius 16 at 48 high (the bar of the page) or 15 at 46 (a bar of tools); its pieces in a row from the reading side, 8 in from each end, on its middle line.
- A tool: a 32 × 32 hit area, tools touching, drawn 30 wide, radius 9; the icon 18 `muted`. Under the pointer `mix(surface, text, 0.08)` and the icon in `text`. In use: `mix(surface, accent, 0.26 night / 0.16 day)` and the icon in the accent's text colour (night `mix(accent, white, 0.5)`, day `mix(accent, black, 0.2)`). Its label is its tooltip and its name.
- Between groups: a 1-point `line` 20 high in a 12-wide slot. Before the main button: 8.

## Breadcrumbs and tree (row 39, as drawn on the people board; built in 2b)

- Breadcrumbs: each step 13.5; earlier ones Body `muted` (under the pointer `text`), links; the last Strong `text`. A chevron 13 `muted` between, in a 24-point gap (the board's 26, on the scale). Hit areas at least 24 wide, 28 high. Too many: the first, "…" (a menu of the folded ones), and as many of the last as fit.
- Tree: rows 32 high, 34 apart, radius 9.6; 10 + 18 a level in from the start side: the chevron 12 `muted` at +5, the icon 16 at +24 (`text` when chosen), the label 13.5 at +38 (Strong when chosen). Chosen: `mix(surface, bg, 0.6)` by day, `raised` by night; under the pointer `mix(surface, text, 0.07)`. Meant to stand on a surface.

## The picked pieces of phase 2d (rows 47–55, 58; built in 2d)

Read from the picked option of each board (`crates/photophore-gallery/tests/options_2.rs`) and built to them; the differences are rulings in `docs/rulings-phase-2.md`.

- **Popover (Card with a point):** a `Surface` card, radius 18, lift 0.9, 12 under the opener from its start, 290 wide; inside 16 from the sides and 14 from top and bottom; the point 14 wide, its tip 6.5 out, on the opener's middle, at least 18 from a corner. No room under: 12 above, the point under it.
- **Sheet (Inset):** a `Surface` card, radius 22, lift 1.2, 12 off the top, the bottom and the reading end, 400 wide; inside 18, 16 from the top, 14 from the bottom; the title in Heading (18, 620), its middle 10 under the inner top; the close mark 18 `muted` centred 9 in from the inner end (a 30 × 30 button); the content from 38 down; `.confirm` a Medium button ≥ 96 wide at the bottom end. Slides in from its width + 12 beyond the reading end.
- **Menu bar (Plain):** 36 high, a 1-point `line` under it; titles in Label (13, 620), each its words + 22 wide and 26 high, 4 apart, the first 8 from the start; the open (or hovered) one washed (`mix(bg, text, 0.08)`, radius 8). Its menu 6 under the bar, at least 210 wide.
- **Combobox (Search in the list):** closed, the select's Well (44, chevrons 18 at 23 from the end); open, the Wash list 8 under it, as wide, a search Well at its top: 32 high, 7 in from the sides and 6 from the top, radius 10, the search icon 15 at 18 in, the typing (Label) 32 in.
- **Range slider (Bar with values):** the track 32 high, radius 10; the fill 4 in, radius 7, `accent`; handles 3 × 14, `on_accent`, 7 in from the fill's ends; the plate in Ink (`text`, words `bg`, 13/620), 26 high, ≥ 52 wide, radius 8, its middle 22 over the track.
- **Tag field (Solid):** a Well, 8 inside on every side; the kit's `Chip` (28, Accent); chips and lines 8 apart; the typing (Body) 4 after the last chip, to a new line under 80 of room; 44 high for one line.
- **File drop (Dashed):** a hollow Well, radius 18; dashes 1.5 wide along the outline shrunk by 3 (radius 15), 7 long with gaps of 5, `muted` (the accent ink with a file over the window, the Well then `mix(well, accent, 0.08)`); the upload icon 28, 26 over the middle; the words (Body) 12 under it; the choose words (Label, accent ink) 36 under.
- **Shortcut recorder (Keycaps):** a Well 44 high; keycaps 26 high, radius 7, `Raised` lift 0.15, 6 apart, from 12 in at the reading start, read left to right (on a Mac the command sign first, in a 26-wide cap); words + 14 wide, at least 26; the clear mark 14 `muted` at 20 from the end (a 24 × 24 button); listening: the accent edge and the app's words (Body) 14 in.
- **Stepper (Stack, row 58):** chevrons 13 `muted` at 18 from the far end, 9 over and under the middle, behind a 1-point `line` 36 in, from 8 to 8 off the top and bottom; the number at the start, 14 in; 48 high (each half 36 × 24). Ends stays as `StepperLook::Ends`.

## Window frame: Unified (row 56, built in 2e)

- No title strip: the page's bar is the title bar (`Toolbar::title_bar`), the sidebar's top too (`Sidebar::title_bar`). A drag on either moves the window; a double click maximises it and again restores it.
- Mac: the system's own lights at the window's left in any language, moved (`place_lights`) to the page bar's middle line and to the sidebar's start line, 12 from the window's left, the system's own spacing between them (Sagi, after running the example); the strip that holds them is the bar's height. The kit leaves them 81 (12, the three buttons' 54, 15 of air). A bar under them starts its row so its inset ends at 81; a sidebar under them starts its content 52 down.
- Elsewhere: the system's frame off; minimise (a 10-wide line), maximise (a 10 × 10 square; restore two 8 × 8), close (the `close` icon 14), each 46 wide and the bar's height, at the far edge (left in a right-to-left app, close nearest the edge); hover `mix(bg, text, 0.08)`, close red `#e81123` with white. The window resizes from a 5-point band at its edges and 10-point corners.

## Moving between pages: Shared axis (row 59), Slide in tabs (row 60); built in 3a

- `Pages`: a move is one spring of the theme's character (`travel()`), from 0 to 1. Forward goes toward the reading end: by `.going(..)`, else by `.order(..)` (a higher place is forward), else forward.
- Shared axis: the old page moves 30 toward the reading start and fades by 2q (gone halfway); the new one comes from 30 toward the reading end and shows from q 0.3 (fully at 1). Mirrored in Hebrew.
- Slide (tabs): both pages the whole width, no fade: the old one out, the new one in from the side of the new tab.
- The old page is drawn in its own layer that takes no input; the new one takes clicks from the first frame. A change in the first half of a move keeps the page still in sight as the old one.
- Reduced motion: no move, a crossfade of the same spring.
- (3a leftovers, fixed in 3b) The leaving page is inert: disabled so it takes no click, focus, key or scroll, hidden from screen readers, and the kit's controls keep their look there. A page takes only the width its content needs.

## Swiping back and forward: Follow (row 61); built in 3b

- `Pages::with_history(&mut place)` keeps sixteen pages back and ahead. Going to the page before is a move back; to the one after it, forward; to any other, forward (and what was ahead is let go). `.going` and `.order` still decide first.
- A swipe: two fingers on the trackpad (egui's `scroll_source` Trackpad, or Unknown where the system does not say), over the pages, a scroll at least 1.5 times more across than up or down, that nothing under the pointer used (an inner scroll area that can still move takes it). Toward the reading end is back. A scroll that starts as something else stays something else; a swipe takes the whole scroll (and its momentum) until the fingers lift.
- Follow: the top page (the leaving one going back, the arriving one going forward) moves the whole width with the fingers, on a sheet of the theme's background (`.backing(..)` for pages on a surface); the page under it waits 30 back and under black at 35%, both easing to nothing as it shows. Mirrored in Hebrew.
- Letting go past half the width, or a throw faster than 800 points a second the same way, finishes on the travel spring from where and how fast the fingers left it (the app's page is set then); otherwise it springs back. Reduced motion: a crossfade, no move.

## Icons: 1013 in 22 worlds

- The 24 grid, every point within ±10.5; round ends and eased corners (no point tighter than 0.2); one line weight, thick strokes drawn as outlined bands.
- Fine: outlines at the fine stroke. Solid: bodies filled, details cut out of them as holes; an icon with a `Fill` keeps its bodies as outlines when solid, so a filled area keeps its meaning.
- A second thing on an icon (a clock on a calendar, a plus on a cart) is a badge at a corner in a clear place of its own; the kit's own shapes are reused (`cloud`, `card`, `cart`, `heart`, `moon`, `bolt`, `refresh`, `user`).
- Worlds and words: `icon::Group::ALL`, `IconDef::words`; `icon::search` for finding one.

## Icons that change state: Morph (row 63); built in 3c

- `MorphIcon::new(from, to, t)`: at 0 the first icon itself, at 1 the second (the same textures as `Icon`); between, the moment in 64ths, rasterised like an icon (fine or solid) and kept in the icons' cache. Past 0 and 1 (a spring's overshoot) it goes on a little, at most a quarter.
- The general rule: parts matched in order, each resampled to 64 points along its length (a closed part turned and set the way nearest the other; a closed part to an open one drawn open round to its start), every point going across; a part with no match shrinks to its middle.
- The pairs drawn by hand, either way: play↔pause (the triangle in two halves folding corner to corner into the bars, as on the board; in the fine style the split shows as a line), menu↔close (the middle line to the centre), plus↔check (the check in two strokes), plus↔close, arrow-down↔arrow-up (the head folds through flat), eye↔eye slashed (the slash and its gap draw on from its start), volume↔volume-x, sun↔moon (the rays draw back into their inner ends).
- An icon that points a way is turned over in Hebrew through the morph too.
- `IconButton::morph(to, to_label, on)`: the icon bends on the travel spring and turns around from where it is; it is read as the label of the state it shows; `.to_variant(..)` for the other state's variant. Reduced motion: the icon swaps.

## Dragging to reorder: Lift (row 62); built in 3b

- `Reorder::new(&mut items)`: each row a card 32 high at least (content plus 6 above and below), radius 8, fill the surface mixed 3% toward text, a 1-point line, 6 between rows; the grip icon (14) 16 from the start, the content from 34. Mirrored in Hebrew.
- The grip (or the whole row with `.whole_row(true)`) takes the drag. The held row follows the pointer, rises 4, grows 3% (its layer scaled about its middle), its fill 6% toward text, a shadow 6 below and 2 wider at 28% black, radius 10; the lift on the touch spring.
- The others slide to their places on the travel spring; the held row goes to the place whose top is nearest its own. Letting go settles it there; Escape puts it back.
- Keyboard: the grip takes focus (the ring round the row); Alt+Up and Alt+Down move the row a place. Screen readers hear "Moved to place 3 of 4" (or the app's `.announce`) for two seconds, and each grip is named "Move" (or the app's `.grip_label`).

## People: Disc (row 39), blob characters (row 41); built in 4a

- `Avatar`: a disc filled `mix(ground, colour, 0.24 by day … 0.34 by night)`; initials at `max(size × 0.36, 9.5)` Strong in `mix(colour, black, 0.4)` by day and `mix(colour, white, 0.45)` by night, deepened (toward black by day, white by night) where they would read under 4.5:1 on the disc. `Avatar::of_name`: the first letters of the first and last words (the first two of one word), the colour one of the eleven from the name (FNV-1a, the approved engine's `seed_of`). The dot of who is here: `max(size × 0.28, 8)`, in a ring of the ground 2 wide, green `0x60d394` (15% deeper by day), at the bottom end (left in Hebrew).
- `AvatarGroup`: 36 in rings of 40, 26 apart from the reading start, the later over the earlier; "+N" on `mix(ground, text, 0.12)`, four shown by default.
- Blob characters: the approved engine (`squircle-ui/src/avatar_set.rs`) as marks drawn both as SVG (`blob_svg`) and with tiny-skia (`blob_rgba`), cut to the disc; the same numbers and choices, the face at 1.6, the body large and low; textures kept by seed and size (256).

## Empty state (the board "What follows", row 39); built in 4a

- On a raised card (radius 20, lift 0.3) unless `.card(false)`: a tile 52 (radius 15.6) tinted `mix(ground, accent, 0.15 by day … 0.26 by night)` with the icon at 26; the title 16 Strong at 96, one line 13 muted at 118, the primary button (Medium, at least 126 wide) with its middle 42 under the last line, 16 below it. All words from the app; one line each.

## Table: Lines (row 34), Hollow as the option; built in 4b

- Rows 44 high; the header 34, its titles 11.5 at weight 620 in muted ink, a line under it (Lines). Lines: a line `line × 0.7` between rows, the chosen row tinted `mix(ground, accent, 0.12 by day … 0.20 by night)`, the hovered row `mix(ground, text, 0.06)`, the chosen row's first words Strong. Hollow: the table a well (radius 18) inset 6, no lines, the chosen row raised (radius 11), the hovered one `mix(well, text, 0.07)`.
- Columns: the checkbox column 42 (an Inset checkbox, small, 20 from the start), 12 between columns, 16 at an end without a box or an action, an action column 32 (a small quiet icon button). Text and badges from the start; numbers at the end, each digit in the room of the widest. All turned over in Hebrew. A table narrower than its fixed columns shrinks them together.
- Sorting: a click on a title sorts by it (up, down, not sorted), the mark (`sort-up`/`sort-down`, 13) on the title's inner side, inside its column; the app sorts and gives the table its order. Choosing: a click (with Cmd adds, with Shift a run), the header's box all or none (mixed when some), the keyboard as one focus (arrows, Shift, Space, Cmd+A), the focus ring round the row the keyboard is on.
- Only the rows that show are drawn (by the clip, or in the table's own scroll area with `max_height`, under a fixed header). Screen readers: a table with its row count, column headers with their sort, rows read by their first words with their place and chosen as selected, the keyboard's row as the Grid's active one. Enter or a double click opens a row.

## Charts: Solid for bars, Soft for lines (row 42); number tiles; built in 4d

- On the kit's card (the surface, radius 20, lift 0.3) unless `.card(false)` (then on the page, or `.on(colour)` for a panel's or card's own); the title 14 Strong (620), its middle 24 under the top, 16 in from the reading side. Four grid lines, 1 wide, `line × 0.7`, at the plot's top, thirds and bottom. The scale from zero (lines: from the lowest when below zero), the highest value at 92% of the plot.
- Bars (210 high): the plot from 52 under the top to 34 above the bottom, 16 in at each side, in equal slots; each bar 24 wide (`slot × 0.72` when narrower), the kit's corner 7. With the pointer on the chart the bar under it is the full series colour and the rest `mix(card, colour, 0.55)`; at rest all are full. The names under the bars 11.5, muted (deepened toward the text to 4.5:1), their middle 18 above the bottom; the hot one Strong in the text colour. The hot bar's value in an ink tooltip: the text colour as the plate, the page as the ink, 24 high, corner 8, 12 Strong, at least 48 wide (the words + 18), a point 5 toward the bar, 8 above it (kept 4 inside the screen's top); at once, on the tooltip layer. A bar without a value (NaN, infinity) is not drawn, never hot, and not read.
- Lines (190 high): the plot from 50 under the top to 18 above the bottom; each line 2.2 wide, a fill under it from 26% of its colour (22% for the later series) fading to nothing at the plot's bottom; the first series drawn last, a dot (3.6) at its last point in a ring of the card (5.5). The legend at the reading end of the title's line: for each series a dot (4) 9 before its name (12, muted), 26 between them, in the series' order. The title keeps its width (at most half the line) and ends 16 before the legend's last dot; a legend name without room is cut there (and the check told), and one with less than 12 left is not drawn. Under the pointer: the nearest step, the nearest series there, a dot in a ring and the value's ink tooltip above it. A missing value (NaN) breaks the line.
- Colours: the accent (by night lifted 16% toward white), the board's second (`0xa99ad6` by night, `0x8e7dbe` by day), then the palette in order as the theme shows it (not lifted); a colour within 0.1 (OKLab) of one already taken is skipped; past the last distinct one they come round again.
- Tile (104 high): what it is 12 Strong muted (middle 22 down), the figure 26 Strong (52), how it moved a solid badge 20 high (82), all 16 from the start; the trend a Soft line (2.2, fill 28%) from 18 after the badge (at least 78 from the start) to 16 from the end, 68 to 92 down, scaled from zero with its highest at 92%; no trend when there is no room after the badge.
- Hebrew: everything from the right; bars and points run from the right, the legend at the left.
- Screen readers: a chart is a figure named by its title; each bar an image named by its label (its number without one) and each point "series, step" (the step's number without labels), the value as the app writes it as the node's value. The tile's words are read as labels.

## Inspector: Plain (row 37), with swatches and the hex field; built in 4c

- Part of the page, on its ground, a 1-point line at its start (toward the work); 16 in from either side. The head 14 from the top: a tile 32 (radius 9.6) tinted `mix(ground, accent, 0.18 by day … 0.30 by night)` with an 18 icon, the title 14.5 Strong 10 after it, the detail 11.5 muted under it, a "more" button at the end.
- A section: a line `line × 0.8` at its top, the title 12 Strong 18 below it, a chevron 13 (muted) at the end that folds it on the spring; the content from 34, 12 after it. A folded section is not drawn and takes nothing.
- Swatches: discs 20 across, the first and last 11 in, evenly between; the chosen one 16 in a ring 24, 2 wide, in the accent (lighter by night); each pressed in its share of the row. A radio group.
- The hex field: a Well 32 high (radius 9.6), a disc 12 of the colour 16 from its start, the hex (13) from 30, the eyedropper (15, muted) 15 from its end when the app names it; a wrong hex in red with a red edge.

## Node graph: Band (row 43); built in phase 6

Read from `../squircle-ui/src/node_board.rs`. Every size is in the graph's points and scales with the zoom (0.3 to 3).

- Canvas: `mix(bg, black, 0.04 day / 0.25 night)`; dots of radius 1 in `mix(line, muted, 0.2)`, 22 apart from (14, 14), moving with the view (every other one where they would be closer than 8 on the screen).
- Node: a surface (Role::Surface, lift 0.3, radius 14), width at least 122 (grows to the title and the widest row: 13 + in + 16 + out + 13), height 34 + 24 per row + 8.
- Band: the card's outline in `mix(surface, kind, 0.26 day / 0.36 night)`, cut straight at 30 (the board covers the card from 4 above the rows); the surface's hairline over it.
- Icon 15 at 18 from the start, its middle at 17 (the middle of the 34 above the rows), in the kind's ink (`mix(kind, black, 0.35)` by day, `mix(kind, white, 0.3)` by night); title 12.5 weight 620 at 32 (13 without an icon), text colour.
- Rows: a port's name 11.5 weight 400 at 13 from its side, in muted (deepened toward the text where under 4.5:1), the first row's middle 16 under the band, then every 24.
- Port: on the card's edge (inputs at the reading start); a circle of 6 in the card's fill, a ring of 4.6 at 1.6 wide; joined: the ring in the kind's ink and a dot of 2.2; empty: the ring in `mix(line, muted, 0.7)`. Hit in 24.
- Wire: a cubic leaving toward the reading end, pull max(|dx|/2, 36), 64 steps; quiet `mix(line, muted, 0.75)` 2.0; chosen: the ring colour 2.4.
- Pulled wire: quiet, 2.0, dashes 6 with gaps 5 measured along the wire, round ends; its end snaps to a port of its kind within 18.
- Chosen node: a ring of 2.0 at 2.5 outside, radius 16.5, `accent` by day, `mix(accent, white, 0.3)` by night. The focus: the kit's ring round a port, or round a node that is not chosen.

## Glass and materials (rows 64–70, built in phase 5)

- A pane is a lens: flat on top, its rim falling like a quarter circle; what is beneath the rim is bent toward the middle (magnified); red and blue sampled `1 ∓ disperse` of the bend from green; light from the upper left in both directions: `rim_line × (0.10 + 0.85 spec) + fresnel × (0.05 + 0.30 spec)`, `spec = max(facing,0)³ + 0.65 max(−facing,0)³`, `fresnel = s⁵`, by day × 0.65; the rim's far side × (1 − 0.10 curve); by day the unlit rim × (1 − 0.14). Vibrancy mixes from grey by `saturation`. Tint `mix(rgb 250,250,252, rgb 18,18,22, night)` at `tint_amount + adapt × (Δ lightness to the deep blur)²` (at most 0.9). Words floor: by night what shows is never lighter than 0.42 luma, by day never darker than 0.58 (only `for_words`). Shadow: the shape 6 points lower, falling from −12 to 26 points, `0.8 × shadow`.
- Blur levels: 0 sharp, 1 about 4 points, 2 about 10, 3 about 38 (a quarter-size texture, 9-tap Gaussians across and down with strides 1, 2.2, 4.5, 8); the rim's blur thins by `1 − 0.7 curve`.
- Regular (every floating surface): blur 2.1, rim 16, bend 20, disperse 0.07, saturation 1.5, tint 0.30, adapt 0.55, rim light 1.0, shadow 0.42, for words.
- Morph: the travel spring (Snappy 520/0.80); the glass from the opener's rect, corners 9 → own; glass alpha `min(5o, 1)`; content clipped to the glass, alpha `smoothstep(0.55, 0.9, o)`; closing: the glass alone back to the opener, alpha `min(o / 0.2, 1)`.
- TabBar: 62 high, up to 320 wide, a stadium of Regular glass; tabs equal, icon 22 eight above the middle, Caption name 14 below; colour `mix(text × 0.72, accent ink, nearness)`, accent ink `mix(accent→black 0.25, accent→white 0.48, night)`; marker cell − 8 × 52, radius 26, clear glass (blur 0, rim 12, bend 10, tint 0.06, disperse 0.08, saturation 1.15, rim light 1.2, shadow 0.25) drawn over the marks; spring 380/0.55; stretch `min(|v| × 9, 0.7 cell)`, 0.4 ahead, 0.07 behind, thinner by `min(stretch / cell × 6, 6)` each side.
- Lens: radius 50; blur 0, rim 42, bend 46, tint white 0.03, disperse 0.10, saturation 1.1, rim light 1.1, shadow 0.45.
- Material: the four `Scheme::stops` (night or day) each pulling with weight `1 / (d² + 0.015)^1.7` around drifting places (the shader's `mesh`); grain Fine 0.25 (0.0275 in the shader), two sizes of noise, strongest in the mid tones; 30 frames a second while drifting; still with reduced motion.
