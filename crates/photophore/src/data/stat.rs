//! Number tiles (row 42): what it is (12 Strong, muted), the figure (26 Strong), how it moved
//! as a solid badge, and the last days as a small Soft line, on the kit's card. Mirrored in
//! Hebrew; every word the app's.

use egui::{
    Align, Align2, Color32, Layout, Pos2, Rect, Response, Sense, Ui, UiBuilder, Widget, WidgetInfo,
    pos2, vec2,
};

use super::chart::{STRONG, Scale, quiet, series_colour, soft_line};
use crate::text::paint_line_in;
use crate::widgets::{Badge, Tone};

/// The tile's height (on the charts' card); the room in from its sides.
const HEIGHT: f32 = 104.0;
const EDGE: f32 = 16.0;
/// The middles of what it is, the figure and the badge, under the top.
const WHAT_Y: f32 = 22.0;
const FIGURE_Y: f32 = 52.0;
const MOVED_Y: f32 = 82.0;
const BADGE: f32 = 20.0;
/// The trend: from 18 after the badge (at least 78 from the start), from 68 to 92 down.
const TREND_AFTER: f32 = 18.0;
const TREND_FROM: f32 = 78.0;
const TREND_TOP: f32 = 68.0;
const TREND_BOTTOM: f32 = 92.0;
/// The soft fill under the trend.
const TREND_FILL: f32 = 0.28;

/// `ui.add(Stat::new("Plays", "12,480").moved("+8%", Tone::Good).trend(&last_days))`.
pub struct Stat<'a> {
    what: &'a str,
    figure: &'a str,
    moved: Option<(&'a str, Tone)>,
    trend: &'a [f32],
    colour: usize,
    card: bool,
    on: Option<Color32>,
}

impl<'a> Stat<'a> {
    /// What it is, and the figure as the app writes it.
    pub fn new(what: &'a str, figure: &'a str) -> Self {
        Self {
            what,
            figure,
            moved: None,
            trend: &[],
            colour: 0,
            card: true,
            on: None,
        }
    }
    /// How it moved ("+8%"), as a solid badge of `tone` (Good, Bad, Care...).
    pub fn moved(self, words: &'a str, tone: Tone) -> Self {
        Self {
            moved: Some((words, tone)),
            ..self
        }
    }
    /// The last days (or any steps) as a small line, from zero (or its lowest, below zero),
    /// its highest at 92% of the line's room.
    pub fn trend(self, values: &'a [f32]) -> Self {
        Self {
            trend: values,
            ..self
        }
    }
    /// Which series colour its line takes: 0 the accent (the default), 1 the next...
    /// (`series_colour`), so tiles beside a chart match its lines.
    pub fn colour(self, nth: usize) -> Self {
        Self {
            colour: nth,
            ..self
        }
    }
    /// On the kit's card (the default), or straight on what is around it.
    pub fn card(self, card: bool) -> Self {
        Self { card, ..self }
    }
    /// What it sits on without a card (the page by default; a panel's or card's colour).
    pub fn on(self, ground: Color32) -> Self {
        Self {
            on: Some(ground),
            ..self
        }
    }
}

impl Widget for Stat<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let look = crate::look(ui);
        let t = look.tokens;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
        let ground = super::chart::ground(ui, &look, rect, self.card, self.on);
        let rtl = look.rtl;
        // From the reading start, `d` points in.
        let start = |d: f32| {
            if rtl {
                rect.right() - d
            } else {
                rect.left() + d
            }
        };
        let anchor = if rtl {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        let room = (rect.width() - 2.0 * EDGE).max(0.0);
        let inner = rect.shrink2(vec2(EDGE, 0.0));
        let painter = ui.painter().with_clip_rect(inner.intersect(ui.clip_rect()));
        let words = |y: f32, text: &str, size: f32, colour, salt: &str| {
            let at = paint_line_in(
                &painter,
                pos2(start(EDGE), rect.top() + y),
                anchor,
                text,
                size,
                STRONG,
                colour,
                Some(ground),
                room,
            );
            let said = text.to_owned();
            ui.interact(
                at.intersect(inner),
                response.id.with(("photophore-stat", salt)),
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, said.clone()));
        };
        words(WHAT_Y, self.what, 12.0, quiet(&look, ground), "what");
        words(FIGURE_Y, self.figure, 26.0, t.text, "figure");

        // The badge from the start; the trend after it.
        let mut trend_from = EDGE;
        if let Some((moved, tone)) = self.moved {
            let row = Rect::from_x_y_ranges(
                inner.x_range(),
                rect.top() + MOVED_Y - BADGE / 2.0..=rect.top() + MOVED_Y + BADGE / 2.0,
            );
            let layout = if rtl {
                Layout::right_to_left(Align::Center)
            } else {
                Layout::left_to_right(Align::Center)
            };
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(("photophore-stat-moved", response.id))
                    .max_rect(row)
                    .layout(layout),
            );
            child.set_clip_rect(row.intersect(ui.clip_rect()));
            let badge = child.add(Badge::new(moved).tone(tone).height(BADGE)).rect;
            trend_from = (badge.width() + EDGE + TREND_AFTER).max(TREND_FROM);
        }
        // Its room from there to 16 before the end: none, no trend.
        let trend_room = rect.width() - EDGE - trend_from;
        let (a, b) = (start(trend_from), start(rect.width() - EDGE));
        let spark = Rect::from_x_y_ranges(
            a.min(b)..=a.max(b),
            rect.top() + TREND_TOP..=rect.top() + TREND_BOTTOM,
        );
        if trend_room > 0.0 && self.trend.iter().any(|v| v.is_finite()) {
            // As the lines: from zero, the highest at 92% of its height.
            let scale = Scale::of(self.trend.iter().copied(), false);
            let n = self.trend.len();
            let points: Vec<Option<Pos2>> = self
                .trend
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    v.is_finite().then(|| {
                        let along = if n == 1 {
                            0.5
                        } else {
                            i as f32 / (n - 1) as f32
                        };
                        let x = if rtl {
                            spark.right() - spark.width() * along
                        } else {
                            spark.left() + spark.width() * along
                        };
                        pos2(x, spark.bottom() - spark.height() * scale.share(*v))
                    })
                })
                .collect();
            let colour = series_colour(&look, self.colour);
            soft_line(
                &ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())),
                &points,
                spark.bottom(),
                colour,
                colour.gamma_multiply(TREND_FILL),
            );
        }
        response
    }
}
