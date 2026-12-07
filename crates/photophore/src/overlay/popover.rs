//! The popover (Card with a point, row 48): a raised card 12 under what opened it, its start
//! on the opener's start, with a small point toward the opener's middle. A few controls go in
//! it; it is not modal. A click on the opener opens and closes it; Escape or a press outside
//! closes it, and the focus goes back to the opener. With no room under it, it opens above.

use egui::{
    Align, Id, Key, Layout, Modifiers, Response, Sense, Shape, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use super::{
    Side, clicked_outside, close, close_quietly, is_open, open_from, place, show_floating,
    under_modal,
};
use crate::surface::{Role, floating};

const GAP: f32 = 12.0;
const RADIUS: f32 = 18.0;
const PAD: Vec2 = vec2(16.0, 14.0);
/// The point: 14 wide, its tip 6.5 past the card's edge, at least 18 from a corner.
const POINT_HALF: f32 = 7.0;
const POINT_TIP: f32 = 6.5;
const POINT_CORNER: f32 = 18.0;

/// The id of the popover `Popover::show` draws for `opener`: `overlay::open(ctx, id)` opens
/// it from code.
pub fn popover_id(opener: &Response) -> Id {
    opener.id.with("photophore-popover")
}

/// `Popover::new().show(&button_response, |ui| { .. })`; true while it is open.
pub struct Popover<'a> {
    width: f32,
    label: &'a str,
}

impl Default for Popover<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Popover<'a> {
    pub fn new() -> Self {
        Self {
            width: 290.0,
            label: "",
        }
    }
    /// Its width (290 by default).
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }
    /// Its name for screen readers (a group of that name).
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }

    pub fn show(self, opener: &Response, add: impl FnOnce(&mut Ui)) -> bool {
        let ctx = &opener.ctx;
        let id = popover_id(opener);
        if opener.clicked() {
            if is_open(ctx, id) {
                close(ctx, id);
                return false;
            }
            open_from(ctx, id, opener.id);
        }
        if !is_open(ctx, id) {
            return false;
        }
        // Left open under something modal opened after it (a dialog its button opened): it
        // closes, giving that its keys and its focus.
        if under_modal(ctx, id) {
            close_quietly(ctx, id);
            return false;
        }
        let look = crate::theme::look_of(ctx);
        let rtl = look.rtl;
        // Its height is what was in it the last time it was drawn.
        let key = id.with("photophore-popover-height");
        let height: f32 = ctx.data(|d| d.get_temp(key)).unwrap_or(120.0);
        let card = place(
            opener.rect,
            vec2(self.width, height),
            ctx.content_rect(),
            Side::Below,
            rtl,
            GAP,
        );
        let above = card.bottom() <= opener.rect.top();
        let label = self.label.to_owned();
        show_floating(ctx, id, card, false, |ui| {
            let fill = floating(ui, &look, card, RADIUS, Role::Surface, 0.9).fill;
            let x = opener.rect.center().x.clamp(
                card.left() + POINT_CORNER,
                (card.right() - POINT_CORNER).max(card.left() + POINT_CORNER),
            );
            let (edge, out) = if above {
                (card.bottom() - 0.5, card.bottom() + POINT_TIP)
            } else {
                (card.top() + 0.5, card.top() - POINT_TIP)
            };
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos2(x - POINT_HALF, edge),
                    pos2(x, out),
                    pos2(x + POINT_HALF, edge),
                ],
                fill,
                Stroke::NONE,
            ));
            let group = ui.interact(card, id.with("photophore-popover-card"), Sense::hover());
            if !label.is_empty() {
                group.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, label.clone()));
            }
            let layout = Layout::top_down(if rtl { Align::Max } else { Align::Min });
            let mut inside = ui.new_child(
                UiBuilder::new()
                    .id_salt("photophore-popover-inside")
                    .max_rect(card.shrink2(PAD))
                    .layout(layout),
            );
            add(&mut inside);
            let used = inside.min_rect().height() + 2.0 * PAD.y;
            if (used - height).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(key, used));
                ui.ctx().request_repaint();
            }
        });
        // Closing, after what is in it had its turn: Escape not taken by a list it opened;
        // a press outside it that is not on something floating over it (that list).
        // (Only a layer above its own counts: the sheet or dialog it sits on does not.)
        let own = egui::LayerId::new(egui::Order::Foreground, id);
        let floating_over = |p: egui::Pos2| {
            ctx.layer_id_at(p).is_some_and(|l| {
                l.order == egui::Order::Foreground
                    && l != own
                    && ctx.memory(|m| {
                        let order: Vec<egui::LayerId> = m.layer_ids().collect();
                        let at = |x: egui::LayerId| order.iter().position(|o| *o == x);
                        at(l) > at(own)
                    })
            })
        };
        let outside = clicked_outside(ctx, card, opener.rect)
            && !ctx
                .input(|i| i.pointer.press_origin())
                .is_some_and(floating_over);
        if outside || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            close(ctx, id);
            return false;
        }
        true
    }
}
