//! Breadcrumbs, as drawn on the people board (row 39): each earlier step a quiet link back,
//! the last where you stand; a chevron between them, the other way in Hebrew. When they do not
//! fit, the middle steps fold into "…", which opens a menu of them.

use egui::{FontFamily, FontId, Id, Rect, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::icon::Icon;
use crate::layout::Piece;
use crate::overlay::{Menu, MenuItem, dropdown};
use crate::text::{install_fonts, set_line};

const HEIGHT: f32 = 28.0;
/// From one step to the next, the chevron in the middle (the board's 26, on the scale).
const GAP: f32 = 24.0;
const MIN_HIT: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
enum Shown {
    Step(usize),
    More(Vec<usize>),
}

/// `Breadcrumbs::new(&["Shows", "Friday night", "Lights"]).show(ui)` returns the step clicked.
pub struct Breadcrumbs<'a> {
    steps: &'a [&'a str],
    picked: Option<&'a mut Option<usize>>,
}

fn font(strong: bool) -> FontId {
    FontId::new(
        13.5,
        FontFamily::Name(
            if strong {
                "photophore-620"
            } else {
                "photophore-400"
            }
            .into(),
        ),
    )
}

impl<'a> Breadcrumbs<'a> {
    pub fn new(steps: &'a [&'a str]) -> Self {
        Self {
            steps,
            picked: None,
        }
    }
    /// Where a click is written when it stands in a layout (as a piece).
    pub fn picked(self, picked: &'a mut Option<usize>) -> Self {
        Self {
            picked: Some(picked),
            ..self
        }
    }

    fn width_of(&self, ui: &Ui, shown: &Shown) -> f32 {
        let n = self.steps.len();
        match shown {
            Shown::Step(i) => set_line(
                ui.ctx(),
                self.steps[*i],
                &font(*i + 1 == n),
                egui::Color32::WHITE,
                None,
            )
            .width
            .max(MIN_HIT),
            Shown::More(_) => MIN_HIT,
        }
    }

    /// Which steps show in `room`: all, or the first, "…", and as many of the last as fit.
    fn layout(&self, ui: &Ui, room: f32) -> Vec<Shown> {
        install_fonts(ui.ctx());
        let n = self.steps.len();
        let total = |shown: &[Shown]| {
            shown.iter().map(|s| self.width_of(ui, s)).sum::<f32>()
                + GAP * shown.len().saturating_sub(1) as f32
        };
        let all: Vec<Shown> = (0..n).map(Shown::Step).collect();
        if n <= 2 || total(&all) <= room {
            return all;
        }
        let folded = |tail: usize| -> Vec<Shown> {
            let mut v = vec![Shown::Step(0), Shown::More((1..n - tail).collect())];
            v.extend((n - tail..n).map(Shown::Step));
            v
        };
        (1..=n - 2)
            .rev()
            .map(folded)
            .find(|v| total(v) <= room)
            .unwrap_or_else(|| folded(1))
    }

    /// Draws them from the start of `ui`'s room; returns the step clicked (never the last).
    pub fn show(mut self, ui: &mut Ui) -> Option<usize> {
        let room = ui.available_width();
        let shown = self.layout(ui, room);
        let width = shown.iter().map(|s| self.width_of(ui, s)).sum::<f32>()
            + GAP * shown.len().saturating_sub(1) as f32;
        let (id, rect) = crate::widgets::place(ui, vec2(width.min(room), HEIGHT));
        self.draw(ui, id, rect, &shown)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect, shown: &[Shown]) -> Option<usize> {
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let n = self.steps.len();
        let cy = rect.center().y;
        let mut edge = if rtl { rect.right() } else { rect.left() };
        let mut picked = None;
        // Still too wide (two steps, or the first, "…" and the last): the last step is cut to
        // the room left, then the first.
        let mut widths: Vec<f32> = shown.iter().map(|s| self.width_of(ui, s)).collect();
        let total = widths.iter().sum::<f32>() + GAP * shown.len().saturating_sub(1) as f32;
        let mut over = (total - rect.width()).max(0.0);
        for k in [shown.len().saturating_sub(1), 0] {
            if over <= 0.0 || widths.is_empty() {
                break;
            }
            let take = over.min((widths[k] - MIN_HIT).max(0.0));
            widths[k] -= take;
            over -= take;
        }
        for (k, item) in shown.iter().enumerate() {
            let w = widths[k];
            let hit = if rtl {
                Rect::from_min_max(
                    pos2(edge - w, cy - HEIGHT / 2.0),
                    pos2(edge, cy + HEIGHT / 2.0),
                )
            } else {
                Rect::from_min_max(
                    pos2(edge, cy - HEIGHT / 2.0),
                    pos2(edge + w, cy + HEIGHT / 2.0),
                )
            };
            match item {
                Shown::Step(i) => {
                    let last = *i + 1 == n;
                    let response = ui.interact(
                        hit,
                        id.with(("photophore-crumb", *i)),
                        if last { Sense::hover() } else { Sense::click() },
                    );
                    let ink = if last || response.hovered() {
                        t.text
                    } else {
                        t.muted
                    };
                    let line = set_line(ui.ctx(), self.steps[*i], &font(last), ink, None);
                    let x = if rtl {
                        hit.right() - line.width
                    } else {
                        hit.left()
                    };
                    let at = pos2(x, cy - line.height / 2.0);
                    // (Cut at its far end to its room.)
                    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(hit));
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        painter.galley(pos2(at.x + dx, at.y), galley.clone(), ink);
                    }
                    crate::record::line(ui.ctx(), at, &line, ink, None, 13.5, last, hit.width());
                    if response.has_focus() {
                        crate::widgets::focus_ring(ui, &look, hit, 6.0);
                    }
                    if !last && response.clicked() {
                        picked = Some(*i);
                    }
                    let label = self.steps[*i].to_owned();
                    let role = if last {
                        egui::Role::Label
                    } else {
                        egui::Role::Link
                    };
                    response.widget_info(|| WidgetInfo::labeled(role, true, label.clone()));
                }
                Shown::More(hidden) => {
                    let response =
                        ui.interact(hit, id.with("photophore-crumb-more"), Sense::click());
                    let ink = if response.hovered() { t.text } else { t.muted };
                    let line = set_line(ui.ctx(), "…", &font(false), ink, None);
                    let at = pos2(hit.center().x - line.width / 2.0, cy - line.height / 2.0);
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        ui.painter()
                            .galley(pos2(at.x + dx, at.y), galley.clone(), ink);
                    }
                    crate::record::line(ui.ctx(), at, &line, ink, None, 13.5, false, line.width);
                    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "…"));
                    let mut menu = Menu::new();
                    for i in hidden {
                        menu = menu.item(MenuItem::new(self.steps[*i]).id(i.to_string()));
                    }
                    if let Some(i) = dropdown(&response, menu).and_then(|s| s.parse().ok()) {
                        picked = Some(i);
                    }
                }
            }
            if k + 1 < shown.len() {
                let (cx, name) = if rtl {
                    (hit.left() - GAP / 2.0, "chevron-left")
                } else {
                    (hit.right() + GAP / 2.0, "chevron-right")
                };
                Icon::new(name).paint_on(
                    ui.painter(),
                    Rect::from_center_size(pos2(cx, cy), Vec2::splat(13.0)),
                    t.muted,
                    false,
                );
            }
            edge = if rtl {
                hit.left() - GAP
            } else {
                hit.right() + GAP
            };
        }
        if let (Some(slot), Some(i)) = (self.picked.as_deref_mut(), picked) {
            *slot = Some(i);
        }
        picked
    }
}

impl Piece for Breadcrumbs<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let room = if max.x.is_finite() {
            max.x
        } else {
            f32::INFINITY
        };
        let shown = self.layout(ui, room);
        let width = shown.iter().map(|s| self.width_of(ui, s)).sum::<f32>()
            + GAP * shown.len().saturating_sub(1) as f32;
        vec2(width.min(room), HEIGHT)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let shown = self.layout(ui, rect.width());
        let _ = self.draw(ui, id, rect, &shown);
    }
}
