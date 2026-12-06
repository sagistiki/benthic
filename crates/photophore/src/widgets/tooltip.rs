//! Tooltip: Ink. The page's colours turned round, 30 high, a point toward what it is about.

use egui::epaint::Shadow;
use egui::{Color32, Context, Id, LayerId, Order, Rect, Response, Shape, Stroke, Vec2, pos2, vec2};

use super::button::{body, strong};
use crate::icon::Icon;
use crate::palette::mix;
use crate::shape::outline;
use crate::text::{install_fonts, set_line};

/// Shows `text` (and a key to press, if any) under `response` once it has been hovered
/// for egui's tooltip delay, or while it has the keyboard's focus.
pub fn tooltip(response: &Response, text: &str, key: Option<&str>) {
    let ctx = &response.ctx;
    let since = response.id.with("photophore-tooltip-since");
    let now = ctx.input(|i| i.time);
    let wanted = response.hovered() || response.has_focus();
    if !wanted {
        ctx.data_mut(|d| d.remove::<f64>(since));
        return;
    }
    let start = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(since, || now));
    let delay = ctx.global_style().interaction.tooltip_delay as f64;
    if response.has_focus() || now - start >= delay {
        paint_tooltip(ctx, response, text, key);
    } else {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            (delay - (now - start)).max(0.0),
        ));
    }
}

/// Paints the tooltip now, whatever the time: for galleries and pictures.
pub fn paint_tooltip(ctx: &Context, response: &Response, text: &str, key: Option<&str>) {
    let anchor = response.rect;
    let look = crate::theme::look_of(ctx);
    let t = &look.tokens;
    let (plate, ink) = (t.text, t.bg);
    let faint = mix(t.bg, t.text, 0.4);
    install_fonts(ctx);
    let line = set_line(ctx, text, &body(12.5), ink, None);
    let hint = if key.is_some() { 34.0 } else { 0.0 };
    let size = vec2(12.0 + line.width + hint + 12.0, 30.0);
    let screen = ctx.content_rect();
    // Under its anchor, 8 away; above it when there is no room below. Kept on the screen.
    let below = anchor.bottom() + 8.0 + size.y <= screen.bottom() - 4.0;
    let top = if below {
        anchor.bottom() + 8.0
    } else {
        anchor.top() - 8.0 - size.y
    };
    let left = (anchor.center().x - size.x / 2.0).clamp(
        screen.left() + 4.0,
        (screen.right() - 4.0 - size.x).max(screen.left() + 4.0),
    );
    let rect = Rect::from_min_size(pos2(left, top.max(screen.top() + 4.0)), size);
    let painter = ctx.layer_painter(LayerId::new(
        Order::Tooltip,
        Id::unique("photophore-tooltip"),
    ));
    let strength = 0.5 + 0.5 * look.night;
    for (offset, blur, alpha) in [(1.0, 3.0, 0.22), (8.0, 22.0, 0.26)] {
        let shade = Shadow {
            offset: [0, offset as i8],
            blur: blur as u8,
            spread: 0,
            color: Color32::from_black_alpha((alpha * strength * 255.0) as u8),
        };
        painter.add(shade.as_shape(rect, 9.0));
    }
    // The point, toward the anchor.
    let ax = anchor
        .center()
        .x
        .clamp(rect.left() + 12.0, rect.right() - 12.0);
    let point = if below {
        vec![
            pos2(ax - 6.0, rect.top() + 0.5),
            pos2(ax, rect.top() - 6.0),
            pos2(ax + 6.0, rect.top() + 0.5),
        ]
    } else {
        vec![
            pos2(ax - 6.0, rect.bottom() - 0.5),
            pos2(ax, rect.bottom() + 6.0),
            pos2(ax + 6.0, rect.bottom() - 0.5),
        ]
    };
    painter.add(Shape::convex_polygon(point, plate, Stroke::NONE));
    painter.add(Shape::convex_polygon(
        outline(rect, 9.0, look.softness),
        plate,
        Stroke::NONE,
    ));
    // The words from the side they are read from; the key hint at the far end.
    let (text_x, chip_x) = if look.rtl {
        (rect.right() - 12.0 - line.width, rect.left() + 8.0)
    } else {
        (rect.left() + 12.0, rect.right() - 36.0)
    };
    let y = rect.center().y - line.height / 2.0;
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        painter.galley(pos2(text_x + x, y), galley.clone(), ink);
    }
    crate::record::line(
        ctx,
        pos2(text_x, y),
        &line,
        ink,
        Some(plate),
        12.5,
        false,
        (size.x - 24.0 - hint).max(0.0),
    );
    if let Some(key) = key {
        let chip = Rect::from_min_size(pos2(chip_x, rect.center().y - 9.0), vec2(28.0, 18.0));
        painter.add(Shape::convex_polygon(
            outline(chip, 5.5, look.softness),
            mix(plate, ink, 0.14),
            Stroke::NONE,
        ));
        Icon::new("command").paint_on(
            &painter,
            Rect::from_center_size(pos2(chip.left() + 9.0, chip.center().y), Vec2::splat(10.5)),
            faint,
            look.rtl,
        );
        let k = set_line(ctx, key, &strong(11.0), faint, None);
        let kx = chip.right() - 6.0 - k.width;
        for (x, galley) in k.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            painter.galley(
                pos2(kx + x, chip.center().y - k.height / 2.0),
                galley.clone(),
                faint,
            );
        }
    }
}
