//! What can stand in a layout.

use egui::{Id, Rect, Ui, Vec2, vec2};

use super::space::Space;

/// Anything that can stand in a layout: it says how much room it needs, then draws
/// in the rect it is given.
pub trait Piece {
    /// The size it needs. `max` may be infinite on either axis; a finite answer
    /// never exceeds a finite `max` on the width.
    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2;
    /// Draws in `rect`.
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect);
    /// How it takes part in its container.
    fn item(&self) -> Item {
        Item::default()
    }
}

/// How a piece takes part in its container: how much of the spare room it takes
/// (`grow`), how much it gives up when room is short (`shrink`), and its own alignment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub grow: f32,
    pub shrink: f32,
    pub align: Option<Align>,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            grow: 0.0,
            shrink: 1.0,
            align: None,
        }
    }
}

impl Item {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn grow(self, grow: f32) -> Self {
        Self { grow, ..self }
    }
    pub fn shrink(self, shrink: f32) -> Self {
        Self { shrink, ..self }
    }
    pub fn align(self, align: Align) -> Self {
        Self {
            align: Some(align),
            ..self
        }
    }
}

/// Where a piece stands across its container. `Start` is the side the interface
/// starts from: the right when it reads from the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

/// Room that grows to fill, or a fixed space from the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacer {
    size: f32,
    grow: f32,
}

impl Spacer {
    /// Takes the spare room.
    pub fn grow() -> Self {
        Self {
            size: 0.0,
            grow: 1.0,
        }
    }
    /// A fixed space.
    pub fn fixed(space: Space) -> Self {
        Self {
            size: space.points(),
            grow: 0.0,
        }
    }
}

impl Piece for Spacer {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        vec2(self.size, self.size)
    }
    fn show(&mut self, _ui: &mut Ui, _id: Id, _rect: Rect) {}
    fn item(&self) -> Item {
        Item::new().grow(self.grow).shrink(0.0)
    }
}

/// How far past a container's edge its children may still draw: room for the soft
/// shadow of a raised piece (lift up to about 0.5). Text is cut at its own edge regardless.
pub(crate) const SHADOW_ROOM: f32 = 32.0;

/// A size that can be drawn: finite and not below nothing.
pub(crate) fn sane(size: Vec2) -> Vec2 {
    let one = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
    vec2(one(size.x), one(size.y))
}
