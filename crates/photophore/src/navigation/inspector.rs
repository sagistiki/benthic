//! The inspector (row 37, Plain): the properties of whatever is chosen, part of the page, set
//! off from the work by a fine line at its start, a fine line between its sections, each of
//! which folds by its chevron. The controls in it are the kit's own.

use std::hash::Hash;

use egui::{
    Align, Align2, Color32, Id, Layout, Rect, Response, Sense, Shape, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::palette::{contrast, mix};
use crate::text::paint_line_in;
use crate::theme::Look;
use crate::widgets::{control, focus_ring};

/// In from either side; the head's top; the tile; a section's title row; after a section.
const PAD: f32 = 16.0;
const HEAD_TOP: f32 = 14.0;
const TILE: f32 = 32.0;
const TITLE_ROW: f32 = 34.0;
const AFTER: f32 = 12.0;
/// The chevron's middle from the end and its icon; the "more" button's; their targets.
const CHEVRON_AT: f32 = 23.0;
const CHEVRON: f32 = 13.0;
const MORE_AT: f32 = 24.0;
const MORE: f32 = 16.0;
const TARGET: f32 = 30.0;

/// A quiet icon button of the inspector, at the board's icon size: a wash under the pointer,
/// the icon muted (the text's ink under the pointer), the kit's focus ring.
#[allow(clippy::too_many_arguments)]
fn quiet_icon(
    ui: &mut Ui,
    look: &Look,
    quiet: Color32,
    id: Id,
    centre: egui::Pos2,
    icon: &str,
    size: f32,
    label: &str,
    expanded: Option<bool>,
) -> Response {
    let t = look.tokens;
    let rect = Rect::from_center_size(centre, Vec2::splat(TARGET));
    let (response, state) = control(ui, id, rect, true);
    if ui.is_rect_visible(rect) {
        if state.hover > 0.01 {
            ui.painter().add(Shape::convex_polygon(
                crate::shape::outline(rect, 9.0, look.softness),
                mix(t.bg, t.text, 0.07 * state.hover),
                Stroke::NONE,
            ));
        }
        crate::icon::Icon::new(icon).paint_on(
            ui.painter(),
            Rect::from_center_size(centre, Vec2::splat(size)),
            mix(quiet, t.text, state.hover),
            look.rtl,
        );
        if state.focus {
            focus_ring(ui, look, rect.shrink(3.5), 5.5);
        }
    }
    let label = label.to_owned();
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    if let Some(open) = expanded {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_expanded(open));
    }
    response
}

type Body<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

struct Section<'a> {
    title: &'a str,
    open: bool,
    body: Body<'a>,
}

/// What happened in a frame of the inspector.
pub struct InspectorResponse {
    pub response: Response,
    /// Its "more" button was pressed.
    pub more: bool,
}

/// `Inspector::new("light").head("spotlight", "Light 12", "Moving head").section("Position", |ui| ..).show(ui)`.
pub struct Inspector<'a> {
    salt: u64,
    head: Option<(&'a str, &'a str, &'a str)>,
    more: Option<&'a str>,
    sections: Vec<Section<'a>>,
}

impl<'a> Inspector<'a> {
    pub fn new(id_salt: impl Hash) -> Self {
        use std::hash::Hasher;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        id_salt.hash(&mut h);
        Self {
            salt: h.finish(),
            head: None,
            more: None,
            sections: Vec::new(),
        }
    }
    /// What is chosen: its icon on a tinted tile, its name, a line under it.
    pub fn head(self, icon: &'a str, title: &'a str, detail: &'a str) -> Self {
        Self {
            head: Some((icon, title, detail)),
            ..self
        }
    }
    /// A "more" button at the head's end, read as `label`.
    pub fn more(self, label: &'a str) -> Self {
        Self {
            more: Some(label),
            ..self
        }
    }
    /// A section, open; its chevron folds it.
    pub fn section(mut self, title: &'a str, body: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.sections.push(Section {
            title,
            open: true,
            body: Box::new(body),
        });
        self
    }
    /// A section that starts folded.
    pub fn section_folded(mut self, title: &'a str, body: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.sections.push(Section {
            title,
            open: false,
            body: Box::new(body),
        });
        self
    }

    pub fn show(self, ui: &mut Ui) -> InspectorResponse {
        let id: Id = ui.make_persistent_id(("photophore-inspector", self.salt));
        let look = crate::look(ui);
        let t = look.tokens;
        let (rtl, night) = (look.rtl, look.night);
        let area = ui.available_rect_before_wrap();
        let ground = t.bg;
        let painter = ui.painter().clone();
        // From the reading start: `x(d)` is `d` in from the start, `end(d)` `d` in from the end.
        let x = |d: f32| {
            if rtl {
                area.right() - d
            } else {
                area.left() + d
            }
        };
        let start_anchor = if rtl {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        // The quiet words, deepened where they would not read at 4.5:1.
        let mut quiet = t.muted;
        let mut k = 0.0;
        while contrast(quiet, ground) < 4.5 && k < 1.0 {
            k += 0.05;
            quiet = mix(t.muted, t.text, k);
        }
        // Words from the start, cut where their room ends (and the check told so).
        let words = |ui: &Ui,
                     at: egui::Pos2,
                     text: &str,
                     size: f32,
                     weight: u16,
                     ink: Color32,
                     room: f32,
                     salt: (&str, &str)| {
            let room = room.max(0.0);
            let span = if rtl {
                Rect::from_x_y_ranges(at.x - room..=at.x, area.y_range())
            } else {
                Rect::from_x_y_ranges(at.x..=at.x + room, area.y_range())
            };
            let drawn = paint_line_in(
                &painter.with_clip_rect(span.intersect(painter.clip_rect())),
                at,
                start_anchor,
                text,
                size,
                weight,
                ink,
                Some(ground),
                room,
            )
            .intersect(span);
            let text = text.to_owned();
            ui.interact(drawn, id.with(salt), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        };
        let mut y = area.top() + HEAD_TOP;
        let mut more = false;

        // ---- The head ----
        if let Some((icon, title, detail)) = self.head {
            let tile = Rect::from_min_size(
                pos2(if rtl { x(PAD) - TILE } else { x(PAD) }, y),
                Vec2::splat(TILE),
            );
            painter.add(Shape::convex_polygon(
                crate::shape::outline(tile, 9.6, look.softness),
                mix(ground, t.accent, 0.18 + 0.12 * night),
                Stroke::NONE,
            ));
            let mark = mix(
                mix(t.accent, Color32::BLACK, 0.2),
                mix(t.accent, Color32::WHITE, 0.5),
                night,
            );
            crate::icon::Icon::new(icon).paint(
                ui,
                Rect::from_center_size(tile.center(), Vec2::splat(18.0)),
                mark,
            );
            let after = PAD + TILE + 10.0;
            // (The words end before the "more" button, or 16 from the end.)
            let room = area.width()
                - after
                - if self.more.is_some() {
                    MORE_AT + TARGET / 2.0 + 4.0
                } else {
                    PAD
                };
            words(
                ui,
                pos2(x(after), y + 8.0),
                title,
                14.5,
                700,
                t.text,
                room,
                ("title", ""),
            );
            words(
                ui,
                pos2(x(after), y + 25.0),
                detail,
                11.5,
                400,
                quiet,
                room,
                ("detail", ""),
            );
            if let Some(label) = self.more {
                let centre = pos2(x(area.width() - MORE_AT), y + TILE / 2.0);
                more = quiet_icon(
                    ui,
                    &look,
                    quiet,
                    id.with("photophore-more"),
                    centre,
                    "more",
                    MORE,
                    label,
                    None,
                )
                .clicked();
            }
            y += TILE + HEAD_TOP;
        }

        // ---- The sections ----
        let travel = look.character.travel();
        for section in self.sections {
            // (Its fold, its height and its widgets' ids are kept by its title, so a section
            // that comes and goes before it moves nothing of its.)
            let key = section.title;
            painter.line_segment(
                [pos2(area.left(), y), pos2(area.right(), y)],
                Stroke::new(1.0, t.line.gamma_multiply(0.8)),
            );
            words(
                ui,
                pos2(x(PAD), y + 18.0),
                section.title,
                12.0,
                700,
                t.text,
                area.width() - PAD - CHEVRON_AT - TARGET / 2.0 - 4.0,
                ("section", key),
            );
            // Open or folded; its chevron changes it.
            let open_id = id.with(("photophore-open", key));
            let mut open = ui
                .ctx()
                .data(|d| d.get_temp(open_id))
                .unwrap_or(section.open);
            let centre = pos2(x(area.width() - CHEVRON_AT), y + 18.0);
            if quiet_icon(
                ui,
                &look,
                quiet,
                id.with(("photophore-chevron", key)),
                centre,
                if open {
                    "chevron-down"
                } else {
                    "chevron-right"
                },
                CHEVRON,
                section.title,
                Some(open),
            )
            .clicked()
            {
                open = !open;
            }
            ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
            // The content's height last time; the room it takes glides there (or to nothing).
            let tall_id = id.with(("photophore-tall", key));
            let known: Option<f32> = ui.ctx().data(|d| d.get_temp(tall_id));
            let tall = known.unwrap_or(0.0);
            // (Not yet measured, a section shows as it is: it does not grow open on its first frame.)
            let mut room = match known {
                Some(tall) => crate::motion::spring(
                    ui,
                    id.with(("photophore-room", key)),
                    if open { tall } else { 0.0 },
                    travel,
                )
                .max(0.0),
                None => 0.0,
            };
            let top = y + TITLE_ROW;
            if open {
                // (Folded, the content is not drawn at all: it takes nothing.)
                let inner = Rect::from_x_y_ranges(
                    area.left() + PAD..=area.right() - PAD,
                    top..=top + 100_000.0,
                );
                let layout = if rtl {
                    Layout::top_down(Align::Max)
                } else {
                    Layout::top_down(Align::Min)
                };
                let mut body = ui.new_child(
                    UiBuilder::new()
                        .scope_id(id.with(("photophore-section", key)))
                        .max_rect(inner)
                        .layout(layout),
                );
                if known.is_some() {
                    let shown = Rect::from_x_y_ranges(area.x_range(), top..=top + room);
                    body.set_clip_rect(shown.expand2(vec2(0.0, 4.0)).intersect(ui.clip_rect()));
                }
                (section.body)(&mut body);
                let measured = body.min_rect().height();
                if known.is_none() {
                    room = measured;
                }
                if (measured - tall).abs() > 0.5 || known.is_none() {
                    ui.ctx().data_mut(|d| d.insert_temp(tall_id, measured));
                    ui.ctx().request_repaint();
                }
            }
            y = top + room + AFTER;
        }

        // ---- The line between it and the work ----
        let bottom = if area.bottom().is_finite() {
            area.bottom().max(y)
        } else {
            y
        };
        let edge = if rtl {
            area.right() - 0.5
        } else {
            area.left() + 0.5
        };
        painter.line_segment(
            [pos2(edge, area.top()), pos2(edge, bottom)],
            Stroke::new(1.0, t.line),
        );
        let response = ui.allocate_rect(
            Rect::from_x_y_ranges(area.x_range(), area.top()..=y),
            Sense::hover(),
        );
        InspectorResponse { response, more }
    }
}
