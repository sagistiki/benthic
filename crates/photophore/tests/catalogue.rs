//! The catalogue: every public piece is in it, and the skill's list is made from it.

use photophore::catalogue::{catalogue, components_markdown};

/// What the modules export that is not a piece of its own: parts, settings, helpers.
const NOT_PIECES: [&str; 116] = [
    // layout
    "Justify",
    "Align",
    "Item",
    "Piece",
    "Space",
    // text
    "VisualLine",
    "joins_before",
    "mirrored",
    "steers",
    "visual_map",
    "Edit",
    "Pin",
    "Stop",
    "Stops",
    "beside",
    "nearest",
    "stops",
    "wrap",
    "Calendar",
    "Date",
    "days_in_month",
    "DrawRun",
    "SetLine",
    "draw_runs",
    "paint_text",
    "set_line",
    "TextStyle",
    "install_fonts",
    "HexResponse",
    "hex_of",
    "parse_hex",
    // icon
    "Group",
    "IconDef",
    "Kind",
    "Part",
    "solid_stroke",
    "rasterise",
    "textures_kept",
    "morph_parts",
    "morph_mask",
    "Cell",
    "Column",
    "ColumnKind",
    "Order",
    "TableLook",
    "TableResponse",
    "series_colour",
    "initials_of",
    "seed_of",
    "blob_rgba",
    "blob_svg",
    // glass
    "GlassLook",
    "pane",
    "pane_ex",
    "Grain",
    "TAB_BAR_HEIGHT",
    "marker_of",
    // graph
    "Change",
    "Chosen",
    "End",
    "GraphResponse",
    "Node",
    "NodeId",
    "Port",
    "View",
    "Wire",
    // widgets
    "ChipResponse",
    "Tone",
    "tone_colours",
    "ButtonRole",
    "ControlSize",
    "State",
    "control",
    "focus_ring",
    "hollow",
    "ring_colour",
    "Segment",
    "SegmentedLook",
    "SegmentedSize",
    "ToggleSize",
    "paint_tooltip",
    // feedback
    "Outcome",
    "MARK_SECONDS",
    "paint_loader",
    "ProgressKind",
    "sheen",
    "Toast",
    "ToastKind",
    // overlay
    "Command",
    "Answer",
    "MenuItem",
    "context_menu",
    "dropdown",
    "menu_id",
    "popover_id",
    "Dropped",
    "Side",
    "place",
    // navigation
    "InspectorResponse",
    "ToolSeparator",
    "ToolbarLook",
    "StepperLook",
    "TreeNode",
    "TreeState",
    // window
    "drag_area",
    "lights_room",
    "resize_edges",
    "place_lights",
    // motion
    "Motion",
    "Spring",
    "Character",
    "springs_kept",
    "spring",
    "spring_from",
    "Going",
    "PagesLook",
];

/// Every name a module exports with `pub use`, read from its source.
fn exported(module: &str) -> Vec<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let folder = src.join(module).join("mod.rs");
    if !folder.exists() {
        // A module in one file: its own `pub` items.
        let source = std::fs::read_to_string(src.join(format!("{module}.rs"))).unwrap();
        let mut names = used_names(&source);
        names.extend(
            source
                .lines()
                .filter_map(|l| {
                    ["pub fn ", "pub struct ", "pub enum "]
                        .iter()
                        .find_map(|k| l.strip_prefix(k))
                })
                .map(|rest| {
                    rest.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or("")
                        .to_owned()
                }),
        );
        return names;
    }
    used_names(&std::fs::read_to_string(&folder).unwrap())
}

/// The names a source brings out with `pub use`.
fn used_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for statement in source.split(';') {
        let Some(at) = statement.find("pub use ") else {
            continue;
        };
        let used = &statement[at + "pub use ".len()..];
        let list = match (used.find('{'), used.rfind('}')) {
            (Some(a), Some(b)) => &used[a + 1..b],
            _ => used.rsplit("::").next().unwrap_or(used),
        };
        for name in list.split(',') {
            let name = name.trim().rsplit(" as ").next().unwrap().trim();
            if !name.is_empty() {
                names.push(name.to_owned());
            }
        }
    }
    names
}

#[test]
fn every_component_is_in_the_catalogue() {
    let names: Vec<&str> = catalogue().iter().map(|e| e.name).collect();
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
        for name in exported(module) {
            assert!(
                names.contains(&name.as_str()) || NOT_PIECES.contains(&name.as_str()),
                "photophore::{module}::{name} is exported but not in the catalogue (or in NOT_PIECES)"
            );
        }
    }
    for e in catalogue() {
        assert!(
            exported(e.module).iter().any(|n| n == e.name),
            "{} is in the catalogue but not exported from {}",
            e.name,
            e.module
        );
        assert!(!e.what.is_empty() && !e.example.is_empty(), "{}", e.name);
    }
}

/// Every example in the catalogue, exactly as it is written there, built (never run) here.
#[allow(dead_code, unused_must_use, unused_variables, clippy::all)]
fn examples(ui: &mut egui::Ui, ctx: &egui::Context, response: egui::Response) {
    use photophore::feedback::*;
    use photophore::icon::*;
    use photophore::layout::*;
    use photophore::motion::*;
    use photophore::navigation::*;
    use photophore::overlay::*;
    use photophore::surface::Role;
    use photophore::text::*;
    use photophore::widgets::*;
    use photophore::window::*;
    #[derive(Clone, Copy, PartialEq)]
    enum View {
        List,
        Grid,
    }
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    enum Place {
        Home,
        Shows,
    }
    let place = Place::Shows;
    let mut cues = vec!["Opening", "Drop"];
    let team = vec![photophore::people::Avatar::of_name("Maya")];
    let shows = ["Friday night"];
    let mut chosen: Vec<usize> = Vec::new();
    let (mut on, mut checked, mut level, mut view) = (true, false, 0.5_f32, View::List);
    let mut name = String::new();
    #[derive(Clone, Copy, PartialEq)]
    enum Gradient {
        Mesh,
        Linear,
    }
    let mut gradient = Gradient::Mesh;
    let id = egui::Id::unique("example-dialog");
    let rect = egui::Rect::ZERO;
    let mut query = String::new();
    let mut x = 0.0_f64;
    let mut date = Date::new(2027, 6, 17).unwrap();
    let (mut hour, mut minute) = (22_u8, 30_u8);
    let (mut tree, roots) = (TreeState::default(), Vec::<TreeNode>::new());
    let (bell_centre, unread) = (egui::Pos2::ZERO, 3_u32);
    let piece = || Text::new("a");
    {
        let (a, b) = (piece(), piece());
        Row::new()
            .gap(Space::S12)
            .add(a)
            .add(Spacer::grow())
            .add(b)
            .show(ui);
    }
    {
        let (a, b) = (piece(), piece());
        Column::new()
            .gap(Space::S16)
            .padding(Space::S24)
            .add(a)
            .add(b)
            .show(ui);
    }
    {
        let (back, front) = (piece(), piece());
        Stack::new()
            .align(Align::Center, Align::Center)
            .add(back)
            .add(front);
    }
    {
        Spacer::grow();
    }
    {
        Egui::new(|ui| {
            ui.label("plain");
        });
    }
    {
        Text::new("Hello").style(TextStyle::Heading);
    }
    {
        TextField::singleline(&mut name)
            .label("Name")
            .hint_text("Your name");
    }
    {
        Icon::new("heart").size(20.0).solid(true);
    }
    {
        let t = 0.5;
        MorphIcon::new("play", "pause", t).size(20.0);
    }
    {
        let content = piece();
        Surface::new(Role::Raised).padding(Space::S16).add(content);
    }
    {
        Button::new("Save").icon("check");
    }
    {
        IconButton::new("settings", "Settings");
    }
    {
        Toggle::new(&mut on).label("Wi-Fi");
    }
    {
        Checkbox::new(&mut checked).label("Remember me");
    }
    {
        Radio::new(&mut view, View::Grid, "Grid");
    }
    {
        Slider::new(&mut level, 0.0..=1.0).step(0.1).label("Level");
    }
    {
        Segmented::new(&mut view)
            .item(View::List, "List")
            .item(View::Grid, "Grid");
    }
    {
        let palette = [egui::Color32::BLUE, egui::Color32::RED];
        let mut chosen_colour = 0;
        ui.add(Swatches::new(&mut chosen_colour, &palette).names(&["Blue", "Violet"]));
    }
    {
        let mut colour = egui::Color32::BLUE;
        HexField::new(&mut colour)
            .label("Colour")
            .eyedropper("Pick from the screen")
            .show(ui);
    }
    {
        Inspector::new("light")
            .head("spotlight", "Front wash", "Light")
            .section("Position", |ui| {
                ui.add(NumberField::new(&mut x).label("X"));
            })
            .show(ui);
    }
    {
        Badge::new("Live").tone(Tone::Accent);
    }
    {
        if Chip::new("Techno").removable(true).show(ui).removed {}
    }
    {
        count_on(ui, bell_centre, 24.0, unread);
    }
    {
        Divider::new().inset(Space::S16);
    }
    {
        tooltip(&response, "Duplicate the show", Some("D"));
    }
    {
        Progress::fill(0.62).label("Uploading").detail("62%");
    }
    {
        Loader::new().size(20.0);
    }
    {
        Skeleton::text(3);
    }
    {
        if EmptyState::new("layers", "No shows yet")
            .detail("A show holds your cues.")
            .action("New show", "plus")
            .show(ui)
        {}
    }
    {
        photophore::people::Avatar::of_name("Maya Cohen")
            .size(40.0)
            .here(true);
    }
    {
        photophore::people::AvatarGroup::new(&team).most(4);
    }
    {
        use photophore::data::{Column, Table};
        Table::new("shows", shows.len())
            .column(Column::text("Show").grow())
            .chosen(&mut chosen)
            .show(ui, |cell| cell.text(shows[cell.row]));
    }
    {
        let nodes = [photophore::graph::Node::new(1, "Beat")
            .icon("pulse")
            .output(photophore::graph::Port::new("Tempo", "number"))];
        let wires: Vec<photophore::graph::Wire> = Vec::new();
        let (mut graph_view, mut graph_chosen) = (
            photophore::graph::View::default(),
            photophore::graph::Chosen::default(),
        );
        let out = photophore::graph::Graph::new("patch")
            .view(&mut graph_view)
            .chosen(&mut graph_chosen)
            .show(ui, &nodes, &wires);
    }
    {
        use photophore::data::{BarChart, LineChart, Stat};
        let (plays, days) = ([3.0_f32, 5.0], ["Mo", "Tu"]);
        let (shows, lights, last_week) = ([1.0_f32, 2.0], [2.0_f32, 1.0], [1.0_f32, 3.0]);
        ui.add(
            BarChart::new(&plays)
                .labels(&days)
                .title("Plays this week")
                .format(|v| format!("{v:.0}")),
        );
        ui.add(
            LineChart::new()
                .title("This month")
                .series("Shows", &shows)
                .series("Lights", &lights),
        );
        ui.add(
            Stat::new("Plays", "12,480")
                .moved("+8%", Tone::Good)
                .trend(&last_week),
        );
    }
    {
        use photophore::glass::{Lens, Material, TabBar};
        let mut tab = 0_usize;
        let mut at = egui::pos2(100.0, 100.0);
        Material::of_theme(ctx).paint(ui, ui.max_rect());
        TabBar::new("places", &mut tab)
            .tab("image", "Albums")
            .tab("map", "Places")
            .show(ui);
        Lens::new(&mut at).name("Magnifier").show(ui);
    }
    {
        dropdown(
            &response,
            Menu::new().item(MenuItem::new("Rename").icon("edit")),
        );
    }
    {
        Select::new(&mut gradient)
            .option(Gradient::Mesh, "Mesh")
            .option(Gradient::Linear, "Linear");
    }
    {
        Dialog::new(id)
            .icon("trash")
            .title("Delete this show?")
            .danger(true)
            .confirm("Delete")
            .cancel("Cancel")
            .show(ctx);
    }
    {
        mark(ctx, response.id, Outcome::Good);
    }
    {
        Sidebar::new(&mut view)
            .section("Library")
            .row(View::List, "list", "List")
            .show(ui);
    }
    {
        Toolbar::new()
            .add(ToolButton::new("cursor", "Select").chosen(true))
            .show(ui, rect);
    }
    {
        ToolButton::new("cursor", "Select").chosen(true);
    }
    {
        Tabs::new(&mut view)
            .tab(View::List, "List")
            .tab(View::Grid, "Grid")
            .show(ui, |ui, view| {});
    }
    {
        Pages::new(&place)
            .order(|p| *p as i64)
            .show(ui, |ui, place| {});
    }
    {
        Reorder::new(&mut cues).show(ui, |ui, cue| {});
    }
    {
        Breadcrumbs::new(&["Shows", "Friday night"]).show(ui);
    }
    {
        Tree::new(&mut tree, &roots);
    }
    {
        SearchField::new(&mut query).hint("Search");
    }
    {
        NumberField::new(&mut x).label("X").range(0.0..=100.0);
    }
    {
        DatePicker::new(&mut date).calendar(Calendar::hebrew());
    }
    {
        TimeField::new(&mut hour, &mut minute);
    }
    {
        CommandPalette::new(id)
            .command(Command::new("save", "Save show"))
            .show(ctx);
    }
    {
        Toasts::push(ctx, Toast::good("Show saved"));
        Toasts::show(ctx);
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Font {
        Inter,
    }
    let mut font = Font::Inter;
    let (mut from, mut to) = (40.0_f32, 120.0_f32);
    let mut genres = vec![String::from("Techno")];
    let mut play: Option<egui::KeyboardShortcut> = None;
    let (file, edit) = (Menu::new(), Menu::new());
    {
        Popover::new().label("Share link").show(&response, |ui| {
            ui.add(Toggle::new(&mut on));
        });
    }
    {
        Sheet::new(id)
            .title("Filters")
            .confirm("Apply")
            .show(ctx, |ui| {
                ui.add(Toggle::new(&mut on));
            });
    }
    {
        Combobox::new(&mut font)
            .option(Font::Inter, "Inter")
            .label("Font");
    }
    {
        MenuBar::new()
            .menu("File", file)
            .menu("Edit", edit)
            .show(ui);
    }
    {
        RangeSlider::new(&mut from, &mut to, 0.0..=200.0).label("Price");
    }
    {
        TagField::new(&mut genres).label("Genres");
    }
    {
        ShortcutField::new(&mut play)
            .label("Play and pause")
            .listening("Press keys…");
    }
    {
        FileDrop::new("Drop files here", "Drop to add")
            .choose("or choose files")
            .show(ui);
    }
    let bar = egui::Rect::ZERO;
    {
        let viewport = unified(egui::ViewportBuilder::default());
    }
    {
        Captions::new().show(ui, bar);
    }
}

#[test]
fn every_example_is_built() {
    // (Compared without spaces and trailing commas, so rustfmt may lay the built ones out as it likes.)
    let bare = |s: &str| {
        s.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .replace(",)", ")")
    };
    let here = bare(include_str!("catalogue.rs"));
    let body =
        &here[here.find("fnexamples(").unwrap()..here.find("fnevery_example_is_built").unwrap()];
    for e in catalogue() {
        assert!(
            body.contains(&bare(e.example)),
            "the example of {} is not built in tests/catalogue.rs: {}",
            e.name,
            e.example
        );
    }
}

#[test]
fn the_skill_lists_what_the_code_has() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/photophore/reference/components.md");
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        on_disk,
        components_markdown(),
        "run: cargo test -p photophore --test catalogue -- --ignored write_the_list"
    );
}

#[test]
#[ignore = "writes the skill's list of components"]
fn write_the_list() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/photophore/reference/components.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, components_markdown()).unwrap();
}
