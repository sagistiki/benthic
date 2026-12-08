---
name: benthic
description: Build Rust interfaces with Benthic, the design and motion kit on egui 0.38 (soft shapes, a palette engine, spring motion, real right-to-left text, and a layout that turns over by itself). Use when writing or changing an egui/eframe screen that uses the `benthic` crate, when asked to make an egui app look designed rather than default, or to check a screen with `benthic-check`.
---

# Benthic

A kit on egui 0.38: install a theme once, build screens from its pieces, check them without a window.

## Start

```toml
[dependencies]
benthic = "0.5"
[dev-dependencies]
benthic-check = "0.5"
```

```rust
use benthic::{layout::*, palette::Scheme, text::*, theme::Theme, widgets::*};

benthic::install(ui.ctx(), Theme::new(Scheme::BLUE)); // every frame is fine
Column::new().gap(Space::S16).padding(Space::S24)
    .add(Text::new("Shows").style(TextStyle::Title))
    .add(TextField::singleline(&mut name).label("Show name"))
    .add(Row::new().gap(Space::S12).add(Spacer::grow()).add(Button::secondary("Cancel")).add(Button::new("Save")))
    .show(ui);
```

## The pieces

See `reference/components.md` (made from the code; every piece with a one-line example).
Layout and its rules: `reference/layout.md`.

## Rules

- **Spacing** only from the scale: `Space::S4, S8, S12, S16, S24, S32`. Gaps and padding take nothing else.
- **Text** only from the scale: `TextStyle::Title, Heading, Body, Label, Caption`.
- **One primary button** per view (`Button::new`); the rest `secondary` or `quiet`. `danger` only for what cannot be undone.
- **Segmented**: `Raised` is the quiet default; `Block` only for the one main choice of a screen, never beside a primary button.
- **Icons** come from the kit, never drawn by hand or taken from another set: find one with `benthic::icon::search("what it is for")` (its words: "delete" finds `trash`) or in `reference/icons.md` (all 1013, by world). Off, new, or in a frame is a variant of the same icon (`Icon::new("bell").variant(Variant::Slashed)`), never a second drawing.
- **Names**: every control has one (a visible label, or `IconButton::new(icon, label)`, or `.name(..)`).
- **The look** comes from one place: a project made by `benthic init` has `src/theme.rs` with the preset the site's builder made (`benthic::Preset::from_code("blue-night-soft-soft-snappy")`): install its `theme` (`benthic::install(ctx, theme::preset().theme)`) and give its `segmented`, `table` and `toolbar` looks to those pieces. Never set colours or corners by hand.
- **Right to left is automatic**: `Theme::direction(Direction::Auto | Ltr | Rtl)`. Never place things by hand from the left; use `Row`/`Column`, and "start"/"end" follow the language.
- **Colour** from the theme (`benthic::look(ui).tokens`), never hard-coded; it must work in all 12 schemes, 3 finishes, night and day.
- **Waiting and outcomes**: while content loads, show its shape with `Skeleton` (not a wheel in the middle of the page); after an action, `mark(ctx, response.id, Outcome::Good | Bad)` on its button and say it in words too (a field's `.note(..)` or a toast). The button's name does not change.
- **Menus, select, dialogs** (`benthic::overlay`): a menu for actions (`dropdown(&button, Menu::new()…)`, `context_menu` for a right click); `Select` for one value of a few; a `Dialog` only for a question that must be answered, the safe answer as `cancel`, `danger(true)` when the other cannot be undone. Open one from code with `overlay::open(ctx, menu_id(&response))` or `open_from(ctx, id, opener)`. To check a screen's floating things, open them in the screen you pass to `benthic-check`: a modal one (dialog, sheet, palette) must hold the focus (`dialog_focus`).
- **An app's frame** (`benthic::navigation`): a `Sidebar` (Plain) beside the work, `Toolbar`s across its top (Plain by default, part of the page; `.look(ToolbarLook::Floating)` to float them over the work): the bar of the page with `Breadcrumbs`, a bar of `ToolButton`s; `Tabs` switch between views of one thing, the sidebar moves between things; a `Tree` for nested things. All of them start from the reading side on their own: never place them from the left by hand.
- **Moving between pages** (`benthic::motion`): change what a page shows through `Pages::new(&place).order(..).show(ui, |ui, place| ..)` (Shared axis: the old page out and the new one in along the reading line, forward toward the reading end), and a tab's content through `Tabs` (it slides the way the tab moved). Never swap a page's content by hand with an `if`: it jumps, and in Hebrew it must go the other way. Where there is a way back (a page opened from a list), use `Pages::with_history(&mut place)`: going to the page before is a move back, and two fingers on the trackpad swipe back and forward (inner scroll areas still scroll first). A list the user puts in order is a `Reorder` (`benthic::layout`): rows dragged by their grip, Alt and the arrows from the keyboard; give it `.announce(..)` and `.grip_label(..)` in the app's language. An icon button with two states (play and pause, mute, show and hide) is one `IconButton` with `.morph(to, to_label, on)` (`.to_variant(Variant::Slashed)` for the same icon switched off): its icon bends into the other. Never swap two icon buttons with an `if`; `MorphIcon::new(from, to, t)` draws a moment of the change where the app moves it itself.
- **People and empty places** (`benthic::people`, `benthic::feedback`): a person is an `Avatar` (`Avatar::of_name(name)` so a name keeps its initials and colour; `.here(true)` for who is here now; `Avatar::blob_of(name)` for a blob character where an app wants faces, not initials; `AvatarGroup` for several), never a hand-drawn circle with letters. A list or page with nothing in it shows an `EmptyState`: an icon, what would be here, one line, and the one thing to do, in the app's words.
- **Properties** (`benthic::navigation`, `benthic::widgets`, `benthic::text`): the properties of what is chosen go in an `Inspector` beside the work (a head with its icon and name, sections that fold), never a hand-made column; a colour from a palette is `Swatches` (the app's names for each colour), a colour typed is a `HexField`.
- **Data** (`benthic::data`): rows of data are a `Table` (Lines; `TableLook::Hollow` for a short list inside a card or panel), never rows of labels: the app defines the columns (`Column::text`, `number`, `badge`, `action`; `.grow()` for the one that takes the rest), fills the cells, and keeps what is chosen (`.chosen(&mut chosen)`, as the app's items) and how it is sorted (`.sorted(&mut sorted)`; the app sorts its own items by it and gives the table their order with `.order(&order)`, reading `cell.item` in the cells). `opened_row` is a row opened by Enter or a double click. A long list gets `.max_height(..)`: only the rows that show are drawn. Numbers over time are a `BarChart` (a few values side by side: days, months) or a `LineChart` (one or more series over many steps), never bars or lines drawn by hand; a figure that matters on its own is a `Stat` tile (`.moved("+8%", Tone::Good)`, `.trend(&last_days)`). Give them the app's words: `.labels(..)` for what each bar or step is, `.title(..)`, the series' names, and `.format(..)` for how a value is written (thousands, units) — the kit writes no words of its own. A tile beside a chart takes the chart's colour with `.colour(n)`; an app's own marks take `series_colour(&look, n)`.
- **A node graph** (`benthic::graph`): where the user joins things (a sound to a beat to a colour), a `Graph` of `Node`s (Band) with `Port`s of a kind (`Port::new("Tempo", "number")`; an empty kind takes any; `.many()` for an input of many wires). The app keeps the nodes and wires and makes every `Change` the graph asks for (`Moved`, `Connect`, `Disconnect`, `Delete`), so its own undo sees them and it can refuse a join (a loop); keep the view and what is chosen with `.view(&mut view)` and `.chosen(&mut chosen)` to restore them. Name it with `.name(..)` in the app's language. Nodes are drawn and gone through with Tab in the app's order: put the chosen last to draw them on top. Never draw nodes or wires by hand.
- **Glass and materials** (`benthic::glass`): glass is a finish of floating surfaces: `Theme::floating_finish(Finish::Glass)` puts every toolbar (Floating), menu, dialog, toast, popover, sheet and the palette in glass at once; never draw glass by hand. Call `benthic::glass::install(&cc.egui_ctx, cc.wgpu_render_state.as_ref().unwrap())` once in the app's creation, before the first frame (`install_msaa(.., n)` when the window has `multisampling: n`); without it a tinted card stands in. Glass sees what is beneath it, words and pictures loaded through egui included; a texture the app made with wgpu itself needs `glass::share`. A page under glass looks best on a `Material` (`Material::of_theme(ctx).paint(ui, rect)`). A bottom bar of a few places is a `TabBar`; a magnifier the user drags is a `Lens`. Things opened from a control grow out of it in glass by themselves (Morph).
- **Input** (`benthic::text`): a `SearchField` filters what is on the screen; the `CommandPalette` (`benthic::overlay`, Cmd+K) runs commands. Every app with more than ten actions has a `CommandPalette`. A `NumberField` for a value with a unit (`.stepper(true)` when it is counted, not measured). Dates and times through `DatePicker`/`TimeField` with a `Calendar` (`Calendar::hebrew()`, or the app's own words); the kit has no words of its own.
- **Picked pieces** (phase 2d): a `Popover` for a few controls beside what opened them; a `Sheet` for a longer set that belongs to the page (filters, settings of one thing); a `MenuBar` only in a desktop app with many commands; a `Combobox` instead of a `Select` past about ten choices; a `TagField` for a short free list; a `RangeSlider` for a from–to value; a `ShortcutField` to let people set their own keys; a `FileDrop` where files come in. Every word they show comes from the app.
- **Window** (`benthic::window`): a desktop app's window is `window::unified(viewport)` with its page bar (and sidebar) `.title_bar(true)`, and `window::resize_edges(ctx)` and `window::place_lights(ctx, frame, 52.0)` once a frame (the Mac's own buttons then stand on the page bar's middle line, from the sidebar's start line). The kit leaves the Mac its own buttons at the left in any language; elsewhere the page bar holds minimize, maximize and close at its far edge (`Captions`), mirrored in Hebrew. Put the page bar across to the far edge so they have a place.
- **Plain egui** goes inside a container through `Egui::new(|ui| ..)`; Benthic pieces go into plain egui with `ui.add(..)` or `Row::..show(ui)`.

## Check what you built

`reference/check.md`. In short:

```rust
let report = benthic_check::check(Default::default(), |ui| my_screen(ui)).unwrap();
assert!(report.is_clean(), "{}", report.json());
report.write(std::path::Path::new("target/check"))?; // ltr.png, rtl.png, report.json
```

Read the JSON: each finding has a `kind` (contrast, hit_area, spacing, cut_text, overlap, no_name, dialog_focus, unknown), the `direction` it was seen in, a `rect` and a `message`. Fix every one; look at the pictures.

## See and drive a running app

`reference/inspection.md`: egui_inspection lets an agent read the widget tree, click, type and take screenshots of a running app; Benthic's names make that tree readable.

## The gallery

`cargo run -p benthic-gallery --release` shows every piece in every theme, from the left and the right.
