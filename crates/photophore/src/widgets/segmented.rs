//! Segmented control: Raised (the main look) and Block (for a choice that is the main thing on
//! its screen, never beside a primary button). A hollow track, the chosen piece raised in it.

use egui::{
    Color32, Id, Key, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use super::button::strong;
use super::control::{control_with, hollow, piece_in_hollow, ring_colour};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::motion::spring;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, fill_of};
use crate::text::{SetLine, TextStyle, install_fonts, set_line};
use crate::theme::Look;

/// How the chosen piece is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SegmentedLook {
    /// A raised piece in the hollow: the quiet default, leaving the accent for actions.
    #[default]
    Raised,
    /// A block of the accent.
    Block,
}

/// The heights: 30, 34 (as in an inspector), 40 (the default).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SegmentedSize {
    Small,
    Compact,
    #[default]
    Regular,
}

impl SegmentedSize {
    fn height(self) -> f32 {
        match self {
            Self::Small => 30.0,
            Self::Compact => 34.0,
            Self::Regular => 40.0,
        }
    }
}

/// What one cell shows.
#[derive(Clone, Copy, Debug)]
pub struct Segment<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    /// Whether the label is shown, or only read by screen readers and agents.
    pub shown: bool,
}

/// One of several, side by side: `ui.add(Segmented::new(&mut view).item(View::List, "List").item(View::Grid, "Grid"))`.
pub struct Segmented<'a, T: PartialEq + Clone> {
    current: &'a mut T,
    items: Vec<(T, Segment<'a>)>,
    look: SegmentedLook,
    size: SegmentedSize,
    width: Option<f32>,
    enabled: bool,
    role: egui::Role,
}

const PAD: f32 = 3.0;

impl<'a, T: PartialEq + Clone> Segmented<'a, T> {
    pub fn new(current: &'a mut T) -> Self {
        Self {
            current,
            items: Vec::new(),
            look: SegmentedLook::Raised,
            size: SegmentedSize::Regular,
            width: None,
            enabled: true,
            role: egui::Role::RadioButton,
        }
    }

    /// Its segments are tabs (for `navigation::Tabs`).
    pub(crate) fn into_tabs(self) -> Self {
        Self {
            role: egui::Role::Tab,
            ..self
        }
    }
    pub fn item(mut self, value: T, label: &'a str) -> Self {
        self.items.push((
            value,
            Segment {
                label,
                icon: None,
                shown: true,
            },
        ));
        self
    }
    /// A cell with an icon alone; its label is read by screen readers and agents.
    pub fn icon_item(mut self, value: T, icon: &'a str, label: &'a str) -> Self {
        self.items.push((
            value,
            Segment {
                label,
                icon: Some(icon),
                shown: false,
            },
        ));
        self
    }
    /// A cell with an icon and its label.
    pub fn icon_label_item(mut self, value: T, icon: &'a str, label: &'a str) -> Self {
        self.items.push((
            value,
            Segment {
                label,
                icon: Some(icon),
                shown: true,
            },
        ));
        self
    }
    pub fn look(self, look: SegmentedLook) -> Self {
        Self { look, ..self }
    }
    pub fn size(self, size: SegmentedSize) -> Self {
        Self { size, ..self }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn label_size(&self) -> f32 {
        (self.size.height() * 0.33).clamp(12.0, 14.5)
    }
    fn mark(&self) -> f32 {
        (self.size.height() * 0.44).round()
    }

    fn line(&self, ui: &Ui, segment: &Segment, chosen: bool, colour: Color32) -> Option<SetLine> {
        if !segment.shown || segment.label.is_empty() {
            return None;
        }
        install_fonts(ui.ctx());
        let font = if chosen {
            strong(self.label_size())
        } else {
            egui::FontId::new(self.label_size(), TextStyle::Body.font_id().family)
        };
        Some(set_line(ui.ctx(), segment.label, &font, colour, None))
    }

    fn natural(&self, ui: &Ui) -> Vec2 {
        let h = self.size.height();
        let widest = self
            .items
            .iter()
            .map(|(_, s)| {
                let text = self
                    .line(ui, s, true, Color32::WHITE)
                    .map_or(0.0, |l| l.width);
                let mark = if s.icon.is_some() { self.mark() } else { 0.0 };
                let gap = if text > 0.0 && mark > 0.0 { 6.0 } else { 0.0 };
                text + gap + mark + 2.0 * 14.0
            })
            .fold(h + 6.0, f32::max);
        let n = self.items.len().max(1) as f32;
        vec2(self.width.unwrap_or(widest * n + 2.0 * PAD), h)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let look = crate::look(ui);
        let n = self.items.len();
        let mut group = ui.interact(rect, id, Sense::hover());
        if n == 0 {
            return group;
        }
        let cell_w = (rect.width() - 2.0 * PAD) / n as f32;
        // Item i stands in slot i, or slot n-1-i from the right.
        let cell = |i: usize| -> Rect {
            let slot = if look.rtl { n - 1 - i } else { i };
            Rect::from_min_size(
                pos2(rect.left() + PAD + slot as f32 * cell_w, rect.top() + PAD),
                vec2(cell_w, rect.height() - 2.0 * PAD),
            )
        };
        let chosen = self.items.iter().position(|(v, _)| v == &*self.current);
        let mut cells = Vec::with_capacity(n);
        let mut changed = false;
        let mut moved = false;
        // One stop for Tab, the chosen cell (or the first when none is chosen); the arrows move from it.
        let stop = chosen.unwrap_or(0);
        for i in 0..n {
            // (An item the arrows moved the focus to earlier this frame keeps it: sensed without
            // focus, egui would take it away.)
            let sense = if i == stop || ui.memory(|m| m.has_focus(id.with(i))) {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let (response, state) = control_with(ui, id.with(i), cell(i), self.enabled, sense);
            if response.clicked() && chosen != Some(i) {
                *self.current = self.items[i].0.clone();
                changed = true;
            }
            // (One move a frame: the one moved to reads the same keys after it.)
            if state.focus && !moved {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id.with(i),
                        egui::EventFilter {
                            horizontal_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                let turn: isize = if look.rtl { -1 } else { 1 };
                let mut to: Option<isize> = None;
                ui.input(|inp| {
                    for e in &inp.events {
                        if let egui::Event::Key {
                            key, pressed: true, ..
                        } = e
                        {
                            match key {
                                Key::ArrowRight => to = Some(i as isize + turn),
                                Key::ArrowLeft => to = Some(i as isize - turn),
                                Key::Home => to = Some(0),
                                Key::End => to = Some(n as isize - 1),
                                _ => {}
                            }
                        }
                    }
                });
                if let Some(to) = to {
                    let to = to.clamp(0, n as isize - 1) as usize;
                    if to != i {
                        *self.current = self.items[to].0.clone();
                        changed = true;
                        moved = true;
                        ui.memory_mut(|m| m.request_focus(id.with(to)));
                    }
                }
            }
            cells.push((response, state));
        }
        let chosen = self.items.iter().position(|(v, _)| v == &*self.current);
        let marker = chosen.map(|c| {
            spring(
                ui,
                id.with("photophore-marker"),
                c as f32,
                look.character.travel(),
            )
        });
        if ui.is_rect_visible(rect) {
            self.paint(ui, &look, rect, &cell, &cells, chosen, marker);
        }
        let role = self.role;
        for (i, (response, _)) in cells.iter().enumerate() {
            let (enabled, on, label) = (
                self.enabled,
                chosen == Some(i),
                self.items[i].1.label.to_owned(),
            );
            response.widget_info(|| WidgetInfo::selected(role, enabled, on, label.clone()));
            // (A tab is selected, not pressed: egui gives `selected` as AccessKit's toggled.)
            if role == egui::Role::Tab {
                ui.ctx().accesskit_node_builder(response.id, |n| {
                    n.clear_toggled();
                    n.set_selected(on);
                });
            }
        }
        if changed {
            group.mark_changed();
        }
        group
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        ui: &Ui,
        look: &Look,
        rect: Rect,
        cell: &dyn Fn(usize) -> Rect,
        cells: &[(Response, super::control::State)],
        chosen: Option<usize>,
        marker: Option<f32>,
    ) {
        let t = &look.tokens;
        let h = rect.height();
        hollow(ui, look, rect, h * 0.30, t.well);
        let n = self.items.len();
        // Hover: a wash on a cell that is not chosen.
        for (i, (_, state)) in cells.iter().enumerate() {
            if chosen != Some(i) && state.hover > 0.01 {
                let r = cell(i);
                ui.painter().add(Shape::convex_polygon(
                    outline(r, r.height() * 0.30, look.softness),
                    mix(t.well, t.text, 0.07 * state.hover),
                    Stroke::NONE,
                ));
            }
        }
        // The chosen piece, gliding between cells.
        if let Some(at) = marker {
            let at = at.clamp(0.0, (n - 1) as f32);
            let (a, b) = (at.floor() as usize, (at.ceil() as usize).min(n - 1));
            let f = at - a as f32;
            let (ra, rb) = (cell(a), cell(b));
            let r = Rect::from_min_size(ra.min + (rb.min - ra.min) * f, ra.size());
            match self.look {
                SegmentedLook::Raised => {
                    piece_in_hollow(ui, look, r, r.height() * 0.30, fill_of(look, Role::Raised));
                }
                SegmentedLook::Block => {
                    let fill = if self.enabled {
                        t.accent
                    } else {
                        mix(t.bg, t.text, 0.22)
                    };
                    ui.painter().add(Shape::convex_polygon(
                        outline(r, r.height() * 0.30, look.softness),
                        fill,
                        Stroke::NONE,
                    ));
                }
            }
        }
        for (i, (_, state)) in cells.iter().enumerate() {
            let r = cell(i);
            let near = marker.map_or(0.0, |m| (1.0 - (m - i as f32).abs()).clamp(0.0, 1.0));
            let ink = if !self.enabled {
                mix(t.muted, t.bg, 0.5)
            } else {
                // (By day `muted` on the track reads 4.41:1; a touch deeper, it reads 4.5.)
                let muted = mix(t.muted, t.text, 0.15 * (1.0 - look.night));
                let rest = mix(muted, t.text, state.hover);
                let on = match self.look {
                    SegmentedLook::Raised => t.text,
                    SegmentedLook::Block => t.on_accent,
                };
                mix(rest, on, near)
            };
            let segment = &self.items[i].1;
            let line = self.line(ui, segment, chosen == Some(i), ink);
            let mark = if segment.icon.is_some() {
                self.mark()
            } else {
                0.0
            };
            let text = line.as_ref().map_or(0.0, |l| l.width);
            let gap = if text > 0.0 && mark > 0.0 { 6.0 } else { 0.0 };
            let total = text + gap + mark;
            let left = r.center().x - total / 2.0;
            // From the right the icon stands to the label's right.
            let (mark_x, text_x) = if look.rtl {
                (left + text + gap, left)
            } else {
                (left, left + mark + gap)
            };
            let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
            if let Some(line) = &line {
                let y = r.center().y - line.height / 2.0;
                for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    painter.galley(pos2(text_x + x, y), galley.clone(), ink);
                }
                let under = if near > 0.5 {
                    match self.look {
                        SegmentedLook::Raised => crate::surface::fill_of(look, Role::Raised),
                        SegmentedLook::Block => t.accent,
                    }
                } else {
                    t.well
                };
                let (size, strong) = crate::record::font_of(line);
                crate::record::line(
                    ui.ctx(),
                    pos2(text_x, y),
                    line,
                    ink,
                    Some(under),
                    size,
                    strong,
                    (r.width() - mark - gap).max(0.0),
                );
                if !self.enabled {
                    crate::record::last_inactive(ui.ctx());
                }
            }
            if let Some(icon) = segment.icon {
                let at = Rect::from_center_size(
                    pos2(mark_x + mark / 2.0, r.center().y),
                    Vec2::splat(mark),
                );
                Icon::new(icon).paint_on(&painter, at, ink, look.rtl);
            }
            if state.focus {
                let ring = outline(
                    r.shrink(1.0),
                    (r.height() * 0.30 - 1.0).max(0.0),
                    look.softness,
                );
                ui.painter().add(Shape::closed_line(
                    ring,
                    Stroke::new(2.0, ring_colour(look)),
                ));
            }
        }
    }
}

impl<T: PartialEq + Clone> Widget for Segmented<'_, T> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = self.natural(ui);
        let size = vec2(size.x.min(ui.available_width().max(0.0)), size.y);
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl<T: PartialEq + Clone> Piece for Segmented<'_, T> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let size = self.natural(ui);
        vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
