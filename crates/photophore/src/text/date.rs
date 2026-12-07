//! Dates and the date picker, as Block (row 38): the chosen day a block of the accent, a range a
//! quiet band between its two ends, today a quiet ring. The words (months, weekdays, AM and PM)
//! come from a `Calendar` the app gives; the kit knows no language, only direction.

use egui::{
    Color32, Context, EventFilter, FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense,
    Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::{install_fonts, set_line};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::overlay::{Side, clicked_outside, close, is_open, open_from, place, show_floating};
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating_in, surface};

/// A day of the Gregorian calendar.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

fn leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// How many days `month` of `year` has.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Date {
    /// The day, if there is such a day.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
            .then_some(Date { year, month, day })
    }
    /// 0 for Sunday … 6 for Saturday.
    pub fn weekday(self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = if self.month < 3 {
            self.year - 1
        } else {
            self.year
        };
        let w = y + y.div_euclid(4) - y.div_euclid(100)
            + y.div_euclid(400)
            + T[self.month as usize - 1]
            + self.day as i32;
        w.rem_euclid(7) as u8
    }
    /// `n` months on (or back), the day held to the month's last.
    pub fn add_months(self, n: i32) -> Date {
        let total = self.year * 12 + (self.month as i32 - 1) + n;
        let (year, month) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u8);
        Date {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }
    /// Days since 1 January 1970 (from Howard Hinnant's civil calendar).
    fn days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }
    fn from_days(z: i64) -> Date {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + if month <= 2 { 1 } else { 0 }) as i32;
        Date { year, month, day }
    }
    /// `n` days on (or back).
    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.days() + n)
    }
}

/// The words of dates and times in one language, and how its week runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Calendar {
    pub months: [String; 12],
    /// Short names of the weekdays, Sunday first.
    pub weekdays: [String; 7],
    /// The day a week starts on: 0 Sunday … 6 Saturday.
    pub first_day: u8,
    pub hours_24: bool,
    pub am: String,
    pub pm: String,
    /// Before the month in a date ("ב" in Hebrew: "17 ביוני 2027").
    pub month_prefix: String,
}

fn words<const N: usize>(list: [&str; N]) -> [String; N] {
    list.map(String::from)
}

impl Calendar {
    /// English: the week from Sunday, 12 hours.
    pub fn english() -> Calendar {
        Calendar {
            months: words([
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]),
            weekdays: words(["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]),
            first_day: 0,
            hours_24: false,
            am: "AM".into(),
            pm: "PM".into(),
            month_prefix: String::new(),
        }
    }
    /// Hebrew: the week from Sunday, 24 hours.
    pub fn hebrew() -> Calendar {
        Calendar {
            months: words([
                "ינואר",
                "פברואר",
                "מרץ",
                "אפריל",
                "מאי",
                "יוני",
                "יולי",
                "אוגוסט",
                "ספטמבר",
                "אוקטובר",
                "נובמבר",
                "דצמבר",
            ]),
            weekdays: words(["א", "ב", "ג", "ד", "ה", "ו", "ש"]),
            first_day: 0,
            hours_24: true,
            am: "לפנה״צ".into(),
            pm: "אחה״צ".into(),
            month_prefix: "ב".into(),
        }
    }
    /// "17 June 2027" / "17 ביוני 2027".
    pub fn format(&self, d: Date) -> String {
        format!(
            "{} {}{} {}",
            d.day,
            self.month_prefix,
            self.months[d.month as usize - 1],
            d.year
        )
    }
    /// "June 2027" / "יוני 2027".
    pub fn month_title(&self, year: i32, month: u8) -> String {
        format!("{} {}", self.months[month as usize - 1], year)
    }
}

fn font(size: f32, strong: bool) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(
            if strong {
                "photophore-620"
            } else {
                "photophore-400"
            }
            .into(),
        ),
    )
}

/// A day, or two (a range): `ui.add(DatePicker::new(&mut date).calendar(Calendar::hebrew()))`.
/// The month opens under the field; `changed()` when a day is chosen.
pub struct DatePicker<'a> {
    from: &'a mut Date,
    to: Option<&'a mut Date>,
    calendar: Calendar,
    today: Option<Date>,
    label: &'a str,
    width: f32,
}

/// What the open month keeps.
#[derive(Clone, Copy)]
struct Shown {
    cursor: Date,
    anchor: Option<Date>,
}

impl<'a> DatePicker<'a> {
    pub fn new(value: &'a mut Date) -> Self {
        Self {
            from: value,
            to: None,
            calendar: Calendar::english(),
            today: None,
            label: "",
            width: 240.0,
        }
    }
    /// Two days and the days between them: the first click sets the start, the second the end.
    pub fn range(from: &'a mut Date, to: &'a mut Date) -> Self {
        Self {
            to: Some(to),
            ..Self::new(from)
        }
    }
    pub fn calendar(self, calendar: Calendar) -> Self {
        Self { calendar, ..self }
    }
    /// Today, ringed (the kit does not read the clock).
    pub fn today(self, today: Date) -> Self {
        Self {
            today: Some(today),
            ..self
        }
    }
    /// Its name for screen readers.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    fn words(&self) -> String {
        match self.to.as_deref() {
            Some(to) if *to != *self.from => format!(
                "{} – {}",
                self.calendar.format(*self.from),
                self.calendar.format(*to)
            ),
            _ => self.calendar.format(*self.from),
        }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let mut response = ui.interact(rect, id, Sense::click());
        let month_id = id.with("photophore-date-month");
        let key = id.with("photophore-date-shown");
        let open = is_open(&ctx, month_id);
        let by_keys = response.has_focus()
            && ctx.input(|i| {
                i.key_pressed(Key::Enter)
                    || i.key_pressed(Key::Space)
                    || i.key_pressed(Key::ArrowDown)
            });
        if open && response.clicked() && ctx.input(|i| i.pointer.any_click()) {
            close(&ctx, month_id);
        } else if !open && (response.clicked() || by_keys) {
            ctx.input_mut(|i| {
                for k in [Key::Enter, Key::Space, Key::ArrowDown] {
                    i.consume_key(Modifiers::NONE, k);
                }
            });
            open_from(&ctx, month_id, id);
            ctx.data_mut(|d| {
                d.insert_temp(
                    key,
                    Shown {
                        cursor: *self.from,
                        anchor: None,
                    },
                )
            });
        }
        let open = is_open(&ctx, month_id);
        // The field.
        if ui.is_rect_visible(rect) {
            surface(ui, &look, rect, 13.2, Role::Well, 0.0);
            if open {
                let edge = mix(t.accent, mix(t.accent, Color32::WHITE, 0.28), look.night);
                ui.painter().add(egui::Shape::closed_line(
                    outline(rect.shrink(0.75), 12.45, look.softness),
                    Stroke::new(1.5, edge),
                ));
            } else if response.has_focus() {
                crate::widgets::focus_ring(ui, &look, rect, 13.2);
            }
            let words = self.words();
            let line = set_line(&ctx, &words, &font(14.0, false), t.text, None);
            let room = (rect.width() - 14.0 - 44.0).max(0.0);
            let x = if rtl {
                rect.right() - 14.0 - line.width
            } else {
                rect.left() + 14.0
            };
            let clip_left = if rtl {
                rect.right() - 14.0 - room
            } else {
                rect.left() + 14.0
            };
            let painter =
                ui.painter()
                    .with_clip_rect(ui.clip_rect().intersect(Rect::from_min_size(
                        pos2(clip_left, rect.top()),
                        vec2(room, rect.height()),
                    )));
            let top = rect.center().y - line.height / 2.0;
            for (dx, g) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(x + dx, top), g.clone(), t.text);
            }
            crate::record::line(
                &ctx,
                pos2(x, top),
                &line,
                t.text,
                Some(t.well),
                14.0,
                false,
                room,
            );
            let ix = if rtl {
                rect.left() + 22.0
            } else {
                rect.right() - 22.0
            };
            Icon::new("calendar").paint_on(
                ui.painter(),
                Rect::from_center_size(pos2(ix, rect.center().y), Vec2::splat(18.0)),
                t.muted,
                false,
            );
        }
        if open {
            let mut shown: Shown = ctx.data(|d| d.get_temp(key)).unwrap_or(Shown {
                cursor: *self.from,
                anchor: None,
            });
            if let Some(chosen) = self.month(&ctx, month_id, rect, &mut shown) {
                let mut done = true;
                match self.to.as_deref_mut() {
                    None => *self.from = chosen,
                    Some(to) => match shown.anchor.take() {
                        None => {
                            shown.anchor = Some(chosen);
                            *self.from = chosen;
                            *to = chosen;
                            done = false;
                        }
                        Some(a) => {
                            *self.from = a.min(chosen);
                            *to = a.max(chosen);
                        }
                    },
                }
                response.mark_changed();
                if done {
                    close(&ctx, month_id);
                }
            }
            ctx.data_mut(|d| d.insert_temp(key, shown));
        }
        let (label, words) = (self.label.to_owned(), self.words());
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::ComboBox, true, label.clone());
            info.current_text_value = Some(words.clone());
            info
        });
        response
    }

    /// The open month under `field`; returns the day chosen on this frame.
    fn month(&self, ctx: &Context, month_id: Id, field: Rect, shown: &mut Shown) -> Option<Date> {
        // Left open under something modal opened after it: it closes, giving that its keys.
        if crate::overlay::under_modal(ctx, month_id) {
            crate::overlay::close_quietly(ctx, month_id);
            return None;
        }
        let look = crate::theme::look_of(ctx);
        let t = look.tokens;
        let rtl = look.rtl;
        let cal = &self.calendar;
        // The keyboard: a day, a week, a month; Enter chooses; Escape closes.
        let (forward, back) = if rtl {
            (Key::ArrowLeft, Key::ArrowRight)
        } else {
            (Key::ArrowRight, Key::ArrowLeft)
        };
        let mut chosen = None;
        let pressed = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if pressed(forward) {
            shown.cursor = shown.cursor.add_days(1);
        }
        if pressed(back) {
            shown.cursor = shown.cursor.add_days(-1);
        }
        if pressed(Key::ArrowDown) {
            shown.cursor = shown.cursor.add_days(7);
        }
        if pressed(Key::ArrowUp) {
            shown.cursor = shown.cursor.add_days(-7);
        }
        if pressed(Key::PageDown) {
            shown.cursor = shown.cursor.add_months(1);
        }
        if pressed(Key::PageUp) {
            shown.cursor = shown.cursor.add_months(-1);
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            chosen = Some(shown.cursor);
        }
        if pressed(Key::Escape) {
            close(ctx, month_id);
            return None;
        }
        let (year, month) = (shown.cursor.year, shown.cursor.month);
        let width = field.width().max(280.0);
        let cell = (width - 24.0) / 7.0;
        let first = Date {
            year,
            month,
            day: 1,
        };
        let lead = (first.weekday() as i32 - cal.first_day as i32).rem_euclid(7) as usize;
        let rows = (lead + days_in_month(year, month) as usize).div_ceil(7);
        let height = 12.0 + 36.0 + 24.0 + rows as f32 * cell + 12.0;
        let panel = place(
            field,
            vec2(width, height),
            ctx.content_rect(),
            Side::Below,
            rtl,
            8.0,
        );
        let panel_id = month_id.with("panel");
        let mut go: Option<i32> = None;
        let mut clicked: Option<Date> = None;
        show_floating(ctx, month_id, panel, false, |ui| {
            let fill = mix(t.surface, mix(t.surface, t.raised, 0.5), look.night);
            floating_in(ui, &look, panel, 18.0, Role::Surface, 0.9, fill, t.text);
            // It holds the keyboard while it is open.
            let p = ui.interact(panel, panel_id, Sense::focusable_noninteractive());
            if !p.has_focus() {
                ui.memory_mut(|m| m.request_focus(panel_id));
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    panel_id,
                    EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            let accent_text = mix(
                mix(t.accent, Color32::BLACK, 0.2),
                mix(t.accent, Color32::WHITE, 0.48),
                look.night,
            );
            // The month and the way to the ones beside it.
            let head = panel.top() + 30.0;
            let title = set_line(
                ui.ctx(),
                &cal.month_title(year, month),
                &font(14.5, true),
                t.text,
                None,
            );
            let tx = if rtl {
                panel.right() - 18.0 - title.width
            } else {
                panel.left() + 18.0
            };
            paint(
                ui,
                &title,
                pos2(tx, head - title.height / 2.0),
                t.text,
                fill,
                14.5,
                true,
            );
            for (k, step) in [(0usize, -1i32), (1, 1)] {
                // Earlier toward the start, later toward the end.
                let x = match (rtl, step) {
                    (false, -1) => panel.right() - 50.0,
                    (false, _) => panel.right() - 22.0,
                    (true, -1) => panel.left() + 50.0,
                    (true, _) => panel.left() + 22.0,
                };
                let icon = if (step < 0) != rtl {
                    "chevron-left"
                } else {
                    "chevron-right"
                };
                let b = Rect::from_center_size(pos2(x, head), Vec2::splat(28.0));
                let r = ui.interact(b, month_id.with(("nav", k)), Sense::click());
                if r.hovered() {
                    ui.painter().add(egui::Shape::convex_polygon(
                        outline(b, 8.0, look.softness),
                        mix(fill, t.text, 0.08),
                        Stroke::NONE,
                    ));
                }
                Icon::new(icon).paint_on(
                    ui.painter(),
                    Rect::from_center_size(b.center(), Vec2::splat(15.0)),
                    t.text,
                    false,
                );
                let target = shown.cursor.add_months(step);
                let name = cal.month_title(target.year, target.month);
                r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
                if r.clicked() {
                    go = Some(step);
                }
            }
            let col = |c: usize| {
                let c = if rtl { 6 - c } else { c };
                panel.left() + 12.0 + cell * (c as f32 + 0.5)
            };
            for c in 0..7 {
                let name = &cal.weekdays[(cal.first_day as usize + c) % 7];
                let l = set_line(ui.ctx(), name, &font(11.0, true), t.muted, None);
                paint(
                    ui,
                    &l,
                    pos2(col(c) - l.width / 2.0, panel.top() + 58.0 - l.height / 2.0),
                    t.muted,
                    fill,
                    11.0,
                    true,
                );
            }
            let top = panel.top() + 12.0 + 36.0 + 24.0;
            let (from, to) = match self.to.as_deref() {
                Some(to) => (*self.from, *to),
                None => (*self.from, *self.from),
            };
            for day in 1..=days_in_month(year, month) {
                let date = Date { year, month, day };
                let slot = lead + day as usize - 1;
                let c = pos2(col(slot % 7), top + cell * ((slot / 7) as f32 + 0.5));
                let r = Rect::from_center_size(c, Vec2::splat(cell - 4.0));
                let resp = ui.interact(r, month_id.with(("day", day)), Sense::click());
                let end = date == from || date == to;
                let inside = from < date && date < to;
                let mut ink = t.text;
                let mut under = fill;
                if inside {
                    under = mix(fill, t.accent, 0.13 + (0.22 - 0.13) * look.night);
                    ui.painter().add(egui::Shape::convex_polygon(
                        outline(
                            Rect::from_center_size(c, vec2(cell, cell - 4.0)),
                            4.0,
                            look.softness,
                        ),
                        under,
                        Stroke::NONE,
                    ));
                    ink = accent_text;
                }
                if end {
                    under = t.accent;
                    ui.painter().add(egui::Shape::convex_polygon(
                        outline(r, r.height() * 0.30, look.softness),
                        t.accent,
                        Stroke::NONE,
                    ));
                    ink = t.on_accent;
                } else if resp.hovered() || date == shown.cursor {
                    under = mix(fill, t.text, 0.08);
                    ui.painter().add(egui::Shape::convex_polygon(
                        outline(r, r.height() * 0.30, look.softness),
                        under,
                        Stroke::NONE,
                    ));
                }
                if Some(date) == self.today && !end {
                    ui.painter().add(egui::Shape::closed_line(
                        outline(r.shrink(0.75), r.height() * 0.30 - 0.75, look.softness),
                        Stroke::new(1.5, mix(t.line, t.muted, 0.7)),
                    ));
                }
                let n = set_line(
                    ui.ctx(),
                    &day.to_string(),
                    &font(13.0, end),
                    ink,
                    Some(false),
                );
                paint(
                    ui,
                    &n,
                    pos2(c.x - n.width / 2.0, c.y - n.height / 2.0),
                    ink,
                    under,
                    13.0,
                    end,
                );
                if resp.clicked() {
                    clicked = Some(date);
                }
                let name = cal.format(date);
                resp.widget_info(|| {
                    WidgetInfo::selected(egui::Role::Button, true, end, name.clone())
                });
            }
        });
        if let Some(step) = go {
            shown.cursor = shown.cursor.add_months(step);
        }
        if clicked.is_some() {
            shown.cursor = clicked.unwrap_or(shown.cursor);
            chosen = clicked;
        }
        if chosen.is_none() && clicked_outside(ctx, panel, field) {
            close(ctx, month_id);
        }
        chosen
    }
}

fn paint(
    ui: &Ui,
    line: &super::SetLine,
    at: egui::Pos2,
    ink: Color32,
    under: Color32,
    size: f32,
    strong: bool,
) {
    for (dx, g) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        ui.painter().galley(pos2(at.x + dx, at.y), g.clone(), ink);
    }
    crate::record::line(
        ui.ctx(),
        at,
        line,
        ink,
        Some(under),
        size,
        strong,
        line.width,
    );
}

impl Widget for DatePicker<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, vec2(self.width, 44.0));
        self.draw(ui, id, rect)
    }
}

impl Piece for DatePicker<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.width.min(max.x.max(0.0)), 44.0)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}

/// A time of day: two small Wells, the hour and the minute (left to right in any language), and
/// with 12 hours a Raised choice of AM and PM. `changed()` when it changes.
pub struct TimeField<'a> {
    hour: &'a mut u8,
    minute: &'a mut u8,
    calendar: Calendar,
    label: &'a str,
    names: (&'a str, &'a str),
}

const WELL: Vec2 = Vec2 { x: 54.0, y: 40.0 };

impl<'a> TimeField<'a> {
    /// `hour` 0–23, `minute` 0–59.
    pub fn new(hour: &'a mut u8, minute: &'a mut u8) -> Self {
        Self {
            hour,
            minute,
            calendar: Calendar::english(),
            label: "",
            names: ("Hour", "Minute"),
        }
    }
    pub fn calendar(self, calendar: Calendar) -> Self {
        Self { calendar, ..self }
    }
    /// Its name for screen readers (the group's).
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    /// The names of its two Wells ("Hour", "Minute" by default).
    pub fn names(self, hour: &'a str, minute: &'a str) -> Self {
        Self {
            names: (hour, minute),
            ..self
        }
    }

    fn width(&self) -> f32 {
        WELL.x * 2.0
            + 12.0
            + if self.calendar.hours_24 {
                0.0
            } else {
                12.0 + 104.0
            }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let t = look.tokens;
        let mut response = ui.interact(rect, id, Sense::hover());
        let width = self.width();
        // The group stands at the reading side; inside it, the hour comes first from the left.
        let left = if look.rtl {
            rect.right() - width
        } else {
            rect.left()
        };
        let cy = rect.center().y;
        let (h0, m0) = (*self.hour, *self.minute);
        let twelve = !self.calendar.hours_24;
        for (k, name) in [self.names.0, self.names.1].into_iter().enumerate() {
            let well = Rect::from_min_size(
                pos2(left + k as f32 * (WELL.x + 12.0), cy - WELL.y / 2.0),
                WELL,
            );
            let wid = id.with(("photophore-time", k));
            let r = ui.interact(well, wid, Sense::click());
            if r.clicked() {
                r.request_focus();
            }
            let key = wid.with("buffer");
            let mut buffer: Option<String> = ui.ctx().data(|d| d.get_temp(key));
            let (most, value): (u8, &mut u8) = if k == 0 {
                (24, &mut *self.hour)
            } else {
                (60, &mut *self.minute)
            };
            if r.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        wid,
                        EventFilter {
                            tab: false,
                            horizontal_arrows: false,
                            vertical_arrows: true,
                            escape: false,
                        },
                    )
                });
                let (up, down, shift) = ui.input_mut(|i| {
                    let shift = i.modifiers.shift;
                    let up = i.consume_key(Modifiers::SHIFT, Key::ArrowUp)
                        || i.consume_key(Modifiers::NONE, Key::ArrowUp);
                    let down = i.consume_key(Modifiers::SHIFT, Key::ArrowDown)
                        || i.consume_key(Modifiers::NONE, Key::ArrowDown);
                    (up, down, shift)
                });
                let by = if shift && k == 1 { 5 } else { 1 };
                if up {
                    *value = ((*value as u16 + by) % most as u16) as u8;
                    buffer = None;
                }
                if down {
                    *value = ((*value as u16 + most as u16 - by % most as u16) % most as u16) as u8;
                    buffer = None;
                }
                let typed: String = ui.input(|i| {
                    i.events
                        .iter()
                        .filter_map(|e| match e {
                            egui::Event::Text(t) => Some(t.clone()),
                            _ => None,
                        })
                        .collect()
                });
                for c in typed.chars().filter(|c| c.is_ascii_digit()) {
                    let b = buffer.get_or_insert_with(String::new);
                    b.push(c);
                    if b.len() == 2 {
                        if let Some(v) = typed_value(b, *value, most, twelve && k == 0) {
                            *value = v;
                        }
                        buffer = None;
                    }
                }
            } else if let Some(b) = buffer.take()
                && let Some(v) = typed_value(&b, *value, most, twelve && k == 0)
            {
                *value = v;
            }
            ui.ctx().data_mut(|d| match &buffer {
                Some(b) => {
                    d.insert_temp(key, b.clone());
                }
                None => {
                    d.remove::<String>(key);
                }
            });
            // The Well and its number.
            surface(ui, &look, well, 12.0, Role::Well, 0.0);
            if r.has_focus() {
                crate::widgets::focus_ring(ui, &look, well, 12.0);
            }
            let shown = match (&buffer, k) {
                (Some(b), _) => b.clone(),
                (None, 0) if !self.calendar.hours_24 => {
                    format!("{}", if *value % 12 == 0 { 12 } else { *value % 12 })
                }
                (None, _) => format!("{:02}", *value),
            };
            let line = set_line(ui.ctx(), &shown, &font(16.0, true), t.text, Some(false));
            paint(
                ui,
                &line,
                pos2(well.center().x - line.width / 2.0, cy - line.height / 2.0),
                t.text,
                t.well,
                16.0,
                true,
            );
            let (n, v) = (name.to_owned(), *value as f64);
            r.widget_info(|| {
                let mut info = WidgetInfo::labeled(egui::Role::SpinButton, true, n.clone());
                info.value = Some(v);
                info
            });
        }
        let colon = set_line(ui.ctx(), ":", &font(16.0, true), t.muted, Some(false));
        paint(
            ui,
            &colon,
            pos2(
                left + WELL.x + 6.0 - colon.width / 2.0,
                cy - 1.0 - colon.height / 2.0,
            ),
            t.muted,
            t.bg,
            16.0,
            true,
        );
        if !self.calendar.hours_24 {
            let mut half = if *self.hour >= 12 { 1u8 } else { 0 };
            let at = Rect::from_min_size(
                pos2(left + 2.0 * WELL.x + 24.0, cy - 20.0),
                vec2(104.0, 40.0),
            );
            let mut choice = crate::widgets::Segmented::new(&mut half)
                .item(0, &self.calendar.am)
                .item(1, &self.calendar.pm)
                .width(104.0);
            let rid = id.with("photophore-time-half");
            Piece::show(&mut choice, ui, rid, at);
            if (half == 1) != (*self.hour >= 12) {
                *self.hour = (*self.hour + 12) % 24;
            }
        }
        if (*self.hour, *self.minute) != (h0, m0) {
            response.mark_changed();
        }
        let label = self.label.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, label.clone()));
        response
    }
}

impl Widget for TimeField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, vec2(self.width(), WELL.y));
        self.draw(ui, id, rect)
    }
}

impl Piece for TimeField<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.width().min(max.x.max(0.0)), WELL.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}

/// What a typed number means: on a 12-hour clock the hour is 1 to 12 in the half of the day
/// already shown (12 is the half's first hour); otherwise any number under `most`.
fn typed_value(typed: &str, current: u8, most: u8, twelve: bool) -> Option<u8> {
    let v: u8 = typed.parse().ok()?;
    if twelve {
        (1..=12)
            .contains(&v)
            .then(|| v % 12 + if current >= 12 { 12 } else { 0 })
    } else {
        (v < most).then_some(v)
    }
}
