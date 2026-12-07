//! Buttons: Solid. A flat colour on a soft shadow; the second button a raised surface;
//! the quiet one text alone.

use egui::{
    Color32, FontFamily, FontId, Id, Rect, Response, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo,
    pos2, vec2,
};

use super::control::{ControlSize, State, control, focus_ring};
use crate::feedback::Outcome;
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::{contrast, mix};
use crate::shape::outline;
use crate::surface::{Role, surface_in};
use crate::text::{install_fonts, set_line};
use crate::theme::Look;

/// What a button is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonRole {
    /// The main thing to do: the accent.
    #[default]
    Primary,
    /// Another thing to do: a raised surface.
    Secondary,
    /// A quiet thing to do: text alone, a wash under it on hover.
    Quiet,
    /// Something that cannot be undone: red.
    Danger,
}

const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);
const DARK_INK: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1e);

/// The Strong face (weight 620) at a size of the look's own.
pub(crate) fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("photophore-620".into()))
}

/// The Body face (weight 400) at a size of the look's own.
pub(crate) fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("photophore-400".into()))
}

/// White or dark ink, whichever reads better on `fill`.
pub(crate) fn ink_on(fill: Color32) -> Color32 {
    if contrast(Color32::WHITE, fill) >= contrast(DARK_INK, fill) {
        Color32::WHITE
    } else {
        DARK_INK
    }
}

/// The text colour of a quiet button: the accent, lightened by night and deepened by day.
pub(super) fn accent_text(look: &Look) -> Color32 {
    let a = look.tokens.accent;
    mix(
        mix(a, Color32::BLACK, 0.28),
        mix(a, Color32::WHITE, 0.48),
        look.night,
    )
}

/// Paints a button's plate in `rect` for its role and state, and returns its fill (none for a
/// quiet button) and the colour of what stands on it.
fn plate(
    ui: &Ui,
    look: &Look,
    rect: Rect,
    role: ButtonRole,
    state: State,
) -> (Option<Color32>, Color32) {
    let t = &look.tokens;
    let h = rect.height();
    let radius = h * 0.30;
    // (Pressed, it gives a little: 0.97 of its size.)
    let rect = Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.03 * state.press));
    if !state.enabled {
        if role == ButtonRole::Quiet {
            return (None, mix(t.muted, t.bg, 0.45));
        }
        let fill = mix(t.bg, t.text, 0.09);
        ui.painter().add(Shape::convex_polygon(
            outline(rect, radius, look.softness),
            fill,
            Stroke::NONE,
        ));
        return (Some(fill), mix(t.muted, fill, 0.35));
    }
    let lift = (0.10 + 0.32 * state.hover) * (1.0 - state.press);
    let shift = |c: Color32| {
        let lit = mix(
            c,
            Color32::WHITE,
            (0.14 + (0.10 - 0.14) * look.night) * state.hover,
        );
        mix(lit, Color32::BLACK, 0.14 * state.press)
    };
    match role {
        ButtonRole::Primary => {
            let fill = shift(t.accent);
            (
                Some(fill),
                surface_in(
                    ui,
                    look,
                    rect,
                    radius,
                    Role::Accent,
                    lift,
                    fill,
                    t.on_accent,
                )
                .ink,
            )
        }
        ButtonRole::Danger => {
            let fill = shift(RED);
            (
                Some(fill),
                surface_in(
                    ui,
                    look,
                    rect,
                    radius,
                    Role::Accent,
                    lift,
                    fill,
                    ink_on(RED),
                )
                .ink,
            )
        }
        ButtonRole::Secondary => {
            let hover = mix(mix(t.surface, t.bg, 0.45), t.raised, look.night);
            let pressed = mix(t.surface, Color32::BLACK, 0.07 + (0.22 - 0.07) * look.night);
            let fill = mix(mix(t.surface, hover, state.hover), pressed, state.press);
            (
                Some(fill),
                surface_in(ui, look, rect, radius, Role::Raised, lift, fill, t.text).ink,
            )
        }
        ButtonRole::Quiet => {
            let wash = 0.07 * state.hover + 0.05 * state.press;
            if wash > 0.002 {
                ui.painter().add(Shape::convex_polygon(
                    outline(rect, radius, look.softness),
                    mix(t.bg, t.text, wash),
                    Stroke::NONE,
                ));
            }
            (None, accent_text(look))
        }
    }
}

/// The label and icons of a button, laid out once.
struct Content<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    trailing: bool,
    busy: bool,
}

impl Content<'_> {
    fn label_size(h: f32) -> f32 {
        (h * 0.33).clamp(12.5, 15.5)
    }
    fn mark(h: f32) -> f32 {
        (h * 0.46).round()
    }
    fn has_mark(&self) -> bool {
        self.icon.is_some() || self.busy
    }
    /// The width of what stands on the plate.
    fn width(&self, ui: &Ui, h: f32) -> f32 {
        install_fonts(ui.ctx());
        let text = if self.label.is_empty() {
            0.0
        } else {
            set_line(
                ui.ctx(),
                self.label,
                &strong(Self::label_size(h)),
                Color32::WHITE,
                None,
            )
            .width
        };
        let mark = if self.has_mark() { Self::mark(h) } else { 0.0 };
        let gap = if mark > 0.0 && text > 0.0 { 7.0 } else { 0.0 };
        text + gap + mark
    }
    fn paint(&self, ui: &Ui, look: &Look, rect: Rect, ink: Color32, under: Option<Color32>) {
        let h = rect.height();
        let line = (!self.label.is_empty()).then(|| {
            set_line(
                ui.ctx(),
                self.label,
                &strong(Self::label_size(h)),
                ink,
                None,
            )
        });
        let mark = if self.has_mark() { Self::mark(h) } else { 0.0 };
        let text = line.as_ref().map_or(0.0, |l| l.width);
        let gap = if mark > 0.0 && text > 0.0 { 7.0 } else { 0.0 };
        let total = text + gap + mark;
        let pad = (h * 0.42).min((rect.width() - total).max(0.0) / 2.0);
        let inner = rect.shrink2(vec2(pad, 0.0));
        // (Too long for its room, it starts at its reading side and is cut at the far edge.)
        let left = if total <= inner.width() {
            inner.center().x - total / 2.0
        } else if line.as_ref().is_some_and(|l| l.map.from_right) {
            inner.right() - total
        } else {
            inner.left()
        };
        // The mark leads on the side the line is read from, or trails when asked.
        let mark_first = self.trailing == look.rtl;
        let (mark_x, text_x) = if mark_first {
            (left, left + mark + gap)
        } else {
            (left + text + gap, left)
        };
        let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
        if let Some(line) = &line {
            let y = rect.center().y - line.height / 2.0;
            for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(text_x + x, y), galley.clone(), ink);
            }
            let size = Self::label_size(h);
            crate::record::line(
                ui.ctx(),
                pos2(text_x, y),
                line,
                ink,
                under,
                size,
                true,
                (inner.width() - mark - gap).max(0.0),
            );
        }
        if mark > 0.0 {
            let at = Rect::from_center_size(
                pos2(mark_x + mark / 2.0, rect.center().y),
                Vec2::splat(mark),
            );
            if self.busy {
                spinner(&painter, ui, at, ink);
            } else if let Some(name) = self.icon {
                Icon::new(name).paint_on(&painter, at, ink, look.rtl);
            }
        }
    }
}

/// The loading wheel in the icon's place: the button is busy.
fn spinner(painter: &egui::Painter, ui: &Ui, rect: Rect, ink: Color32) {
    let reduced = crate::theme(ui.ctx()).reduced_motion;
    crate::feedback::paint_loader(
        painter,
        rect.center(),
        rect.height(),
        ink,
        ui.input(|i| i.time),
        reduced,
    );
    ui.ctx().request_repaint();
}

/// A button with a label: `ui.add(Button::primary("Save"))`.
pub struct Button<'a> {
    content: Content<'a>,
    role: ButtonRole,
    size: ControlSize,
    enabled: bool,
    min_width: f32,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            content: Content {
                label,
                icon: None,
                trailing: false,
                busy: false,
            },
            role: ButtonRole::Primary,
            size: ControlSize::Regular,
            enabled: true,
            min_width: 0.0,
        }
    }
    pub fn primary(label: &'a str) -> Self {
        Self::new(label)
    }
    pub fn secondary(label: &'a str) -> Self {
        Self::new(label).role(ButtonRole::Secondary)
    }
    pub fn quiet(label: &'a str) -> Self {
        Self::new(label).role(ButtonRole::Quiet)
    }
    pub fn danger(label: &'a str) -> Self {
        Self::new(label).role(ButtonRole::Danger)
    }
    pub fn role(self, role: ButtonRole) -> Self {
        Self { role, ..self }
    }
    pub fn size(self, size: ControlSize) -> Self {
        Self { size, ..self }
    }
    /// An icon before the label (on the side it is read from).
    pub fn icon(mut self, name: &'a str) -> Self {
        self.content.icon = Some(name);
        self.content.trailing = false;
        self
    }
    /// An icon after the label: "Learn more →".
    pub fn trailing_icon(mut self, name: &'a str) -> Self {
        self.content.icon = Some(name);
        self.content.trailing = true;
        self
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
    /// Busy: a turning mark in the icon's place, and clicks are not taken.
    pub fn busy(mut self, busy: bool) -> Self {
        self.content.busy = busy;
        self
    }
    pub fn min_width(self, width: f32) -> Self {
        Self {
            min_width: width,
            ..self
        }
    }

    fn natural(&self, ui: &Ui) -> Vec2 {
        let h = self.size.height();
        let w = self.content.width(ui, h) + 2.0 * (h * 0.42);
        vec2(w.max(self.min_width).max(h), h)
    }

    fn draw(&self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (response, state) = control(ui, id, rect, self.enabled && !self.content.busy);
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            // (Busy, it looks as at rest: only its mark turns.)
            let shown = if self.content.busy && self.enabled {
                State {
                    enabled: true,
                    ..state
                }
            } else {
                state
            };
            // (Told how it went, its label becomes a mark for a moment: a failure on red.)
            let marked = crate::feedback::marked(ui.ctx(), id);
            let role = match marked {
                Some(Outcome::Bad) if self.role != ButtonRole::Quiet => ButtonRole::Danger,
                _ => self.role,
            };
            let (fill, ink) = plate(ui, &look, rect, role, shown);
            match marked {
                Some(outcome) => {
                    let ink = if role == ButtonRole::Quiet {
                        outcome.ink(&look)
                    } else {
                        ink
                    };
                    let mark = Content {
                        label: "",
                        icon: Some(outcome.mark()),
                        trailing: false,
                        busy: false,
                    };
                    mark.paint(ui, &look, rect, ink, fill);
                }
                None => self.content.paint(ui, &look, rect, ink, fill),
            }
            if !self.enabled && !self.content.label.is_empty() {
                crate::record::last_inactive(ui.ctx());
            }
            if state.focus {
                focus_ring(ui, &look, rect, rect.height() * 0.30);
            }
        }
        // As it is: disabled by itself or by the Ui it is in.
        let (enabled, label) = (state.enabled, self.content.label.to_owned());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label.clone()));
        response
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.natural(ui);
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl Piece for Button<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let size = self.natural(ui);
        vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}

/// A button with an icon alone. Its label is not shown; screen readers and agents read it.
pub struct IconButton<'a> {
    icon: &'a str,
    label: &'a str,
    role: ButtonRole,
    size: ControlSize,
    enabled: bool,
    /// The other state: its icon, its label, and whether it is the one shown.
    morph: Option<(&'a str, &'a str, bool)>,
    /// The variant of the other state's icon (an eye switched off).
    to_variant: crate::icon::Variant,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: &'a str, label: &'a str) -> Self {
        Self {
            icon,
            label,
            role: ButtonRole::Secondary,
            size: ControlSize::Regular,
            enabled: true,
            morph: None,
            to_variant: crate::icon::Variant::Plain,
        }
    }
    pub fn role(self, role: ButtonRole) -> Self {
        Self { role, ..self }
    }
    /// A button with two states (play and pause): when `on` it shows `to` and is read as
    /// `to_label`; its icon bends between the two on the theme's spring (Morph), and swaps
    /// with reduced motion.
    pub fn morph(self, to: &'a str, to_label: &'a str, on: bool) -> Self {
        Self {
            morph: Some((to, to_label, on)),
            ..self
        }
    }
    /// The variant of the other state's icon: `Slashed` for the same icon switched off.
    pub fn to_variant(self, variant: crate::icon::Variant) -> Self {
        Self {
            to_variant: variant,
            ..self
        }
    }
    pub fn size(self, size: ControlSize) -> Self {
        Self { size, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn draw(&self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (response, state) = control(ui, id, rect, self.enabled);
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            let (_, ink) = plate(ui, &look, rect, self.role, state);
            let mark = (rect.height() * 0.46).round();
            let at = Rect::from_center_size(rect.center(), Vec2::splat(mark));
            match self.morph {
                Some((to, _, on)) => {
                    let target = if on { 1.0 } else { 0.0 };
                    let t = if crate::theme(ui.ctx()).reduced_motion {
                        target
                    } else {
                        crate::motion::spring(
                            ui,
                            id.with("photophore-icon-morph"),
                            target,
                            look.character.travel(),
                        )
                    };
                    crate::icon::MorphIcon::new(self.icon, to, t)
                        .variants(crate::icon::Variant::Plain, self.to_variant)
                        .paint(ui, at, ink);
                }
                None => Icon::new(self.icon).paint(ui, at, ink),
            }
            if state.focus {
                focus_ring(ui, &look, rect, rect.height() * 0.30);
            }
        }
        let label = match self.morph {
            Some((_, to_label, true)) => to_label,
            _ => self.label,
        };
        let (enabled, label) = (state.enabled, label.to_owned());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label.clone()));
        response
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let h = self.size.height();
        let (id, rect) = super::control::place(ui, Vec2::splat(h));
        self.draw(ui, id, rect)
    }
}

impl Piece for IconButton<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        Vec2::splat(self.size.height())
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
