//! The menu bar (Plain, row 49): the menus' titles as words on the page over a fine line,
//! from the reading start; the open one (and the one under the pointer) washed. Each opens
//! its `Menu` 6 under the bar. While one is open, Left and Right move to the next title's
//! menu (the other way in Hebrew, and round), and the pointer passing over another title
//! moves the open menu there.

use egui::{
    FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use crate::layout::Piece;
use crate::overlay::menu::{first, open_menu, show_menu};
use crate::overlay::{Menu, Side, close, is_open};
use crate::palette::mix;
use crate::shape::outline;
use crate::text::{install_fonts, set_line};

const HIGH: f32 = 36.0;
/// A title: its words + 22 wide, 5 in from the bar's top and bottom, 4 apart, 8 from the start.
const PAD: f32 = 22.0;
const INSET: f32 = 5.0;
const GAP: f32 = 4.0;
const START: f32 = 8.0;
const RADIUS: f32 = 8.0;
/// A menu stands 6 under the bar, 210 wide at least.
const MENU_GAP: f32 = 6.0;
const MENU_WIDTH: f32 = 210.0;

/// `if let Some(id) = MenuBar::new().menu("File", file).menu("Edit", edit).show(ui) { .. }`
#[derive(Default)]
pub struct MenuBar<'a> {
    menus: Vec<(&'a str, Menu)>,
    picked: Option<&'a mut Option<String>>,
}

impl<'a> MenuBar<'a> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn menu(mut self, title: &'a str, menu: Menu) -> Self {
        self.menus.push((title, menu));
        self
    }
    /// Where the id of a picked row goes when it is shown as a `Piece` in a layout.
    pub fn picked(self, slot: &'a mut Option<String>) -> Self {
        Self {
            picked: Some(slot),
            ..self
        }
    }

    /// Draws it across the width there is; the id of the row picked this frame.
    pub fn show(mut self, ui: &mut Ui) -> Option<String> {
        let (id, rect) = crate::widgets::place(ui, vec2(ui.available_width(), HIGH));
        self.draw(ui, id, rect)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Option<String> {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let menu_id = |i: usize| id.with(("photophore-menubar-menu", i));
        let open = (0..self.menus.len()).find(|&i| is_open(&ctx, menu_id(i)));
        ui.interact(rect, id.with("photophore-menubar"), Sense::hover())
            .widget_info(|| WidgetInfo::labeled(egui::Role::MenuBar, true, ""));
        ui.painter().line_segment(
            [
                pos2(rect.left(), rect.bottom()),
                pos2(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0, t.line),
        );
        let font = FontId::new(13.0, FontFamily::Name("photophore-620".into()));
        let mut from = START;
        let mut titles: Vec<(Rect, Response)> = Vec::new();
        for (i, (title, menu)) in self.menus.iter().enumerate() {
            let line = set_line(&ctx, title, &font, t.text, None);
            let w = line.width + PAD;
            let (a, b) = if rtl {
                (rect.right() - from - w, rect.right() - from)
            } else {
                (rect.left() + from, rect.left() + from + w)
            };
            let r = Rect::from_x_y_ranges(a..=b, rect.top() + INSET..=rect.bottom() - INSET);
            from += w + GAP;
            let tid = id.with(("photophore-menubar-title", i));
            let resp = ui.interact(r, tid, Sense::click());
            let this_open = open == Some(i);
            if this_open || resp.hovered() {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(r, RADIUS, look.softness),
                    mix(t.bg, t.text, 0.08),
                    Stroke::NONE,
                ));
            }
            let top = r.center().y - line.height / 2.0;
            let x = r.center().x - line.width / 2.0;
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                ui.painter()
                    .galley(pos2(x + dx, top), galley.clone(), t.text);
            }
            crate::record::line(
                &ctx,
                pos2(x, top),
                &line,
                t.text,
                Some(t.bg),
                13.0,
                true,
                line.width,
            );
            if resp.has_focus() {
                crate::widgets::focus_ring(ui, &look, r, RADIUS);
            }
            let name = title.to_string();
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::MenuItem, true, name.clone()));
            ctx.accesskit_node_builder(tid, |n| n.set_expanded(this_open));
            // Opening and closing: a click, or Enter, Space or Down on the focused title.
            let by_pointer = ctx.input(|i| i.pointer.any_click());
            let by_keys = resp.has_focus()
                && ctx.input(|i| {
                    i.key_pressed(Key::Enter)
                        || i.key_pressed(Key::Space)
                        || i.key_pressed(Key::ArrowDown)
                });
            if this_open && resp.clicked() && by_pointer {
                close(&ctx, menu_id(i));
            } else if !this_open && (resp.clicked() || by_keys) {
                let active = if by_pointer { None } else { first(menu) };
                open_menu(&ctx, menu_id(i), tid, active);
            } else if open.is_some()
                && !this_open
                && resp.hovered()
                && ctx.input(|i| i.pointer.delta() != Vec2::ZERO)
            {
                // (Only a pointer that moves takes the menu along: a resting one does not.)
                open_menu(&ctx, menu_id(i), tid, None);
            }
            titles.push((r, resp));
        }
        // The open menu, 6 under the bar from its title's start.
        let open = (0..self.menus.len()).find(|&i| is_open(&ctx, menu_id(i)));
        let mut pick = None;
        if let Some(i) = open {
            let anchor = Rect::from_x_y_ranges(titles[i].0.x_range(), rect.y_range());
            pick = show_menu(
                &ctx,
                menu_id(i),
                anchor,
                Side::Below,
                MENU_GAP,
                &self.menus[i].1,
                Some(MENU_WIDTH),
            );
            // Left and Right the menu did not take: the next menu along the bar.
            let n = self.menus.len();
            let (next, back) = if rtl {
                (Key::ArrowLeft, Key::ArrowRight)
            } else {
                (Key::ArrowRight, Key::ArrowLeft)
            };
            let step = if ctx.input_mut(|k| k.consume_key(Modifiers::NONE, next)) {
                Some(1)
            } else if ctx.input_mut(|k| k.consume_key(Modifiers::NONE, back)) {
                Some(n - 1)
            } else {
                None
            };
            if pick.is_none()
                && is_open(&ctx, menu_id(i))
                && let Some(step) = step
            {
                let j = (i + step) % n;
                let tid = id.with(("photophore-menubar-title", j));
                open_menu(&ctx, menu_id(j), tid, first(&self.menus[j].1));
            }
        }
        if let (Some(p), Some(slot)) = (&pick, self.picked.as_deref_mut()) {
            *slot = Some(p.clone());
        }
        pick
    }
}

impl Piece for MenuBar<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(max.x.max(0.0), HIGH)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
