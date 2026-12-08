//! The glass tab bar (Sagi's pick 5.3, Liquid): a floating bar of tabs, an icon over a name
//! each, its marker clear glass that stretches toward where it goes like a drop pulled along.

use egui::{Color32, Id, Key, Rect, Response, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::icon::Icon;
use crate::motion::{Motion, Spring};
use crate::palette::mix;
use crate::shape::Softness;
use crate::surface::{Role, floating, surface};
use crate::text::{TextStyle, paint_text};
use crate::theme::Look;

/// The bar's height.
pub const TAB_BAR_HEIGHT: f32 = 62.0;
/// Its width when the room allows.
const WIDTH: f32 = 320.0;
/// The marker's spring (5.3).
const MARKER: Motion = Motion {
    stiffness: 380.0,
    damping: 0.55,
};

/// A floating bar of tabs in glass: `TabBar::new("places", &mut chosen).tab("image",
/// "Albums").tab("map", "Places").show(ui)`. Every word comes from the app.
pub struct TabBar<'a> {
    id: Id,
    chosen: &'a mut usize,
    tabs: Vec<(&'static str, String)>,
    width: Option<f32>,
}

#[derive(Clone, Copy, Default)]
struct Marker {
    spring: Spring,
    /// Where the marker was drawn (for tests).
    drawn: Option<Rect>,
}

impl<'a> TabBar<'a> {
    pub fn new(id_salt: impl std::hash::Hash, chosen: &'a mut usize) -> TabBar<'a> {
        TabBar {
            id: bar_id(id_salt),
            chosen,
            tabs: Vec::new(),
            width: None,
        }
    }

    /// A tab: its icon and its name.
    pub fn tab(mut self, icon: &'static str, label: impl Into<String>) -> TabBar<'a> {
        self.tabs.push((icon, label.into()));
        self
    }

    /// Its width (otherwise 320, or the room there is).
    pub fn width(self, width: f32) -> TabBar<'a> {
        TabBar {
            width: Some(width),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let look = crate::look(ui);
        let n = self.tabs.len().max(1);
        let width = self
            .width
            .unwrap_or(WIDTH)
            .min(ui.available_width())
            .max(48.0 * n as f32);
        let (bar, mut group) = ui.allocate_exact_size(vec2(width, TAB_BAR_HEIGHT), Sense::hover());
        group.widget_info(|| WidgetInfo::labeled(egui::Role::TabList, true, ""));
        if self.tabs.is_empty() {
            return group;
        }
        let last = self.tabs.len() - 1;
        *self.chosen = (*self.chosen).min(last);
        let cell = bar.width() / n as f32;
        let centre = |i: f32| tab_centre(bar, cell, look.rtl, i);

        // Choosing: a click, or the arrows (mirrored in Hebrew), Home and End.
        let mut cells = Vec::with_capacity(n);
        let mut changed = false;
        for i in 0..self.tabs.len() {
            let r = Rect::from_center_size(centre(i as f32), vec2(cell, bar.height()));
            let response = ui.interact(r, self.id.with(i), Sense::click());
            if response.clicked() && *self.chosen != i {
                *self.chosen = i;
                changed = true;
            }
            cells.push(response);
        }
        // The keys, once a frame, for the tab that has the focus. It keeps the sideways arrows
        // (egui would otherwise move the focus on as well, a tab too far).
        if let Some(i) = cells.iter().position(|r| r.has_focus()) {
            // (egui takes the filter only from a widget that had the focus last frame: one
            // more frame, so the next arrow finds it set.)
            if !ui.memory(|m| m.had_focus_last_frame(cells[i].id)) {
                ui.ctx().request_repaint();
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    cells[i].id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                )
            });
            let (forward, back) = if look.rtl {
                (Key::ArrowLeft, Key::ArrowRight)
            } else {
                (Key::ArrowRight, Key::ArrowLeft)
            };
            let to = ui.input(|input| {
                if input.key_pressed(forward) {
                    Some((i + 1).min(last))
                } else if input.key_pressed(back) {
                    Some(i.saturating_sub(1))
                } else if input.key_pressed(Key::Home) {
                    Some(0)
                } else if input.key_pressed(Key::End) {
                    Some(last)
                } else {
                    None
                }
            });
            if let Some(to) = to.filter(|to| *to != *self.chosen) {
                *self.chosen = to;
                changed = true;
                ui.memory_mut(|m| m.request_focus(self.id.with(to)));
            }
        }

        // The marker: on its spring, still with reduced motion.
        let key = self.id.with("marker");
        let mut marker = ui.data(|d| d.get_temp::<Marker>(key)).unwrap_or(Marker {
            spring: Spring::at(*self.chosen as f32),
            drawn: None,
        });
        let target = *self.chosen as f32;
        if look.reduced_motion {
            marker.spring = Spring::at(target);
        } else if !marker
            .spring
            .step(target, ui.input(|i| i.stable_dt), MARKER)
        {
            ui.ctx().request_repaint();
        }
        let (x, v) = (marker.spring.x, marker.spring.v);
        let m = marker_rect(bar, cell, look.rtl, x, v);
        marker.drawn = Some(m);
        ui.data_mut(|d| d.insert_temp(key, marker));

        if ui.is_rect_visible(bar) {
            paint(ui, &look, bar, cell, m, x, &self.tabs);
        }

        for (i, response) in cells.iter().enumerate() {
            let on = i == *self.chosen;
            let label = self.tabs[i].1.clone();
            response.widget_info(|| WidgetInfo::selected(egui::Role::Tab, true, on, label.clone()));
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.clear_toggled();
                node.set_selected(on);
            });
            if response.has_focus() {
                crate::widgets::focus_ring(ui, &look, response.rect.shrink(4.0), 22.0);
            }
            group = group.union(response.clone());
        }
        if changed {
            group.mark_changed();
        }
        group
    }
}

/// The middle of tab `i` (fractional while the marker moves), from the reading side.
fn tab_centre(bar: Rect, cell: f32, rtl: bool, i: f32) -> egui::Pos2 {
    let x = if rtl {
        bar.right() - (i + 0.5) * cell
    } else {
        bar.left() + (i + 0.5) * cell
    };
    pos2(x, bar.center().y)
}

/// The marker at `x` tabs moving `v` tabs a second: cell − 8 by bar − 10, stretched toward
/// where it goes by `min(|v| × 9, 0.7 cell)` (0.4 of that ahead, 0.07 behind) and thinner by
/// up to 6 points (pick 5.3).
pub(crate) fn marker_rect(bar: Rect, cell: f32, rtl: bool, x: f32, v: f32) -> Rect {
    let m = Rect::from_center_size(
        tab_centre(bar, cell, rtl, x),
        vec2(cell - 8.0, bar.height() - 10.0),
    );
    let stretch = (v.abs() * 9.0).min(cell * 0.7);
    let rightward = (v >= 0.0) != rtl;
    let (left, right) = if rightward {
        (m.left() - stretch * 0.07, m.right() + stretch * 0.4)
    } else {
        (m.left() - stretch * 0.4, m.right() + stretch * 0.07)
    };
    let squash = (stretch / cell * 6.0).min(6.0);
    Rect::from_min_max(
        pos2(left, m.top() + squash),
        pos2(right, m.bottom() - squash),
    )
}

/// The accent as ink on glass, by day and by night (as the boards drew the chosen tab).
fn accent_ink(look: &Look) -> Color32 {
    let a = look.tokens.accent;
    mix(
        mix(a, Color32::BLACK, 0.25),
        mix(a, Color32::WHITE, 0.48),
        look.night,
    )
}

fn paint(
    ui: &Ui,
    look: &Look,
    bar: Rect,
    cell: f32,
    marker: Rect,
    x: f32,
    tabs: &[(&'static str, String)],
) {
    let glass = cfg!(feature = "glass") && super::installed(ui.ctx());
    let round = Look {
        softness: Softness::Round,
        ..*look
    };
    let marks = |ui: &Ui, accent: Color32| {
        let ink = look.tokens.text;
        for (i, (name, label)) in tabs.iter().enumerate() {
            let near = (1.0 - (x - i as f32).abs()).clamp(0.0, 1.0);
            let colour = mix(ink.gamma_multiply(0.72), accent, near);
            let c = tab_centre(bar, cell, look.rtl, i as f32);
            Icon::new(name).paint(
                ui,
                Rect::from_center_size(c - vec2(0.0, 8.0), Vec2::splat(22.0)),
                colour,
            );
            paint_text(
                ui.painter(),
                c + vec2(0.0, 14.0),
                egui::Align2::CENTER_CENTER,
                label,
                TextStyle::Caption,
                colour,
            );
        }
    };
    #[cfg(feature = "glass")]
    if glass {
        // The bar, its marks, and the marker over them (it sees them, as on the board).
        super::paint_pane(
            ui.painter(),
            &round,
            bar,
            bar.height() / 2.0,
            super::GlassLook::regular(look),
            1.0,
            None,
        );
        marks(ui, accent_ink(look));
        super::paint_pane(
            ui.painter(),
            &round,
            marker,
            26.0,
            super::GlassLook::marker(look),
            1.0,
            None,
        );
        return;
    }
    let _ = glass;
    // Without glass: a floating card, and the marker a raised plate under the marks.
    floating(ui, &round, bar, bar.height() / 2.0, Role::Surface, 0.6);
    surface(ui, &round, marker, 26.0, Role::Raised, 0.0);
    marks(ui, accent_ink(look));
}

/// Where the marker of the tab bar `id_salt` was drawn last (for tests).
#[doc(hidden)]
pub fn marker_of(ctx: &egui::Context, id_salt: impl std::hash::Hash) -> Option<Rect> {
    let key = bar_id(id_salt).with("marker");
    ctx.data(|d| d.get_temp::<Marker>(key))
        .and_then(|m| m.drawn)
}

/// The bar's id from the app's salt.
fn bar_id(id_salt: impl std::hash::Hash) -> Id {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id_salt.hash(&mut h);
    Id::unique("photophore-tab-bar").with(h.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 62.0))
    }

    #[test]
    fn still_marker_is_a_cell_less_8() {
        let m = marker_rect(bar(), 80.0, false, 1.0, 0.0);
        assert_eq!(
            m,
            Rect::from_center_size(pos2(120.0, 31.0), vec2(72.0, 52.0))
        );
    }

    #[test]
    fn stretches_ahead() {
        let still = marker_rect(bar(), 80.0, false, 1.0, 0.0);
        let moving = marker_rect(bar(), 80.0, false, 1.0, 4.0);
        // 4 tabs a second: 36 points, 14.4 ahead, 2.52 behind, 2.7 thinner each side.
        assert!((moving.right() - still.right() - 14.4).abs() < 0.01);
        assert!((still.left() - moving.left() - 2.52).abs() < 0.01);
        assert!((moving.top() - still.top() - 2.7).abs() < 0.01);
        // In Hebrew the next tab is to the left: it stretches that way.
        let still = marker_rect(bar(), 80.0, true, 1.0, 0.0);
        let moving = marker_rect(bar(), 80.0, true, 1.0, 4.0);
        assert!((still.left() - moving.left() - 14.4).abs() < 0.01);
    }

    #[test]
    fn stretch_is_capped() {
        let m = marker_rect(bar(), 80.0, false, 1.0, 100.0);
        let still = marker_rect(bar(), 80.0, false, 1.0, 0.0);
        assert!((m.right() - still.right() - 56.0 * 0.4).abs() < 0.01);
        assert!((m.top() - still.top() - 4.2).abs() < 0.01);
    }
}
