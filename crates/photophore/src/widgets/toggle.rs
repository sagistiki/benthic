//! Toggle, Checkbox, Radio: Inset. The track is a hollow in the page and the knob a
//! raised piece in it.

use egui::epaint::Shadow;
use egui::{
    Color32, Id, Pos2, Rect, Response, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::control::{State, control, focus_ring, hollow, piece_in_hollow};
use crate::layout::Piece;
use crate::motion::spring;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::text::{SetLine, TextStyle, install_fonts, set_line};
use crate::theme::Look;

/// The sizes of a toggle: a switch 36×22, 40×24 (the inspector's), 46×28, 56×34; a checkbox or
/// radio 18, 20, 22, 26.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToggleSize {
    Small,
    /// The inspector's (row 37): a switch 40×24.
    Compact,
    #[default]
    Regular,
    Large,
}

impl ToggleSize {
    fn switch(self) -> Vec2 {
        match self {
            Self::Small => vec2(36.0, 22.0),
            Self::Compact => vec2(40.0, 24.0),
            Self::Regular => vec2(46.0, 28.0),
            Self::Large => vec2(56.0, 34.0),
        }
    }
    fn side(self) -> f32 {
        match self {
            Self::Small => 18.0,
            Self::Compact => 20.0,
            Self::Regular => 22.0,
            Self::Large => 26.0,
        }
    }
}

/// The look with round corners: tracks, knobs and radios are round whatever the theme's softness.
fn rounded(look: &Look) -> Look {
    Look {
        softness: Softness::Round,
        ..*look
    }
}

/// A control with a label beside it: where each stands. The control comes first as the line is
/// read (at the left, or at the right from the right), the label after it, 9 points away.
struct Row {
    whole: Rect,
    mark: Rect,
    label: Option<(Pos2, SetLine)>,
}

fn label_line(ui: &Ui, label: Option<&str>, colour: Color32) -> Option<SetLine> {
    let label = label.filter(|l| !l.is_empty())?;
    install_fonts(ui.ctx());
    Some(set_line(
        ui.ctx(),
        label,
        &TextStyle::Body.font_id(),
        colour,
        None,
    ))
}

/// What takes a click is never under 24 points either way, however small what is drawn.
const TOUCH: f32 = 24.0;

fn natural(ui: &Ui, mark: Vec2, label: Option<&str>) -> Vec2 {
    let size = match label_line(ui, label, Color32::WHITE) {
        // (The mark stands in at least its 24 points of touch; the label comes 9 after them.)
        Some(line) => vec2(
            mark.x.max(TOUCH) + 9.0 + line.width,
            mark.y.max(line.height),
        ),
        None => mark,
    };
    size.max(Vec2::splat(TOUCH))
}

fn row(ui: &Ui, look: &Look, rect: Rect, mark: Vec2, label: Option<(&str, Color32)>) -> Row {
    let cy = rect.center().y;
    // (A mark narrower than a finger stands in the middle of its 24 points.)
    let inset = ((TOUCH - mark.x) / 2.0).max(0.0);
    let (mark_x, label_side) = if look.rtl {
        (rect.right() - mark.x - inset, -1.0)
    } else {
        (rect.left() + inset, 1.0)
    };
    let mark_rect = Rect::from_min_size(pos2(mark_x, cy - mark.y / 2.0), mark);
    let label = label.and_then(|(text, colour)| {
        let line = label_line(ui, Some(text), colour)?;
        let x = if label_side > 0.0 {
            mark_rect.right() + inset + 9.0
        } else {
            mark_rect.left() - inset - 9.0 - line.width
        };
        Some((pos2(x, cy - line.height / 2.0), line))
    });
    Row {
        whole: rect,
        mark: mark_rect,
        label,
    }
}

fn paint_label(ui: &Ui, row: &Row) {
    if let Some((at, line)) = &row.label {
        let painter = ui
            .painter()
            .with_clip_rect(ui.clip_rect().intersect(row.whole));
        for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            painter.galley(pos2(at.x + x, at.y), galley.clone(), Color32::PLACEHOLDER);
        }
        let room = (row.whole.right().min(at.x + line.width) - row.whole.left().max(at.x)).max(0.0);
        let (size, strong) = crate::record::font_of(line);
        crate::record::line(
            ui.ctx(),
            *at,
            line,
            crate::record::ink_of(line),
            None,
            size,
            strong,
            room,
        );
    }
}

fn label_colour(look: &Look, enabled: bool) -> Color32 {
    if enabled {
        look.tokens.text
    } else {
        look.tokens.muted
    }
}

/// A switch: `ui.add(Toggle::new(&mut on).label("Wi-Fi"))`.
pub struct Toggle<'a> {
    on: &'a mut bool,
    label: Option<&'a str>,
    name: Option<&'a str>,
    size: ToggleSize,
    enabled: bool,
}

impl<'a> Toggle<'a> {
    pub fn new(on: &'a mut bool) -> Self {
        Self {
            on,
            label: None,
            name: None,
            size: ToggleSize::Regular,
            enabled: true,
        }
    }
    pub fn label(self, label: &'a str) -> Self {
        Self {
            label: Some(label),
            ..self
        }
    }
    /// A name read by screen readers and agents when no label is shown.
    pub fn name(self, name: &'a str) -> Self {
        Self {
            name: Some(name),
            ..self
        }
    }
    pub fn size(self, size: ToggleSize) -> Self {
        Self { size, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (mut response, state) = control(ui, id, rect, self.enabled);
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let look = crate::look(ui);
        let at = spring(
            ui,
            id.with("photophore-knob"),
            f32::from(u8::from(*self.on)),
            look.character.switch(),
        );
        if ui.is_rect_visible(rect) {
            let row = row(
                ui,
                &look,
                rect,
                self.size.switch(),
                self.label.map(|l| (l, label_colour(&look, state.enabled))),
            );
            paint_switch(ui, &look, row.mark, at.clamp(-0.2, 1.2), state);
            paint_label(ui, &row);
            if !state.enabled && self.label.is_some() {
                crate::record::last_inactive(ui.ctx());
            }
        }
        let (enabled, on, label) = (
            self.enabled,
            *self.on,
            self.label.or(self.name).unwrap_or("").to_owned(),
        );
        response
            .widget_info(|| WidgetInfo::selected(egui::Role::Switch, enabled, on, label.clone()));
        response
    }
}

fn paint_switch(ui: &Ui, look: &Look, track: Rect, at: f32, state: State) {
    let t = &look.tokens;
    let round = rounded(look);
    let h = track.height();
    let on = at.clamp(0.0, 1.0);
    let radius = h / 2.0;
    if state.enabled {
        let on_fill = mix(t.accent, Color32::BLACK, 0.10);
        let lit_on = mix(on_fill, Color32::WHITE, 0.11 * state.hover);
        let lit_off = mix(
            mix(t.well, Color32::BLACK, 0.07 * state.hover),
            mix(t.well, Color32::WHITE, 0.11 * state.hover),
            look.night,
        );
        hollow(ui, &round, track, radius, mix(lit_off, lit_on, on));
    } else {
        let dead = mix(t.bg, t.text, 0.09 + 0.08 * on);
        ui.painter().add(Shape::convex_polygon(
            outline(track, radius, Softness::Round),
            dead,
            Stroke::NONE,
        ));
    }
    if state.focus {
        focus_ring(ui, &round, track, radius);
    }
    // The knob: 4 in from the track's edge; pressed, it stretches toward the other side.
    let d = h - 8.0;
    let w = d * (1.0 + 0.28 * state.press);
    let travel = track.width() - 8.0 - w;
    let from_left = if look.rtl { 1.0 - at } else { at };
    let x = track.left() + 4.0 + travel * from_left;
    let knob = Rect::from_min_size(pos2(x, track.top() + 4.0), vec2(w, d));
    if state.enabled {
        let fill = mix(
            Color32::WHITE,
            mix(t.raised, Color32::WHITE, 0.36),
            look.night * (1.0 - on),
        );
        piece_in_hollow(ui, &round, knob, d / 2.0, fill);
    } else {
        let fill = mix(t.bg, t.text, 0.24 + 0.10 * look.night);
        ui.painter().add(Shape::convex_polygon(
            outline(knob, d / 2.0, Softness::Round),
            fill,
            Stroke::NONE,
        ));
    }
}

impl Widget for Toggle<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = natural(ui, self.size.switch(), self.label);
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl Piece for Toggle<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let size = natural(ui, self.size.switch(), self.label);
        vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}

/// A checkbox: `ui.add(Checkbox::new(&mut checked).label("Remember"))`.
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    mixed: bool,
    label: Option<&'a str>,
    name: Option<&'a str>,
    size: ToggleSize,
    enabled: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            mixed: false,
            label: None,
            name: None,
            size: ToggleSize::Regular,
            enabled: true,
        }
    }
    /// Some of what it stands for are checked: a line instead of a tick. A click checks all.
    pub fn mixed(self, mixed: bool) -> Self {
        Self { mixed, ..self }
    }
    pub fn label(self, label: &'a str) -> Self {
        Self {
            label: Some(label),
            ..self
        }
    }
    /// A name read by screen readers and agents when no label is shown.
    pub fn name(self, name: &'a str) -> Self {
        Self {
            name: Some(name),
            ..self
        }
    }
    pub fn size(self, size: ToggleSize) -> Self {
        Self { size, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (mut response, state) = control(ui, id, rect, self.enabled);
        if response.clicked() {
            *self.checked = self.mixed || !*self.checked;
            self.mixed = false;
            response.mark_changed();
        }
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            let side = self.size.side();
            let row = row(
                ui,
                &look,
                rect,
                Vec2::splat(side),
                self.label.map(|l| (l, label_colour(&look, state.enabled))),
            );
            paint_box(ui, &look, row.mark, *self.checked, self.mixed, state);
            paint_label(ui, &row);
            if !state.enabled && self.label.is_some() {
                crate::record::last_inactive(ui.ctx());
            }
        }
        let (enabled, label) = (
            self.enabled,
            self.label.or(self.name).unwrap_or("").to_owned(),
        );
        let checked = (!self.mixed).then_some(*self.checked);
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::CheckBox, enabled, label.clone());
            info.selected = checked;
            info
        });
        response
    }
}

fn paint_box(ui: &Ui, look: &Look, rect: Rect, checked: bool, mixed: bool, state: State) {
    let t = &look.tokens;
    let s = rect.width();
    let radius = s * 0.30;
    let dead = mix(t.bg, t.text, 0.13);
    let full = checked || mixed;
    if full {
        let fill = if state.enabled {
            mix(t.accent, Color32::WHITE, 0.12 * state.hover)
        } else {
            dead
        };
        ui.painter().add(Shape::convex_polygon(
            outline(rect, radius, look.softness),
            fill,
            Stroke::NONE,
        ));
        let ink = if state.enabled {
            t.on_accent
        } else {
            mix(t.muted, dead, 0.3)
        };
        let c = rect.center();
        let width = (s * 0.095).max(1.8);
        let points: Vec<Pos2> = if mixed {
            vec![c + vec2(-0.22, 0.0) * s, c + vec2(0.22, 0.0) * s]
        } else {
            vec![
                c + vec2(-0.24, 0.02) * s,
                c + vec2(-0.07, 0.19) * s,
                c + vec2(0.25, -0.17) * s,
            ]
        };
        for end in [points[0], points[points.len() - 1]] {
            ui.painter().circle_filled(end, width / 2.0, ink);
        }
        ui.painter()
            .add(Shape::line(points, Stroke::new(width, ink)));
    } else if state.enabled {
        hollow(ui, look, rect, radius, t.well);
    } else {
        ui.painter().add(Shape::convex_polygon(
            outline(rect, radius, look.softness),
            dead,
            Stroke::NONE,
        ));
    }
    if state.focus {
        focus_ring(ui, look, rect, radius);
    }
}

impl Widget for Checkbox<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = natural(ui, Vec2::splat(self.size.side()), self.label);
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl Piece for Checkbox<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let size = natural(ui, Vec2::splat(self.size.side()), self.label);
        vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}

/// One choice of several: `ui.add(Radio::new(&mut mode, Mode::Night, "Night"))`.
pub struct Radio<'a, T: PartialEq + Clone> {
    current: &'a mut T,
    value: T,
    label: &'a str,
    size: ToggleSize,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> Radio<'a, T> {
    pub fn new(current: &'a mut T, value: T, label: &'a str) -> Self {
        Self {
            current,
            value,
            label,
            size: ToggleSize::Regular,
            enabled: true,
        }
    }
    pub fn size(self, size: ToggleSize) -> Self {
        Self { size, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (mut response, state) = control(ui, id, rect, self.enabled);
        if response.clicked() && *self.current != self.value {
            *self.current = self.value.clone();
            response.mark_changed();
        }
        let on = *self.current == self.value;
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            let side = self.size.side();
            let row = row(
                ui,
                &look,
                rect,
                Vec2::splat(side),
                Some((self.label, label_colour(&look, state.enabled))),
            );
            paint_radio(ui, &look, row.mark, on, state);
            paint_label(ui, &row);
            if !state.enabled {
                crate::record::last_inactive(ui.ctx());
            }
        }
        let (enabled, label) = (self.enabled, self.label.to_owned());
        response.widget_info(|| {
            WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label.clone())
        });
        response
    }
}

fn paint_radio(ui: &Ui, look: &Look, rect: Rect, on: bool, state: State) {
    let t = &look.tokens;
    let round = rounded(look);
    let r = rect.width() / 2.0;
    let c = rect.center();
    let dead = mix(t.bg, t.text, 0.13);
    if on {
        let fill = if state.enabled { t.accent } else { dead };
        ui.painter().circle_filled(c, r, fill);
        let dot = r * 0.42;
        if state.enabled {
            let shade = Shadow {
                offset: [0, 2],
                blur: 6,
                spread: 0,
                color: Color32::from_black_alpha(70),
            };
            ui.painter()
                .add(shade.as_shape(Rect::from_center_size(c, Vec2::splat(r * 0.84)), r * 0.42));
            ui.painter().circle_filled(c, dot, t.on_accent);
        } else {
            ui.painter().circle_filled(c, dot, mix(t.muted, dead, 0.3));
        }
    } else if state.enabled {
        hollow(ui, &round, rect, r, t.well);
    } else {
        ui.painter().circle_filled(c, r, dead);
    }
    if state.focus {
        focus_ring(ui, &round, rect, r);
    }
}

impl<T: PartialEq + Clone> Widget for Radio<'_, T> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = natural(ui, Vec2::splat(self.size.side()), Some(self.label));
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl<T: PartialEq + Clone> Piece for Radio<'_, T> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let size = natural(ui, Vec2::splat(self.size.side()), Some(self.label));
        vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
