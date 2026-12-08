//! Every piece of the kit, what it is for, and how it is added: the skill's list of
//! components is made from this, and a test keeps the two the same.

/// One piece of the kit.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// Its type or function name.
    pub name: &'static str,
    /// Where it lives.
    pub module: &'static str,
    /// What it is for, in one line.
    pub what: &'static str,
    /// How it is added, in one line.
    pub example: &'static str,
}

const fn e(
    name: &'static str,
    module: &'static str,
    what: &'static str,
    example: &'static str,
) -> Entry {
    Entry {
        name,
        module,
        what,
        example,
    }
}

static CATALOGUE: [Entry; 67] = [
    e(
        "Row",
        "layout",
        "Children side by side, from the side the interface starts from; `wrapping()` flows onto new rows; `stack_below(w)` becomes a column when narrower",
        "Row::new().gap(Space::S12).add(a).add(Spacer::grow()).add(b).show(ui)",
    ),
    e(
        "Column",
        "layout",
        "Children one under the other",
        "Column::new().gap(Space::S16).padding(Space::S24).add(a).add(b).show(ui)",
    ),
    e(
        "Stack",
        "layout",
        "Children one over the other, aligned",
        "Stack::new().align(Align::Center, Align::Center).add(back).add(front)",
    ),
    e(
        "Reorder",
        "layout",
        "Rows the user drags into a new order by their grip (Lift); Alt and the arrows move the focused one, and screen readers hear where it went",
        "Reorder::new(&mut cues).show(ui, |ui, cue| {})",
    ),
    e(
        "Spacer",
        "layout",
        "Room that grows; `Spacer::fixed(Space::S8)` for a fixed space from the scale",
        "Spacer::grow()",
    ),
    e(
        "Egui",
        "layout",
        "Any plain egui widget inside a Photophore container",
        "Egui::new(|ui| { ui.label(\"plain\"); })",
    ),
    e(
        "Text",
        "text",
        "Words in the text scale, Hebrew and mixed lines in reading order",
        "Text::new(\"Hello\").style(TextStyle::Heading)",
    ),
    e(
        "TextField",
        "text",
        "A text field (the Well) that reads from the right where the text does; `.note(Outcome::Bad, \"Too short\")` puts a red edge and a note under it",
        "TextField::singleline(&mut name).label(\"Name\").hint_text(\"Your name\")",
    ),
    e(
        "Icon",
        "icon",
        "One of the 1013 icons in 22 worlds, fine or solid, plain or slashed, badged, in a circle or square; `icon::search(\"delete\")` finds one by what it is for",
        "Icon::new(\"heart\").size(20.0).solid(true)",
    ),
    e(
        "MorphIcon",
        "icon",
        "One icon bending into another as a state changes (Morph): at 0 the first, at 1 the second; eight pairs drawn by hand, any two by the general rule",
        "MorphIcon::new(\"play\", \"pause\", t).size(20.0)",
    ),
    e(
        "Surface",
        "widgets",
        "A raised card (or another role) holding one piece",
        "Surface::new(Role::Raised).padding(Space::S16).add(content)",
    ),
    e(
        "Button",
        "widgets",
        "A button: Primary (one per view), `Button::secondary`, Quiet, Danger; icon, busy, four sizes",
        "Button::new(\"Save\").icon(\"check\")",
    ),
    e(
        "IconButton",
        "widgets",
        "A button with an icon alone; its label is read, not shown; with two states (`.morph`) its icon bends into the other's",
        "IconButton::new(\"settings\", \"Settings\")",
    ),
    e(
        "Toggle",
        "widgets",
        "A switch (Inset) for something on or off now",
        "Toggle::new(&mut on).label(\"Wi-Fi\")",
    ),
    e(
        "Checkbox",
        "widgets",
        "A checkbox (Inset), mixed when some are checked",
        "Checkbox::new(&mut checked).label(\"Remember me\")",
    ),
    e(
        "Radio",
        "widgets",
        "One choice of a few, shown all at once",
        "Radio::new(&mut view, View::Grid, \"Grid\")",
    ),
    e(
        "Slider",
        "widgets",
        "A value in a range (Bar): steps, ticks, upright as a fader",
        "Slider::new(&mut level, 0.0..=1.0).step(0.1).label(\"Level\")",
    ),
    e(
        "Segmented",
        "widgets",
        "One of a few side by side, or tabs: Raised (quiet default), Block (the main choice of a screen)",
        "Segmented::new(&mut view).item(View::List, \"List\").item(View::Grid, \"Grid\")",
    ),
    e(
        "Swatches",
        "widgets",
        "A palette as discs spread over the width, the chosen one in a ring of the accent; a radio group",
        "ui.add(Swatches::new(&mut chosen_colour, &palette).names(&[\"Blue\", \"Violet\"]))",
    ),
    e(
        "Badge",
        "widgets",
        "A short word or number in a solid pill: status",
        "Badge::new(\"Live\").tone(Tone::Accent)",
    ),
    e(
        "Chip",
        "widgets",
        "A tag that can be removed",
        "if Chip::new(\"Techno\").removable(true).show(ui).removed { }",
    ),
    e(
        "count_on",
        "widgets",
        "A red count on an icon's corner",
        "count_on(ui, bell_centre, 24.0, unread)",
    ),
    e(
        "Divider",
        "widgets",
        "A hairline between things",
        "Divider::new().inset(Space::S16)",
    ),
    e(
        "tooltip",
        "widgets",
        "A short explanation (Ink) under something hovered or focused",
        "tooltip(&response, \"Duplicate the show\", Some(\"D\"))",
    ),
    e(
        "Progress",
        "feedback",
        "Six bars: fill, tall, sweep (no known end), shimmer (still working), steps, ring",
        "Progress::fill(0.62).label(\"Uploading\").detail(\"62%\")",
    ),
    e(
        "Loader",
        "feedback",
        "The loading wheel: four bars in a wave",
        "Loader::new().size(20.0)",
    ),
    e(
        "Skeleton",
        "feedback",
        "A place that waits for its content (Wash): text lines, a circle, a block, in a soft grey crossed by one slow band",
        "Skeleton::text(3)",
    ),
    e(
        "EmptyState",
        "feedback",
        "What would be here, and the one thing to do about it, on a raised card: a tinted tile with an icon, a title, one line, a primary button",
        "if EmptyState::new(\"layers\", \"No shows yet\").detail(\"A show holds your cues.\").action(\"New show\", \"plus\").show(ui) { }",
    ),
    e(
        "Table",
        "data",
        "Rows of data (Lines; Hollow for a short list in a card): columns the app defines, cells it fills, a header that sorts, rows chosen by click and keyboard, only the rows that show drawn",
        "Table::new(\"shows\", shows.len()).column(Column::text(\"Show\").grow()).chosen(&mut chosen).show(ui, |cell| cell.text(shows[cell.row]))",
    ),
    e(
        "BarChart",
        "data",
        "Bars (Solid): full colour with the kit's corner on fine grid lines, on the kit's card; the bar under the pointer at full strength and the rest lighter, its value in an ink tooltip; each bar read aloud; from the right in Hebrew",
        "ui.add(BarChart::new(&plays).labels(&days).title(\"Plays this week\").format(|v| format!(\"{v:.0}\")))",
    ),
    e(
        "LineChart",
        "data",
        "Lines (Soft): a soft fill under each line, a dot at the first line's last point, a legend; the nearest point's value under the pointer; each point read aloud; from the right in Hebrew",
        "ui.add(LineChart::new().title(\"This month\").series(\"Shows\", &shows).series(\"Lights\", &lights))",
    ),
    e(
        "Stat",
        "data",
        "A number tile: what it is, the figure, how it moved as a solid badge, the last days as a small line",
        "ui.add(Stat::new(\"Plays\", \"12,480\").moved(\"+8%\", Tone::Good).trend(&last_week))",
    ),
    e(
        "Graph",
        "graph",
        "A node graph (Band): nodes the app describes, as raised cards with their title on a band of their kind's colour and a row for each port; wires between ports of one kind; a canvas that pans and pinches. The graph asks for changes (moved, connect, disconnect, delete) and the app makes them",
        "let out = photophore::graph::Graph::new(\"patch\").view(&mut graph_view).chosen(&mut graph_chosen).show(ui, &nodes, &wires);",
    ),
    e(
        "Material",
        "glass",
        "A living background: the Mesh gradient of the colour set with a fine grain, drifting slowly (on the GPU with glass installed, on the CPU without)",
        "Material::of_theme(ctx).paint(ui, ui.max_rect())",
    ),
    e(
        "TabBar",
        "glass",
        "A floating bar of icon-and-name tabs in glass, its marker clear glass that stretches toward where it goes (Liquid); arrows move between tabs",
        "TabBar::new(\"places\", &mut tab).tab(\"image\", \"Albums\").tab(\"map\", \"Places\").show(ui)",
    ),
    e(
        "Lens",
        "glass",
        "A disc of clear glass the user drags over what is beneath it (Clear); arrows move it, Shift ten",
        "Lens::new(&mut at).name(\"Magnifier\").show(ui)",
    ),
    e(
        "Avatar",
        "people",
        "A person as a disc (Disc): initials on a tint of their colour, from a name always the same; a green dot for who is here; or a blob character",
        "Avatar::of_name(\"Maya Cohen\").size(40.0).here(true)",
    ),
    e(
        "AvatarGroup",
        "people",
        "People one over the other from the reading start, and how many more",
        "AvatarGroup::new(&team).most(4)",
    ),
    e(
        "mark",
        "feedback",
        "Tells a button how what it started went (Mark): its label becomes a check, or a cross on red, for 1.2 s",
        "mark(ctx, response.id, Outcome::Good)",
    ),
    e(
        "Toasts",
        "feedback",
        "Messages that come and go (Card): info, good, care, bad; an action; a job line",
        "Toasts::push(ctx, Toast::good(\"Show saved\")); Toasts::show(ctx);",
    ),
    e(
        "Menu",
        "overlay",
        "A menu (Wash) under a button (`dropdown`) or at a right click (`context_menu`): icons, shortcuts, checks, submenus, red rows; keyboard and pointer",
        "dropdown(&response, Menu::new().item(MenuItem::new(\"Rename\").icon(\"edit\")))",
    ),
    e(
        "Select",
        "overlay",
        "One value of a few: a Well that opens a list as wide as itself, a check beside the chosen",
        "Select::new(&mut gradient).option(Gradient::Mesh, \"Mesh\").option(Gradient::Linear, \"Linear\")",
    ),
    e(
        "Dialog",
        "overlay",
        "A question that must be answered (Leading), over a dimmed page; open it with `overlay::open_from(ctx, id, button.id)`",
        "Dialog::new(id).icon(\"trash\").title(\"Delete this show?\").danger(true).confirm(\"Delete\").cancel(\"Cancel\").show(ctx)",
    ),
    e(
        "Sidebar",
        "navigation",
        "An app's sidebar (Plain): the app's mark, sections, rows with icons and counts, the chosen row raised; folds to a rail",
        "Sidebar::new(&mut view).section(\"Library\").row(View::List, \"list\", \"List\").show(ui)",
    ),
    e(
        "Inspector",
        "navigation",
        "The properties of what is chosen, in a column beside the work (Plain): a head with its icon and name, sections that fold, a line toward the work",
        "Inspector::new(\"light\").head(\"spotlight\", \"Front wash\", \"Light\").section(\"Position\", |ui| { ui.add(NumberField::new(&mut x).label(\"X\")); }).show(ui)",
    ),
    e(
        "Toolbar",
        "navigation",
        "A bar across the top of the work (Plain, part of the page; Floating as the option): the bar of the page or a bar of tools; pieces from the reading side",
        "Toolbar::new().add(ToolButton::new(\"cursor\", \"Select\").chosen(true)).show(ui, rect)",
    ),
    e(
        "ToolButton",
        "navigation",
        "A tool as an icon; the one in use tinted with the accent; its label is its tooltip",
        "ToolButton::new(\"cursor\", \"Select\").chosen(true)",
    ),
    e(
        "Tabs",
        "navigation",
        "Tabs (Segmented, Raised) over the content of the chosen one, which slides the way the tab moved; arrows move between them",
        "Tabs::new(&mut view).tab(View::List, \"List\").tab(View::Grid, \"Grid\").show(ui, |ui, view| {})",
    ),
    e(
        "Pages",
        "motion",
        "What a page shows, moving along when it changes: the old page out, the new one in (Shared axis; Slide as the option); with a history (`Pages::with_history`), two fingers on the trackpad swipe back and forward (Follow)",
        "Pages::new(&place).order(|p| *p as i64).show(ui, |ui, place| {})",
    ),
    e(
        "Breadcrumbs",
        "navigation",
        "Where you are, each earlier step a way back; the middle folds into a menu when they do not fit",
        "Breadcrumbs::new(&[\"Shows\", \"Friday night\"]).show(ui)",
    ),
    e(
        "Tree",
        "navigation",
        "Folders that open, indented from the reading side; the chosen row raised; the keyboard walks it",
        "Tree::new(&mut tree, &roots)",
    ),
    e(
        "SearchField",
        "text",
        "A search field (the sidebar's small Well): a search mark, a clear mark, Escape clears",
        "SearchField::new(&mut query).hint(\"Search\")",
    ),
    e(
        "NumberField",
        "text",
        "A number in a small Well (a letter before it), or with `.stepper(true)` up and down chevrons at its far end (`StepperLook::Ends`: minus and plus at its ends); arrows, typing, a drag",
        "NumberField::new(&mut x).label(\"X\").range(0.0..=100.0)",
    ),
    e(
        "DatePicker",
        "text",
        "A day (or a range) chosen in a month under its field (Block); the words from a `Calendar`",
        "DatePicker::new(&mut date).calendar(Calendar::hebrew())",
    ),
    e(
        "TimeField",
        "text",
        "A time: two small Wells, and AM/PM where the calendar counts 12 hours",
        "TimeField::new(&mut hour, &mut minute)",
    ),
    e(
        "CommandPalette",
        "overlay",
        "Commands found by typing (Bare), on Cmd+K, over a dimmed page; groups, shortcuts, key hints",
        "CommandPalette::new(id).command(Command::new(\"save\", \"Save show\")).show(ctx)",
    ),
    e(
        "Popover",
        "overlay",
        "A few controls on a raised card beside what opened it, with a small point toward it (Card with a point)",
        "Popover::new().label(\"Share link\").show(&response, |ui| { ui.add(Toggle::new(&mut on)); })",
    ),
    e(
        "Sheet",
        "overlay",
        "A longer set of controls on a card from the reading end, over the dimmed page (Inset); closes as a dialog",
        "Sheet::new(id).title(\"Filters\").confirm(\"Apply\").show(ctx, |ui| { ui.add(Toggle::new(&mut on)); })",
    ),
    e(
        "Combobox",
        "overlay",
        "One of many: a select whose open list has a search at its top (Search in the list)",
        "Combobox::new(&mut font).option(Font::Inter, \"Inter\").label(\"Font\")",
    ),
    e(
        "MenuBar",
        "navigation",
        "The menus' titles over a fine line (Plain); Left and Right cross the bar",
        "MenuBar::new().menu(\"File\", file).menu(\"Edit\", edit).show(ui)",
    ),
    e(
        "RangeSlider",
        "widgets",
        "Two values on the Bar, the fill between them; a held handle shows its value in Ink (Bar with values)",
        "RangeSlider::new(&mut from, &mut to, 0.0..=200.0).label(\"Price\")",
    ),
    e(
        "TagField",
        "text",
        "A short free list: Solid chips in a Well, the typing after them; Enter or a comma adds",
        "TagField::new(&mut genres).label(\"Genres\")",
    ),
    e(
        "HexField",
        "text",
        "A colour as its hex in a Well: a disc of the colour, the hex typed (a wrong one marked), an eyedropper button when the app has one",
        "HexField::new(&mut colour).label(\"Colour\").eyedropper(\"Pick from the screen\").show(ui)",
    ),
    e(
        "ShortcutField",
        "text",
        "Records a key combination, shown as raised keycaps in a Well (Keycaps)",
        "ShortcutField::new(&mut play).label(\"Play and pause\").listening(\"Press keys…\")",
    ),
    e(
        "FileDrop",
        "widgets",
        "A dashed zone for dropped files; a file over the window lights it (Dashed)",
        "FileDrop::new(\"Drop files here\", \"Drop to add\").choose(\"or choose files\").show(ui)",
    ),
    e(
        "unified",
        "window",
        "A desktop window with no title strip (Unified): the page's bar `.title_bar(true)` is the title bar; the Mac keeps its own buttons",
        "let viewport = unified(egui::ViewportBuilder::default());",
    ),
    e(
        "Captions",
        "window",
        "Minimize, maximize and close at a bar's far edge where the system's frame is off (not on a Mac); mirrored in a right-to-left app",
        "Captions::new().show(ui, bar)",
    ),
];

/// Every piece of the kit.
pub fn catalogue() -> &'static [Entry] {
    &CATALOGUE
}

/// The skill's list of components, made from the catalogue.
pub fn components_markdown() -> String {
    let mut out = String::from(
        "# Photophore components\n\nMade from `photophore::catalogue()`; do not edit by hand.\n",
    );
    for module in [
        "layout",
        "text",
        "icon",
        "widgets",
        "feedback",
        "people",
        "data",
        "graph",
        "glass",
        "overlay",
        "navigation",
        "window",
        "motion",
    ] {
        out.push_str(&format!("\n## `photophore::{module}`\n\n"));
        for entry in CATALOGUE.iter().filter(|e| e.module == module) {
            out.push_str(&format!(
                "- **`{}`**: {}.\n  `{}`\n",
                entry.name, entry.what, entry.example
            ));
        }
    }
    out
}
