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
    // A leaving page's Ui is disabled so that it takes nothing; its controls keep their look.
    let looks_enabled = enabled && (ui.is_enabled() || crate::motion::pages::inert_but_enabled(ui));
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
        enabled: looks_enabled,
    };
    (response, state)
}

/// Takes room for a widget of `size` in a plain egui layout, and its id. The id comes in
/// the order widgets are added (as egui's own), so focus, springs and timers stay with a
/// widget that moves (a scroll, a label that changes its width).
pub(crate) fn place(ui: &mut Ui, size: egui::Vec2) -> (Id, Rect) {
    let (id, room) = ui.allocate_space(size);
    (id, ui.layout().align_size_within_rect(size, room))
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

/// A raised piece standing in a hollow (a switch's knob, the chosen segment): a soft
/// two-layer shadow at rest, the fill, and a fine edge lit from above.
pub(crate) fn piece_in_hollow(ui: &Ui, look: &Look, rect: Rect, radius: f32, fill: Color32) {
    let p = ui.painter();
    let strength = 0.5 + 0.5 * look.night;
    let corner = radius.clamp(0.0, 255.0) as u8;
    for (offset, blur, alpha) in [(1i8, 3u8, 0.22f32), (4, 12, 0.20)] {
        let shade = egui::epaint::Shadow {
            offset: [0, offset],
            blur,
            spread: 0,
            color: Color32::from_black_alpha((alpha * strength * 255.0) as u8),
        };
        p.add(shade.as_shape(rect, corner));
    }
    p.add(Shape::convex_polygon(
        outline(rect, radius, look.softness),
        fill,
        Stroke::NONE,
    ));
    let (top, bottom) = (
        mix(
            Color32::from_black_alpha(8),
            Color32::from_white_alpha(34),
            look.night,
        ),
        mix(
            Color32::from_black_alpha(24),
            Color32::from_white_alpha(8),
            look.night,
        ),
    );
    hairline(
        p,
        outline(rect.shrink(0.5), (radius - 0.5).max(0.0), look.softness),
        top,
        bottom,
    );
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
