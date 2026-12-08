//! Where a floating thing stands beside what opened it.

use egui::{Rect, Vec2, pos2, vec2};

/// Which side of its anchor a floating thing opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Under it (above when there is more room there), from its start edge.
    Below,
    /// Beside it, toward the reading end (a submenu): right in English, left in Hebrew.
    End,
}

/// How far a floating thing keeps from the screen's edges.
const MARGIN: f32 = 8.0;

/// The rect of a floating thing of `size` beside `anchor`, `gap` away, on `screen`.
/// It flips to the other side when there is no room, and is moved (not shrunk) to lie
/// 8 points inside the screen; only what is larger than the screen less 16 is shrunk.
pub fn place(anchor: Rect, size: Vec2, screen: Rect, side: Side, rtl: bool, gap: f32) -> Rect {
    let room = screen.shrink(MARGIN);
    let size = vec2(
        size.x.min(room.width()).max(0.0),
        size.y.min(room.height()).max(0.0),
    );
    let rect = match side {
        Side::Below => {
            let x = if rtl {
                anchor.right() - size.x
            } else {
                anchor.left()
            };
            let below = room.bottom() - (anchor.bottom() + gap);
            let above = (anchor.top() - gap) - room.top();
            let y = if below < size.y && above > below {
                anchor.top() - gap - size.y
            } else {
                anchor.bottom() + gap
            };
            Rect::from_min_size(pos2(x, y), size)
        }
        Side::End => {
            let right = room.right() - (anchor.right() + gap);
            let left = (anchor.left() - gap) - room.left();
            let go_right = if rtl {
                left < size.x && right > left
            } else {
                right >= size.x || right >= left
            };
            let x = if go_right {
                anchor.right() + gap
            } else {
                anchor.left() - gap - size.x
            };
            Rect::from_min_size(pos2(x, anchor.top()), size)
        }
    };
    let dx = if rect.right() > room.right() {
        room.right() - rect.right()
    } else if rect.left() < room.left() {
        room.left() - rect.left()
    } else {
        0.0
    };
    let dy = if rect.bottom() > room.bottom() {
        room.bottom() - rect.bottom()
    } else if rect.top() < room.top() {
        room.top() - rect.top()
    } else {
        0.0
    };
    rect.translate(vec2(dx, dy))
}
