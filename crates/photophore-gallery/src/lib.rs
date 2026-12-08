//! The gallery: every part of Photophore in every theme.
//!
//! The controls on the bar are plain egui, in egui's own font: Photophore's own components
//! arrive in plans 1c and 1d and replace them then. The Text page shows Photophore's text.

use eframe::egui::{
    self, Align2, Color32, Id, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2,
};
use photophore::icon::Group;
use photophore::layout::{Align, Column, Egui, Item, Piece, Reorder, Row, Space, Spacer, Stack};
use photophore::motion::{Character, Pages, spring, spring_from};
use photophore::palette::{DAY_PAGE, Scheme, Strength, TONE_STEPS, contrast, own_step};
use photophore::shape::{Softness, outline};
use photophore::surface::{Role, floating, surface};
use photophore::text::{Text, TextField, TextStyle, paint_text, visual_map};
use photophore::theme::{Direction, Finish, Look, Mode, Theme};

/// The eight pages.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Page {
    #[default]
    Colour,
    Shape,
    Surface,
    Motion,
    Text,
    Layout,
    Components,
    Feedback,
    Overlays,
    Window,
    Input,
    People,
    Data,
    Graph,
}

/// The gallery's state: the theme being shown and the page.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Gallery {
    pub theme: Theme,
    pub page: Page,
}

impl Gallery {
    /// Installs `self.theme`, draws the bar and the page.
    pub fn ui(&mut self, ui: &mut Ui) {
        photophore::install(ui.ctx(), self.theme);
        let look = photophore::look(ui);
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, look.tokens.bg);
        *ui.visuals_mut() = if look.night > 0.5 {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        ui.visuals_mut().override_text_color = Some(look.tokens.text);
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(12.0);
            self.bar(ui);
        });
        // (The pages wrap onto a second line in a narrow window; each a target of 24.)
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 24.0;
            ui.add_space(12.0);
            for (page, name) in [
                (Page::Colour, "Colour"),
                (Page::Shape, "Shape"),
                (Page::Surface, "Surface"),
                (Page::Motion, "Motion"),
                (Page::Text, "Text"),
                (Page::Layout, "Layout"),
                (Page::Components, "Components"),
                (Page::Feedback, "Feedback"),
                (Page::Overlays, "Overlays"),
                (Page::Window, "Window"),
                (Page::Input, "Input"),
                (Page::People, "People"),
                (Page::Data, "Data"),
                (Page::Graph, "Graph"),
            ] {
                if ui.selectable_label(self.page == page, name).clicked() {
                    self.page = page;
                }
            }
        });
        ui.add_space(12.0);
        let area = Rect::from_min_max(
            pos2(full.left() + 24.0, ui.cursor().top()),
            full.max - vec2(24.0, 12.0),
        );
        let mut page = ui.new_child(egui::UiBuilder::new().max_rect(area));
        match self.page {
            Page::Colour => colour_page(&mut page, &look, &self.theme.scheme),
            Page::Shape => shape_page(&mut page, &look),
            Page::Surface => surface_page(&mut page, &look),
            Page::Motion => motion_page(&mut page, &look),
            Page::Text => text_page(&mut page, &look),
            Page::Layout => layout_page(&mut page, &look),
            Page::Components => components_page(&mut page, &look),
            Page::Feedback => feedback_page(&mut page, &look),
            Page::Overlays => overlays_page(&mut page, &look),
            Page::Window => window_page(&mut page, &look),
            Page::Input => input_page(&mut page, &look),
            Page::People => people_page(&mut page, &look),
            Page::Data => data_page(&mut page, &look),
            Page::Graph => graph_page(&mut page, &look),
        }
    }

    fn bar(&mut self, ui: &mut Ui) {
        let t = &mut self.theme;
        let scheme_name = Scheme::ALL
            .iter()
            .find(|(_, s)| *s == t.scheme)
            .map_or("Custom", |(n, _)| n);
        egui::ComboBox::new("scheme", "Scheme")
            .selected_text(scheme_name)
            .show_ui(ui, |ui| {
                for (name, scheme) in Scheme::ALL {
                    ui.selectable_value(&mut t.scheme, scheme, name);
                }
            });
        egui::ComboBox::new("finish", "Finish")
            .selected_text(format!("{:?}", t.finish))
            .show_ui(ui, |ui| {
                for finish in [Finish::Soft, Finish::Satin, Finish::Clay] {
                    ui.selectable_value(&mut t.finish, finish, format!("{finish:?}"));
                }
            });
        let floating = t
            .floating_finish
            .map_or("As finish".to_owned(), |f| format!("{f:?}"));
        egui::ComboBox::new("floating", "Floating")
            .selected_text(floating)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut t.floating_finish, None, "As finish");
                for finish in [Finish::Soft, Finish::Satin, Finish::Clay] {
                    ui.selectable_value(
                        &mut t.floating_finish,
                        Some(finish),
                        format!("{finish:?}"),
                    );
                }
            });
        egui::ComboBox::new("softness", "Softness")
            .selected_text(format!("{:?}", t.softness))
            .show_ui(ui, |ui| {
                for softness in [
                    Softness::Crisp,
                    Softness::Soft,
                    Softness::Softer,
                    Softness::Round,
                ] {
                    ui.selectable_value(&mut t.softness, softness, format!("{softness:?}"));
                }
            });
        egui::ComboBox::new("mode", "Mode")
            .selected_text(format!("{:?}", t.mode))
            .show_ui(ui, |ui| {
                for mode in [Mode::System, Mode::Dark, Mode::Light] {
                    ui.selectable_value(&mut t.mode, mode, format!("{mode:?}"));
                }
            });
        egui::ComboBox::new("character", "Character")
            .selected_text(format!("{:?}", t.character))
            .show_ui(ui, |ui| {
                for character in [Character::Snappy, Character::Bouncy, Character::Crisp] {
                    ui.selectable_value(&mut t.character, character, format!("{character:?}"));
                }
            });
        egui::ComboBox::new("direction", "Direction")
            .selected_text(format!("{:?}", t.direction))
            .show_ui(ui, |ui| {
                for direction in [Direction::Auto, Direction::Ltr, Direction::Rtl] {
                    ui.selectable_value(&mut t.direction, direction, format!("{direction:?}"));
                }
            });
    }
}

fn caption(ui: &Ui, at: egui::Pos2, text: &str, colour: Color32) {
    paint_text(
        ui.painter(),
        at,
        Align2::LEFT_TOP,
        text,
        TextStyle::Caption,
        colour,
    );
}

fn colour_page(ui: &mut Ui, look: &Look, scheme: &Scheme) {
    let t = &look.tokens;
    // The scheme's colour in ten steps, at three strengths; a dot on the colour's own step.
    let own = own_step(scheme.colour());
    for (name, strength) in [
        ("Given", Strength::Given),
        ("Muted", Strength::Muted),
        ("Vivid", Strength::Vivid),
    ] {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
        caption(ui, rect.left_top() + vec2(0.0, 14.0), name, t.muted);
        let cell = (rect.width() - 64.0) / 10.0;
        for (i, colour) in scheme.tones(strength).into_iter().enumerate() {
            let swatch = Rect::from_min_size(
                pos2(rect.left() + 64.0 + i as f32 * cell, rect.top()),
                vec2(cell - 4.0, 30.0),
            );
            ui.painter().rect_filled(swatch, 8.0, colour);
            if strength == Strength::Given && i == own {
                let ink = if contrast(Color32::BLACK, colour) > contrast(Color32::WHITE, colour) {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                };
                ui.painter().circle_filled(swatch.center(), 4.0, ink);
            }
        }
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    let cell = (rect.width() - 64.0) / 10.0;
    for (i, step) in TONE_STEPS.iter().enumerate() {
        let at = pos2(
            rect.left() + 64.0 + i as f32 * cell + (cell - 4.0) / 2.0,
            rect.top(),
        );
        paint_text(
            ui.painter(),
            at,
            Align2::CENTER_TOP,
            &step.to_string(),
            TextStyle::Caption,
            t.muted,
        );
    }
    ui.add_space(14.0);

    // One swatch per token, the three rules beside the ones they bind.
    let rule = |name: &str, has: f32, needs: f32| {
        let fails = if has < needs { "  FAILS" } else { "" };
        format!("{name}  {has:.1} : 1  (needs {needs:.1}){fails}")
    };
    let accent_page = if look.night > 0.5 { t.bg } else { DAY_PAGE };
    let rows: [(String, Color32); 13] = [
        ("bg".into(), t.bg),
        ("surface".into(), t.surface),
        ("raised".into(), t.raised),
        ("well".into(), t.well),
        ("line".into(), t.line),
        (rule("text", contrast(t.text, t.surface), 7.0), t.text),
        ("muted".into(), t.muted),
        (
            rule("accent", contrast(t.accent, accent_page), 1.6),
            t.accent,
        ),
        (
            rule("on_accent", contrast(t.on_accent, t.accent), 4.5),
            t.on_accent,
        ),
        ("second".into(), t.second),
        ("third".into(), t.third),
        ("edge_top".into(), t.edge_top),
        ("edge_bottom".into(), t.edge_bottom),
    ];
    ui.columns(2, |columns| {
        for (i, (label, colour)) in rows.iter().enumerate() {
            let ui = &mut columns[i % 2];
            ui.horizontal(|ui| {
                let (swatch, _) = ui.allocate_exact_size(vec2(28.0, 20.0), Sense::hover());
                ui.painter().rect_filled(swatch, 6.0, *colour);
                ui.painter().rect_stroke(
                    swatch,
                    6.0,
                    Stroke::new(1.0, t.line),
                    egui::StrokeKind::Inside,
                );
                ui.add(Text::new(label.as_str()));
            });
        }
    });
}

fn shape_page(ui: &mut Ui, look: &Look) {
    for softness in [
        Softness::Crisp,
        Softness::Soft,
        Softness::Softer,
        Softness::Round,
    ] {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.0), Sense::hover());
        let shape = Rect::from_min_size(rect.left_top(), vec2(200.0, 64.0));
        ui.painter().add(Shape::convex_polygon(
            outline(shape, 14.0, softness),
            look.tokens.surface,
            Stroke::new(1.0, look.tokens.line),
        ));
        caption(
            ui,
            pos2(shape.right() + 16.0, shape.center().y - 7.0),
            &format!("{softness:?}"),
            look.tokens.text,
        );
    }
}

fn surface_page(ui: &mut Ui, look: &Look) {
    let roles = [
        (Role::Surface, "Surface"),
        (Role::Raised, "Raised"),
        (Role::Well, "Well"),
        (Role::Accent, "Accent"),
    ];
    let row = |ui: &mut Ui,
               label: &str,
               draw: &dyn Fn(&Ui, Rect, Role) -> photophore::surface::Painted| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::hover());
        caption(ui, rect.left_top(), label, look.tokens.muted);
        let cell = rect.width() / 4.0;
        for (i, (role, name)) in roles.iter().enumerate() {
            let plate = Rect::from_min_size(
                pos2(rect.left() + i as f32 * cell, rect.top() + 22.0),
                vec2(cell - 20.0, 60.0),
            );
            let painted = draw(ui, plate, *role);
            paint_text(
                ui.painter(),
                plate.center(),
                Align2::CENTER_CENTER,
                name,
                TextStyle::Label,
                painted.ink,
            );
        }
    };
    for lift in [0.0, 0.3, 1.0] {
        row(ui, &format!("lift {lift}"), &|ui, rect, role| {
            surface(ui, look, rect, 14.0, role, lift)
        });
    }
    row(
        ui,
        &format!("floating, lift 1, in {:?}", look.floating_finish),
        &|ui, rect, role| floating(ui, look, rect, 14.0, role, 1.0),
    );
}

fn motion_page(ui: &mut Ui, look: &Look) {
    let t = &look.tokens;
    let c = look.character;
    let pointer = ui.input(|i| i.pointer.hover_pos()).map(|p| p.x);
    for (name, motion) in [
        ("touch", c.touch()),
        ("travel", c.travel()),
        ("arrive", c.arrive()),
    ] {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
        caption(ui, rect.left_top(), name, t.muted);
        let track = Rect::from_min_max(
            pos2(rect.left() + 70.0, rect.center().y - 1.0),
            pos2(rect.right() - 12.0, rect.center().y + 1.0),
        );
        ui.painter().rect_filled(track, 1.0, t.line);
        let target = pointer
            .unwrap_or(track.left())
            .clamp(track.left(), track.right());
        let x = spring(ui, Id::unique(("follow", name)), target, motion);
        ui.painter()
            .circle_filled(pos2(x, track.center().y), 9.0, t.accent);
    }
    ui.add_space(12.0);
    let restarted = Id::unique("restarted");
    let (count, since) = ui
        .ctx()
        .data(|d| d.get_temp::<(u32, f64)>(restarted))
        .unwrap_or((0, 0.0));
    let now = ui.input(|i| i.time);
    if ui
        .add(photophore::widgets::Button::secondary("Restart"))
        .clicked()
    {
        ui.ctx()
            .data_mut(|d| d.insert_temp(restarted, (count + 1, now)));
    }
    ui.add_space(8.0);
    for i in 0..5 {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width().min(420.0), 40.0), Sense::hover());
        let due = since + i as f64 * c.stagger();
        let arrived = now >= due;
        let shift = spring_from(
            ui,
            Id::unique(("arrive", count, i)),
            40.0,
            if arrived { 0.0 } else { 40.0 },
            c.arrive(),
        );
        let opacity = spring_from(
            ui,
            Id::unique(("fade", count, i)),
            0.0,
            if arrived { 1.0 } else { 0.0 },
            photophore::motion::SMOOTH,
        );
        if !arrived {
            ui.ctx().request_repaint();
        }
        let plate = rect.shrink2(vec2(0.0, 4.0)).translate(vec2(0.0, shift));
        let fill = t.surface.gamma_multiply(opacity.clamp(0.0, 1.0));
        ui.painter().rect_filled(plate, 10.0, fill);
        paint_text(
            ui.painter(),
            plate.left_center() + vec2(14.0, 0.0),
            Align2::LEFT_CENTER,
            &format!("Row {}", i + 1),
            TextStyle::Body,
            t.text.gamma_multiply(opacity.clamp(0.0, 1.0)),
        );
    }
    // Pages with a history: open one, then two fingers on the trackpad pull it back (row 61).
    ui.add_space(20.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    caption(ui, rect.left_top(), "swipe back", t.muted);
    let kept = Id::unique("gallery-swipe-page");
    let mut page: usize = ui.ctx().data(|d| d.get_temp(kept)).unwrap_or(0);
    let mut open = None;
    Pages::with_history(&mut page)
        .id_salt("gallery-swipe")
        .show(ui, |ui, p| {
            ui.add(Text::new(["Shows", "Friday night", "Encore"][*p]).style(TextStyle::Title));
            ui.add_space(8.0);
            if *p < 2
                && ui
                    .add(photophore::widgets::Button::secondary("Open"))
                    .clicked()
            {
                open = Some(*p + 1);
            }
        });
    if let Some(p) = open {
        page = p;
    }
    ui.ctx().data_mut(|d| d.insert_temp(kept, page));
    // A list to reorder: drag a row by its grip, or Alt and the arrows (row 62).
    ui.add_space(20.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    caption(ui, rect.left_top(), "reorder", t.muted);
    let kept = Id::unique("gallery-reorder");
    let mut cues: Vec<&'static str> = ui
        .ctx()
        .data(|d| d.get_temp(kept))
        .unwrap_or_else(|| vec!["Opening", "Lights up", "Drop", "Encore"]);
    ui.allocate_ui(vec2(ui.available_width().min(420.0), 200.0), |ui| {
        Reorder::new(&mut cues)
            .id_salt("gallery-reorder")
            .show(ui, |ui, cue| {
                ui.add(Text::new(cue));
            });
    });
    ui.ctx().data_mut(|d| d.insert_temp(kept, cues));
    // Icons that change state: each button bends its icon into the other (row 63).
    ui.add_space(20.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    caption(ui, rect.left_top(), "icons that change", t.muted);
    let kept = Id::unique("gallery-morphs");
    let mut on: [bool; 8] = ui.ctx().data(|d| d.get_temp(kept)).unwrap_or_default();
    let pairs: [(&str, &str, &str, &str, photophore::icon::Variant); 8] = [
        (
            "play",
            "Play",
            "pause",
            "Pause",
            photophore::icon::Variant::Plain,
        ),
        (
            "menu",
            "Menu",
            "close",
            "Close",
            photophore::icon::Variant::Plain,
        ),
        (
            "plus",
            "Add",
            "check",
            "Added",
            photophore::icon::Variant::Plain,
        ),
        (
            "plus",
            "Open",
            "close",
            "Close",
            photophore::icon::Variant::Plain,
        ),
        (
            "arrow-down",
            "Lower",
            "arrow-up",
            "Raise",
            photophore::icon::Variant::Plain,
        ),
        (
            "eye",
            "Hide",
            "eye",
            "Show",
            photophore::icon::Variant::Slashed,
        ),
        (
            "volume",
            "Mute",
            "volume-x",
            "Sound on",
            photophore::icon::Variant::Plain,
        ),
        (
            "sun",
            "Night",
            "moon",
            "Day",
            photophore::icon::Variant::Plain,
        ),
    ];
    ui.horizontal(|ui| {
        for (i, (icon, label, to, to_label, variant)) in pairs.iter().enumerate() {
            let button = photophore::widgets::IconButton::new(icon, label)
                .morph(to, to_label, on[i])
                .to_variant(*variant);
            if ui.add(button).clicked() {
                on[i] = !on[i];
            }
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(kept, on));
}

/// The nine lines every text change is read against.
const SPECIMEN: [&str; 9] = [
    "Hello, world",
    "שלום עולם",
    "שלום world",
    "Hello עולם 123",
    "המחיר הוא 120 ₪ (כולל מע״מ)",
    "שָׁלוֹם עֲלֵיכֶם",
    "Rust 1.95 ו-egui 0.38",
    "\u{200F}(טקסט)",
    "a\u{2067}שלום\u{2069}b",
];

/// The two fields' texts, kept between frames.
#[derive(Clone)]
struct Fields {
    latin: String,
    hebrew: String,
}

fn text_page(ui: &mut Ui, look: &Look) {
    let t = &look.tokens;
    let area = ui.max_rect();
    let half = (area.width() - 32.0) / 2.0;
    // With the interface from the right, the columns and their labels change sides.
    let (first, second) = if look.rtl {
        (area.right() - half, area.left())
    } else {
        (area.left(), area.left() + half + 32.0)
    };
    let column = |x: f32| Rect::from_min_size(pos2(x, area.top()), vec2(half, area.height()));
    let layout = if look.rtl {
        egui::Layout::top_down(egui::Align::Max)
    } else {
        egui::Layout::top_down(egui::Align::Min)
    };

    // The scale, and the two fields.
    let mut left = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(column(first))
            .layout(layout),
    );
    for (style, name) in [
        (TextStyle::Title, "Title"),
        (TextStyle::Heading, "Heading"),
        (TextStyle::Body, "Body"),
        (TextStyle::Label, "Label"),
        (TextStyle::Caption, "Caption"),
    ] {
        let line = format!("{name}  {} · {}", style.size(), style.weight());
        left.add(Text::new(&line).style(style));
        left.add_space(8.0);
    }
    left.add_space(16.0);
    let id = Id::unique("photophore-gallery-fields");
    let mut fields = left.ctx().data_mut(|d| {
        d.get_temp_mut_or_insert_with(id, || Fields {
            latin: "Friday night".to_owned(),
            hebrew: "ליל שישי".to_owned(),
        })
        .clone()
    });
    for (label, text) in [
        ("Show name", &mut fields.latin),
        ("שם המופע", &mut fields.hebrew),
    ] {
        let width = half.min(320.0);
        // (A caption stands on the side its own text is read from, over its field.)
        let side = if visual_map(label, None).from_right {
            egui::Layout::right_to_left(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Min)
        };
        left.allocate_ui_with_layout(vec2(width, 16.0), side, |ui| {
            ui.set_min_width(width);
            ui.add(Text::new(label).style(TextStyle::Caption).colour(t.muted));
        });
        left.add_space(6.0);
        left.add(
            TextField::singleline(text)
                .id_salt(label)
                .label(label)
                .desired_width(width),
        );
        left.add_space(14.0);
    }
    left.ctx().data_mut(|d| d.insert_temp(id, fields));

    // The specimen, each line on its own side.
    let lines = column(second);
    let mut y = lines.top() + 4.0;
    for line in SPECIMEN {
        let (x, anchor) = if visual_map(line, None).from_right {
            (lines.right(), Align2::RIGHT_TOP)
        } else {
            (lines.left(), Align2::LEFT_TOP)
        };
        let took = paint_text(
            ui.painter(),
            pos2(x, y),
            anchor,
            line,
            TextStyle::Body,
            t.text,
        );
        y = took.bottom() + 12.0;
    }
}

/// A surface of a role, as a piece of a layout. (The kit's own cards arrive in 1d.)
struct SurfacePiece {
    look: Look,
    role: Role,
    size: egui::Vec2,
}

impl Piece for SurfacePiece {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: egui::Vec2) -> egui::Vec2 {
        self.size
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        surface(ui, &self.look, rect, 14.0, self.role, 0.3);
    }
}

/// The layout page's two fields, kept between frames.
#[derive(Clone)]
struct LayoutFields {
    name: String,
    place: String,
}

fn layout_page(ui: &mut Ui, look: &Look) {
    let t = &look.tokens;
    // (From the right the page is in Hebrew, to show it turned over and read.)
    let say = |english: &'static str, hebrew: &'static str| if look.rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-layout-fields");
    let mut fields = ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_insert_with(id, || LayoutFields {
            name: "Friday night".to_owned(),
            place: "Tel Aviv".to_owned(),
        })
        .clone()
    });

    let header = Row::new()
        .align(Align::Center)
        .add(Text::new(say("Layout", "פריסה")).style(TextStyle::Title))
        .add(Spacer::grow())
        .add(Egui::new(|ui| {
            ui.add(photophore::widgets::Button::secondary("Share"));
        }));

    let names = [
        ("Rows", "שורות"),
        ("Columns", "עמודות"),
        ("Stacks", "ערימות"),
        ("Wrapping", "גלישה"),
        ("Spacing", "ריווח"),
        ("Grow", "גדילה"),
        ("Align", "יישור"),
        ("Direction", "כיוון"),
    ];
    let mut cards = Row::wrapping().gap(Space::S12);
    for (i, (english, hebrew)) in names.into_iter().enumerate() {
        cards = cards.add(
            Stack::new()
                .add(SurfacePiece {
                    look: *look,
                    role: Role::Raised,
                    size: vec2(140.0, 72.0),
                })
                .add(
                    Column::new()
                        .padding(Space::S12)
                        .gap(Space::S4)
                        .add(Text::new(say(english, hebrew)).style(TextStyle::Label))
                        .add(
                            Text::new(say("one of eight", "אחד משמונה"))
                                .style(TextStyle::Caption)
                                .colour(t.muted),
                        ),
                ),
        );
        let _ = i;
    }

    let form = Column::new()
        .gap(Space::S8)
        .add(
            Text::new(say("Show name", "שם המופע"))
                .style(TextStyle::Caption)
                .colour(t.muted),
        )
        .add(
            TextField::singleline(&mut fields.name)
                .id_salt("layout name")
                .label("Show name"),
        )
        .add(Spacer::fixed(Space::S8))
        .add(
            Text::new(say("Place", "מקום"))
                .style(TextStyle::Caption)
                .colour(t.muted),
        )
        .add(
            TextField::singleline(&mut fields.place)
                .id_salt("layout place")
                .label("Place"),
        )
        .align(Align::Stretch);
    let notes = Column::new()
        .gap(Space::S8)
        .add(Text::new(say(
            "Rows, columns, stacks and wrapping rows.",
            "שורות, עמודות, ערימות ושורות גולשות.",
        )))
        .add(Text::new(say(
            "Every gap from the scale: 4, 8, 12, 16, 24, 32.",
            "כל רווח מהסולם: 4, 8, 12, 16, 24, 32.",
        )))
        .add(Text::new(say(
            "Narrower than 560, the panes stand one under the other.",
            "צר מ־560, החלוניות עומדות זו מתחת לזו.",
        )));
    let panes = Row::new()
        .gap(Space::S24)
        .stack_below(560.0)
        .add_item(form, Item::new().grow(1.0))
        .add_item(notes, Item::new().grow(1.0));

    Column::new()
        .gap(Space::S24)
        .align(Align::Stretch)
        .add(header)
        .add(cards)
        .add(panes)
        .show(ui);
    ui.ctx().data_mut(|d| d.insert_temp(id, fields));
}

/// What the components page remembers between frames.
#[derive(Clone)]
struct Demo {
    wifi: bool,
    sync: bool,
    remember: bool,
    some: bool,
    mode: usize,
    level: f32,
    quality: f32,
    view: usize,
    period: usize,
    tags: Vec<&'static str>,
    solid: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            wifi: true,
            sync: false,
            remember: true,
            some: false,
            mode: 1,
            level: 0.62,
            quality: 2.0,
            view: 0,
            period: 1,
            tags: vec!["Techno", "House", "Live"],
            solid: false,
        }
    }
}

fn components_page(ui: &mut Ui, look: &Look) {
    use photophore::widgets::{
        Badge, Button, ButtonRole, Checkbox, Chip, ControlSize, Divider, IconButton, Radio,
        Segmented, SegmentedLook, Slider, Toggle, Tone, count_on, tooltip,
    };
    let say = |english: &'static str, hebrew: &'static str| if look.rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-components");
    let mut d = ui
        .ctx()
        .data_mut(|data| data.get_temp_mut_or_default::<Demo>(id).clone());
    let title = |text: &'static str| Text::new(text).style(TextStyle::Heading);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let buttons = Row::wrapping()
                .gap(Space::S12)
                .align(Align::Center)
                .add(Button::new(say("Save", "שמירה")))
                .add(Button::secondary(say("Upload", "העלאה")).icon("upload"))
                .add(Button::quiet(say("Learn more", "עוד")).trailing_icon("arrow-right"))
                .add(Button::danger(say("Delete", "מחיקה")))
                .add(Button::new(say("Off", "כבוי")).enabled(false))
                .add(Button::secondary(say("Saving", "שומר")).busy(true))
                .add(IconButton::new("settings", "Settings"))
                .add(IconButton::new("more", "More").role(ButtonRole::Quiet))
                .add(Egui::new(|ui| {
                    let r = ui.add(IconButton::new("copy", "Duplicate"));
                    tooltip(&r, say("Duplicate the show", "שכפול המופע"), Some("D"));
                }));
            let sizes = Row::wrapping()
                .gap(Space::S12)
                .align(Align::Center)
                .add(Button::new(say("Small", "קטן")).size(ControlSize::Small))
                .add(Button::new(say("Medium", "בינוני")).size(ControlSize::Medium))
                .add(Button::new(say("Regular", "רגיל")).size(ControlSize::Regular))
                .add(Button::new(say("Large", "גדול")).size(ControlSize::Large));
            let mut off = true;
            let mut none = false;
            let choices = Row::wrapping()
                .gap(Space::S32)
                .add(
                    Column::new()
                        .gap(Space::S12)
                        .add(Toggle::new(&mut d.wifi).label("Wi-Fi"))
                        .add(Toggle::new(&mut d.sync).label(say("Sync", "סנכרון")))
                        .add(
                            Toggle::new(&mut off)
                                .label(say("Off", "כבוי"))
                                .enabled(false),
                        ),
                )
                .add(
                    Column::new()
                        .gap(Space::S12)
                        .add(Checkbox::new(&mut d.remember).label(say("Remember me", "לזכור אותי")))
                        .add(
                            Checkbox::new(&mut d.some)
                                .mixed(true)
                                .label(say("All lights", "כל האורות")),
                        )
                        .add(
                            Checkbox::new(&mut none)
                                .label(say("Off", "כבוי"))
                                .enabled(false),
                        ),
                )
                .add({
                    // (Radios of one choice share one value: they are added one after another in one piece.)
                    let mode = &mut d.mode;
                    Egui::new(move |ui| {
                        ui.spacing_mut().item_spacing.y = 12.0;
                        for (i, (en, he)) in
                            [("Night", "לילה"), ("Day", "יום"), ("Auto", "אוטומטי")]
                                .into_iter()
                                .enumerate()
                        {
                            ui.add(Radio::new(mode, i, say(en, he)));
                        }
                    })
                });
            let sliders = Column::new()
                .gap(Space::S16)
                .add(
                    Slider::new(&mut d.level, 0.0..=1.0)
                        .length(360.0)
                        .label(say("Brightness", "בהירות")),
                )
                .add(
                    Slider::new(&mut d.quality, 0.0..=4.0)
                        .step(1.0)
                        .ticks(5)
                        .length(360.0)
                        .label(say("Quality", "איכות")),
                );
            let segmented = Column::new()
                .gap(Space::S16)
                .add(
                    Segmented::new(&mut d.view)
                        .item(0, say("Overview", "סקירה"))
                        .item(1, say("Cues", "רמזים"))
                        .item(2, say("Lights", "אורות"))
                        .item(3, say("Settings", "הגדרות"))
                        .width(440.0),
                )
                .add(
                    Segmented::new(&mut d.period)
                        .item(0, say("Week", "שבוע"))
                        .item(1, say("Month", "חודש"))
                        .item(2, say("Year", "שנה"))
                        .look(SegmentedLook::Block)
                        .width(300.0),
                );
            let tags = &mut d.tags;
            let badges = Row::wrapping()
                .gap(Space::S8)
                .align(Align::Center)
                .add(Badge::new(say("Draft", "טיוטה")))
                .add(Badge::new(say("Live", "חי")).tone(Tone::Accent))
                .add(Badge::new(say("Done", "בוצע")).tone(Tone::Good))
                .add(Badge::new(say("Late", "באיחור")).tone(Tone::Care))
                .add(Badge::new(say("Failed", "נכשל")).tone(Tone::Bad))
                .add(Egui::new(move |ui| {
                    ui.horizontal(|ui| {
                        let mut gone = None;
                        for (i, tag) in tags.iter().enumerate() {
                            if Chip::new(tag).removable(true).show(ui).removed {
                                gone = Some(i);
                            }
                        }
                        if let Some(i) = gone {
                            tags.remove(i);
                        }
                        let (rect, _) = ui.allocate_exact_size(vec2(36.0, 28.0), Sense::hover());
                        photophore::icon::Icon::new("bell").paint(
                            ui,
                            Rect::from_center_size(rect.center(), vec2(22.0, 22.0)),
                            ui.visuals().text_color(),
                        );
                        count_on(ui, rect.center(), 22.0, 3);
                    });
                }));
            // The icons by world, each under its name and count.
            let worlds: Vec<(Group, String)> = Group::ALL
                .iter()
                .map(|&g| {
                    let name = if look.rtl { world_he(g) } else { g.title() };
                    (
                        g,
                        format!("{name} · {}", photophore::icon::of_group(g).count()),
                    )
                })
                .collect();
            let mut icons = Column::new().gap(Space::S16).align(Align::Stretch);
            for (g, label) in &worlds {
                let mut row = Row::wrapping().gap(Space::S12);
                for def in photophore::icon::of_group(*g) {
                    row = row.add(
                        photophore::icon::Icon::new(def.name)
                            .size(20.0)
                            .solid(d.solid),
                    );
                }
                icons = icons.add(Text::new(label).style(TextStyle::Label)).add(row);
            }
            let mut solid = d.solid;
            Column::new()
                .gap(Space::S24)
                .align(Align::Stretch)
                .add(title(say("Buttons", "כפתורים")))
                .add(buttons)
                .add(sizes)
                .add(Divider::new())
                .add(title(say("Choices", "בחירות")))
                .add(choices)
                .add(Divider::new())
                .add(title(say("Sliders", "מחוונים")))
                .add(sliders)
                .add(Divider::new())
                .add(title(say("Segmented", "בחירה מקוטעת")))
                .add(segmented)
                .add(Divider::new())
                .add(title(say("Badges and tags", "תגים ותגיות")))
                .add(badges)
                .add(Divider::new())
                .add(
                    Row::new()
                        .gap(Space::S16)
                        .align(Align::Center)
                        .add(title(say("Icons", "אייקונים")))
                        .add(Toggle::new(&mut solid).label(say("Solid", "מלא"))),
                )
                .add(icons)
                .show(ui);
            d.solid = solid;
        });
    ui.ctx().data_mut(|data| data.insert_temp(id, d));
}

/// A world's name in Hebrew, for the icons in the gallery.
fn world_he(group: Group) -> &'static str {
    match group {
        Group::Interface => "ממשק וחלון",
        Group::Arrows => "חצים וניווט",
        Group::Files => "קבצים ומסמכים",
        Group::Text => "טקסט וכתיבה",
        Group::Design => "עיצוב ווקטור",
        Group::Paint => "צבע, ציור וצילום",
        Group::Video => "וידאו ועריכת תנועה",
        Group::Audio => "אודיו והפקת מוזיקה",
        Group::ThreeD => "תלת־ממד",
        Group::Code => "קוד, פיתוח וגיט",
        Group::People => "תקשורת ואנשים",
        Group::Data => "נתונים וגרפים",
        Group::Devices => "מכשירים וחיבורים",
        Group::Security => "אבטחה ופרטיות",
        Group::Time => "זמן ולוח שנה",
        Group::Commerce => "מסחר",
        Group::Maps => "מפות, נסיעות ותחבורה",
        Group::Weather => "מזג אוויר וטבע",
        Group::Status => "מצב, משוב ותגים",
        Group::Playback => "ניגון מדיה",
        Group::Ai => "בינה מלאכותית ויצירה",
        Group::Stage => "במה ותאורה",
    }
}

/// What the feedback page remembers between frames.
#[derive(Clone, Default)]
struct FeedbackDemo {
    value: f32,
    job: Option<u64>,
    started: f64,
    day: String,
    name: String,
}

fn feedback_page(ui: &mut Ui, look: &Look) {
    use photophore::feedback::{Loader, Outcome, Progress, Skeleton, Toast, Toasts, mark};
    use photophore::widgets::{Button, Slider, Surface};
    let say = |english: &'static str, hebrew: &'static str| if look.rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-feedback");
    let mut d = ui.ctx().data_mut(|data| {
        data.get_temp_mut_or_insert_with(id, || FeedbackDemo {
            value: 0.62,
            day: say("Friday", "שישי").to_owned(),
            name: say("Al", "אל").to_owned(),
            ..Default::default()
        })
        .clone()
    });
    let now = ui.input(|i| i.time);
    // A job that fills over five seconds.
    if let Some(job) = d.job {
        let done = ((now - d.started) / 5.0).clamp(0.0, 1.0) as f32;
        Toasts::update(ui.ctx(), job, |t| *t = t.clone().done(done));
        if done >= 1.0 {
            d.job = None;
        }
    }
    let percent = format!("{:.0}%", d.value * 100.0);
    let value = d.value;
    let mut level = d.value;
    let mut push: Option<Toast> = None;
    let mut start_job = false;
    let bars = Column::new()
        .gap(Space::S16)
        .align(Align::Stretch)
        .add(
            Slider::new(&mut level, 0.0..=1.0)
                .length(360.0)
                .label(say("Amount", "כמות")),
        )
        .add(
            Progress::fill(value)
                .label(say("Uploading", "מעלה"))
                .detail(&percent),
        )
        .add(
            Progress::tall(value)
                .label(say("Exporting show", "מייצא את המופע"))
                .detail(&percent),
        )
        .add(Progress::sweep().label(say("Connecting", "מתחבר")))
        .add(
            Progress::shimmer(value)
                .label(say("Rendering", "מרנדר"))
                .detail(&percent),
        )
        .add(
            Progress::steps((value * 5.0).round() as u32, 5)
                .label(say("Setting up", "מכין"))
                .detail(say("Five steps", "חמישה שלבים")),
        )
        .add(
            Progress::ring(value)
                .label(say("Syncing 12 files", "מסנכרן 12 קבצים"))
                .detail(say("About a minute left", "בערך דקה")),
        );
    let loaders = Row::wrapping()
        .gap(Space::S24)
        .align(Align::Center)
        .add(Loader::new().size(16.0))
        .add(Loader::new().size(20.0))
        .add(Loader::new().size(56.0))
        .add(Button::secondary(say("Saving", "שומר")).busy(true));
    // Waiting for content (Wash): a list row and a card, as they would wait.
    let waiting = Surface::new(Role::Surface).padding(Space::S16).add(
        Column::new()
            .gap(Space::S16)
            .align(Align::Stretch)
            .add(
                Row::new()
                    .gap(Space::S12)
                    .align(Align::Center)
                    .add_item(Skeleton::circle(36.0), Item::new().shrink(0.0))
                    .add_item(Skeleton::text(2), Item::new().grow(1.0)),
            )
            .add(Skeleton::block(110.0))
            .add(Skeleton::text(3)),
    );
    // Success and failure (Mark): the label becomes a mark; the field's edge and note say it.
    let (mut day, mut name) = (d.day.clone(), d.name.clone());
    let marks = Column::new()
        .gap(Space::S16)
        .align(Align::Start)
        .add(Egui::new(|ui| {
            ui.horizontal_wrapped(|ui| {
                let saved = ui.add(Button::new(say("Save", "שמירה")));
                if saved.clicked() {
                    mark(ui.ctx(), saved.id, Outcome::Good);
                }
                let sent = ui.add(Button::secondary(say("Send", "שליחה")));
                if sent.clicked() {
                    mark(ui.ctx(), sent.id, Outcome::Bad);
                }
            });
        }))
        .add(
            TextField::singleline(&mut day)
                .label(say("Day", "יום"))
                .desired_width(280.0)
                .note(Outcome::Good, say("Saved", "נשמר")),
        )
        .add(
            TextField::singleline(&mut name)
                .label(say("Name", "שם"))
                .desired_width(280.0)
                .note(Outcome::Bad, say("Too short", "קצר מדי")),
        );
    let toasts = Row::wrapping().gap(Space::S12).add(Egui::new(|ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.add(Button::secondary(say("Saved", "נשמר"))).clicked() {
                push = Some(Toast::good(say("Show saved", "המופע נשמר")));
            }
            if ui.add(Button::secondary(say("Moved", "הוזז"))).clicked() {
                push = Some(
                    Toast::info(say("Cue 12 moved", "רמז 12 הוזז"))
                        .text(say("It now starts at 01:24", "עכשיו הוא מתחיל ב־01:24"))
                        .action(say("Undo", "ביטול")),
                );
            }
            if ui.add(Button::secondary(say("Warning", "אזהרה"))).clicked() {
                push = Some(
                    Toast::care(say("Two lights did not answer", "שני פנסים לא ענו"))
                        .text(say("Check their cables", "כדאי לבדוק את הכבלים")),
                );
            }
            if ui.add(Button::danger(say("Failed", "נכשל"))).clicked() {
                push = Some(
                    Toast::bad(say("Could not export", "הייצוא נכשל"))
                        .text(say("The disk is full", "הדיסק מלא")),
                );
            }
            if ui.add(Button::new(say("Export", "ייצוא"))).clicked() {
                start_job = true;
            }
        });
    }));
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Column::new()
                .gap(Space::S24)
                .align(Align::Stretch)
                .add(Text::new(say("Progress", "התקדמות")).style(TextStyle::Heading))
                .add(bars)
                .add(Text::new(say("Loading", "טעינה")).style(TextStyle::Heading))
                .add(loaders)
                .add(Text::new(say("Waiting", "ממתין")).style(TextStyle::Heading))
                .add(waiting)
                .add(
                    Text::new(say("Success and failure", "הצלחה וכישלון"))
                        .style(TextStyle::Heading),
                )
                .add(marks)
                .add(Text::new(say("Toasts", "הודעות")).style(TextStyle::Heading))
                .add(toasts)
                .show(ui);
        });
    d.value = level;
    (d.day, d.name) = (day, name);
    if let Some(toast) = push {
        Toasts::push(ui.ctx(), toast);
    }
    if start_job {
        d.job = Some(Toasts::push(
            ui.ctx(),
            Toast::info(say("Exporting show", "מייצא את המופע"))
                .text(say("About five seconds", "בערך חמש שניות"))
                .done(0.0),
        ));
        d.started = now;
    }
    Toasts::show(ui.ctx());
    ui.ctx().data_mut(|data| data.insert_temp(id, d));
}

/// What the overlays page remembers between frames.
#[derive(Clone, Default)]
struct OverlaysDemo {
    gradient: usize,
    name: String,
    said: String,
    anyone: bool,
    lights_only: bool,
    drafts: bool,
}

fn overlays_page(ui: &mut Ui, look: &Look) {
    use photophore::navigation::MenuBar;
    use photophore::overlay::{
        Answer, Dialog, Menu, MenuItem, Popover, Select, Sheet, context_menu, dropdown, open_from,
    };
    use photophore::widgets::{Button, Toggle};
    let say = |english: &'static str, hebrew: &'static str| if look.rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-overlays");
    let mut d = ui.ctx().data_mut(|data| {
        data.get_temp_mut_or_insert_with(id, || OverlaysDemo {
            gradient: 1,
            name: say("Friday night", "ערב שישי").to_owned(),
            ..Default::default()
        })
        .clone()
    });
    let delete_id = id.with("delete");
    let rename_id = id.with("rename");
    let actions = || {
        Menu::new()
            .item(
                MenuItem::new(say("Rename", "שינוי שם"))
                    .icon("edit")
                    .shortcut("R"),
            )
            .item(
                MenuItem::new(say("Duplicate", "שכפול"))
                    .icon("copy")
                    .shortcut("D"),
            )
            .item(
                MenuItem::new(say("Share", "שיתוף")).icon("share").submenu(
                    Menu::new()
                        .item(MenuItem::new(say("Copy link", "העתקת קישור")).icon("link"))
                        .item(MenuItem::new(say("Email", "דוא״ל")).icon("mail")),
                ),
            )
            .separator()
            .item(
                MenuItem::new(say("Lock", "נעילה"))
                    .icon("lock")
                    .enabled(false),
            )
            .item(
                MenuItem::new(say("Delete", "מחיקה"))
                    .icon("trash")
                    .danger(true),
            )
    };
    let mut said = d.said.clone();
    let shown = if d.said.is_empty() {
        " ".to_owned()
    } else {
        d.said.clone()
    };
    let mut gradient = d.gradient;
    // The menu bar, across the top of the page.
    if let Some(picked) = MenuBar::new()
        .menu(
            say("File", "קובץ"),
            Menu::new()
                .item(
                    MenuItem::new(say("New show", "מופע חדש"))
                        .icon("plus")
                        .shortcut("N"),
                )
                .item(
                    MenuItem::new(say("Open…", "פתיחה…"))
                        .icon("folder")
                        .shortcut("O"),
                ),
        )
        .menu(
            say("Edit", "עריכה"),
            Menu::new()
                .item(
                    MenuItem::new(say("Undo", "ביטול"))
                        .icon("undo")
                        .shortcut("Z"),
                )
                .item(MenuItem::new(say("Redo", "חזרה")).icon("redo"))
                .separator()
                .item(
                    MenuItem::new(say("Copy", "העתקה"))
                        .icon("copy")
                        .shortcut("C"),
                ),
        )
        .menu(
            say("View", "תצוגה"),
            Menu::new().item(MenuItem::new(say("Zoom in", "הגדלה")).icon("plus")),
        )
        .show(ui)
    {
        said = picked;
    }
    ui.add_space(16.0);
    let (mut anyone, mut lights_only, mut drafts) = (d.anyone, d.lights_only, d.drafts);
    let sheet_id = id.with("sheet");
    let mut open_sheet = None;
    let floating = Egui::new(|ui| {
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(Button::secondary(say("Share", "שיתוף")).icon("share"));
            Popover::new()
                .label(say("Share link", "שיתוף קישור"))
                .show(&r, |ui| {
                    ui.add(Text::new(say("Share link", "שיתוף קישור")).style(TextStyle::Label));
                    ui.add(
                        Toggle::new(&mut anyone).label(say("Anyone can view", "כולם יכולים לצפות")),
                    );
                });
            let r = ui.add(Button::secondary(say("Filters", "מסננים")).icon("filter"));
            if r.clicked() {
                open_sheet = Some(r.id);
            }
        });
    });
    let menus = Egui::new(|ui| {
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(Button::secondary(say("Actions", "פעולות")).icon("list"));
            if let Some(picked) = dropdown(&r, actions()) {
                said = picked;
            }
            let (rect, area) = ui.allocate_exact_size(egui::vec2(240.0, 44.0), Sense::click());
            photophore::widgets::hollow(ui, look, rect, 13.2, look.tokens.well);
            paint_text(
                ui.painter(),
                rect.center(),
                Align2::CENTER_CENTER,
                say("Right-click here", "לחיצה ימנית כאן"),
                TextStyle::Label,
                look.tokens.text,
            );
            if let Some(picked) = context_menu(&area, actions()) {
                said = picked;
            }
        });
    });
    let mut open_delete = None;
    let mut open_rename = None;
    let dialogs = Egui::new(|ui| {
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(Button::danger(say("Delete show", "מחיקת המופע")).icon("trash"));
            if r.clicked() {
                open_delete = Some(r.id);
            }
            let r = ui.add(Button::secondary(say("Rename", "שינוי שם")).icon("edit"));
            if r.clicked() {
                open_rename = Some(r.id);
            }
        });
    });
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Column::new()
                .gap(Space::S24)
                .align(Align::Start)
                .add(Text::new(say("Menus", "תפריטים")).style(TextStyle::Heading))
                .add(menus)
                .add(Text::new(say("Select", "בחירה")).style(TextStyle::Heading))
                .add(
                    Select::new(&mut gradient)
                        .option(0, say("Mesh", "רשת"))
                        .option(1, say("Linear", "ליניארי"))
                        .option(2, say("Aurora", "זוהר"))
                        .label(say("Gradient", "מעבר צבע")),
                )
                .add(Text::new(say("Dialogs", "דיאלוגים")).style(TextStyle::Heading))
                .add(dialogs)
                .add(Text::new(say("Popover and sheet", "חלונית ומגירה")).style(TextStyle::Heading))
                .add(floating)
                .add(Text::new(shown.as_str()).colour(look.tokens.muted))
                .show(ui);
        });
    if let Some(opener) = open_sheet {
        open_from(ui.ctx(), sheet_id, opener);
    }
    if let Some(answer) = Sheet::new(sheet_id)
        .title(say("Filters", "מסננים"))
        .close_label(say("Close", "סגירה"))
        .confirm(say("Apply", "החלה"))
        .show(ui.ctx(), |ui| {
            ui.add(
                Toggle::new(&mut lights_only)
                    .label(say("Only shows with lights", "רק מופעים עם תאורה")),
            );
            ui.add(Toggle::new(&mut drafts).label(say("Hide drafts", "הסתרת טיוטות")));
        })
    {
        said = format!("{answer:?}");
    }
    if let Some(opener) = open_delete {
        open_from(ui.ctx(), delete_id, opener);
    }
    if let Some(opener) = open_rename {
        open_from(ui.ctx(), rename_id, opener);
    }
    if let Some(answer) = Dialog::new(delete_id)
        .icon("trash")
        .title(say("Delete this show?", "למחוק את המופע?"))
        .text(say(
            "24 cues and their lights will be removed.",
            "24 רמזים והתאורה שלהם יימחקו.",
        ))
        .text(say("This cannot be undone.", "אי אפשר לבטל את הפעולה."))
        .danger(true)
        .confirm(say("Delete", "מחיקה"))
        .cancel(say("Cancel", "ביטול"))
        .show(ui.ctx())
    {
        said = format!("{answer:?}");
    }
    let mut name = d.name.clone();
    if let Some(answer) = Dialog::new(rename_id)
        .icon("edit")
        .title(say("Rename show", "שינוי שם המופע"))
        .text(say("Shown to the whole team.", "מוצג לכל הצוות."))
        .content(
            TextField::singleline(&mut name)
                .label(say("Show name", "שם המופע"))
                .desired_width(380.0),
        )
        .confirm(say("Save", "שמירה"))
        .cancel(say("Cancel", "ביטול"))
        .show(ui.ctx())
    {
        said = format!("{answer:?}");
    }
    let _ = Answer::Confirm;
    (d.gradient, d.name, d.said) = (gradient, name, said);
    (d.anyone, d.lights_only, d.drafts) = (anyone, lights_only, drafts);
    ui.ctx().data_mut(|data| data.insert_temp(id, d));
}

/// Where the whole-window page stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Place {
    Home,
    Shows,
    Scenes,
    Lights,
    Media,
    Mixer,
    Timeline,
}

/// The places in the sidebar's order: going down it is going forward.
const PLACES: [Place; 7] = [
    Place::Home,
    Place::Shows,
    Place::Scenes,
    Place::Lights,
    Place::Media,
    Place::Mixer,
    Place::Timeline,
];

/// What each place puts on the work (from the reading side and the top: x, y, w, h); the
/// second is the chosen one.
fn place_things(place: Place) -> &'static [(f32, f32, f32, f32)] {
    match place {
        Place::Home => &[
            (40.0, 140.0, 200.0, 130.0),
            (260.0, 140.0, 200.0, 130.0),
            (480.0, 140.0, 200.0, 130.0),
        ],
        Place::Shows => &[
            (60.0, 170.0, 190.0, 130.0),
            (300.0, 150.0, 170.0, 220.0),
            (110.0, 350.0, 150.0, 110.0),
        ],
        Place::Scenes => &[
            (40.0, 140.0, 150.0, 110.0),
            (210.0, 140.0, 150.0, 110.0),
            (380.0, 140.0, 150.0, 110.0),
            (40.0, 270.0, 150.0, 110.0),
            (210.0, 270.0, 150.0, 110.0),
            (380.0, 270.0, 150.0, 110.0),
        ],
        Place::Lights => &[
            (40.0, 160.0, 90.0, 90.0),
            (150.0, 160.0, 90.0, 90.0),
            (260.0, 160.0, 90.0, 90.0),
            (370.0, 160.0, 90.0, 90.0),
            (480.0, 160.0, 90.0, 90.0),
        ],
        Place::Media => &[
            (40.0, 140.0, 560.0, 56.0),
            (40.0, 212.0, 420.0, 56.0),
            (40.0, 284.0, 500.0, 56.0),
            (40.0, 356.0, 340.0, 56.0),
        ],
        Place::Mixer => &[
            (40.0, 140.0, 60.0, 260.0),
            (120.0, 140.0, 60.0, 260.0),
            (200.0, 140.0, 60.0, 260.0),
            (280.0, 140.0, 60.0, 260.0),
            (360.0, 140.0, 60.0, 260.0),
        ],
        Place::Timeline => &[
            (40.0, 150.0, 240.0, 60.0),
            (200.0, 226.0, 300.0, 60.0),
            (120.0, 302.0, 200.0, 60.0),
            (360.0, 378.0, 260.0, 60.0),
        ],
    }
}

/// What the whole-window page remembers between frames.
#[derive(Clone)]
struct WindowDemo {
    place: Place,
    folded: bool,
    tool: usize,
    x: f64,
    y: f64,
    query: String,
    level: f32,
    sync: bool,
    strobe: bool,
    gradient: usize,
    swatch: usize,
    colour: Color32,
}

/// The light's palette on the Window page (the board's).
const LIGHT_PALETTE: [Color32; 8] = [
    Color32::from_rgb(0x3e, 0x7d, 0xa0),
    Color32::from_rgb(0x8e, 0x7d, 0xbe),
    Color32::from_rgb(0xe4, 0xc1, 0xf9),
    Color32::from_rgb(0xd8, 0x8c, 0x9a),
    Color32::from_rgb(0xee, 0x60, 0x55),
    Color32::from_rgb(0xff, 0xd9, 0x7d),
    Color32::from_rgb(0x60, 0xd3, 0x94),
    Color32::from_rgb(0xa9, 0xde, 0xf9),
];

impl Default for WindowDemo {
    fn default() -> Self {
        Self {
            place: Place::Shows,
            folded: false,
            tool: 0,
            x: 248.0,
            y: 96.0,
            query: String::new(),
            level: 0.62,
            sync: true,
            strobe: false,
            gradient: 1,
            swatch: 0,
            colour: LIGHT_PALETTE[0],
        }
    }
}

/// The window Sagi chose (screen C), built from the kit: the sidebar, the work under the bar of
/// the page and the bar of tools (Plain, part of the page, since 7.12), and, in a wide window,
/// the inspector of the light that is chosen (Plain, row 37).
/// Screen C alone, filling `ui`: the window example's whole window.
pub fn window_screen(ui: &mut Ui) {
    let look = photophore::look(ui);
    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
    window_page(ui, &look);
}

fn window_page(ui: &mut Ui, look: &Look) {
    use photophore::layout::Spacer;
    use photophore::navigation::{
        Breadcrumbs, Inspector, Sidebar, ToolButton, ToolSeparator, Toolbar,
    };
    use photophore::palette::mix;
    use photophore::text::HexField;
    use photophore::widgets::{
        Button, ButtonRole, ControlSize, IconButton, Segmented, SegmentedSize, Slider, Swatches,
        Toggle, ToggleSize,
    };
    let t = look.tokens;
    let rtl = look.rtl;
    let say = |english: &'static str, hebrew: &'static str| if rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-window");
    let mut d = ui
        .ctx()
        .data_mut(|data| data.get_temp_mut_or_default::<WindowDemo>(id).clone());
    let full = ui.max_rect();
    // The columns, from the reading side: the sidebar, the work, and (wide) the settings.
    let side_w = if d.folded { 62.0 } else { 236.0 };
    let props_w = if full.width() - side_w >= 724.0 {
        276.0
    } else {
        0.0
    };
    let span = |from: f32, w: f32| {
        if rtl {
            Rect::from_min_max(
                pos2(full.right() - from - w, full.top()),
                pos2(full.right() - from, full.bottom()),
            )
        } else {
            Rect::from_min_max(
                pos2(full.left() + from, full.top()),
                pos2(full.left() + from + w, full.bottom()),
            )
        }
    };
    let side = span(0.0, side_w);
    let work = span(side_w, full.width() - side_w - props_w);
    let mut props = span(full.width() - props_w, props_w);
    // At the window's top (the window example), the bars are its title bar (Unified): the page
    // bar runs to the far edge, where Windows' buttons stand, and the settings start under it.
    let titled = full.top() <= ui.ctx().content_rect().top() + 0.5;
    let bar_span = if titled && props_w > 0.0 {
        work.union(props)
    } else {
        work
    };
    if titled && props_w > 0.0 {
        props.min.y += 52.0;
    }
    ui.painter().line_segment(
        [
            pos2(full.left(), full.top()),
            pos2(full.right(), full.top()),
        ],
        Stroke::new(1.0, t.line),
    );

    // The work: a few things on it, one of them chosen.
    ui.painter().rect_filled(
        work,
        0.0,
        mix(
            mix(t.bg, Color32::BLACK, 0.04),
            mix(t.bg, Color32::BLACK, 0.25),
            look.night,
        ),
    );
    // Each place has its own work, and going to another place moves it along (row 59): down
    // the sidebar is forward.
    let mut work_ui = ui.new_child(UiBuilder::new().max_rect(work));
    Pages::new(&d.place)
        .order(|p: &Place| PLACES.iter().position(|q| q == p).unwrap_or(0) as i64)
        .id_salt("photophore-gallery-window-work")
        .show(&mut work_ui, |ui, place| {
            let (page, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), work.height()),
                Sense::hover(),
            );
            for (i, &(dx, dy, w, h)) in place_things(*place).iter().enumerate() {
                let x = if rtl {
                    page.right() - dx - w
                } else {
                    page.left() + dx
                };
                let shape =
                    Rect::from_min_size(pos2(x, page.top() + 98.0 + dy - 110.0), egui::vec2(w, h))
                        .intersect(page.shrink(8.0));
                if shape.width() < 40.0 || shape.height() < 40.0 {
                    continue;
                }
                let fill = if i == 1 {
                    mix(t.surface, t.accent, 0.5)
                } else {
                    t.surface
                };
                ui.painter().add(Shape::convex_polygon(
                    outline(shape, 18.0, look.softness),
                    fill,
                    Stroke::NONE,
                ));
                if i == 1 {
                    let edge = mix(t.accent, mix(t.accent, Color32::WHITE, 0.3), look.night);
                    ui.painter().add(Shape::closed_line(
                        outline(shape.expand(5.0), 22.0, look.softness),
                        Stroke::new(1.5, edge),
                    ));
                }
            }
        });
    // The bar of the page and the bar of tools, floating over the work.
    let steps = [say("Shows", "מופעים"), say("Friday night", "ערב שישי")];
    let bar = Rect::from_min_size(bar_span.min, egui::vec2(bar_span.width(), 52.0));
    Toolbar::new()
        .height(52.0)
        .title_bar(true)
        .add(Breadcrumbs::new(&steps))
        .add(Spacer::grow())
        .add(ToolButton::new("undo", say("Undo", "ביטול")))
        .add(ToolButton::new("redo", say("Redo", "חזרה")))
        .add(ToolButton::new("share", say("Share", "שיתוף")))
        .add(Spacer::fixed(Space::S8))
        .add(Button::new(say("Publish", "פרסום")).size(ControlSize::Medium))
        .show(ui, bar);
    let tools = [
        ("cursor", say("Select", "בחירה")),
        ("text", say("Text", "טקסט")),
        ("shapes", say("Shapes", "צורות")),
        ("bezier", say("Curve", "עקומה")),
    ];
    let mut tool_bar = Toolbar::new().height(46.0);
    for (i, (icon, label)) in tools.into_iter().enumerate() {
        tool_bar = tool_bar.add(ToolButton::new(icon, label).chosen(d.tool == i));
    }
    tool_bar
        .add(ToolSeparator)
        .add(ToolButton::new(
            "eyedropper",
            say("Pick a colour", "דוגם צבע"),
        ))
        .add(ToolButton::new("ruler", say("Measure", "מדידה")))
        .show(
            ui,
            Rect::from_min_size(
                pos2(work.left(), bar.bottom()),
                egui::vec2(work.width(), 46.0),
            ),
        );

    // The sidebar.
    let footer = Row::new()
        .align(Align::Center)
        .add(Text::new("Maya").style(TextStyle::Label))
        .add(Spacer::grow())
        .add(
            IconButton::new("settings", say("Settings", "הגדרות"))
                .role(ButtonRole::Quiet)
                .size(ControlSize::Small),
        );
    {
        let mut sidebar = Sidebar::new(&mut d.place)
            .app("waveform", "Noctiluca")
            .title_bar(true)
            .folded(&mut d.folded)
            .fold_labels(
                say("Fold the sidebar", "קיפול סרגל הצד"),
                say("Open the sidebar", "פתיחת סרגל הצד"),
            )
            .search(&mut d.query, say("Search", "חיפוש"))
            .section(say("Library", "ספרייה"))
            .row(Place::Home, "home", say("Home", "בית"))
            .row(Place::Shows, "layers", say("Shows", "מופעים"))
            .count(24)
            .row(Place::Scenes, "grid", say("Scenes", "סצנות"))
            .row(Place::Lights, "bulb", say("Lights", "פנסים"))
            .row(Place::Media, "music", say("Media", "מדיה"))
            .section(say("Tools", "כלים"))
            .row(Place::Mixer, "equalizer", say("Mixer", "מיקסר"))
            .row(Place::Timeline, "timeline", say("Timeline", "ציר זמן"))
            .count(3)
            .footer(footer);
        Piece::show(&mut sidebar, ui, id.with("sidebar"), side);
    }

    // The inspector of the light that is chosen, in a wide window (Plain): a fine line toward
    // the work, sections that fold.
    if props_w > 0.0 {
        let mut column = ui.new_child(egui::UiBuilder::new().max_rect(props));
        let WindowDemo {
            x,
            y,
            level,
            sync,
            strobe,
            gradient,
            swatch,
            colour,
            ..
        } = &mut d;
        let names = [
            say("Blue", "כחול"),
            say("Violet", "סגול"),
            say("Lilac", "לילך"),
            say("Rose", "ורד"),
            say("Red", "אדום"),
            say("Sun", "שמש"),
            say("Green", "ירוק"),
            say("Sky", "תכלת"),
        ];
        let accent = t.accent;
        Inspector::new("photophore-gallery-light")
            .head(
                "spotlight",
                say("Light 12", "פנס 12"),
                say("Moving head", "ראש נע"),
            )
            .more(say("More", "עוד"))
            .section(say("Position", "מיקום"), |ui| {
                Row::new()
                    .gap(Space::S8)
                    .add(
                        photophore::text::NumberField::new(x)
                            .label("X")
                            .width(118.0),
                    )
                    .add(
                        photophore::text::NumberField::new(y)
                            .label("Y")
                            .width(118.0),
                    )
                    .show(ui);
            })
            .section(say("Colour", "צבע"), |ui| {
                // A swatch sets the colour; a hex typed chooses its swatch, or none. (The field
                // 36 under the swatches' top, as the board.)
                ui.spacing_mut().item_spacing.y = 0.0;
                if ui
                    .add(Swatches::new(swatch, &LIGHT_PALETTE).names(&names))
                    .changed()
                {
                    *colour = LIGHT_PALETTE[*swatch];
                }
                ui.add_space(12.0);
                let hex = HexField::new(colour)
                    .label(say("Colour", "צבע"))
                    .eyedropper(say("Pick from the screen", "דגימה מהמסך"))
                    .show(ui);
                if hex.eyedropper {
                    *colour = accent;
                }
                if hex.response.changed() || hex.eyedropper {
                    *swatch = LIGHT_PALETTE
                        .iter()
                        .position(|c| c == colour)
                        .unwrap_or(usize::MAX);
                }
            })
            .section(say("Intensity", "עוצמה"), |ui| {
                // The Bar, with its value at the end (as the board).
                let percent = format!("{}%", (*level * 100.0).round() as i32);
                Row::new()
                    .align(Align::Center)
                    .add(
                        Slider::new(level, 0.0..=1.0)
                            .length(198.0)
                            .label(say("Intensity", "עוצמה")),
                    )
                    .add(Spacer::grow())
                    .add(Text::new(&percent).style(TextStyle::Label))
                    .show(ui);
            })
            .section(say("Behaviour", "התנהגות"), |ui| {
                // As the board: the words at the start and a switch (40×24) at the end, rows 36
                // apart; the choice across the whole width, 34 high, 72 under the top.
                ui.spacing_mut().item_spacing.y = 0.0;
                let w = ui.available_width();
                // (The rows' places set here: 28 high, 36 apart, the choice 72 under the top.)
                let (all, _) = ui.allocate_exact_size(egui::vec2(w, 72.0), Sense::hover());
                // (In a Ui of their own: egui's `put` moves its Ui's cursor to what it put.)
                let mut rows = ui.new_child(UiBuilder::new().max_rect(all));
                for (i, (on, label)) in [
                    (sync, say("Sync to the music", "סנכרון למוזיקה")),
                    (strobe, say("Strobe", "הבהוב")),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = Rect::from_min_size(
                        all.min + egui::vec2(0.0, i as f32 * 36.0),
                        egui::vec2(w, 28.0),
                    );
                    let end = if rtl {
                        row.left() + 20.0
                    } else {
                        row.right() - 20.0
                    };
                    rows.put(
                        Rect::from_center_size(pos2(end, row.center().y), egui::vec2(40.0, 24.0)),
                        Toggle::new(on).size(ToggleSize::Compact).name(label),
                    );
                    let words = if rtl {
                        Rect::from_x_y_ranges(row.left() + 48.0..=row.right(), row.y_range())
                    } else {
                        Rect::from_x_y_ranges(row.left()..=row.right() - 48.0, row.y_range())
                    };
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Center)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Center)
                    };
                    rows.new_child(UiBuilder::new().max_rect(words).layout(layout))
                        .add(Text::new(label));
                }
                ui.add(
                    Segmented::new(gradient)
                        .size(SegmentedSize::Compact)
                        .width(w)
                        .item(0, say("Mesh", "רשת"))
                        .item(1, say("Linear", "ליניארי"))
                        .item(2, say("Aurora", "זוהר")),
                );
            })
            .show(&mut column);
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, d));
}

/// What the input page remembers between frames.
#[derive(Clone)]
struct InputDemo {
    query: String,
    x: f64,
    copies: f64,
    width: f64,
    date: photophore::text::Date,
    from: photophore::text::Date,
    to: photophore::text::Date,
    hour: u8,
    minute: u8,
    said: String,
    font: usize,
    low: f32,
    high: f32,
    tags: Vec<String>,
    seeded: bool,
    keys: Option<egui::KeyboardShortcut>,
}

impl Default for InputDemo {
    fn default() -> Self {
        let d = |m, day| {
            photophore::text::Date::new(2027, m, day).unwrap_or(photophore::text::Date {
                year: 2027,
                month: 1,
                day: 1,
            })
        };
        Self {
            query: String::new(),
            x: 248.0,
            copies: 3.0,
            width: 240.0,
            date: d(6, 17),
            from: d(6, 12),
            to: d(6, 17),
            hour: 22,
            minute: 30,
            said: String::new(),
            font: 0,
            low: 40.0,
            high: 120.0,
            tags: Vec::new(),
            seeded: false,
            keys: Some(egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::P,
            )),
        }
    }
}

/// The input pieces of phase 2: search, numbers, the stepper, dates, time, and the command
/// palette (Cmd+K, or the button).
fn input_page(ui: &mut Ui, look: &Look) {
    use photophore::overlay::{Combobox, Command, CommandPalette, open};
    use photophore::text::{
        Calendar, Date, DatePicker, NumberField, SearchField, ShortcutField, StepperLook, TagField,
        TimeField,
    };
    use photophore::widgets::{Button, FileDrop, RangeSlider};
    let say = |english: &'static str, hebrew: &'static str| if look.rtl { hebrew } else { english };
    let id = Id::unique("photophore-gallery-input");
    let mut d = ui
        .ctx()
        .data_mut(|data| data.get_temp_mut_or_default::<InputDemo>(id).clone());
    let calendar = || {
        if look.rtl {
            Calendar::hebrew()
        } else {
            Calendar::english()
        }
    };
    let today = Date::new(2027, 6, 4).unwrap_or(d.date);
    let palette_id = id.with("palette");
    let mut open_palette = false;
    let shown = if d.said.is_empty() {
        " ".to_owned()
    } else {
        d.said.clone()
    };
    if !d.seeded {
        d.seeded = true;
        d.tags = vec![
            say("Techno", "טכנו").to_owned(),
            say("House", "האוס").to_owned(),
        ];
    }
    let mut dropped: Option<String> = None;
    let files = Egui::new(|ui| {
        ui.set_width(380.0);
        let got = FileDrop::new(
            say("Drop files here", "גררו קבצים לכאן"),
            say("Drop to add", "שחררו כדי להוסיף"),
        )
        .choose(say("or choose files", "או בחרו קבצים"))
        .height(160.0)
        .show(ui);
        if let Some(f) = got.files.first() {
            dropped = Some(f.path().display().to_string());
        }
    });
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Column::new()
                .gap(Space::S16)
                .align(Align::Start)
                .add(Text::new(say("Search", "חיפוש")).style(TextStyle::Heading))
                .add(
                    SearchField::new(&mut d.query)
                        .hint(say("Search shows", "חיפוש מופעים"))
                        .width(280.0),
                )
                .add(Text::new(say("Numbers", "מספרים")).style(TextStyle::Heading))
                .add(NumberField::new(&mut d.x).label("X").range(0.0..=1000.0))
                .add(
                    NumberField::new(&mut d.copies)
                        .label(say("Copies", "עותקים"))
                        .range(1.0..=99.0)
                        .stepper(true),
                )
                .add(
                    NumberField::new(&mut d.width)
                        .label(say("Width", "רוחב"))
                        .unit("px")
                        .range(0.0..=2000.0)
                        .step(8.0)
                        .stepper(true)
                        .stepper_look(StepperLook::Ends),
                )
                .add(Text::new(say("Choices", "בחירה")).style(TextStyle::Heading))
                .add(
                    Combobox::new(&mut d.font)
                        .option(0usize, "Manrope")
                        .option(1, "Mandali")
                        .option(2, "Manjari")
                        .option(3, "Inter")
                        .option(4, "Assistant")
                        .option(5, "Rubik")
                        .label(say("Font", "גופן"))
                        .hint(say("Search fonts", "חיפוש גופנים"))
                        .empty(say("Nothing found", "לא נמצא")),
                )
                .add(Text::new(say("Range", "טווח")).style(TextStyle::Heading))
                .add(
                    RangeSlider::new(&mut d.low, &mut d.high, 0.0..=200.0)
                        .step(5.0)
                        .label(say("Price", "מחיר"))
                        .names(say("Minimum", "מינימום"), say("Maximum", "מקסימום"))
                        .value_text(|v| format!("₪{v:.0}")),
                )
                .add(Text::new(say("Tags", "תגיות")).style(TextStyle::Heading))
                .add(
                    TagField::new(&mut d.tags)
                        .label(say("Genres", "ז'אנרים"))
                        .hint(say("Add a genre", "הוספת ז'אנר"))
                        .remove_name(move |t| {
                            if look.rtl {
                                format!("הסרת {t}")
                            } else {
                                format!("Remove {t}")
                            }
                        })
                        .width(380.0),
                )
                .add(Text::new(say("Shortcut", "קיצור מקשים")).style(TextStyle::Heading))
                .add(
                    ShortcutField::new(&mut d.keys)
                        .label(say("Play and pause", "ניגון והשהיה"))
                        .listening(say("Press keys…", "הקישו צירוף מקשים…")),
                )
                .add(Text::new(say("Files", "קבצים")).style(TextStyle::Heading))
                .add(files)
                .add(Text::new(say("Dates", "תאריכים")).style(TextStyle::Heading))
                .add(
                    DatePicker::new(&mut d.date)
                        .calendar(calendar())
                        .today(today)
                        .label(say("Show date", "תאריך המופע"))
                        .width(280.0),
                )
                .add(
                    DatePicker::range(&mut d.from, &mut d.to)
                        .calendar(calendar())
                        .today(today)
                        .label(say("Tour", "סיבוב הופעות"))
                        .width(280.0),
                )
                .add(
                    TimeField::new(&mut d.hour, &mut d.minute)
                        .calendar(calendar())
                        .label(say("Doors open", "פתיחת דלתות")),
                )
                .add(Text::new(say("Commands", "פקודות")).style(TextStyle::Heading))
                .add(Egui::new(|ui| {
                    if ui
                        .add(Button::secondary(say(
                            "Open the palette",
                            "פתיחת לוח הפקודות",
                        )))
                        .clicked()
                    {
                        open_palette = true;
                    }
                }))
                .add(Text::new(shown.as_str()).colour(look.tokens.muted))
                .show(ui);
        });
    if open_palette {
        open(ui.ctx(), palette_id);
    }
    let picked = CommandPalette::new(palette_id)
        .hints(
            say("Move", "מעבר"),
            say("Open", "פתיחה"),
            say("Close", "סגירה"),
        )
        .empty(say("Nothing found", "לא נמצא"))
        .label(say("Commands", "פקודות"))
        .command(
            Command::new("save", say("Save show", "שמירת מופע"))
                .icon("check")
                .shortcut("S")
                .group(say("Actions", "פעולות")),
        )
        .command(
            Command::new("copy", say("Save as a copy", "שמירה כעותק"))
                .icon("copy")
                .group(say("Actions", "פעולות")),
        )
        .command(
            Command::new("export", say("Export show", "ייצוא מופע"))
                .icon("upload")
                .shortcut("E")
                .group(say("Actions", "פעולות")),
        )
        .command(
            Command::new("scenes", say("Saved scenes", "סצנות שמורות"))
                .icon("layers")
                .group(say("Go to", "מעבר אל")),
        )
        .command(
            Command::new("lights", say("Lights", "פנסים"))
                .icon("bulb")
                .group(say("Go to", "מעבר אל")),
        )
        .command(
            Command::new("settings", say("Settings", "הגדרות"))
                .icon("settings")
                .group(say("Go to", "מעבר אל")),
        )
        .show(ui.ctx());
    if let Some(p) = picked {
        d.said = p;
    }
    if let Some(f) = dropped {
        d.said = f;
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, d));
}

/// People (rows 39 and 41): avatars at the board's sizes, a group, the team on a card, blob
/// characters, and an empty state.
fn people_page(ui: &mut Ui, look: &Look) {
    use photophore::people::{Avatar, AvatarGroup};
    use photophore::widgets::{Badge, Tone};
    let t = &look.tokens;
    // From the reading side, as the skill asks of apps.
    let (along, back) = if look.rtl {
        (
            egui::Layout::right_to_left(egui::Align::Center),
            egui::Layout::left_to_right(egui::Align::Center),
        )
    } else {
        (
            egui::Layout::left_to_right(egui::Align::Center),
            egui::Layout::right_to_left(egui::Align::Center),
        )
    };
    egui::ScrollArea::vertical().show(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "sizes", t.muted);
        let names = ["Maya", "Noam", "דנה לוי", "Tal Katz"];
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 60.0), along, |ui| {
            for (i, size) in [24.0, 32.0, 40.0, 56.0].into_iter().enumerate() {
                ui.add(Avatar::of_name(names[i]).size(size).here(i >= 2));
                ui.add_space(16.0);
            }
        });
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "a group", t.muted);
        let team: Vec<Avatar> = ["Maya", "Noam", "דנה לוי", "Tal Katz", "Roni", "Lior", "Gal"]
            .iter()
            .map(|n| Avatar::of_name(n))
            .collect();
        ui.add(AvatarGroup::new(&team));
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "the team", t.muted);
        let card = Rect::from_min_size(
            ui.cursor().min,
            vec2(ui.available_width().min(420.0), 3.0 * 56.0 + 8.0),
        );
        photophore::surface::surface(ui, look, card, 20.0, Role::Raised, 0.3);
        for (i, (name, role, tone, here)) in [
            ("Maya", "Owner", Tone::Accent, true),
            ("Noam", "Editor", Tone::Plain, true),
            ("דנה לוי", "Viewer", Tone::Plain, false),
        ]
        .into_iter()
        .enumerate()
        {
            let cy = card.top() + 4.0 + 28.0 + i as f32 * 56.0;
            let row = Rect::from_min_max(
                pos2(card.left() + 16.0, cy - 22.0),
                pos2(card.right() - 16.0, cy + 22.0),
            );
            let mut inside = ui.new_child(UiBuilder::new().max_rect(row).layout(along));
            inside.add(Avatar::of_name(name).size(38.0).here(here).on(t.surface));
            inside.add_space(12.0);
            inside.vertical(|ui| {
                ui.add(Text::new(name).style(TextStyle::Label));
                ui.add(
                    Text::new(if here { "Here now" } else { "Seen yesterday" })
                        .style(TextStyle::Caption)
                        .colour(t.muted),
                );
            });
            inside.with_layout(back, |ui| {
                ui.add(Badge::new(role).tone(tone));
            });
            if i < 2 {
                // From after the avatar to the far end: the other way in Hebrew.
                let (from, to) = if look.rtl {
                    (card.right() - 66.0, card.left() + 16.0)
                } else {
                    (card.left() + 66.0, card.right() - 16.0)
                };
                ui.painter().line_segment(
                    [pos2(from, cy + 28.0), pos2(to, cy + 28.0)],
                    Stroke::new(1.0, t.line.gamma_multiply(0.7)),
                );
            }
        }
        ui.allocate_rect(card, Sense::hover());
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "blob characters", t.muted);
        for row in 0..3 {
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 50.0), along, |ui| {
                for col in 0..10 {
                    ui.add(Avatar::blob(row * 10 + col).size(44.0));
                    ui.add_space(6.0);
                }
            });
            ui.add_space(6.0);
        }
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "empty", t.muted);
        ui.allocate_ui(vec2(ui.available_width().min(420.0), 240.0), |ui| {
            photophore::feedback::EmptyState::new("layers", "No shows yet")
                .detail("A show holds your cues and lights.")
                .action("New show", "plus")
                .show(ui);
        });
    });
}

/// Data (rows 34, 42): the board's shows table (Lines), a short list in a card (Hollow), a long
/// list of ten thousand rows, and the chart board's tiles, bars and lines.
fn data_page(ui: &mut Ui, look: &Look) {
    use photophore::data::{Column, Order, Table, TableLook};
    use photophore::widgets::Tone;
    let t = &look.tokens;
    const SHOWS: [(&str, &str, Tone, u32); 6] = [
        ("Friday night", "Live", Tone::Good, 128),
        ("Warehouse set", "Draft", Tone::Plain, 132),
        ("Sunrise", "Live", Tone::Good, 122),
        ("Rehearsal 3", "Paused", Tone::Care, 126),
        ("Open air", "Failed", Tone::Bad, 130),
        ("ליל שישי", "Beta", Tone::Accent, 128),
    ];
    #[derive(Clone, Default)]
    struct Kept {
        chosen: Vec<usize>,
        sorted: Option<(usize, Order)>,
        short: Vec<usize>,
        long: Vec<usize>,
    }
    let kept_id = Id::unique("gallery-data");
    let mut kept: Kept = ui.ctx().data(|d| d.get_temp(kept_id)).unwrap_or_default();
    // The app sorts its own rows by the table's sort.
    let mut order: Vec<usize> = (0..SHOWS.len()).collect();
    if let Some((column, way)) = kept.sorted {
        order.sort_by(|a, b| {
            let (x, y) = (SHOWS[*a], SHOWS[*b]);
            let o = match column {
                0 => x.0.cmp(y.0),
                1 => x.1.cmp(y.1),
                _ => x.3.cmp(&y.3),
            };
            if way == Order::Down { o.reverse() } else { o }
        });
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "lines", t.muted);
        ui.allocate_ui(vec2(ui.available_width().min(640.0), 340.0), |ui| {
            Table::new("gallery-shows", SHOWS.len())
                .column(Column::text("Show").grow())
                .column(Column::badge("Status").width(110.0))
                .column(Column::number("BPM").width(70.0))
                .column(Column::action())
                .chosen(&mut kept.chosen)
                .sorted(&mut kept.sorted)
                .order(&order)
                .show(ui, |cell| {
                    let (name, status, tone, bpm) = SHOWS[cell.item];
                    match cell.column {
                        0 => cell.text(name),
                        1 => cell.badge(status, tone),
                        2 => cell.number(&bpm.to_string()),
                        _ => cell.icon("more", "More"),
                    }
                });
        });
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "hollow, in a card", t.muted);
        let width = ui.available_width().min(420.0);
        let short = Table::new("gallery-short", 4)
            .look(TableLook::Hollow)
            .column(Column::text("Cue").grow())
            .column(Column::number("Bar").width(50.0))
            .chosen(&mut kept.short);
        let card = Rect::from_min_size(ui.cursor().min, vec2(width, short.height() + 24.0));
        photophore::surface::surface(ui, look, card, 20.0, Role::Raised, 0.3);
        let mut inside = ui.new_child(UiBuilder::new().max_rect(card.shrink(12.0)));
        short.show(&mut inside, |cell| {
            let cues = [
                ("Opening", "1"),
                ("Lights up", "9"),
                ("Drop", "33"),
                ("Encore", "97"),
            ];
            if cell.column == 0 {
                cell.text(cues[cell.row].0)
            } else {
                cell.number(cues[cell.row].1)
            }
        });
        ui.allocate_rect(card, Sense::hover());
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "ten thousand rows", t.muted);
        ui.allocate_ui(vec2(ui.available_width().min(640.0), 320.0), |ui| {
            Table::new("gallery-long", 10_000)
                .column(Column::text("Take").grow())
                .column(Column::number("Length").width(90.0))
                .chosen(&mut kept.long)
                .max_height(300.0)
                .show(ui, |cell| {
                    if cell.column == 0 {
                        cell.text(&format!("Take {}", cell.row + 1))
                    } else {
                        cell.number(&format!("{}:{:02}", 2 + cell.row % 5, cell.row * 7 % 60))
                    }
                });
        });
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "charts and number tiles", t.muted);
        {
            use photophore::data::{BarChart, LineChart, Stat};
            let grouped = |v: f32| {
                let n = v.round() as i64;
                let digits = n.abs().to_string();
                let mut out = String::new();
                for (i, c) in digits.chars().enumerate() {
                    if i > 0 && (digits.len() - i).is_multiple_of(3) {
                        out.push(',');
                    }
                    out.push(c);
                }
                if n < 0 { format!("-{out}") } else { out }
            };
            let width = ui.available_width().min(440.0);
            let half = (width - 14.0) / 2.0;
            let top = ui.cursor().min;
            let rtl = look.rtl;
            for (i, (what, figure, moved, tone, trend)) in [
                (
                    "Plays",
                    "12,480",
                    "+8%",
                    Tone::Good,
                    [30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0],
                ),
                (
                    "Errors",
                    "3",
                    "-2",
                    Tone::Bad,
                    [80.0, 60.0, 66.0, 40.0, 46.0, 28.0, 20.0],
                ),
            ]
            .into_iter()
            .enumerate()
            {
                // The first tile at the reading start.
                let k = if rtl { 1 - i } else { i } as f32;
                let tile =
                    Rect::from_min_size(top + vec2(k * (half + 14.0), 0.0), vec2(half, 104.0));
                ui.new_child(UiBuilder::new().max_rect(tile)).add(
                    Stat::new(what, figure)
                        .moved(moved, tone)
                        .trend(&trend)
                        .colour(i),
                );
            }
            ui.allocate_rect(Rect::from_min_size(top, vec2(width, 104.0)), Sense::hover());
            ui.add_space(16.0);
            ui.allocate_ui(vec2(width, 210.0), |ui| {
                ui.add(
                    BarChart::new(&[1055.0, 1456.0, 1255.0, 1858.0, 2310.0, 1657.0, 904.0])
                        .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                        .title("Plays this week")
                        .format(grouped),
                );
            });
            ui.add_space(16.0);
            ui.allocate_ui(vec2(width, 190.0), |ui| {
                ui.add(
                    LineChart::new()
                        .title("This month")
                        .series(
                            "Shows",
                            &[
                                20.0, 28.0, 24.0, 40.0, 46.0, 42.0, 60.0, 56.0, 70.0, 78.0, 74.0,
                                90.0,
                            ],
                        )
                        .series(
                            "Lights",
                            &[
                                50.0, 44.0, 52.0, 48.0, 36.0, 42.0, 30.0, 38.0, 34.0, 26.0, 32.0,
                                22.0,
                            ],
                        ),
                );
            });
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(kept_id, kept));
}

/// The node graph (Band, row 43): the board's patch, which the page keeps and changes as the
/// graph asks.
fn graph_page(ui: &mut Ui, look: &Look) {
    use photophore::graph::{Change, Chosen, End, Graph, Node, Port, View, Wire};
    let _ = look;
    #[derive(Clone)]
    struct Kept {
        at: Vec<(u64, egui::Pos2)>,
        wires: Vec<Wire>,
        view: View,
        chosen: Chosen,
    }
    let kept_id = Id::unique("gallery-graph");
    let mut kept: Kept = ui
        .ctx()
        .data(|d| d.get_temp(kept_id))
        .unwrap_or_else(|| Kept {
            at: vec![
                (1, pos2(24.0, 40.0)),
                (2, pos2(24.0, 300.0)),
                (3, pos2(168.0, 110.0)),
                (4, pos2(312.0, 200.0)),
            ],
            wires: vec![
                Wire::new(End::new(1, 0), End::new(3, 0)),
                Wire::new(End::new(3, 0), End::new(4, 0)),
                Wire::new(End::new(2, 0), End::new(4, 1)),
            ],
            view: View::default(),
            chosen: Chosen {
                nodes: vec![4],
                wires: Vec::new(),
            },
        });
    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    // What each node is; where it is, the page keeps.
    let describe = |id: u64| -> Option<Node<'static>> {
        Some(match id {
            1 => Node::new(1, "Audio in")
                .icon("mic")
                .colour(rgb(0x60d394))
                .output(Port::new("Sound", "audio")),
            2 => Node::new(2, "Slow wave")
                .icon("sine")
                .colour(rgb(0xffd97d))
                .output(Port::new("Value", "number")),
            3 => Node::new(3, "Beat")
                .icon("pulse")
                .colour(rgb(0xee6055))
                .input(Port::new("Sound", "audio"))
                .output(Port::new("Beat", "pulse"))
                .output(Port::new("Tempo", "number")),
            4 => Node::new(4, "Colour")
                .icon("colours")
                .colour(rgb(0x8e7dbe))
                .input(Port::new("Beat", "pulse"))
                .input(Port::new("Shift", "number"))
                .output(Port::new("Colour", "colour")),
            _ => return None,
        })
    };
    let nodes: Vec<Node<'static>> = kept
        .at
        .iter()
        .filter_map(|(id, at)| Some(describe(*id)?.at(*at)))
        .collect();
    let out = Graph::new("gallery-graph")
        .name("Patch")
        .view(&mut kept.view)
        .chosen(&mut kept.chosen)
        .show(ui, &nodes, &kept.wires);
    // The page is the app here: it makes what the graph asks for.
    for change in out.changes {
        match change {
            Change::Moved { node, to } => {
                if let Some((_, p)) = kept.at.iter_mut().find(|(n, _)| *n == node) {
                    *p = to;
                }
            }
            Change::Connect(w) => kept.wires.push(w),
            Change::Disconnect(w) => kept.wires.retain(|x| *x != w),
            Change::Delete { nodes, wires } => {
                kept.at.retain(|(n, _)| !nodes.contains(n));
                kept.wires.retain(|w| !wires.contains(w));
            }
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(kept_id, kept));
}
