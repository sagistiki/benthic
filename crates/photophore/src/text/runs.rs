//! Setting a line: the stretches egui gets, one after another, left to right.
//!
//! egui shapes a stretch of Hebrew from the right by itself, but does not put
//! the words of a mixed line in order. So the line is cut into stretches in the
//! order they stand on the screen: a stretch of Hebrew or Arabic letters goes
//! over as typed, anything else in the order drawn with its brackets turned.

use std::sync::Arc;

use egui::{Align2, Color32, Context, FontId, Galley, Painter, Pos2, Rect, Vec2, pos2, vec2};

use super::bidi::{VisualLine, joins_before, mirrored, steers, visual_map};
use super::style::TextStyle;

/// A stretch of a line to hand to egui as one piece.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawRun {
    /// The letters to hand over: as typed for a stretch of Hebrew or Arabic letters
    /// and their points, which egui sets from the right itself; in the order drawn,
    /// brackets turned, for anything else.
    pub text: String,
    pub hebrew: bool,
    /// For each place of the stretch on the screen, left to right: which typed letter of the line stands there.
    pub places: Vec<usize>,
}

/// Whether egui sets a letter from the right in a stretch of its own:
/// Hebrew and Arabic letters and their points.
fn sets_itself_from_the_right(c: char) -> bool {
    matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFE}')
}

/// The stretches of `line`, left to right, by its map.
pub fn draw_runs(line: &str, map: &VisualLine) -> Vec<DrawRun> {
    let letters: Vec<char> = line.chars().collect();
    let mut runs: Vec<DrawRun> = Vec::new();
    for (v, typed) in map.order.iter().enumerate() {
        let Some(&c) = letters.get(*typed) else {
            continue;
        };
        let hebrew = sets_itself_from_the_right(c);
        let shown = if steers(c) {
            None
        } else if map.right[v] && !hebrew {
            Some(mirrored(c))
        } else {
            Some(c)
        };
        match runs.last_mut() {
            Some(run) if run.hebrew == hebrew => {
                run.places.push(*typed);
                run.text.extend(shown);
            }
            _ => runs.push(DrawRun {
                text: shown.into_iter().collect(),
                hebrew,
                places: vec![*typed],
            }),
        }
    }
    // A Hebrew stretch goes over as it was typed (egui turns it round itself), without the
    // marks that only steer direction. A stretch that stands left to right (under an override)
    // would be turned round too: it goes over a letter at a time, each with its points.
    let mut out = Vec::with_capacity(runs.len());
    for run in runs {
        if !run.hebrew {
            out.push(run);
            continue;
        }
        let forced = run.places.windows(2).any(|w| w[0] < w[1]);
        if forced {
            for place in run.places {
                let c = letters[place];
                match out.last_mut() {
                    Some(DrawRun {
                        hebrew: true,
                        text,
                        places,
                    }) if joins_before(c) && places.last().is_some_and(|p| p + 1 == place) => {
                        text.push(c);
                        places.push(place);
                    }
                    _ => out.push(DrawRun {
                        text: if steers(c) {
                            String::new()
                        } else {
                            c.to_string()
                        },
                        hebrew: true,
                        places: vec![place],
                    }),
                }
            }
            continue;
        }
        let mut typed = run.places.clone();
        typed.sort_unstable();
        let text = typed
            .iter()
            .map(|i| letters[*i])
            .filter(|c| !steers(*c))
            .collect();
        out.push(DrawRun { text, ..run });
    }
    out
}

/// One line laid in reading order: each run's galley and where it starts, and the line's size.
pub struct SetLine {
    pub runs: Vec<(f32, Arc<Galley>)>,
    pub width: f32,
    pub height: f32,
    pub map: VisualLine,
}

/// Lays `line` out in reading order. `base` as in `visual_map`.
pub fn set_line(
    ctx: &Context,
    line: &str,
    font: &FontId,
    colour: Color32,
    base: Option<bool>,
) -> SetLine {
    let map = visual_map(line, base);
    let mut runs = Vec::new();
    let mut x = 0.0;
    let mut height = ctx.fonts_mut(|f| f.row_height(font));
    for run in draw_runs(line, &map) {
        if run.text.is_empty() {
            continue;
        }
        let galley = ctx.fonts_mut(|f| f.layout_no_wrap(run.text, font.clone(), colour));
        let size = galley.size();
        runs.push((x, galley));
        x += size.x;
        height = height.max(size.y);
    }
    SetLine {
        runs,
        width: x,
        height,
        map,
    }
}

/// Paints `text` (lines split at '\n') with the block's corner or edge named by
/// `anchor` at `at`; every line is aligned to the anchor's side. Returns the rect it took.
pub fn paint_text(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    style: TextStyle,
    colour: Color32,
) -> Rect {
    paint_text_as(painter, at, anchor, text, style, colour, true)
}

/// The same; `record` says whether the words go to `photophore::record` (a `Text` records its own).
pub(crate) fn paint_text_as(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    style: TextStyle,
    colour: Color32,
    record: bool,
) -> Rect {
    let font = style.font_id();
    let lines: Vec<SetLine> = text
        .split('\n')
        .map(|line| set_line(painter.ctx(), line, &font, colour, None))
        .collect();
    let size = vec2(
        lines.iter().map(|l| l.width).fold(0.0, f32::max),
        lines.iter().map(|l| l.height).sum(),
    );
    let block = anchor.anchor_size(at, size);
    let mut y = block.top();
    for line in &lines {
        let left = match anchor.x() {
            egui::Align::Min => block.left(),
            egui::Align::Center => block.center().x - line.width / 2.0,
            egui::Align::Max => block.right() - line.width,
        };
        // (A run of nothing but spaces keeps its width but is not painted: epaint gives its bounds as NaN.)
        for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            painter.galley(pos2(left + x, y), galley.clone(), colour);
        }
        if record {
            crate::record::line(
                painter.ctx(),
                pos2(left, y),
                line,
                colour,
                None,
                style.size(),
                style.weight() >= 600,
                f32::INFINITY,
            );
        }
        y += line.height;
    }
    block
}

/// The size `text` takes in `style`.
pub(crate) fn measure(ctx: &Context, text: &str, style: TextStyle) -> (Vec2, bool) {
    let font = style.font_id();
    let mut size = Vec2::ZERO;
    let mut from_right = false;
    for (i, line) in text.split('\n').enumerate() {
        let set = set_line(ctx, line, &font, Color32::WHITE, None);
        if i == 0 {
            from_right = set.map.from_right;
        }
        size.x = size.x.max(set.width);
        size.y += set.height;
    }
    (size, from_right)
}

/// One line in the kit's face at any size and weight, its middle at `centre`, in reading
/// order, and recorded for `photophore::record` (and so for the check). Returns its rect.
pub(crate) fn paint_line_centred(
    painter: &Painter,
    centre: Pos2,
    text: &str,
    size: f32,
    weight: u16,
    colour: Color32,
    under: Option<Color32>,
) -> Rect {
    paint_line(
        painter,
        centre,
        Align2::CENTER_CENTER,
        text,
        size,
        weight,
        colour,
        under,
    )
}

/// The same with the line's corner or edge named by `anchor` at `at`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_line(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    weight: u16,
    colour: Color32,
    under: Option<Color32>,
) -> Rect {
    paint_line_in(
        painter,
        at,
        anchor,
        text,
        size,
        weight,
        colour,
        under,
        f32::INFINITY,
    )
}

/// The same in `room` points: what is wider is recorded as cut (the painter's clip cuts it).
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_line_in(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    weight: u16,
    colour: Color32,
    under: Option<Color32>,
    room: f32,
) -> Rect {
    let font = super::font_at(size, weight);
    let line = set_line(painter.ctx(), text, &font, colour, None);
    let block = anchor.anchor_size(at, vec2(line.width, line.height));
    // (Each run at its own place: a run of spaces keeps its width but is not painted.)
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        painter.galley(pos2(block.left() + x, block.top()), galley.clone(), colour);
    }
    crate::record::line(
        painter.ctx(),
        block.min,
        &line,
        colour,
        under,
        size,
        weight >= 600,
        room,
    );
    block
}
