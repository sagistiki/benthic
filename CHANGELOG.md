# Changelog

Photophore UI, an open design and motion kit for Rust on egui. Local only so far; nothing published.

## 0.2.0 (2026-12-07): the structure of an app

Built from the looks Sagi picked (`docs/design-decisions.md`, rows 27–58); every sub-phase reviewed by a fresh reader and its faults fixed with tests (`docs/rulings-phase-2.md`).

- **2a, floating things:** `photophore::overlay` places, opens and closes what floats over the page (flipping at the edge, from the reading side; a modal one dims the page and holds the focus). `Menu` (Wash: dropdown, right click, submenus, the keyboard), `Select`, `Dialog` (Leading).
- **2b, the frame of an app:** `photophore::navigation`: `Sidebar` (Plain, folding to a rail), `Toolbar` (Plain, Floating as the option), `Tabs`, `Breadcrumbs`, `Tree`. The gallery builds screen C, the whole window, from the kit.
- **2c, input:** `SearchField`, `NumberField` (with the Stack stepper; Ends kept), `DatePicker` (Block) and `TimeField` with the app's own `Calendar` words, and the `CommandPalette` (Bare, Cmd+K).
- **2d, the picked pieces:** `Popover`, `Sheet`, `MenuBar`, `Combobox`, `RangeSlider`, `TagField`, `FileDrop`, `ShortcutField`.
- **2e, the window frame (Unified):** `photophore::window`: the page's bar is the title bar; the Mac keeps its own buttons, moved to the bar's middle line; elsewhere minimise, maximise and close at the far edge, mirrored in Hebrew; drag, double click and resize edges. `cargo run -p photophore-gallery --example window`.
- **2f, for agents:** `photophore-check` finds a modal dialog that is open while the focus is not in it (`dialog_focus`); the skill has the phase's rules.
- Switches move on a quicker spring of their own.

## 0.1.0 (2026-12-06): foundations

- **1a:** colour (OKLCH, the palette of eleven and Mono, tone ramps), shapes (squircle, four softnesses), motion (springs, three characters, reduced motion), the theme and surfaces.
- **1b:** text: Manrope and Assistant in five styles, mixed Hebrew and Latin in bidirectional order, `Text` and `TextField`.
- **1c:** layout: `Row`, `Column`, `Stack`, `Spacer` on the spacing scale, turned over by themselves from the right.
- **1d:** the components and the 256 icons.
- **1e:** small feedback: progress, the loading wheel, toasts, the skeleton, success and failure marks.
- **1f:** for agents: `photophore::record`, `photophore-check`, the catalogue and the skill.
