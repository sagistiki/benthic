//! Badges, chips and counts: Solid. A full pill of one colour, its text dark or white,
//! whichever reads; a count on an icon always solid red.

use egui::{
    Color32, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use super::button::{ink_on, strong};
use super::control::{control, focus_ring};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::text::{SetLine, install_fonts, set_line};
use crate::theme::Look;

/// What a badge says by its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Plain,
    Accent,
    Good,
    Care,
    Bad,
}

const GOOD: Color32 = Color32::from_rgb(0x60, 0xd3, 0x94);
const CARE: Color32 = Color32::from_rgb(0xff, 0xd9, 0x7d);
const BAD: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);
const DARK_INK: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1e);

/// A tone's fill, and the colour of what is written on it.
pub fn tone_colours(look: &Look, tone: Tone) -> (Color32, Color32) {
    let t = &look.tokens;
    match tone {
        Tone::Plain => {
            let fill = mix(t.bg, t.text, 0.78);
            (fill, ink_on(fill))
        }
        Tone::Accent => (t.accent, t.on_accent),
        Tone::Good => (GOOD, ink_on(GOOD)),
        Tone::Care => (CARE, ink_on(CARE)),
        Tone::Bad => (BAD, ink_on(BAD)),
    }
}

fn pill(ui: &Ui, rect: Rect, fill: Color32) {
    ui.painter().add(Shape::convex_polygon(
        outline(rect, rect.height() / 2.0, Softness::Round),
        fill,
        Stroke::NONE,
    ));
}

/// The parts of a pill, laid out.
struct Pill<'a> {
    text: &'a str,
    tone: Tone,
    height: f32,
    icon: Option<&'a str>,
    close: bool,
}

impl Pill<'_> {
    fn text_size(&self) -> f32 {
        if self.height < 22.0 { 11.0 } else { 12.0 }
    }
    fn pad(&self) -> f32 {
        self.height * 0.42
    }
    fn mark(&self) -> f32 {
        (self.height * 0.58).round()
    }
    fn line(&self, ui: &Ui, colour: Color32) -> Option<SetLine> {
        (!self.text.is_empty()).then(|| {
            install_fonts(ui.ctx());
            set_line(ui.ctx(), self.text, &strong(self.text_size()), colour, None)
        })
    }
    fn lead(&self) -> f32 {
        if self.icon.is_some() {
            self.mark() + 4.0
        } else {
            0.0
        }
    }
    fn close_width(&self) -> f32 {
        if self.close { self.mark() + 3.0 } else { 0.0 }
    }
    fn width(&self, ui: &Ui) -> f32 {
        let text = self.line(ui, Color32::WHITE).map_or(0.0, |l| l.width);
        2.0 * self.pad() + self.lead() + text + self.close_width()
    }
    /// Paints the pill in `rect`; returns where its close mark stands, if it has one.
    fn paint(&self, ui: &Ui, look: &Look, rect: Rect) -> Option<Rect> {
        let (fill, ink) = tone_colours(look, self.tone);
        pill(ui, rect, fill);
        let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
        let line = self.line(ui, ink);
        let text = line.as_ref().map_or(0.0, |l| l.width);
        let mark = self.mark();
        // Read from the right, the icon leads at the right and the close mark ends at the left.
        let (start, dir) = if look.rtl {
            (rect.right() - self.pad(), -1.0)
        } else {
            (rect.left() + self.pad(), 1.0)
        };
        let mut x = start;
        if let Some(icon) = self.icon {
            let c = pos2(x + dir * mark / 2.0, rect.center().y);
            Icon::new(icon).paint_on(
                &painter,
                Rect::from_center_size(c, Vec2::splat(mark)),
                ink,
                look.rtl,
            );
            x += dir * (mark + 4.0);
        }
        if let Some(line) = &line {
            let left = if dir > 0.0 { x } else { x - text };
            let y = rect.center().y - line.height / 2.0;
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(left + dx, y), galley.clone(), ink);
            }
            crate::record::line(
                ui.ctx(),
                pos2(left, y),
                line,
                ink,
                Some(fill),
                self.text_size(),
                true,
                (rect.width() - 2.0 * self.pad() - self.lead() - self.close_width()).max(0.0),
            );
            x += dir * text;
        }
        self.close.then(|| {
            let c = pos2(x + dir * (3.0 + mark / 2.0), rect.center().y);
            Icon::new("close").paint_on(
                &painter,
                Rect::from_center_size(c, Vec2::splat(mark * 0.82)),
                ink.gamma_multiply(0.75),
                look.rtl,
            );
            Rect::from_center_size(c, Vec2::splat((mark + 6.0).max(24.0)))
        })
    }
}

/// A short word or number in a pill: `ui.add(Badge::new("Live").tone(Tone::Accent))`.
pub struct Badge<'a> {
    pill: Pill<'a>,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            pill: Pill {
                text,
                tone: Tone::Plain,
                height: 24.0,
                icon: None,
                close: false,
            },
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.pill.tone = tone;
        self
    }
    /// 24 by default; 20 for counts and tables, 22 for people, 28 for tags.
    pub fn height(mut self, height: f32) -> Self {
        self.pill.height = if height.is_finite() {
            height.clamp(12.0, 64.0)
        } else {
            24.0
        };
        self
    }
    pub fn icon(mut self, name: &'a str) -> Self {
        self.pill.icon = Some(name);
        self
    }
}

impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = vec2(self.pill.width(ui), self.pill.height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            self.pill.paint(ui, &look, rect);
        }
        let text = self.pill.text.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        response
    }
}

impl Piece for Badge<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.pill.width(ui).min(max.x.max(0.0)), self.pill.height)
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        let look = crate::look(ui);
        self.pill.paint(ui, &look, rect);
    }
}

/// What a chip did this frame.
pub struct ChipResponse {
    pub response: Response,
    /// Its close mark was clicked (or pressed with the keyboard).
    pub removed: bool,
}

/// A tag, 28 high, that can be removed: `if Chip::new("Techno").removable(true).show(ui).removed { .. }`.
pub struct Chip<'a> {
    pill: Pill<'a>,
    remove_name: Option<String>,
}

impl<'a> Chip<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            pill: Pill {
                text,
                tone: Tone::Plain,
                height: 28.0,
                icon: None,
                close: false,
            },
            remove_name: None,
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.pill.tone = tone;
        self
    }
    pub fn icon(mut self, name: &'a str) -> Self {
        self.pill.icon = Some(name);
        self
    }
    /// A close mark at its end, its own button named "Remove <text>".
    pub fn removable(mut self, removable: bool) -> Self {
        self.pill.close = removable;
        self
    }

    /// Its close button's name, instead of "Remove <text>" (for the tag field's app).
    pub(crate) fn remove_name(mut self, name: String) -> Self {
        self.remove_name = Some(name);
        self
    }
    /// Its width, at its height.
    pub(crate) fn width_in(&self, ui: &Ui) -> f32 {
        self.pill.width(ui)
    }
    /// Draws it in `rect` (a body named by its text, its close button under `id`).
    pub(crate) fn show_in(&self, ui: &mut Ui, id: Id, rect: Rect) -> ChipResponse {
        let response = ui.interact(rect, id.with("photophore chip body"), Sense::hover());
        self.draw(ui, id, rect, response)
    }

    pub fn show(self, ui: &mut Ui) -> ChipResponse {
        let size = vec2(self.pill.width(ui), self.pill.height);
        let (id, rect) = super::control::place(ui, size);
        let response = ui.interact(rect, id.with("photophore chip body"), Sense::hover());
        self.draw(ui, id, rect, response)
    }

    fn draw(&self, ui: &mut Ui, id: Id, rect: Rect, response: Response) -> ChipResponse {
        let look = crate::look(ui);
        let close = self.pill.paint(ui, &look, rect);
        let text = self.pill.text.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        let mut removed = false;
        if let Some(close) = close {
            let (r, state) = control(ui, id.with("close"), close, true);
            removed = r.clicked();
            if state.focus {
                focus_ring(ui, &look, close.shrink(3.0), close.height() / 2.0);
            }
            let name = self
                .remove_name
                .clone()
                .unwrap_or_else(|| format!("Remove {}", self.pill.text));
            r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
        }
        ChipResponse { response, removed }
    }
}

impl Piece for Chip<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.pill.width(ui).min(max.x.max(0.0)), self.pill.height)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let response = ui.interact(rect, id, Sense::hover());
        let _ = self.draw(ui, id, rect, response);
    }
}

/// A count on an icon's corner, always solid red: `count_on(ui, bell_centre, 24.0, unread)`.
/// Above 99 it reads "99+"; 0 draws nothing.
pub fn count_on(ui: &Ui, at: Pos2, icon: f32, count: u32) {
    if count == 0 || !icon.is_finite() || icon <= 0.0 {
        return;
    }
    let k = icon / 24.0;
    let text = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let wide = match text.chars().count() {
        1 => 18.0,
        2 => 24.0,
        _ => 30.0,
    } * k;
    let dot = Rect::from_center_size(at + vec2(11.0, -9.0) * k, vec2(wide, 18.0 * k));
    let look = crate::look(ui);
    pill(ui, dot.expand(2.0 * k), look.tokens.bg);
    pill(ui, dot, BAD);
    install_fonts(ui.ctx());
    let line = set_line(ui.ctx(), &text, &strong(10.5 * k), DARK_INK, None);
    let left = dot.center().x - line.width / 2.0;
    let top = dot.center().y - line.height / 2.0;
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        ui.painter()
            .galley(pos2(left + x, top), galley.clone(), DARK_INK);
    }
}
