//! The tag field (Solid, row 53): Solid chips in the accent inside a Well, the typing after
//! them, wrapping to more lines as they grow. Enter or a comma adds what was typed (not a
//! blank or a repeat); Backspace with nothing typed takes the last chip; each chip has its
//! own remove button. From the right in Hebrew.

use egui::{
    Color32, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use super::set_line;
use super::style::{TextStyle, install_fonts};
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, surface};
use crate::widgets::{Chip, Tone};

/// Inside the Well: 8 on every side; chips 28 high, 8 apart, lines 8 apart.
const IN: f32 = 8.0;
const CHIP: f32 = 28.0;
const GAP: f32 = 8.0;
/// The typing: 4 after the last chip (14 in from the Well's edge with none), to a new line
/// when less than 80 is left.
const AFTER: f32 = 4.0;
const ALONE: f32 = 6.0;
const ROOM: f32 = 80.0;

type Name<'a> = Box<dyn Fn(&str) -> String + 'a>;

/// `ui.add(TagField::new(&mut genres).label("Genres"))`; `changed()` when the tags change.
pub struct TagField<'a> {
    tags: &'a mut Vec<String>,
    label: &'a str,
    hint: &'a str,
    width: f32,
    remove_name: Option<Name<'a>>,
}

/// Where everything stands, from the reading start of the inside.
struct Laid {
    chips: Vec<(usize, f32, f32)>,
    typing: (usize, f32),
    lines: usize,
}

impl<'a> TagField<'a> {
    pub fn new(tags: &'a mut Vec<String>) -> Self {
        Self {
            tags,
            label: "",
            hint: "",
            width: 320.0,
            remove_name: None,
        }
    }
    /// Its name for screen readers and tests.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    /// The words in it while it is empty.
    pub fn hint(self, hint: &'a str) -> Self {
        Self { hint, ..self }
    }
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }
    /// Each chip's remove button's name ("Remove <tag>" by default).
    pub fn remove_name(self, name: impl Fn(&str) -> String + 'a) -> Self {
        Self {
            remove_name: Some(Box::new(name)),
            ..self
        }
    }

    fn chip<'t>(&self, tag: &'t str) -> Chip<'t> {
        let chip = Chip::new(tag).tone(Tone::Accent).removable(true);
        match &self.remove_name {
            Some(f) => chip.remove_name(f(tag)),
            None => chip,
        }
    }

    fn lay(&self, ui: &Ui, width: f32) -> Laid {
        let inner = (width - 2.0 * IN).max(0.0);
        let (mut from, mut line) = (0.0, 0);
        let mut chips = Vec::new();
        for (i, tag) in self.tags.iter().enumerate() {
            let w = self.chip(tag).width_in(ui).min(inner);
            if from > 0.0 && from + w > inner {
                line += 1;
                from = 0.0;
            }
            chips.push((line, from, w));
            from += w + GAP;
            let _ = i;
        }
        let mut typing = if chips.is_empty() {
            (0, ALONE)
        } else {
            (line, from - GAP + AFTER)
        };
        if !chips.is_empty() && inner - typing.1 < ROOM {
            typing = (line + 1, ALONE);
        }
        Laid {
            chips,
            typing,
            lines: typing.0.max(line) + 1,
        }
    }

    fn height(lines: usize) -> f32 {
        2.0 * IN + lines as f32 * CHIP + (lines.saturating_sub(1)) as f32 * GAP
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let mut response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let key = id.with("photophore-tags-typing");
        let mut typing: String = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
        let before = self.tags.clone();
        let commit = |typing: &mut String, tags: &mut Vec<String>| {
            let word = typing.trim().to_owned();
            if !word.is_empty() && !tags.contains(&word) {
                tags.push(word);
            }
            typing.clear();
        };
        if focused {
            let typed: String = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        // (What is pasted goes in as if typed.)
                        egui::Event::Text(t) | egui::Event::Paste(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            for c in typed.chars().filter(|c| !c.is_control()) {
                if c == ',' {
                    commit(&mut typing, self.tags);
                } else {
                    typing.push(c);
                }
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                commit(&mut typing, self.tags);
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace))
                && typing.pop().is_none()
            {
                self.tags.pop();
            }
        }
        // The Well, and its edge while the typing is in it.
        let laid = self.lay(ui, rect.width());
        let radius = (rect.height() * 0.30).min(13.2);
        if ui.is_rect_visible(rect) {
            surface(ui, &look, rect, radius, Role::Well, 0.0);
            if focused {
                ui.painter().add(egui::Shape::closed_line(
                    outline(rect.shrink(0.75), (radius - 0.75).max(0.0), look.softness),
                    Stroke::new(1.5, t.accent),
                ));
            }
        }
        let at = |line: usize, from: f32, w: f32| {
            let top = rect.top() + IN + line as f32 * (CHIP + GAP);
            let x = if rtl {
                rect.right() - IN - from - w
            } else {
                rect.left() + IN + from
            };
            Rect::from_min_size(pos2(x, top), vec2(w, CHIP))
        };
        // The chips, each with its remove button.
        let mut gone = None;
        for (i, &(line, from, w)) in laid.chips.iter().enumerate() {
            let tag = self.tags[i].clone();
            let r = self
                .chip(&tag)
                .show_in(ui, id.with(("photophore-tag", i)), at(line, from, w));
            if r.removed {
                gone = Some(i);
            }
        }
        if let Some(i) = gone {
            self.tags.remove(i);
        }
        // The typing (or the hint), and the cursor after it.
        let style = TextStyle::Body;
        let (words, ink) = if typing.is_empty() && self.tags.is_empty() {
            (self.hint, mix(t.muted, t.text, 0.15 * (1.0 - look.night)))
        } else {
            (typing.as_str(), t.text)
        };
        let line = set_line(&ctx, words, &style.font_id(), ink, None);
        let place = at(laid.typing.0, laid.typing.1, 0.0);
        let cy = place.center().y;
        let x = if rtl {
            place.right() - line.width
        } else {
            place.left()
        };
        if !words.is_empty() {
            let top = cy - line.height / 2.0;
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                ui.painter().galley(pos2(x + dx, top), galley.clone(), ink);
            }
            crate::record::line(
                &ctx,
                pos2(x, top),
                &line,
                ink,
                Some(t.well),
                style.size(),
                false,
                line.width,
            );
        }
        if focused {
            let caret = if typing.is_empty() {
                place.left()
            } else if rtl {
                x - 1.5
            } else {
                x + line.width + 1.5
            };
            ui.painter().line_segment(
                [pos2(caret, cy - 9.0), pos2(caret, cy + 9.0)],
                Stroke::new(
                    1.5,
                    mix(t.accent, mix(t.accent, Color32::WHITE, 0.28), look.night),
                ),
            );
        }
        ctx.data_mut(|d| d.insert_temp(key, typing.clone()));
        if *self.tags != before {
            response.mark_changed();
        }
        let label = self.label.to_owned();
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::TextInput, true, label.clone());
            info.current_text_value = Some(typing.clone());
            info
        });
        response
    }
}

impl Widget for TagField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        install_fonts(ui.ctx());
        let width = self.width.min(ui.available_width().max(0.0));
        let size = vec2(width, Self::height(self.lay(ui, width).lines));
        let (id, rect) = crate::widgets::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl Piece for TagField<'_> {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        install_fonts(ui.ctx());
        let width = self.width.min(max.x.max(0.0));
        vec2(width, Self::height(self.lay(ui, width).lines))
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
