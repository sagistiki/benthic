//! Charts (row 42). Bars are **Solid**: full colour with the kit's corner on four fine grid
//! lines; the bar under the pointer at full strength, the others toward the card, its value in
//! an ink tooltip above it. Lines are **Soft**: 2.2 wide, a soft fill under each fading to
//! nothing, a dot at the first line's last point, a legend of dots and names. Each on the kit's
//! card; every word and number written as the app writes it; read aloud bar by bar, point by
//! point; from the right in Hebrew.

use std::sync::OnceLock;

use egui::accesskit;
use egui::{
    Align2, Color32, Id, LayerId, Mesh, Order, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    Ui, UiBuilder, Widget, WidgetInfo, pos2, vec2,
};

use crate::palette::{Scheme, contrast, mix, to_oklch};
use crate::shape::outline;
use crate::surface::{Role, surface};
use crate::text::paint_line_in;
use crate::theme::Look;

/// The board's second colour, by day and by night.
const SECOND_DAY: Color32 = Color32::from_rgb(0x8e, 0x7d, 0xbe);
const SECOND_NIGHT: Color32 = Color32::from_rgb(0xa9, 0x9a, 0xd6);
/// How far apart (in OKLab) a series colour stands from those before it, or it is skipped.
const APART: f32 = 0.1;
/// The card's corner and how it stands; the room in from its sides.
const CARD: f32 = 20.0;
const CARD_LIFT: f32 = 0.3;
const EDGE: f32 = 16.0;
/// The title's size and its middle under the card's top.
const TITLE: f32 = 14.0;
const TITLE_Y: f32 = 24.0;
/// The highest value stands at this share of the plot.
const HIGHEST: f32 = 0.92;
/// Bars: the chart's height, the plot's top and bottom room, a bar's width and corner, how
/// far toward the bar's colour the others are, the day names' size and middle above the bottom.
const BARS_HEIGHT: f32 = 210.0;
const BARS_TOP: f32 = 52.0;
const BARS_BOTTOM: f32 = 34.0;
const BAR: f32 = 24.0;
const BAR_CORNER: f32 = 7.0;
const BAR_REST: f32 = 0.55;
const NAMES: f32 = 11.5;
const NAMES_Y: f32 = 18.0;
/// Lines: the chart's height, the plot's top and bottom room, the line's width, the fill under
/// the first line and under the rest, the last dot and its ring, the legend.
const LINES_HEIGHT: f32 = 190.0;
const LINES_TOP: f32 = 50.0;
const LINES_BOTTOM: f32 = 18.0;
pub(crate) const LINE: f32 = 2.2;
const FILL_FIRST: f32 = 0.26;
const FILL_REST: f32 = 0.22;
const DOT: f32 = 3.6;
const RING: f32 = 5.5;
const LEGEND: f32 = 12.0;
const LEGEND_DOT: f32 = 4.0;
const LEGEND_GAP: f32 = 26.0;
/// The ink tooltip: its height, corner, words, point, and room above what it is about.
const TIP: f32 = 24.0;
const TIP_CORNER: f32 = 8.0;
const TIP_WORDS: f32 = 12.0;
const TIP_POINT: f32 = 5.0;
const TIP_ABOVE: f32 = 8.0;
/// The kit's Strong weight (as the board's Strong face).
pub(crate) const STRONG: u16 = 620;

/// The colour of the `nth` series (from 0): the accent (lifted 16% toward white by night, as
/// the board has it), the board's second, then the palette in order, each as the theme shows
/// it. A colour too close to one already taken is skipped; past the last distinct one (about
/// ten), they come round again.
pub fn series_colour(look: &Look, nth: usize) -> Color32 {
    let night = look.night.clamp(0.0, 1.0);
    let palette = palette_shown()
        .iter()
        .map(|(day, by_night)| mix(*day, *by_night, night));
    let mut taken: Vec<Color32> = Vec::with_capacity(nth + 1);
    for c in [
        mix(look.tokens.accent, Color32::WHITE, 0.16 * night),
        mix(SECOND_DAY, SECOND_NIGHT, night),
    ]
    .into_iter()
    .chain(palette)
    {
        if taken.iter().all(|t| apart(*t, c) >= APART) {
            taken.push(c);
            if taken.len() > nth {
                return c;
            }
        }
    }
    taken[nth % taken.len()]
}

/// The palette's colours as the themes show them, by day and by night.
fn palette_shown() -> &'static [(Color32, Color32); 11] {
    static SHOWN: OnceLock<[(Color32, Color32); 11]> = OnceLock::new();
    SHOWN.get_or_init(|| {
        Scheme::PALETTE.map(|(_, s)| (s.tokens(false).accent, s.tokens(true).accent))
    })
}

/// How far apart two colours are, in OKLab.
fn apart(a: Color32, b: Color32) -> f32 {
    let lab = |c: Color32| {
        let [l, ch, h] = to_oklch(c);
        let h = h.to_radians();
        [l, ch * h.cos(), ch * h.sin()]
    };
    let (a, b) = (lab(a), lab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The muted ink, deepened toward the text where it would not read at 4.5:1 on `ground`.
pub(crate) fn quiet(look: &Look, ground: Color32) -> Color32 {
    let t = &look.tokens;
    let mut ink = t.muted;
    let mut k = 0.0;
    while contrast(ink, ground) < 4.5 && k < 1.0 {
        k += 0.05;
        ink = mix(t.muted, t.text, k);
    }
    ink
}

/// A number as the app writes it, or plainly.
type Format<'a> = Box<dyn Fn(f32) -> String + 'a>;

fn written(format: &Option<Format<'_>>, v: f32) -> String {
    match format {
        Some(f) => f(v),
        None => format!("{v}"),
    }
}

/// A finite value, or nothing.
fn finite(v: f32) -> Option<f32> {
    v.is_finite().then_some(v)
}

/// From `low` (at the plot's bottom) to `high` (its top): the highest value at 92% of the plot.
#[derive(Clone, Copy)]
pub(crate) struct Scale {
    low: f32,
    high: f32,
}

impl Scale {
    /// Over `values` (those that are finite), from zero or the lowest below it; bars always
    /// from zero (`from_zero`), what is below it standing at nothing.
    pub(crate) fn of(values: impl Iterator<Item = f32>, from_zero: bool) -> Scale {
        let (mut low, mut most) = (0.0_f32, 0.0_f32);
        for v in values.filter_map(finite) {
            if !from_zero {
                low = low.min(v);
            }
            most = most.max(v);
        }
        let high = if most > low {
            low + (most - low) / HIGHEST
        } else {
            low + 1.0
        };
        Scale { low, high }
    }
    /// How high `v` stands, 0 to 1.
    pub(crate) fn share(self, v: f32) -> f32 {
        let s = (v - self.low) / (self.high - self.low);
        if s.is_finite() {
            s.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// What a chart or tile stands on: the card (painted here), or the app's ground (the page by
/// default).
pub(crate) fn ground(ui: &Ui, look: &Look, rect: Rect, card: bool, on: Option<Color32>) -> Color32 {
    if card {
        surface(ui, look, rect, CARD, Role::Surface, CARD_LIFT).fill
    } else {
        on.unwrap_or(look.tokens.bg)
    }
}

/// How wide `words` are in the kit's face at `size` and `weight`.
fn width_of(ui: &Ui, words: &str, size: f32, weight: u16) -> f32 {
    crate::text::set_line(
        ui.ctx(),
        words,
        &crate::text::font_at(size, weight),
        Color32::WHITE,
        None,
    )
    .width
}

/// The four fine grid lines across `plot`: its top, thirds and bottom.
fn grid(painter: &Painter, look: &Look, plot: Rect) {
    let stroke = Stroke::new(1.0, look.tokens.line.gamma_multiply(0.7));
    for k in 0..4 {
        let y = plot.top() + plot.height() * k as f32 / 3.0;
        painter.line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], stroke);
    }
}

/// The title at the reading start of the card's top line, in `room` points.
fn title(ui: &Ui, look: &Look, rect: Rect, words: &str, ground: Color32, room: f32) {
    let (x, anchor) = if look.rtl {
        (rect.right() - EDGE, Align2::RIGHT_CENTER)
    } else {
        (rect.left() + EDGE, Align2::LEFT_CENTER)
    };
    let room = room.max(0.0);
    let clip = if look.rtl {
        Rect::from_x_y_ranges(x - room..=x, rect.y_range())
    } else {
        Rect::from_x_y_ranges(x..=x + room, rect.y_range())
    };
    let painter = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
    paint_line_in(
        &painter,
        pos2(x, rect.top() + TITLE_Y),
        anchor,
        words,
        TITLE,
        STRONG,
        look.tokens.text,
        Some(ground),
        room,
    );
}

/// The ink tooltip with `words`, its point on `at` (the top of what it is about).
fn tip(ui: &Ui, look: &Look, id: Id, at: Pos2, words: &str) {
    let ctx = ui.ctx();
    let (plate, ink) = (look.tokens.text, look.tokens.bg);
    let width = width_of(ui, words, TIP_WORDS, STRONG);
    let size = vec2((width + 18.0).max(48.0), TIP);
    let screen = ctx.content_rect();
    let left = (at.x - size.x / 2.0).clamp(
        screen.left() + 4.0,
        (screen.right() - 4.0 - size.x).max(screen.left() + 4.0),
    );
    // Above what it is about, kept on the screen.
    let top = (at.y - TIP_ABOVE - size.y).max(screen.top() + 4.0);
    let rect = Rect::from_min_size(pos2(left, top), size);
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, id.with("benthic-chart-tip")));
    let x = at.x.clamp(rect.left() + 10.0, rect.right() - 10.0);
    painter.add(Shape::convex_polygon(
        vec![
            pos2(x - TIP_POINT, rect.bottom() - 0.5),
            pos2(x, rect.bottom() + TIP_POINT),
            pos2(x + TIP_POINT, rect.bottom() - 0.5),
        ],
        plate,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        outline(rect, TIP_CORNER, look.softness),
        plate,
        Stroke::NONE,
    ));
    paint_line_in(
        &painter,
        rect.center(),
        Align2::CENTER_CENTER,
        words,
        TIP_WORDS,
        STRONG,
        ink,
        Some(plate),
        size.x - 12.0,
    );
}

/// A bar or point for screen readers: its name and its value as written (each made only when
/// screen readers ask).
fn read(ui: &Ui, id: Id, rect: Rect, name: impl Fn() -> String, value: impl Fn() -> String) {
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(accesskit::Role::Image, true, name()));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_value(value()));
}

/// Runs `draw` in a Ui screen readers know as a figure, named by the title.
fn figure<R>(ui: &mut Ui, salt: &str, title: Option<&str>, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let mut builder = UiBuilder::new()
        .id_salt(salt)
        .accessibility_role(accesskit::Role::Figure);
    if let Some(title) = title {
        builder = builder.accessibility_label(title.to_owned());
    }
    ui.scope_builder(builder, draw).inner
}

/// Bars, Solid: `ui.add(BarChart::new(&plays).labels(&days).title("Plays this week"))`.
pub struct BarChart<'a> {
    values: &'a [f32],
    labels: &'a [&'a str],
    title: Option<&'a str>,
    format: Option<Format<'a>>,
    height: f32,
    card: bool,
    on: Option<Color32>,
    hot: Option<usize>,
}

impl<'a> BarChart<'a> {
    pub fn new(values: &'a [f32]) -> Self {
        Self {
            values,
            labels: &[],
            title: None,
            format: None,
            height: BARS_HEIGHT,
            card: true,
            on: None,
            hot: None,
        }
    }
    /// A bar shown as if under the pointer, its value above it, for showcases and films; the
    /// pointer, when it is over the chart, still wins.
    pub fn hot(self, hot: Option<usize>) -> Self {
        Self { hot, ..self }
    }
    /// What each bar is, written under it (a day, a month), in the app's words.
    pub fn labels(self, labels: &'a [&'a str]) -> Self {
        Self { labels, ..self }
    }
    /// The chart's title, at the start of its top line; it names the chart for screen readers.
    pub fn title(self, title: &'a str) -> Self {
        Self {
            title: Some(title),
            ..self
        }
    }
    /// How a value is written (in the tooltip, and for screen readers): the app's own way.
    pub fn format(self, format: impl Fn(f32) -> String + 'a) -> Self {
        Self {
            format: Some(Box::new(format)),
            ..self
        }
    }
    /// The chart's height (210 as the board).
    pub fn height(self, height: f32) -> Self {
        Self {
            height: if height.is_finite() {
                height.max(BARS_TOP + BARS_BOTTOM)
            } else {
                BARS_HEIGHT
            },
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

impl Widget for BarChart<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let title_words = self.title;
        figure(ui, "benthic-bars", title_words, |ui| self.draw(ui))
    }
}

impl BarChart<'_> {
    fn draw(self, ui: &mut Ui) -> Response {
        let look = crate::look(ui);
        let t = look.tokens;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let id = response.id;
        let ground = ground(ui, &look, rect, self.card, self.on);
        if let Some(words) = self.title {
            title(ui, &look, rect, words, ground, rect.width() - 2.0 * EDGE);
        }
        let plot = Rect::from_min_max(
            pos2(rect.left() + EDGE, rect.top() + BARS_TOP),
            pos2(
                (rect.right() - EDGE).max(rect.left() + EDGE),
                rect.bottom() - BARS_BOTTOM,
            ),
        );
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        grid(&painter, &look, plot);
        let n = self.values.len();
        if n == 0 {
            return response;
        }
        let scale = Scale::of(self.values.iter().copied(), true);
        let slot = plot.width() / n as f32;
        let width = BAR.min(slot * 0.72);
        // The slot from the reading start.
        let slot_at = |i: usize| {
            let from = if look.rtl {
                plot.right() - slot * (i as f32 + 1.0)
            } else {
                plot.left() + slot * i as f32
            };
            Rect::from_x_y_ranges(from..=from + slot, plot.top()..=rect.bottom())
        };
        // The bar under the pointer: the slot it is in, over the plot and the names; a bar
        // without a value is never hot.
        let hot = ui
            .ctx()
            .pointer_hover_pos()
            .filter(|p| ui.rect_contains_pointer(rect) && plot.top() <= p.y)
            .and_then(|p| (0..n).find(|i| slot_at(*i).contains(p)))
            .or(self.hot.filter(|i| *i < n))
            .filter(|i| self.values[*i].is_finite());
        let colour = series_colour(&look, 0);
        let rest = mix(ground, colour, BAR_REST);
        let quiet = quiet(&look, ground);
        for (i, v) in self.values.iter().enumerate() {
            let s = slot_at(i);
            let cx = s.center().x;
            let height = plot.height() * finite(*v).map_or(0.0, |v| scale.share(v));
            let bar = Rect::from_min_max(
                pos2(cx - width / 2.0, plot.bottom() - height),
                pos2(cx + width / 2.0, plot.bottom()),
            );
            let is_hot = hot == Some(i);
            if height > 0.0 {
                painter.add(Shape::convex_polygon(
                    outline(bar, BAR_CORNER, look.softness),
                    if hot.is_none() || is_hot {
                        colour
                    } else {
                        rest
                    },
                    Stroke::NONE,
                ));
            }
            let label = self.labels.get(i).copied().unwrap_or("");
            if !label.is_empty() {
                let names = painter.with_clip_rect(s.intersect(painter.clip_rect()));
                paint_line_in(
                    &names,
                    pos2(cx, rect.bottom() - NAMES_Y),
                    Align2::CENTER_CENTER,
                    label,
                    NAMES,
                    if is_hot { STRONG } else { 400 },
                    if is_hot { t.text } else { quiet },
                    Some(ground),
                    slot,
                );
            }
            // Read by its label (its number without one), its value as written; a bar
            // without a value is not read, as a missing point is not.
            if v.is_finite() {
                let format = &self.format;
                read(
                    ui,
                    id.with(("bar", i)),
                    bar,
                    || {
                        if label.is_empty() {
                            format!("{}", i + 1)
                        } else {
                            label.to_owned()
                        }
                    },
                    || written(format, *v),
                );
            }
            if is_hot {
                tip(
                    ui,
                    &look,
                    id,
                    pos2(cx, bar.top()),
                    &written(&self.format, *v),
                );
            }
        }
        response
    }
}

/// Lines, Soft: `ui.add(LineChart::new().title("This month").series("Shows", &shows))`.
pub struct LineChart<'a> {
    series: Vec<(&'a str, &'a [f32])>,
    labels: &'a [&'a str],
    title: Option<&'a str>,
    format: Option<Format<'a>>,
    height: f32,
    card: bool,
    on: Option<Color32>,
}

impl Default for LineChart<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> LineChart<'a> {
    pub fn new() -> Self {
        Self {
            series: Vec::new(),
            labels: &[],
            title: None,
            format: None,
            height: LINES_HEIGHT,
            card: true,
            on: None,
        }
    }
    /// One line: its name (in the legend, and for screen readers) and its values, one a step.
    /// The first is drawn on top, in the accent.
    pub fn series(mut self, name: &'a str, values: &'a [f32]) -> Self {
        self.series.push((name, values));
        self
    }
    /// What each step is (a day, a week), for screen readers; the step's number without them.
    pub fn labels(self, labels: &'a [&'a str]) -> Self {
        Self { labels, ..self }
    }
    /// The chart's title, at the start of its top line; it names the chart for screen readers.
    pub fn title(self, title: &'a str) -> Self {
        Self {
            title: Some(title),
            ..self
        }
    }
    /// How a value is written (in the tooltip, and for screen readers): the app's own way.
    pub fn format(self, format: impl Fn(f32) -> String + 'a) -> Self {
        Self {
            format: Some(Box::new(format)),
            ..self
        }
    }
    /// The chart's height (190 as the board).
    pub fn height(self, height: f32) -> Self {
        Self {
            height: if height.is_finite() {
                height.max(LINES_TOP + LINES_BOTTOM)
            } else {
                LINES_HEIGHT
            },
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

impl Widget for LineChart<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let title_words = self.title;
        figure(ui, "benthic-lines", title_words, |ui| self.draw(ui))
    }
}

/// Draws `points` (None where a value is missing) as lines, with a soft fill from each run down
/// to `bottom` if `under` has any colour. Returns the last point drawn.
pub(crate) fn soft_line(
    painter: &Painter,
    points: &[Option<Pos2>],
    bottom: f32,
    colour: Color32,
    under: Color32,
) -> Option<Pos2> {
    let mut last = None;
    for run in points.split(|p| p.is_none()) {
        let run: Vec<Pos2> = run.iter().flatten().copied().collect();
        match run.len() {
            0 => continue,
            1 => {
                painter.circle_filled(run[0], LINE / 2.0, colour);
            }
            _ => {
                if under.a() > 0 {
                    let mut mesh = Mesh::default();
                    for p in &run {
                        mesh.colored_vertex(*p, under);
                        mesh.colored_vertex(pos2(p.x, bottom), Color32::TRANSPARENT);
                    }
                    for i in 0..run.len() as u32 - 1 {
                        mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2);
                        mesh.add_triangle(2 * i + 1, 2 * i + 3, 2 * i + 2);
                    }
                    painter.add(Shape::mesh(mesh));
                }
                painter.add(Shape::line(run.clone(), Stroke::new(LINE, colour)));
            }
        }
        last = run.last().copied();
    }
    last
}

impl LineChart<'_> {
    fn draw(self, ui: &mut Ui) -> Response {
        let look = crate::look(ui);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let id = response.id;
        let ground = ground(ui, &look, rect, self.card, self.on);
        let quiet = quiet(&look, ground);
        let colours: Vec<Color32> = (0..self.series.len())
            .map(|k| series_colour(&look, k))
            .collect();

        // The legend at the reading end of the top line, in the series' order. The title keeps
        // its width (at most half the line); the legend takes what is left, less 16 between
        // them, and a name with too little room is cut (and the check told).
        let y = rect.top() + TITLE_Y;
        let rtl = look.rtl;
        let inner = rect.shrink2(vec2(EDGE, 0.0));
        let line = inner.width().max(0.0);
        let title_keep = self
            .title
            .map_or(0.0, |w| width_of(ui, w, TITLE, STRONG).min(line / 2.0));
        let legend_room =
            (line - title_keep - if self.title.is_some() { EDGE } else { 0.0 }).max(0.0);
        let dot_room = 9.0 + LEGEND_DOT;
        let toward = if rtl { 1.0 } else { -1.0 };
        let mut x = if rtl { inner.left() } else { inner.right() };
        let mut used = 0.0;
        let mut extent = 0.0_f32;
        let clipped = ui.painter().with_clip_rect(inner.intersect(ui.clip_rect()));
        for (k, (name, _)) in self.series.iter().enumerate().rev() {
            let available = legend_room - used - dot_room;
            if available < LEGEND {
                break;
            }
            let drawn = width_of(ui, name, LEGEND, 400).min(available);
            let near = x + toward * drawn;
            let span = Rect::from_x_y_ranges(
                x.min(near)..=x.max(near),
                rect.top()..=rect.top() + 2.0 * TITLE_Y,
            );
            let anchor = if rtl {
                Align2::LEFT_CENTER
            } else {
                Align2::RIGHT_CENTER
            };
            paint_line_in(
                &clipped.with_clip_rect(span.intersect(clipped.clip_rect())),
                pos2(x, y),
                anchor,
                name,
                LEGEND,
                400,
                quiet,
                Some(ground),
                available,
            );
            clipped.circle_filled(pos2(near + toward * 9.0, y), LEGEND_DOT, colours[k]);
            let said = name.to_string();
            let words = Rect::from_x_y_ranges(span.x_range(), y - LEGEND * 0.7..=y + LEGEND * 0.7);
            ui.interact(words, id.with(("legend", k)), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(accesskit::Role::Label, true, said.clone()));
            extent = used + drawn + dot_room;
            used += drawn + LEGEND_GAP;
            x = near + toward * LEGEND_GAP;
        }
        if let Some(words) = self.title {
            // Up to the legend's last dot, less 16.
            let room = if extent > 0.0 {
                line - extent - EDGE
            } else {
                line
            };
            title(ui, &look, rect, words, ground, room);
        }

        let plot = Rect::from_min_max(
            pos2(rect.left() + EDGE, rect.top() + LINES_TOP),
            pos2(
                (rect.right() - EDGE).max(rect.left() + EDGE),
                rect.bottom() - LINES_BOTTOM,
            ),
        );
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        grid(&painter, &look, plot);
        let steps = self.series.iter().map(|(_, v)| v.len()).max().unwrap_or(0);
        if steps == 0 {
            return response;
        }
        let scale = Scale::of(
            self.series.iter().flat_map(|(_, v)| v.iter().copied()),
            false,
        );
        let x_at = |i: usize| {
            let share = if steps == 1 {
                0.5
            } else {
                i as f32 / (steps - 1) as f32
            };
            if look.rtl {
                plot.right() - plot.width() * share
            } else {
                plot.left() + plot.width() * share
            }
        };
        let at = |v: f32, i: usize| {
            finite(v).map(|v| pos2(x_at(i), plot.bottom() - plot.height() * scale.share(v)))
        };
        let points: Vec<Vec<Option<Pos2>>> = self
            .series
            .iter()
            .map(|(_, values)| values.iter().enumerate().map(|(i, v)| at(*v, i)).collect())
            .collect();
        // The first drawn last, on top; a dot at its last point.
        for k in (0..self.series.len()).rev() {
            let share = if k == 0 { FILL_FIRST } else { FILL_REST };
            let last = soft_line(
                &painter,
                &points[k],
                plot.bottom(),
                colours[k],
                colours[k].gamma_multiply(share),
            );
            if k == 0
                && let Some(last) = last
            {
                painter.circle_filled(last, RING, ground);
                painter.circle_filled(last, DOT, colours[k]);
            }
        }

        // Each point for screen readers.
        for (k, (name, values)) in self.series.iter().enumerate() {
            for (i, v) in values.iter().enumerate() {
                let Some(p) = points[k][i] else { continue };
                let (labels, format) = (self.labels, &self.format);
                read(
                    ui,
                    id.with(("point", k, i)),
                    Rect::from_center_size(p, vec2(8.0, 8.0)),
                    || match labels.get(i) {
                        Some(step) => format!("{name}, {step}"),
                        None => format!("{name}, {}", i + 1),
                    },
                    || written(format, *v),
                );
            }
        }

        // The point nearest the pointer: its step by the pointer's place along, then the
        // series whose point there is nearest.
        let pointer = ui
            .ctx()
            .pointer_hover_pos()
            .filter(|p| ui.rect_contains_pointer(rect) && plot.expand(8.0).contains(*p));
        if let Some(p) = pointer {
            let along = if look.rtl {
                (plot.right() - p.x) / plot.width()
            } else {
                (p.x - plot.left()) / plot.width()
            };
            let i = if steps == 1 || !along.is_finite() {
                0
            } else {
                ((along * (steps - 1) as f32).round().max(0.0) as usize).min(steps - 1)
            };
            let nearest = (0..self.series.len())
                .filter_map(|k| points[k].get(i).copied().flatten().map(|q| (k, q)))
                .min_by(|a, b| (a.1.y - p.y).abs().total_cmp(&(b.1.y - p.y).abs()));
            if let Some((k, q)) = nearest {
                painter.circle_filled(q, RING, ground);
                painter.circle_filled(q, DOT, colours[k]);
                let value = written(&self.format, self.series[k].1[i]);
                tip(ui, &look, id, pos2(q.x, q.y - RING), &value);
            }
        }
        response
    }
}
