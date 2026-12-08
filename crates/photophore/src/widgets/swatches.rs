//! Swatches (row 37's colour section): the palette as discs 20 across spread evenly over the
//! width; the chosen one smaller (16) in a ring 24 across, 2 wide, in the accent (lighter by
//! night), with a clear gap between. A radio group: one Tab stop, the arrows move.

use egui::{Color32, Key, Rect, Response, Sense, Stroke, Ui, Widget, WidgetInfo, pos2, vec2};

use super::control::{control_with, place, ring_colour};
use crate::motion::spring;
use crate::palette::mix;

/// A disc's width, the ring's, and the least room from one middle to the next (a ring's).
const DISC: f32 = 20.0;
const RING: f32 = 24.0;
/// Rows when they do not fit in one: a ring high, this far apart.
const ROW_GAP: f32 = 8.0;

/// `ui.add(Swatches::new(&mut chosen, &palette).names(&["Blue", "Violet", ..]))`.
pub struct Swatches<'a> {
    chosen: &'a mut usize,
    colours: &'a [Color32],
    names: &'a [&'a str],
}

impl<'a> Swatches<'a> {
    pub fn new(chosen: &'a mut usize, colours: &'a [Color32]) -> Self {
        Self {
            chosen,
            colours,
            names: &[],
        }
    }
    /// What each colour is read aloud as (the app's words; without one, its hex).
    pub fn names(self, names: &'a [&'a str]) -> Self {
        Self { names, ..self }
    }

    /// How many stand in a row of `width`, and how far apart their middles are.
    fn per_row(&self, width: f32) -> (usize, f32) {
        let n = self.colours.len().max(1);
        let room = (width - DISC - 2.0).max(0.0);
        let fit = (room / RING).floor() as usize + 1;
        let k = n.min(fit).max(1);
        let step = if k > 1 { room / (k - 1) as f32 } else { 0.0 };
        (k, step)
    }

    fn name(&self, i: usize) -> String {
        match self.names.get(i) {
            Some(name) => (*name).to_owned(),
            None => {
                let c = self.colours[i];
                format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
            }
        }
    }
}

impl Widget for Swatches<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let width = ui.available_width().max(DISC + 2.0);
        let n = self.colours.len();
        let (k, step) = self.per_row(width);
        let rows = n.div_ceil(k).max(1);
        let height = rows as f32 * RING + (rows - 1) as f32 * ROW_GAP;
        let (id, rect) = place(ui, vec2(width, height));
        let mut group = ui.interact(rect, id, Sense::hover());
        if n == 0 {
            return group;
        }
        let look = crate::look(ui);
        let t = &look.tokens;
        let rtl = look.rtl;
        // Swatch i: its row, and from the reading start along it; the first 11 in.
        let centre = |i: usize| {
            let (row, at) = (i / k, i % k);
            let along = DISC / 2.0 + 1.0 + at as f32 * step;
            let x = if rtl {
                rect.right() - along
            } else {
                rect.left() + along
            };
            pos2(x, rect.top() + RING / 2.0 + row as f32 * (RING + ROW_GAP))
        };
        let current = (*self.chosen).min(n - 1);
        let mut chosen = current;
        let mut changed = false;
        let mut moved = false;
        for i in 0..n {
            // One stop for Tab, the chosen one; the arrows move from it.
            // (One the arrows moved the focus to earlier this frame keeps it: sensed without
            // focus, egui would take it away.)
            let sense = if i == current || ui.memory(|m| m.has_focus(id.with(i))) {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let hit = Rect::from_center_size(centre(i), vec2(DISC + 2.0, DISC + 2.0));
            let (response, state) = control_with(ui, id.with(i), hit, true, sense);
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if response.clicked() && i != chosen {
                chosen = i;
                changed = true;
            }
            // (One move a frame: the one moved to reads the same keys after it.)
            if state.focus && !moved {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id.with(i),
                        egui::EventFilter {
                            horizontal_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                let turn: isize = if rtl { -1 } else { 1 };
                let mut to: Option<isize> = None;
                ui.input(|inp| {
                    for e in &inp.events {
                        if let egui::Event::Key {
                            key, pressed: true, ..
                        } = e
                        {
                            match key {
                                Key::ArrowRight => to = Some(i as isize + turn),
                                Key::ArrowLeft => to = Some(i as isize - turn),
                                Key::Home => to = Some(0),
                                Key::End => to = Some(n as isize - 1),
                                _ => {}
                            }
                        }
                    }
                });
                if let Some(to) = to {
                    let to = to.clamp(0, n as isize - 1) as usize;
                    if to != chosen {
                        chosen = to;
                        changed = true;
                        moved = true;
                        ui.memory_mut(|m| m.request_focus(id.with(to)));
                    }
                }
            }
            let name = self.name(i);
            let on = i == chosen;
            response.widget_info(|| {
                WidgetInfo::selected(egui::Role::RadioButton, true, on, name.clone())
            });
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.clear_toggled();
                node.set_selected(on);
            });
            // The ring comes in on the spring (at once with reduced motion); a hovered disc
            // grows a touch.
            let k_on = spring(
                ui,
                id.with(("photophore-swatch", i)),
                f32::from(u8::from(on)),
                look.character.touch(),
            )
            .clamp(0.0, 1.0);
            if ui.is_rect_visible(hit.expand(4.0)) {
                let c = centre(i);
                let p = ui.painter();
                let ring = mix(t.accent, Color32::WHITE, 0.3 * look.night);
                let radius = DISC / 2.0 - 2.0 * k_on + 0.75 * state.hover * (1.0 - k_on);
                if k_on > 0.01 {
                    p.circle_stroke(c, RING / 2.0, Stroke::new(2.0, ring.gamma_multiply(k_on)));
                }
                p.circle_filled(c, radius, self.colours[i]);
                if state.focus {
                    p.circle_stroke(c, RING / 2.0 + 3.0, Stroke::new(2.0, ring_colour(&look)));
                }
            }
        }
        if changed {
            *self.chosen = chosen;
            group.mark_changed();
        }
        group
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_hold_what_fits() {
        let colours = [Color32::RED; 20];
        let mut chosen = 0;
        let s = Swatches::new(&mut chosen, &colours);
        let (k, step) = s.per_row(276.0);
        assert_eq!(k, 11);
        assert!(step >= RING);
        let (k, _) = s.per_row(10.0);
        assert_eq!(k, 1);
    }
}
