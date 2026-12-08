# Changelog

Benthic, an open design and motion kit for Rust on egui.

## 0.5.0 (2026-12-09): the launch

The first release on crates.io, with the site (https://sagistiki.github.io/benthic/). Published together: `benthic` 0.5.0, `benthic-check` 0.5.0, `benthic-preset` 0.1.0 and `benthic-cli` 0.1.0.

- **Presets.** `benthic-preset` (no dependencies) reads and writes a look as a short code, such as `blue-night-soft-soft-snappy`; capitals, spaces and stray dashes are forgiven, and a wrong word is named with its place. `benthic::Preset::from_code` turns a code into a theme and the looks of the segmented controls, tables and toolbars.
- **`benthic-cli`:** `benthic init --preset <code>` starts an app in an empty folder, or brings the kit into a Rust project (`src/theme.rs`), and puts the agent skill in `.claude/skills/benthic/`. It never overwrites a file it did not make, and stops naming the file in the way.
- **The Studio bento** (the gallery's Bento page): a whole screen of the kit with everyday content (projects, tasks, people, team capacity), the builder's live preview. `BarChart::hot` marks one bar.
- **The builder** (the gallery's Builder page, and `benthic-web` in the browser: WebGPU, WebGL where there is none, floating surfaces as tinted cards without glass): every choice beside the live bento, right to left included, and the code to copy.
- **1013 icons in 22 worlds** (757 new, drawn from `docs/icons/catalogue.md` and approved sheet by sheet; `docs/icons/approvals.md`). `icon::search(query)` finds icons by name or word, best first. A `Fill` kind keeps a meaning that is a filled area in both styles. New checks: no near twins at 48 px (`icon_twins`), every icon a catalogue row (`icon_catalogue`), words in lower case (`icon_worlds`). The skill lists every icon by world (`reference/icons.md`); the gallery shows them by world.
- Icons are sorted into 22 worlds (`icon::Group`, `icon::of_group`), each with search words (`IconDef::words`). Renamed: `align-left`, `align-center`, `align-right` and `justify` are now `text-align-left`, `text-align-center`, `text-align-right` and `text-align-justify`; `distribute` is `distribute-h` (the plain `align-*` names are for aligning objects).
- `benthic::glass` (phase 5, feature `glass`, on by default): glass as a finish of floating surfaces (Regular), things opened from a control grow out of it in glass (Morph), `TabBar` (Liquid), `Lens` (Clear), `Material` (Mesh with Fine grain, all twelve colour sets). Rulings: `docs/rulings-phase-5.md`.

## 0.4.0 (2026-12-08): information, and the node graph

Phase 4 from the looks Sagi picked in phase 1 (rows 34, 37, 39, 41, 42), and phase 6's node graph (row 43), built in a session of its own; every part reviewed by a fresh reader and its faults fixed with tests (`docs/rulings-phase-4.md`, `docs/rulings-phase-6.md`).

- `benthic::people`: `Avatar` (Disc: initials, a colour from the name, a dot for who is here, blob characters from the approved engine) and `AvatarGroup`; `benthic::feedback::EmptyState`.
- `benthic::data::Table` (Lines; Hollow for a short list in a card): columns the app defines, the app's order and choice kept as items, sorting, choosing by click and keyboard (one Tab stop), rows opened by Enter or a double click, only the rows that show drawn, read by screen readers as a table.
- `benthic::data::{BarChart, LineChart, Stat}` (Solid bars, Soft lines, number tiles; the app's words and number format; read by screen readers as figures).
- `benthic::navigation::Inspector` (Plain): the properties of what is chosen, sections that fold; `benthic::widgets::Swatches`; `benthic::text::HexField`.
- The check measures two tables stacked; only one table's own rows are spared the spacing rule.
- `Segmented` keeps the focus as the arrows move it (a second arrow did nothing); `ToggleSize::Compact` (40×24, the inspector's switch).
- `benthic::graph::Graph` (Band, phase 6): a node graph the app describes; wires between ports of one kind; pan and pinch; the app makes the changes it asks for.

## 0.3.0 (2026-12-08): motion

Built from the five video boards Sagi picked (`docs/design-decisions.md`, rows 59–63); every sub-phase reviewed by a fresh reader and its faults fixed with tests (`docs/rulings-phase-3.md`).

- **3a, moving between pages:** `benthic::motion::Pages` (Shared axis: the old page out and the new one in along the reading line, back the other way; reduced motion fades); `Tabs` slide their content the way the tab moved (Slide). The leaving page is drawn as it was and takes nothing.
- **3b, swiping and reordering:** `Pages::with_history`: two fingers on the trackpad pull a page back or forward (Follow: the page with the fingers, the one under it 30 back and dimmed; past half or a throw finishes). `benthic::layout::Reorder`: rows dragged into a new order (Lift: the held row rises, grows 3% and casts a shadow; the others slide aside), Alt and the arrows from the keyboard, each move read aloud; it scrolls a scroll area at its edge.
- **3c, icons that change state:** `benthic::icon::MorphIcon` bends one icon into another (Morph), eight pairs drawn by hand and any two by a general rule; `IconButton::morph` for a button with two states.
- Buttons tell screen readers they are disabled when their area is.

## 0.2.0 (2026-12-07): the structure of an app

Built from the looks Sagi picked (`docs/design-decisions.md`, rows 27–58); every sub-phase reviewed by a fresh reader and its faults fixed with tests (`docs/rulings-phase-2.md`).

- **2a, floating things:** `benthic::overlay` places, opens and closes what floats over the page (flipping at the edge, from the reading side; a modal one dims the page and holds the focus). `Menu` (Wash: dropdown, right click, submenus, the keyboard), `Select`, `Dialog` (Leading).
- **2b, the frame of an app:** `benthic::navigation`: `Sidebar` (Plain, folding to a rail), `Toolbar` (Plain, Floating as the option), `Tabs`, `Breadcrumbs`, `Tree`. The gallery builds screen C, the whole window, from the kit.
- **2c, input:** `SearchField`, `NumberField` (with the Stack stepper; Ends kept), `DatePicker` (Block) and `TimeField` with the app's own `Calendar` words, and the `CommandPalette` (Bare, Cmd+K).
- **2d, the picked pieces:** `Popover`, `Sheet`, `MenuBar`, `Combobox`, `RangeSlider`, `TagField`, `FileDrop`, `ShortcutField`.
- **2e, the window frame (Unified):** `benthic::window`: the page's bar is the title bar; the Mac keeps its own buttons, moved to the bar's middle line; elsewhere minimise, maximise and close at the far edge, mirrored in Hebrew; drag, double click and resize edges. `cargo run -p benthic-gallery --example window`.
- **2f, for agents:** `benthic-check` finds a modal dialog that is open while the focus is not in it (`dialog_focus`); the skill has the phase's rules.
- Switches move on a quicker spring of their own.

## 0.1.0 (2026-12-06): foundations

- **1a:** colour (OKLCH, the palette of eleven and Mono, tone ramps), shapes (squircle, four softnesses), motion (springs, three characters, reduced motion), the theme and surfaces.
- **1b:** text: Manrope and Assistant in five styles, mixed Hebrew and Latin in bidirectional order, `Text` and `TextField`.
- **1c:** layout: `Row`, `Column`, `Stack`, `Spacer` on the spacing scale, turned over by themselves from the right.
- **1d:** the components and the 256 icons.
- **1e:** small feedback: progress, the loading wheel, toasts, the skeleton, success and failure marks.
- **1f:** for agents: `benthic::record`, `benthic-check`, the catalogue and the skill.
