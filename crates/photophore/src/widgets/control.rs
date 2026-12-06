//! What every control shares: its heights, its state, the focus ring, and the hollow.

use egui::{Color32, Id, Rect, Response, Sense, Shape, Stroke, Ui};

use crate::motion::spring;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::hairline;
use crate::theme::Look;

/// The heights controls come in: 30, 38, 44 (the default, as a text field), 48.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ControlSize {
    Small,
    Medium,
    #[default]
    Regular,
    Large,
}

impl ControlSize {
    pub fn height(self) -> f32 {
        match self {
            Self::Small => 30.0,
            Self::Medium => 38.0,
            Self::Regular => 44.0,
            Self::Large => 48.0,
        }
    }
}

/// A control's state this frame: hover and press glide from 0 to 1 with the theme's motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub hover: f32,
    pub press: f32,
    pub focus: bool,
    pub enabled: bool,
}

/// Senses `rect` as a control: clicks and focus when enabled, nothing when not.
pub fn control(ui: &mut Ui, id: Id, rect: Rect, enabled: bool) -> (Response, State) {
    control_with(ui, id, rect, enabled, Sense::click())
}

/// The same, sensing what the control needs (a slider is dragged too).
pub(crate) fn control_with(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    enabled: bool,
    sense: Sense,
) -> (Response, State) {
    let enabled = enabled && ui.is_enabled();
    let sense = if enabled { sense } else { Sense::hover() };
    let response = ui.interact(rect, id, sense);
    let look = crate::look(ui);
    let touch = look.character.touch();
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let hover = spring(
        ui,
        id.with("photophore-hover"),
        f32::from(u8::from(hovered)),
        touch,
    );
    let press = spring(
        ui,
        id.with("photophore-press"),
        f32::from(u8::from(pressed)),
        touch,
    );
    let state = State {
        hover: hover.clamp(0.0, 1.0),
        press: press.clamp(0.0, 1.0),
        focus: enabled && response.has_focus(),
        enabled,
    };
    (response, state)
}

/// The colour of the focus ring: the accent by day, a lighter accent by night.
pub fn ring_colour(look: &Look) -> Color32 {
    let t = &look.tokens;
    mix(t.accent, mix(t.accent, Color32::WHITE, 0.35), look.night)
}

/// The focus ring: 2 points wide, 3.5 points out from the control's outline.
pub fn focus_ring(ui: &Ui, look: &Look, rect: Rect, radius: f32) {
    let ring = outline(rect.expand(3.5), radius + 3.5, look.softness);
    ui.painter().add(Shape::closed_line(
        ring,
        Stroke::new(2.0, ring_colour(look)),
    ));
}

/// A hollow in the page: a fill, a quiet edge, and a shade along its inside top.
pub fn hollow(ui: &Ui, look: &Look, rect: Rect, radius: f32, fill: Color32) {
    let t = &look.tokens;
    let p = ui.painter();
    p.add(Shape::convex_polygon(
        outline(rect, radius, look.softness),
        fill,
        Stroke::NONE,
    ));
    let edge = outline(rect.shrink(0.5), (radius - 0.5).max(0.0), look.softness);
    let quiet = mix(t.line, t.muted, 0.3 + 0.2 * look.night);
    p.add(Shape::closed_line(edge.clone(), Stroke::new(1.0, quiet)));
    let shade = Color32::from_black_alpha((34.0 + (120.0 - 34.0) * look.night) as u8);
    hairline(p, edge, shade, Color32::TRANSPARENT);
}
