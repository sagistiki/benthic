//! The hex field (row 37's colour section): a Well 32 high (radius 9.6) with a disc 12 of the
//! colour 16 from its start, the hex (13) after it, and the eyedropper (15, muted) at its end
//! as a button when the app gives it one. Typing a valid hex sets the colour; an invalid one
//! is shown as it is and marked. A hex reads left to right in any language.

use egui::accesskit;
use egui::{
    Color32, EventFilter, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};

use super::{font_at, install_fonts, set_line};
use crate::icon::Icon;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, surface};

const HIGH: f32 = 32.0;
const RADIUS: f32 = 9.6;
/// The disc's middle from the start, the hex's start, the eyedropper's middle from the end.
const DISC_AT: f32 = 16.0;
const WORDS_AT: f32 = 30.0;
const DROPPER_AT: f32 = 15.0;
/// The most that is kept of what is typed (a longer hex is shown, cut, and marked).
const LONGEST: usize = 16;

/// `HexField::new(&mut colour).label("Colour").eyedropper("Pick from the screen").show(ui)`.
pub struct HexField<'a> {
    colour: &'a mut Color32,
    label: &'a str,
    eyedropper: Option<&'a str>,
    width: Option<f32>,
}

/// What happened in a frame of the hex field.
pub struct HexResponse {
    /// `changed()` when the colour changed.
    pub response: Response,
    /// The eyedropper was pressed: the app picks a colour from the screen.
    pub eyedropper: bool,
}

/// What it keeps while it is typed into: the words as typed (invalid ones stay, marked), the
/// colour it had when the typing began (Escape gives it back), and the colour a wrong entry
/// was left against (it gives way when the colour changes from elsewhere).
#[derive(Clone, Default)]
struct Kept {
    buffer: Option<String>,
    before: Option<Color32>,
    against: Option<Color32>,
}

/// A hex as a colour: `#3E7DA0`, `3e7da0`, `#abc`; nothing for anything else.
pub fn parse_hex(typed: &str) -> Option<Color32> {
    let digits = typed.trim().trim_start_matches('#');
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |i: usize| u8::from_str_radix(&digits[i..=i], 16).ok();
    match digits.len() {
        3 => Some(Color32::from_rgb(
            digit(0)? * 17,
            digit(1)? * 17,
            digit(2)? * 17,
        )),
        6 => {
            let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
            Some(Color32::from_rgb(byte(0)?, byte(2)?, byte(4)?))
        }
        _ => None,
    }
}

/// A colour as its hex, `#3E7DA0`.
pub fn hex_of(colour: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", colour.r(), colour.g(), colour.b())
}

impl<'a> HexField<'a> {
    pub fn new(colour: &'a mut Color32) -> Self {
        Self {
            colour,
            label: "",
            eyedropper: None,
            width: None,
        }
    }
    /// What it is read aloud as (the app's words).
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    /// An eyedropper button at the end, read aloud as `label`; the response says when it was
    /// pressed.
    pub fn eyedropper(self, label: &'a str) -> Self {
        Self {
            eyedropper: Some(label),
            ..self
        }
    }
    /// Its width (the room it is given, without one).
    pub fn width(self, width: f32) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui) -> HexResponse {
        let width = self
            .width
            .unwrap_or_else(|| ui.available_width())
            .max(HIGH * 2.0);
        let (id, rect) = crate::widgets::place(ui, vec2(width, HIGH));
        self.draw(ui, id, rect)
    }

    fn draw(self, ui: &mut Ui, id: Id, rect: Rect) -> HexResponse {
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let key = id.with("photophore-hex");
        let mut kept: Kept = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
        // The eyedropper first, so a click on it is its own and not the field's.
        let dropper = self.eyedropper.map(|label| {
            let x = if rtl {
                rect.left() + DROPPER_AT
            } else {
                rect.right() - DROPPER_AT
            };
            let at = Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(26.0));
            let hit = ui.interact(at, id.with("photophore-eyedropper"), Sense::click());
            let label = label.to_owned();
            hit.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            hit
        });
        let field = match &dropper {
            Some(d) if rtl => Rect::from_x_y_ranges(d.rect.right()..=rect.right(), rect.y_range()),
            Some(d) => Rect::from_x_y_ranges(rect.left()..=d.rect.left(), rect.y_range()),
            None => rect,
        };
        let mut response = ui.interact(field, id, Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        // (egui gives no focus on a click; a click puts it in, for typing.)
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let before = *self.colour;
        let mut colour = before;
        // A wrong entry gives way when the colour is changed from elsewhere (a swatch).
        if !focused && kept.against.is_some_and(|c| c != before) {
            kept.buffer = None;
            kept.against = None;
        }
        if focused {
            kept.against = None;
            let at_start = *kept.before.get_or_insert(before);
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    EventFilter {
                        escape: true,
                        ..Default::default()
                    },
                )
            });
            // Copying gives the hex as shown.
            if ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
                let shown = kept.buffer.clone().unwrap_or_else(|| hex_of(before));
                ui.ctx().copy_text(shown);
            }
            // Typing goes into what is typed (a fresh start on the first key); anything but a
            // hex digit or `#` is kept too, so it is shown and marked.
            let typed: String = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) | egui::Event::Paste(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            for c in typed.chars().filter(|c| !c.is_control()) {
                let buffer = kept.buffer.get_or_insert_with(String::new);
                if buffer.chars().count() < LONGEST {
                    buffer.extend(c.to_uppercase());
                }
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace)) {
                kept.buffer.get_or_insert_with(|| hex_of(colour)).pop();
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                // Escape gives back the colour it had when the typing began.
                kept.buffer = None;
                kept.before = None;
                colour = at_start;
                ui.memory_mut(|m| m.surrender_focus(id));
            } else {
                // Six digits set the colour as they are typed; three only on Enter or on
                // leaving (on the way to six they would flash another colour).
                if let Some(b) = kept.buffer.as_deref()
                    && b.trim().trim_start_matches('#').len() == 6
                    && let Some(c) = parse_hex(b)
                {
                    colour = c;
                }
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    ui.memory_mut(|m| m.surrender_focus(id));
                    kept.before = None;
                    if let Some(c) = kept.buffer.as_deref().and_then(parse_hex) {
                        colour = c;
                        kept.buffer = None;
                    }
                }
            }
        } else {
            kept.before = None;
            // Leaving it: a valid hex is the colour now; an invalid one stays, marked.
            if let Some(c) = kept.buffer.as_deref().and_then(parse_hex) {
                colour = c;
                kept.buffer = None;
            } else if kept.buffer.as_deref().is_some_and(str::is_empty) {
                kept.buffer = None;
            }
            if kept.buffer.is_some() && kept.against.is_none() {
                kept.against = Some(colour);
            }
        }
        if colour != before {
            *self.colour = colour;
            response.mark_changed();
        }
        let shown = kept.buffer.clone().unwrap_or_else(|| hex_of(*self.colour));
        // Marked: left (or Enter pressed) with words that are not a hex.
        let wrong = !focused
            && kept
                .buffer
                .as_deref()
                .is_some_and(|b| parse_hex(b).is_none());
        ui.ctx().data_mut(|d| d.insert_temp(key, kept.clone()));

        let bad = crate::feedback::Outcome::Bad.ink(&look);
        if ui.is_rect_visible(rect) {
            surface(ui, &look, rect, RADIUS, Role::Well, 0.0);
            let edge = if wrong {
                Some(bad)
            } else if focused {
                Some(mix(
                    t.accent,
                    mix(t.accent, Color32::WHITE, 0.28),
                    look.night,
                ))
            } else {
                None
            };
            if let Some(edge) = edge {
                ui.painter().add(egui::Shape::closed_line(
                    outline(rect.shrink(0.75), RADIUS - 0.75, look.softness),
                    Stroke::new(1.5, edge),
                ));
            }
            let from_start = |d: f32| {
                if rtl {
                    rect.right() - d
                } else {
                    rect.left() + d
                }
            };
            ui.painter().circle_filled(
                pos2(from_start(DISC_AT), rect.center().y),
                6.0,
                *self.colour,
            );
            let ink = if wrong { bad } else { t.text };
            let line = set_line(ui.ctx(), &shown, &font_at(13.0, 400), ink, Some(false));
            let top = rect.center().y - line.height / 2.0;
            let x = if rtl {
                from_start(WORDS_AT) - line.width
            } else {
                from_start(WORDS_AT)
            };
            // The words' room: to the eyedropper (or 10 from the end); cut there, and the check
            // told.
            let room =
                (field.width() - WORDS_AT - if dropper.is_some() { 2.0 } else { 10.0 }).max(0.0);
            let words = if rtl {
                Rect::from_x_y_ranges(
                    from_start(WORDS_AT) - room..=from_start(WORDS_AT),
                    rect.y_range(),
                )
            } else {
                Rect::from_x_y_ranges(
                    from_start(WORDS_AT)..=from_start(WORDS_AT) + room,
                    rect.y_range(),
                )
            };
            let painter = ui.painter().with_clip_rect(words.intersect(ui.clip_rect()));
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(x + dx, top), galley.clone(), ink);
            }
            crate::record::line(
                ui.ctx(),
                pos2(x, top),
                &line,
                ink,
                Some(t.well),
                13.0,
                false,
                room,
            );
            if focused {
                let cx = x + line.width + 1.5;
                ui.painter().line_segment(
                    [
                        pos2(cx, rect.center().y - 8.0),
                        pos2(cx, rect.center().y + 8.0),
                    ],
                    Stroke::new(1.5, t.accent),
                );
            }
            if let Some(d) = &dropper {
                let ink = if d.hovered() { t.text } else { t.muted };
                Icon::new("eyedropper").paint_on(
                    ui.painter(),
                    Rect::from_center_size(d.rect.center(), Vec2::splat(15.0)),
                    ink,
                    false,
                );
                if d.has_focus() {
                    crate::widgets::focus_ring(ui, &look, d.rect.shrink(3.5), 6.0);
                }
            }
        }
        let (label, value) = (self.label.to_owned(), shown.clone());
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::TextInput, true, label.clone());
            info.current_text_value = Some(value.clone());
            info
        });
        if wrong {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_invalid(accesskit::Invalid::True)
            });
        }
        HexResponse {
            response,
            eyedropper: dropper.is_some_and(|d| d.clicked()),
        }
    }
}

impl Widget for HexField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hexes() {
        assert_eq!(
            parse_hex("#3E7DA0"),
            Some(Color32::from_rgb(0x3e, 0x7d, 0xa0))
        );
        assert_eq!(parse_hex("abc"), Some(Color32::from_rgb(0xaa, 0xbb, 0xcc)));
        assert_eq!(parse_hex("#12"), None);
        assert_eq!(parse_hex("#ééé"), None);
        assert_eq!(parse_hex(""), None);
        assert_eq!(hex_of(Color32::from_rgb(0x3e, 0x7d, 0xa0)), "#3E7DA0");
    }
}
