//! Layout: rows, columns, stacks and wrapping rows of pieces that are measured
//! before they are drawn, spaced from a fixed scale, and turned over by
//! themselves when the interface reads from the right.

mod egui_piece;
mod flex;
mod piece;
mod space;
mod stack;

pub use egui_piece::Egui;
pub use flex::{Column, Justify, Row};
pub(crate) use piece::SHADOW_ROOM;
pub(crate) use piece::sane as sane_size;
pub use piece::{Align, Item, Piece, Spacer};
pub use space::Space;
pub use stack::Stack;
