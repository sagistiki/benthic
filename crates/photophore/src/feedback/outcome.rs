//! Success and failure, as Mark: a button's label becomes a mark for 1.2 s; a field's edge and
//! a note under it say how it went.

use egui::{Color32, Context, Id};

use crate::palette::mix;
use crate::theme::Look;

/// How something went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Good,
    Bad,
}

/// How long a button shows its mark.
pub const MARK_SECONDS: f64 = 1.2;

const GREEN: Color32 = Color32::from_rgb(0x60, 0xd3, 0x94);
pub(crate) const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);

impl Outcome {
    /// The outcome's colour as something to read on the page: as on the board Sagi chose,
    /// deeper by day; the red lighter by night.
    pub fn ink(self, look: &Look) -> Color32 {
        let (hue, night, day) = match self {
            Outcome::Good => (GREEN, 0.0, 0.42),
            Outcome::Bad => (RED, 0.18, 0.25),
        };
        mix(
            mix(hue, Color32::BLACK, day),
            mix(hue, Color32::WHITE, night),
            look.night,
        )
    }
    /// The icon that says it.
    pub fn icon(self) -> &'static str {
        match self {
            Outcome::Good => "success",
            Outcome::Bad => "warning",
        }
    }
    /// The mark a button shows.
    pub(crate) fn mark(self) -> &'static str {
        match self {
            Outcome::Good => "check",
            Outcome::Bad => "close",
        }
    }
}

fn key(id: Id) -> Id {
    id.with("photophore-mark")
}

/// Tells the button with `id` how what it started went: for 1.2 s its label becomes a mark
/// (a check, or a cross on red). Say it in words too, in a toast or a field's note: the
/// button's name does not change.
pub fn mark(ctx: &Context, id: Id, outcome: Outcome) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(key(id), (outcome, now)));
    ctx.request_repaint();
}

/// The mark the control with `id` shows now, if any.
pub(crate) fn marked(ctx: &Context, id: Id) -> Option<Outcome> {
    let (outcome, at) = ctx.data(|d| d.get_temp::<(Outcome, f64)>(key(id)))?;
    let now = ctx.input(|i| i.time);
    let left = MARK_SECONDS - (now - at);
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        Some(outcome)
    } else {
        ctx.data_mut(|d| d.remove::<(Outcome, f64)>(key(id)));
        None
    }
}
