# Phase 1: decisions made while building, and what was left

Every call made during the build on the way to what the spec asks, as "what — why — cost if wrong", and the minor review findings left for later. Copied from the build ledgers of 1d, 1e and 1f (1a–1c are in the README's status lines).

## 1d

### Rulings

- Setup: Ruling: work on `main`, inline, as for 1a–1c — he approved working continuously and locally to the end of the project (6.12) — none
- Setup: Ruling: phase 1 is split 1d (components, icons), 1e (feedback: toast, loader, progress, skeleton), 1f (agents: check and skill) — the spec puts all of them in phase 1 and the README listed 1d and 1e only — none
- Task 1: Ruling: the groups become an enum one to one with the families they were approved in (Interface, Things, Doing, Navigation, State, Variants, Pairs, Editing, Stage, Places, Making, Rig, World), not the plan's guessed list — the plan said map one to one — none.
- Task 1: Ruling: the Hebrew review texts (`purpose`) are dropped from the source; the geometry file allows clippy's excessive_precision and type_complexity (moved code, numbers as approved) — none.
- Task 2: Ruling: icons are rasterised with tiny-skia (features std, simd; no png) into white alpha masks; "behind" paints are BlendMode::Clear, so cuts are real holes over any background — not the boards' painting of the page colour — none.
- Task 2: Ruling: an Icon is drawn no bigger than 512 points and no texture side past 512 pixels; a missing name draws nothing and publishes "missing icon: <name>" as its label; `textures_kept(ctx)` is public for tests and tools — none.
- Task 2: Ruling: textures are kept in one Arc<Mutex<..>> in ctx.data (cloning the map every call would be costly), least recently drawn freed past 512 — none.
- Task 3: Ruling: surface.rs gains `surface_in` (a surface with the caller's own fill and ink, in the theme's finish), so a control's plate can change with hover and press — the plan had controls call `surface()`, whose fill is fixed by role — none.
- Task 3: Ruling: while editing surface.rs the doc line glued to satin_ends (a deferred minor of 1c) was put back on fill_down — one line, no behaviour — none.
- Task 3: Ruling: `Surface` defaults to a card: radius 20, lift 0.3, padding S16 (the settings card of the switch board) — none.
- Task 4: Ruling: button padding is h·0.42 each side (the boards' widths are fixed numbers; this matches them within a few points) — none.
- Task 4: Ruling: a disabled button (any role but Quiet) is drawn as a flat grey plate with no shadow and no finish (the looks say a switched-off button is grey whatever its role); a busy button looks at rest with a turning mark and takes no clicks — none.
- Task 4: Ruling: Icon gains `paint_on(painter, rect, colour, rtl)` so a component can draw an icon clipped or on another layer — none.
- Task 4: Ruling: a label too long for its button starts on its reading side and is cut at the far edge (clip to the button) — no ellipsis in this phase — a long label loses its end silently.
- Task 5: Ruling: Toggle and Checkbox gain `.name(..)`, a name read by screen readers and agents when no label is shown — kittest refused a switch with no name, and the spec wants a name on every component — none.
- Task 5: Ruling: the label stands after the control as read (right of it in ltr, left of it from the right), Body 14 (the looks' 13.5 is not on the scale); the whole row is the hit area — none.
- Task 5: Ruling: tracks, knobs and radios are round whatever the theme's softness (the look draws them round); the knob is a Raised surface at lift 0 in the theme's finish; it moves with the character's touch spring — none.
- Task 6: Ruling: the slider writes its settled value back (clamped to the range, on a step, NaN → the low end, a reversed range turned round) whenever it is drawn — as egui's own slider clamps — an app's out-of-range value is changed without a user touch.
- Task 6: Ruling: the bar takes 32 points across always (the held size) so growing from 28 to 32 never moves what is around it; the value plate is drawn on the tooltip layer so a parent's clip does not cut it — none.
- Task 6: Ruling: min, max and step reach AccessKit through ctx.accesskit_node_builder (WidgetInfo has no field for them) — none.
- Task 7: Ruling: each cell is its own widget (RadioButton with its label and checked state) and the group has no node of its own; only the chosen cell is a Tab stop (the others sense clicks without focus), so the group is one stop and the arrows move the choice and the focus — the plan left the AccessKit shape open — a screen reader does not announce "radio group".
- Task 7: Ruling: SegmentedSize {Small 30, Compact 34, Regular 40}; a natural cell is its widest content + 28, the whole as wide as n such cells + 6 unless `.width` is given; `icon_label_item` added for an icon with its label shown — none.
- Task 8: Ruling: the tooltip publishes nothing to AccessKit (egui 0.38 has no description field for a node) and is painted on egui's tooltip layer; `paint_tooltip` draws it at once (for galleries and pictures); a focused anchor shows it at once — none.
- Task 8: Ruling: theme gains `look_of(ctx)` so a tooltip on its own layer reads the look without a Ui — none.
- Task 8: Ruling: Divider and Chip had no option round; they follow the boards' drawn uses (1 px line at 70 %; a 28-high Solid badge with a close mark) and are shown to Sagi in the report before they count as closed — he may want another look.
- Task 9: Ruling: containers (rows, columns, stacks, Surface) leave 32 points past their edge for a child that fits, so raised pieces' shadows are not cut in straight lines; a child that sticks out is still cut exactly at the edge — found on the Components snapshot — test shadows_are_not_cut_at_the_container_edge RED→GREEN; the 1c overflow test now checks what is visible (bounds within clip) instead of the clip rect — content may draw up to 32 points over a neighbour only if it is itself a shadow or past its own rect while fitting (rare).
- Task 9: Ruling: radios of one value are added one after another inside one `Egui` piece on the page (a layout tree cannot hold two `&mut` of one value); a `RadioGroup` piece is left for later — an app needs the same workaround.
- Task 9: Ruling: the keyboard walk checks that 60 Tabs reach at least 30 distinct widgets (the bar's egui controls are in the same Tab order, so "all on this page" cannot be told apart) — none.
- Final: Ruling: a disabled Secondary button stays grey as every disabled button (the notes of the boards say "a switched-off button is grey whatever its role"; the board's code kept the plate) — the reviewer read the code, I followed the notes — he may want the plate kept.

### After phase 1: Wash and Mark (2026-12-07)

- Ruling: the band's place comes from the whole window (`content_rect`), so every skeleton on screen is lit at the same place; from the right in a right-to-left look — skeletons in two side panels share one band, which is the point.
- Ruling: with reduced motion the skeleton stands still (no glow either) — a still grey reads as waiting less clearly.
- Ruling: a circle given less room one way stays round at the most that fits; in a row give it `Item::new().shrink(0.0)` to keep its size — a row that squeezes it shows a smaller avatar.
- Ruling: `mark` is said once by the app and lasts 1.2 s on its own; the button's name for screen readers does not change, so the outcome must be said in words too (the skill says so) — a screen-reader user who gets no words hears nothing.
- Ruling: a field's note takes 26 points under it while set, so what is below moves down — a form whose notes come and go shifts.
- Ruling: while a field has a note its edge is the note's colour even with the cursor in it — the accent edge for focus is not shown then.
- Ruling: notes use the board's colours (red deepened 0.25 by day, lightened 0.18 by night; green deepened 0.42 by day); toasts keep their own (their red by day read 4.38:1 on the page) — two reds by day, a shade apart.

### Minor findings left

- tooltip text can reach AccessKit as the anchor's description through accesskit_node_builder (ruling of Task 8 was wrong on that premise)
- focus ring radius r+3.5 where the looks give (h+7)·0.30 = r+2.1
- a segment label too long for its cell is centred and cut at both ends; it should start at its reading side
- the icon cache is bounded by count (512), not by bytes (up to ~512 MB at 512 px)
- a squeezed chip loses its close mark to the clip but keeps its hit area; after a keyboard remove, focus goes nowhere
- a vertical Slider added plainly takes the panel's whole remaining height (96 inside a ScrollArea)
- a mixed checkbox could set Toggled::Mixed explicitly through the node builder (egui already does for a CheckBox with no selected value; check it reads)
- the keyboard-walk test cannot tell a missing or out-of-order stop
- the long tooltip runs past the screen; the gallery's every-combination test now takes ~4 minutes in debug

## 1e

### Rulings

- Setup: Ruling: work on `main`, inline — his standing word to work continuously and locally to the end (6.12) — none
- Task 1: Ruling: heights — Fill/Sweep/Steps 8, with words 38; Tall/Shimmer 22, with words 46; Ring 46 — from the board's offsets (words, then the bar 30 or 24 below) — none.
- Task 1: Ruling: reduced motion — the Sweep's hollow breathes instead of a piece travelling; the sheen becomes a slow glow over the whole fill — none.
- Task 1: Ruling: the repaint test lets ten frames settle first (fonts and the look ask for repaints at the start) — none.
- Task 2: Ruling: a busy button's mark is now the loading wheel (four bars at the icon's size) instead of the turning arc of 1d — the plan said to replace it — the busy test was written alongside the swap and was not watched failing on its own.
- Task 3: Ruling: each shown toast is its own egui Area on the Foreground layer (so its action and close mark are real, focusable buttons); the queue lives in one Arc<Mutex<..>> in ctx.data; Bad toasts stay 7 s, others 4 s, a job until done — none.
- Task 3: Ruling: the toast's card is a floating surface (lift 0.8) in the floating finish, as menus and dialogs will be — none.
- Task 3: Ruling: the snapshot pushes toasts that stay (seconds 0), since kittest's steps run time on faster than 4 s — none.
- Task 4: Ruling: the boards are written as pictures per mode (night and day files) rather than one sheet with both, through kittest's render — none.
- Task 4: Ruling: the states board turns off kittest's name check (its mark-only buttons are drawings of a moment; the built pieces will keep their names) — none.
- Task 5: Ruling: the Feedback page sits in a scroll area (it is taller than the window); the job toast fills over five seconds from the page's own clock — none.

### Minor findings left

- the sheen always crosses left to right; from the right it should start at the right
- toasts arrive on the arrive spring (the motion doc names travel for toasts); the others jump when the oldest leaves
- long toast text is cut mid-glyph without an ellipsis; a long Progress label and detail overlap; a focused toast that leaves drops focus; the Alert has no live-region flag; a Shimmer at a tiny value draws a sheen wider than its fill
- the gallery's toasts and job stop while another page is shown (show is called by that page only)

## 1f

### Rulings

- Setup: Ruling: work on `main`, inline — his standing word to work continuously and locally to the end (6.12) — none
- Task 1: Ruling: the kit records words only (TextRecord: rect, ink, the colour under them when the kit painted it, size, strong, cut, text); controls are read by the check from AccessKit, which knows every control (plain egui ones too) with its rect, role and name — the plan had a Control record as well — none.
- Task 1: Ruling: a text field's line scrolls, so it is recorded with no cut — none.
- Task 2: Ruling: the check renders at 1 pixel a point (picture coordinates are points), after 4 settling frames records one more frame; controls come from AccessKit (Button, CheckBox, Switch, RadioButton, Slider, TextInput, MultilineTextInput, ComboBox, Link); a panic inside the screen becomes Err with its message; sizes under 1 point give an empty report; sizes are capped at 4096 — none.
- Task 2: Ruling: the check depends on egui with `default_fonts` — egui 0.38 here has no fonts by default and a plain egui widget panicked; the kit itself still adds nothing to an app's own families — an app with plain egui widgets and no fonts of its own still panics outside the check (as plain egui does).
- Task 2: Ruling: text whose colour under it is unknown is judged against the worst of eight points just outside its rect in the picture; ink with alpha is blended over what is under it first — none.
- Task 3: Ruling: switched-off words are recorded `inactive` and not judged for contrast (WCAG exempts inactive controls) — switched_off_words_are_not_judged_for_contrast; the spacing rule measures only controls of one size that line up — controls_of_different_sizes_are_not_measured_for_spacing RED→GREEN — off-scale gaps between controls of different sizes go unreported.
- Task 3: Ruling: the gallery's own bar of plain egui controls (its top 96 points) is left out of the gallery check; the gallery's "Share" and "Restart" became kit buttons and its painted captions go through paint_text; the Surface page's rows got more room (a caption sat in the shadow of the floating plates above it, reading 4.47:1) — none.
- Task 4: Ruling: the catalogue lists 24 public pieces (layout 5, text 2, icon 1, widgets 13, feedback 3), each with one line of what it is for and one example; the skill's components.md is generated from it and compared by a test (an ignored test writes it) — none.
- Task 4: Ruling: the skill teaches egui_inspection from its own README (eframe `inspection` feature + EGUI_INSPECTION, or InspectionPlugin) and warns to keep it on loopback — none.
- Final: Ruling: the check reads each control's visible part from egui's clipped interact rect, turning AccessKit ids back into egui ids with Id::from_high_entropy_bits (unsafe in name only, documented by egui for this) — a later egui that changes its AccessKit ids would make every control count as fully seen again (the old behaviour) — hit areas and spacing still use the full rect, so a half-scrolled button is not "small".
- Final: Ruling: theme::hold_direction is public (for checks and previews); while held, photophore::theme(ctx) reports the held direction — an app that reads its theme back during a check sees the check's direction.
- Final: Ruling: plain egui words are found from AccessKit Label nodes only (not plain button captions: an IconButton has a name but no words, and would be a false "unknown") — plain egui button text stays unjudged without a finding.

### Minor findings left

- recording costs more than a flag read when off (write lock, Arc clone, label text allocated, field rows walked every frame)
- text on a picture or gradient is judged against 8 points just outside its rect, not the pixels under it; Satin's darker bottom is not in `under`
- the 4096 size cap is not said in the report
- last_inactive marks the last record, not this control's (a disabled toggle with no label can exempt the previous text)
- check() needs Clone + 'static screens
- the gallery check sees only the first 640 points of scrolling pages
