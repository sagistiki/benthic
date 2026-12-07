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

static CATALOGUE: [Entry; 40] = [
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
        "One of the 256 icons, fine or solid, plain or slashed, badged, in a circle or square",
        "Icon::new(\"heart\").size(20.0).solid(true)",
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
        "A button with an icon alone; its label is read, not shown",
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
        "Tabs (Segmented, Raised) over the content of the chosen one; arrows move between them",
        "Tabs::new(&mut view).tab(View::List, \"List\").tab(View::Grid, \"Grid\").show(ui, |ui, view| {})",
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
        "overlay",
        "navigation",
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
