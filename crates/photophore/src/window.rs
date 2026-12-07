//! The window frame (Unified, row 56): no title strip; the page's bar is the title bar. The
//! Mac keeps its own buttons at the window's left in any language (the kit leaves them room);
//! elsewhere the kit draws minimise, maximise and close at the window's far edge, mirrored to
//! the left in a right-to-left app, as Windows draws them. The window is dragged by its bar,
//! maximised by a double click on it, and resized from its edges.
//!
//! `eframe::NativeOptions { viewport: window::unified(ViewportBuilder::default()), .. }`, the
//! page bar `.title_bar(true)`, and `window::resize_edges(ctx)` once a frame.

use egui::os::OperatingSystem;
use egui::{
    Area, Color32, Context, CursorIcon, Id, Order, Rect, ResizeDirection, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2, ViewportBuilder, ViewportCommand, WidgetInfo, pos2, vec2,
};

use crate::icon::Icon;
use crate::palette::mix;

/// The Mac's lights start on the sidebar's own start line, 12 from the window's left (Sagi:
/// on one line with the menu under them); the three take 54 with the system's spacing, then
/// 15 of air.
const LIGHTS_START: f32 = 12.0;
const LIGHTS: f32 = LIGHTS_START + 54.0 + 15.0;
/// A caption button: 46 wide, the bar's height.
const CAPTION: f32 = 46.0;
/// Windows' red under a hovered close.
const CLOSE_RED: Color32 = Color32::from_rgb(0xe8, 0x11, 0x23);
/// The resize band along the edges, and its corners.
const EDGE: f32 = 5.0;
const CORNER: f32 = 10.0;

fn is_mac(ctx: &Context) -> bool {
    ctx.os() == OperatingSystem::Mac
}

fn maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// The viewport of a Unified window: on a Mac the content runs under a hidden title bar (its
/// buttons stay); elsewhere the system's frame is off (the kit draws the buttons).
pub fn unified(viewport: ViewportBuilder) -> ViewportBuilder {
    if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    }
}

/// How far from the window's left the Mac's buttons reach (0 elsewhere).
/// (In egui's points: at another zoom, the system's 78 are more or fewer of them.)
pub fn lights_room(ctx: &Context) -> f32 {
    if is_mac(ctx) {
        LIGHTS / ctx.zoom_factor()
    } else {
        0.0
    }
}

/// On a Mac, moves the window's own buttons down to the middle of the page bar, `bar_height`
/// high at the window's top (52 for the kit's page bar), as the board has them; the strip that
/// holds them grows to the bar's height. Call it once a frame with the window (eframe's
/// `Frame`): AppKit lays them out again on a resize. Nothing elsewhere, or in full screen.
pub fn place_lights(
    ctx: &Context,
    window: &impl raw_window_handle::HasWindowHandle,
    bar_height: f32,
) {
    if !is_mac(ctx) || ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
        return;
    }
    // (AppKit counts in its own points: egui's are those times the zoom.)
    let zoom = ctx.zoom_factor();
    let bar = (bar_height * zoom) as f64;
    let start = (LIGHTS_START * zoom) as f64;
    #[cfg(target_os = "macos")]
    mac::place_lights(window, bar, start);
    #[cfg(not(target_os = "macos"))]
    let _ = (window, bar, start);
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2_app_kit::{NSView, NSWindowButton};
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    pub(super) fn place_lights(window: &impl HasWindowHandle, bar: f64, start: f64) {
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return;
        };
        // SAFETY: an AppKit window handle holds a live NSView of this window, and egui runs
        // its frames on the main thread, where AppKit's views may be used.
        let view: &NSView = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        let Some(window) = view.window() else {
            return;
        };
        let buttons = [
            NSWindowButton::CloseButton,
            NSWindowButton::MiniaturizeButton,
            NSWindowButton::ZoomButton,
        ]
        .map(|b| window.standardWindowButton(b));
        let Some(close) = &buttons[0] else {
            return;
        };
        // The buttons stand in the title bar's view, inside its container in the window's frame.
        let Some(titlebar) = (unsafe { close.superview() }) else {
            return;
        };
        let Some(container) = (unsafe { titlebar.superview() }) else {
            return;
        };
        let height = window.frame().size.height;
        let mut strip = container.frame();
        if (strip.size.height - bar).abs() > 0.5 || (strip.origin.y - (height - bar)).abs() > 0.5 {
            strip.size.height = bar;
            strip.origin.y = height - bar;
            container.setFrame(strip);
            titlebar.setFrame(CGRect::new(
                CGPoint::new(0.0, 0.0),
                CGSize::new(strip.size.width, bar),
            ));
        }
        // Their own spacing kept (the gap between the first two), the first from `start`.
        let gap = match (&buttons[0], &buttons[1]) {
            (Some(a), Some(b)) => (b.frame().origin.x - a.frame().origin.x).max(0.0),
            _ => 20.0,
        };
        for (k, button) in buttons.iter().enumerate() {
            let Some(button) = button else {
                continue;
            };
            let f = button.frame();
            let x = start + k as f64 * gap;
            let y = ((bar - f.size.height) / 2.0).round();
            if (f.origin.y - y).abs() > 0.5 || (f.origin.x - x).abs() > 0.5 {
                button.setFrameOrigin(CGPoint::new(x, y));
            }
        }
    }
}

/// How far in from the window's edge a bar still counts as at it (an app's own margin).
pub const CORNER_SLACK: f32 = 16.0;

/// A place that moves the window: a drag on it drags the window; a double click maximises it
/// (and restores it). Behind what is drawn after it, so the bar's own pieces keep their clicks.
pub fn drag_area(ui: &mut Ui, rect: Rect) -> Response {
    let id = ui.auto_id_with("photophore-window-drag");
    // (Clicks and drags, never the keyboard's focus.)
    let response = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
    note_drag_area(ui.ctx(), id);
    let ctx = ui.ctx();
    if response.double_clicked() {
        let to = !maximized(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Maximized(to));
    } else if response.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    response
}

/// Minimise, maximise and close at the far edge of a bar: `Captions::new().show(ui, bar)`.
/// Nothing on a Mac, which draws its own.
pub struct Captions<'a> {
    labels: [&'a str; 4],
}

impl Default for Captions<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Captions<'a> {
    pub fn new() -> Self {
        Self {
            labels: ["Minimize", "Maximize", "Restore", "Close"],
        }
    }
    /// Their names for screen readers.
    pub fn labels(
        self,
        minimize: &'a str,
        maximize: &'a str,
        restore: &'a str,
        close: &'a str,
    ) -> Self {
        Self {
            labels: [minimize, maximize, restore, close],
        }
    }

    /// Draws them at `bar`'s far edge; returns where they stand (`Rect::NOTHING` on a Mac).
    pub fn show(self, ui: &mut Ui, bar: Rect) -> Rect {
        if is_mac(ui.ctx()) {
            return Rect::NOTHING;
        }
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let big = maximized(ui.ctx());
        let all = 3.0 * CAPTION;
        let room = if rtl {
            Rect::from_x_y_ranges(bar.left()..=bar.left() + all, bar.y_range())
        } else {
            Rect::from_x_y_ranges(bar.right() - all..=bar.right(), bar.y_range())
        };
        // From the edge in: close, maximise, minimise.
        for k in 0..3 {
            let from_edge = k as f32 * CAPTION;
            let r = if rtl {
                Rect::from_x_y_ranges(
                    bar.left() + from_edge..=bar.left() + from_edge + CAPTION,
                    bar.y_range(),
                )
            } else {
                Rect::from_x_y_ranges(
                    bar.right() - from_edge - CAPTION..=bar.right() - from_edge,
                    bar.y_range(),
                )
            };
            let id = ui.make_persistent_id(("photophore-caption", k));
            let resp = ui.interact(r, id, Sense::click());
            let close = k == 0;
            let mut ink = t.text;
            if resp.hovered() {
                let fill = if close {
                    ink = Color32::WHITE;
                    CLOSE_RED
                } else {
                    mix(t.bg, t.text, 0.08)
                };
                ui.painter().rect_filled(r, 0.0, fill);
            }
            if resp.has_focus() {
                crate::widgets::focus_ring(ui, &look, r.shrink(3.0), 4.0);
            }
            let c = r.center();
            let s = Stroke::new(1.0, ink);
            let under = if resp.hovered() {
                mix(t.bg, t.text, 0.08)
            } else {
                t.bg
            };
            let painter = ui.painter();
            match k {
                0 => {
                    Icon::new("close").paint_on(
                        painter,
                        Rect::from_center_size(c, Vec2::splat(14.0)),
                        ink,
                        false,
                    );
                }
                1 if big => {
                    // Restore: two squares, the front one over the back.
                    let back = Rect::from_center_size(c + vec2(1.5, -1.5), Vec2::splat(8.0));
                    let front = Rect::from_center_size(c + vec2(-1.0, 1.0), Vec2::splat(8.0));
                    painter.rect_stroke(back, 1.0, s, StrokeKind::Inside);
                    painter.rect_filled(front, 1.0, under);
                    painter.rect_stroke(front, 1.0, s, StrokeKind::Inside);
                }
                1 => {
                    painter.rect_stroke(
                        Rect::from_center_size(c, Vec2::splat(10.0)),
                        1.0,
                        s,
                        StrokeKind::Inside,
                    );
                }
                _ => {
                    painter.line_segment([pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)], s);
                }
            }
            let name = match k {
                0 => self.labels[3],
                1 if big => self.labels[2],
                1 => self.labels[1],
                _ => self.labels[0],
            }
            .to_owned();
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
            if resp.clicked() {
                let command = match k {
                    0 => ViewportCommand::Close,
                    1 => ViewportCommand::Maximized(!big),
                    _ => ViewportCommand::Minimized(true),
                };
                ui.ctx().send_viewport_cmd(command);
            }
        }
        room
    }
}

/// The window's edges resize it, where the system's frame is off (not on a Mac, which keeps
/// its own, nor while maximised). Call once a frame.
pub fn resize_edges(ctx: &Context) {
    if is_mac(ctx) || maximized(ctx) {
        return;
    }
    let s = ctx.content_rect();
    let zones = [
        (
            Rect::from_min_max(s.min, pos2(s.right(), s.top() + EDGE)),
            ResizeDirection::North,
            CursorIcon::ResizeNorth,
        ),
        (
            Rect::from_min_max(pos2(s.left(), s.bottom() - EDGE), s.max),
            ResizeDirection::South,
            CursorIcon::ResizeSouth,
        ),
        (
            Rect::from_min_max(s.min, pos2(s.left() + EDGE, s.bottom())),
            ResizeDirection::West,
            CursorIcon::ResizeWest,
        ),
        (
            Rect::from_min_max(pos2(s.right() - EDGE, s.top()), s.max),
            ResizeDirection::East,
            CursorIcon::ResizeEast,
        ),
        (
            Rect::from_min_max(s.min, pos2(s.left() + CORNER, s.top() + CORNER)),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNorthWest,
        ),
        (
            Rect::from_min_max(
                pos2(s.right() - CORNER, s.top()),
                pos2(s.right(), s.top() + CORNER),
            ),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNorthEast,
        ),
        (
            Rect::from_min_max(
                pos2(s.left(), s.bottom() - CORNER),
                pos2(s.left() + CORNER, s.bottom()),
            ),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeSouthWest,
        ),
        (
            Rect::from_min_max(pos2(s.right() - CORNER, s.bottom() - CORNER), s.max),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeSouthEast,
        ),
    ];
    let id = Id::unique("photophore-resize-edges");
    // What the app put at the edge keeps its clicks: where something else would take a press
    // (a click or a drag that is not a band's), the bands stand aside this frame.
    let bands: Vec<Id> = (0..zones.len()).map(|k| id.with(k)).collect();
    // (Read from the last frame's widgets on every layer: egui's own hit test hides a lower
    // layer's widgets under the bands' layer. The window's own drag areas do not count: the
    // top edge resizes over the title bar.)
    let movers = drag_areas(ctx);
    let taken = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| {
        ctx.viewport(|vp| {
            let widgets = &vp.prev_pass.widgets;
            widgets.layer_ids().any(|layer| {
                widgets.get_layer(layer).any(|w| {
                    w.interact_rect.contains(p)
                        && !bands.contains(&w.id)
                        && !movers.contains(&w.id)
                        && (w.sense.senses_click() || w.sense.senses_drag())
                })
            })
        })
    });
    if taken {
        return;
    }
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(s.min)
        .movable(false)
        .show(ctx, |ui| {
            for (k, (rect, direction, cursor)) in zones.into_iter().enumerate() {
                // (Corners last: egui gives a press to the last place sensed, so the corner wins.)
                let r = ui.interact(rect, id.with(k), Sense::DRAG);
                if r.hovered() || r.dragged() {
                    ctx.set_cursor_icon(cursor);
                }
                if r.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                }
            }
        });
}

/// The drag areas of this frame and the last: they move the window, so they do not keep the
/// resize bands from the window's top edge.
#[derive(Clone, Default)]
struct Movers {
    frame: u64,
    now: Vec<Id>,
    last: Vec<Id>,
}

fn movers_key() -> Id {
    Id::unique("photophore-window-movers")
}

fn note_drag_area(ctx: &Context, id: Id) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| {
        let m = d.get_temp_mut_or_default::<Movers>(movers_key());
        if m.frame != frame {
            m.last = std::mem::take(&mut m.now);
            m.frame = frame;
        }
        m.now.push(id);
    });
}

fn drag_areas(ctx: &Context) -> Vec<Id> {
    ctx.data(|d| {
        d.get_temp::<Movers>(movers_key())
            .map(|m| m.now.iter().chain(&m.last).copied().collect())
            .unwrap_or_default()
    })
}
