//! Menus, as Wash (row 28): a floating panel of rows; the row under the pointer or the
//! keyboard gets a faint wash of the text colour; the accent stays for what is chosen.

use egui::{
    Color32, Context, EventFilter, FontFamily, FontId, Id, Key, LayerId, Modifiers, Order, Pos2,
    Rect, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::{Kind, Side, clicked_outside, close, is_open, open_as, open_of, place, show_floating};
use crate::icon::Icon;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating_in};
use crate::text::{install_fonts, set_line};
use crate::theme::Look;

const PAD: f32 = 5.0;
const ROW: f32 = 34.0;
const SEPARATOR: f32 = 9.0;
const RADIUS: f32 = 14.0;
const ROW_RADIUS: f32 = 9.5;
const MIN_WIDTH: f32 = 180.0;
const LABEL: f32 = 13.5;
const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);

/// One row of a menu.
#[derive(Clone, Debug)]
pub struct MenuItem {
    id: String,
    label: String,
    icon: Option<&'static str>,
    shortcut: Option<String>,
    checked: bool,
    danger: bool,
    enabled: bool,
    submenu: Option<Menu>,
    separator_before: bool,
}

impl MenuItem {
    /// A row; what a pick of it returns is its label, unless given an `id`.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            id: label.clone(),
            label,
            icon: None,
            shortcut: None,
            checked: false,
            danger: false,
            enabled: true,
            submenu: None,
            separator_before: false,
        }
    }
    pub fn id(self, id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..self
        }
    }
    pub fn icon(self, name: &'static str) -> Self {
        Self {
            icon: Some(name),
            ..self
        }
    }
    /// The letter of its shortcut, drawn after the command key; it reads left to right.
    pub fn shortcut(self, letter: impl Into<String>) -> Self {
        Self {
            shortcut: Some(letter.into()),
            ..self
        }
    }
    /// A check at its end: what is chosen.
    pub fn checked(self, checked: bool) -> Self {
        Self { checked, ..self }
    }
    /// Red: something that cannot be undone.
    pub fn danger(self, danger: bool) -> Self {
        Self { danger, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
    /// A menu that opens from this row, toward the reading end.
    pub fn submenu(self, menu: Menu) -> Self {
        Self {
            submenu: Some(menu),
            ..self
        }
    }
}

/// A menu: rows, with lines between groups.
#[derive(Clone, Debug, Default)]
pub struct Menu {
    items: Vec<MenuItem>,
    pending_separator: bool,
}

impl Menu {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn item(mut self, mut item: MenuItem) -> Self {
        item.separator_before = self.pending_separator && !self.items.is_empty();
        self.pending_separator = false;
        self.items.push(item);
        self
    }
    /// A line before the next row.
    pub fn separator(mut self) -> Self {
        self.pending_separator = true;
        self
    }
    fn pickable(&self, i: usize) -> bool {
        self.items.get(i).is_some_and(|it| it.enabled)
    }
}

/// A menu's own state between frames.
#[derive(Clone, Copy, Debug, Default)]
struct State {
    active: Option<usize>,
    sub: Option<usize>,
    at: Option<Pos2>,
    /// How far a list longer than the window is scrolled.
    scroll: f32,
}

fn state(ctx: &Context, id: Id) -> State {
    ctx.data(|d| d.get_temp::<State>(id.with("photophore-menu-state")))
        .unwrap_or_default()
}

fn set_state(ctx: &Context, id: Id, st: State) {
    ctx.data_mut(|d| d.insert_temp(id.with("photophore-menu-state"), st));
}

fn sub_id(id: Id, i: usize) -> Id {
    id.with(("photophore-submenu", i))
}

fn font() -> FontId {
    FontId::new(LABEL, FontFamily::Name("photophore-400".into()))
}

fn letter_font() -> FontId {
    FontId::new(12.0, FontFamily::Name("photophore-400".into()))
}

/// The accent's colour as text: lighter by night, deeper by day.
fn accent_text(look: &Look) -> Color32 {
    let a = look.tokens.accent;
    mix(
        mix(a, Color32::BLACK, 0.25),
        mix(a, Color32::WHITE, 0.48),
        look.night,
    )
}

fn danger_text(look: &Look) -> Color32 {
    mix(
        mix(RED, Color32::BLACK, 0.25),
        mix(RED, Color32::WHITE, 0.18),
        look.night,
    )
}

fn panel_fill(look: &Look) -> Color32 {
    let t = &look.tokens;
    mix(t.surface, mix(t.surface, t.raised, 0.5), look.night)
}

/// The width a row's trail takes: a shortcut, a check, a chevron.
fn trail_width(ctx: &Context, item: &MenuItem) -> f32 {
    if let Some(letter) = &item.shortcut {
        set_line(ctx, letter, &letter_font(), Color32::WHITE, None).width + 18.0
    } else if item.checked || item.submenu.is_some() {
        16.0
    } else {
        0.0
    }
}

fn natural_size(ctx: &Context, menu: &Menu) -> Vec2 {
    install_fonts(ctx);
    let mut width: f32 = 0.0;
    let mut height = 2.0 * PAD;
    for item in &menu.items {
        let label = set_line(ctx, &item.label, &font(), Color32::WHITE, None).width;
        let icon = if item.icon.is_some() { 26.0 } else { 0.0 };
        let trail = trail_width(ctx, item);
        let gap = if trail > 0.0 { 24.0 } else { 0.0 };
        width = width.max(10.0 + icon + label + gap + trail + 10.0);
        height += ROW
            + if item.separator_before {
                SEPARATOR
            } else {
                0.0
            };
    }
    vec2((width + 2.0 * PAD).max(MIN_WIDTH), height)
}

/// Something drawn at the top of a menu, over its rows (the combobox's search): its height
/// under the menu's top pad, and what draws it into that space. With a head, typing is not
/// the menu's (no letter jumps, Space is not a pick).
pub(crate) struct Head<'h> {
    pub height: f32,
    pub draw: DrawHead<'h>,
}

/// What draws a menu's head into its space.
pub(crate) type DrawHead<'h> = Box<dyn FnOnce(&mut Ui, Rect) + 'h>;

/// Makes row `active` of the open menu `id` the active one (the keyboard's).
pub(crate) fn set_active(ctx: &Context, id: Id, active: Option<usize>) {
    let mut st = state(ctx, id);
    st.active = active;
    st.scroll = 0.0;
    set_state(ctx, id, st);
}

/// What one level drew and what was picked in it or below it.
struct Shown {
    pick: Option<String>,
    rects: Vec<Rect>,
}

/// Shows the menu with `id` if it is open, beside `anchor`; returns the id of the row
/// picked in it (or in a submenu), on the frame it is picked.
pub(crate) fn show_menu(
    ctx: &Context,
    id: Id,
    anchor: Rect,
    side: Side,
    gap: f32,
    menu: &Menu,
    min_width: Option<f32>,
) -> Option<String> {
    show_menu_headed(ctx, id, anchor, side, gap, menu, min_width, None)
}

/// `show_menu`, with a head over its rows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_menu_headed(
    ctx: &Context,
    id: Id,
    anchor: Rect,
    side: Side,
    gap: f32,
    menu: &Menu,
    min_width: Option<f32>,
    head: Option<Head<'_>>,
) -> Option<String> {
    if !is_open(ctx, id) {
        return None;
    }
    let shown = level(ctx, id, 0, anchor, side, gap, menu, min_width, head);
    if shown.pick.is_none() && is_open(ctx, id) {
        let outside = shown
            .rects
            .iter()
            .chain(std::iter::once(&anchor))
            .all(|r| clicked_outside(ctx, *r, Rect::NOTHING));
        if outside {
            close(ctx, id);
        }
    }
    shown.pick
}

/// The first pickable row from `from` going `step` (wrapping).
fn next(menu: &Menu, from: Option<usize>, step: isize) -> Option<usize> {
    let n = menu.items.len() as isize;
    if n == 0 {
        return None;
    }
    let mut i = match from {
        Some(i) => i as isize,
        None if step > 0 => -1,
        None => n,
    };
    for _ in 0..n {
        i = (i + step).rem_euclid(n);
        if menu.pickable(i as usize) {
            return Some(i as usize);
        }
    }
    None
}

pub(crate) fn first(menu: &Menu) -> Option<usize> {
    next(menu, None, 1)
}

/// The keys this level answers, when it is the deepest one open.
enum Act {
    Pick(usize),
    OpenSub(usize),
    Close,
}

fn keys(
    ctx: &Context,
    menu: &Menu,
    st: &mut State,
    depth: usize,
    rtl: bool,
    typing: bool,
) -> Option<Act> {
    let (forward, back) = if rtl {
        (Key::ArrowLeft, Key::ArrowRight)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    let pressed = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
    if pressed(Key::ArrowDown) {
        st.active = next(menu, st.active, 1);
    }
    if pressed(Key::ArrowUp) {
        st.active = next(menu, st.active, -1);
    }
    if pressed(Key::Home) {
        st.active = first(menu);
    }
    if pressed(Key::End) {
        st.active = next(menu, None, -1);
    }
    if pressed(Key::Escape) {
        return Some(Act::Close);
    }
    if depth > 0 && pressed(back) {
        return Some(Act::Close);
    }
    let has_sub = |i: usize| menu.items[i].submenu.is_some();
    if let Some(i) = st.active.filter(|i| menu.pickable(*i)) {
        // (Forward is taken only by a row with a submenu: a menu bar moves on with it.)
        if has_sub(i) && pressed(forward) {
            return Some(Act::OpenSub(i));
        }
        if pressed(Key::Enter) || (!typing && pressed(Key::Space)) {
            return Some(if has_sub(i) {
                Act::OpenSub(i)
            } else {
                Act::Pick(i)
            });
        }
    }
    // A letter moves to the next row that starts with it (unless the menu has a search).
    if typing {
        return None;
    }
    let typed: Option<char> = ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Text(t) => t.chars().next(),
            _ => None,
        })
    });
    if let Some(c) = typed.map(|c| c.to_lowercase().next().unwrap_or(c)) {
        let n = menu.items.len();
        let start = st.active.map_or(0, |a| a + 1);
        let found = (0..n).map(|k| (start + k) % n).find(|&k| {
            menu.pickable(k)
                && menu.items[k]
                    .label
                    .chars()
                    .next()
                    .and_then(|f| f.to_lowercase().next())
                    == Some(c)
        });
        if found.is_some() {
            st.active = found;
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn level(
    ctx: &Context,
    id: Id,
    depth: usize,
    anchor: Rect,
    side: Side,
    gap: f32,
    menu: &Menu,
    min_width: Option<f32>,
    head: Option<Head<'_>>,
) -> Shown {
    let look = crate::theme::look_of(ctx);
    let rtl = look.rtl;
    let head_height = head.as_ref().map_or(0.0, |h| h.height);
    let typing = head.is_some();
    let mut size = natural_size(ctx, menu);
    size.y += head_height;
    if let Some(w) = min_width {
        size.x = size.x.max(w);
    }
    // A menu left open under a dialog (the dialog came after it) closes.
    let layer = LayerId::new(Order::Foreground, id);
    if ctx.memory(|m| m.areas().visible_last_frame(&layer) && !m.allows_interaction(layer)) {
        // (Quietly: the focus belongs to what is modal over it now.)
        super::close_quietly(ctx, id);
        return Shown {
            pick: None,
            rects: Vec::new(),
        };
    }
    let rect = place(anchor, size, ctx.content_rect(), side, rtl, gap);
    let mut st = state(ctx, id);
    // (The app's rows may have changed since the last frame.)
    if st.active.is_some_and(|a| a >= menu.items.len()) {
        st.active = None;
    }
    if let Some(s) = st.sub
        && menu.items.get(s).is_none_or(|it| it.submenu.is_none())
    {
        close(ctx, sub_id(id, s));
        st.sub = None;
    }
    if st.sub.is_some_and(|i| !is_open(ctx, sub_id(id, i))) {
        st.sub = None;
    }
    let mut pick: Option<usize> = None;
    let mut open_sub: Option<usize> = None;
    let mut close_self = false;
    if st.sub.is_none() {
        match keys(ctx, menu, &mut st, depth, rtl, typing) {
            Some(Act::Pick(i)) => pick = Some(i),
            Some(Act::OpenSub(i)) => open_sub = Some(i),
            Some(Act::Close) => close_self = true,
            None => {}
        }
    }
    // Where each row stands; a list longer than its room scrolls, keeping the active row in view.
    let visible = Rect::from_min_max(
        pos2(rect.left(), rect.top() + PAD + head_height),
        pos2(rect.right(), rect.bottom() - PAD),
    );
    let most = (size.y - rect.height()).max(0.0);
    let lay = |scroll: f32| {
        let mut rows = Vec::with_capacity(menu.items.len());
        let mut y = rect.top() + PAD + head_height - scroll;
        for item in &menu.items {
            if item.separator_before {
                y += SEPARATOR;
            }
            rows.push(Rect::from_min_size(
                pos2(rect.left() + PAD, y),
                vec2(rect.width() - 2.0 * PAD, ROW),
            ));
            y += ROW;
        }
        rows
    };
    st.scroll = st.scroll.clamp(0.0, most);
    if let Some(a) = st.active {
        let row = lay(st.scroll)[a];
        if row.bottom() > visible.bottom() {
            st.scroll += row.bottom() - visible.bottom();
        } else if row.top() < visible.top() {
            st.scroll -= visible.top() - row.top();
        }
        st.scroll = st.scroll.clamp(0.0, most);
    }
    let rows = lay(st.scroll);
    let panel_id = id.with("photophore-menu-panel");
    show_floating(ctx, id, rect, false, |ui| {
        let fill = panel_fill(&look);
        floating_in(
            ui,
            &look,
            rect,
            RADIUS,
            Role::Surface,
            0.9,
            fill,
            look.tokens.text,
        );
        // The panel takes the keyboard's focus while it is open, and keeps the arrows.
        let panel = ui.interact(rect, panel_id, Sense::focusable_noninteractive());
        panel.widget_info(|| WidgetInfo::labeled(egui::Role::Menu, true, ""));
        if let Some(head) = head {
            (head.draw)(
                ui,
                Rect::from_min_size(rect.min, vec2(rect.width(), PAD + head_height)),
            );
        }
        if depth == 0 {
            if !panel.has_focus() {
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
        }
        let moved = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
        if most > 0.0 && panel.hovered() {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            st.scroll = (st.scroll - dy).clamp(0.0, most);
        }
        let outer_clip = ui.clip_rect();
        ui.set_clip_rect(outer_clip.intersect(visible));
        for (i, (item, row)) in menu.items.iter().zip(&rows).enumerate() {
            if !row.intersects(visible) {
                continue;
            }
            if item.separator_before {
                let line_y = row.top() - SEPARATOR / 2.0;
                ui.painter().line_segment(
                    [
                        pos2(rect.left() + 12.0, line_y),
                        pos2(rect.right() - 12.0, line_y),
                    ],
                    Stroke::new(1.0, look.tokens.line.gamma_multiply(0.8)),
                );
            }
            let response = ui.interact(*row, id.with(("photophore-row", i)), Sense::click());
            if item.enabled && response.hovered() && moved {
                st.active = Some(i);
                if item.submenu.is_some() {
                    open_sub = Some(i);
                } else if let Some(s) = st.sub.take() {
                    close(ui.ctx(), sub_id(id, s));
                }
            }
            if item.enabled && response.clicked() {
                if item.submenu.is_some() {
                    open_sub = Some(i);
                } else {
                    pick = Some(i);
                }
            }
            paint_row(ui, &look, item, *row, st.active == Some(i), fill);
            let (enabled, label, checked) = (item.enabled, item.label.clone(), item.checked);
            response.widget_info(|| {
                let role = if checked {
                    egui::Role::MenuItemCheckBox
                } else {
                    egui::Role::MenuItem
                };
                let mut info = WidgetInfo::labeled(role, enabled, label.clone());
                if checked {
                    info.selected = Some(true);
                }
                info
            });
        }
        ui.set_clip_rect(outer_clip);
    });
    if let Some(i) = open_sub {
        if st.sub != Some(i) {
            if let Some(old) = st.sub {
                close(ctx, sub_id(id, old));
            }
            open_as(ctx, sub_id(id, i), None, Kind::Other);
            let mut sub_st = State::default();
            // Opened by the keyboard, its first row is active.
            if ctx.input(|inp| !inp.pointer.is_moving()) {
                sub_st.active = menu
                    .items
                    .get(i)
                    .and_then(|it| it.submenu.as_ref())
                    .and_then(first);
            }
            set_state(ctx, sub_id(id, i), sub_st);
            st.sub = Some(i);
        }
        st.active = Some(i);
    }
    let mut shown = Shown {
        pick: pick.map(|i| menu.items[i].id.clone()),
        rects: vec![rect],
    };
    if let Some(i) = st.sub
        && let Some(sub) = menu.items.get(i).and_then(|it| it.submenu.as_ref())
    {
        let anchor = rows[i].translate(vec2(0.0, -PAD));
        let below = level(
            ctx,
            sub_id(id, i),
            depth + 1,
            anchor,
            Side::End,
            4.0,
            sub,
            None,
            None,
        );
        shown.rects.extend(below.rects);
        if below.pick.is_some() {
            shown.pick = below.pick;
        }
    }
    set_state(ctx, id, st);
    if shown.pick.is_some() || close_self {
        if let Some(s) = st.sub {
            close(ctx, sub_id(id, s));
        }
        close(ctx, id);
    }
    shown
}

fn paint_row(ui: &Ui, look: &Look, item: &MenuItem, row: Rect, active: bool, fill: Color32) {
    let t = &look.tokens;
    let rtl = look.rtl;
    let behind = if active && item.enabled {
        let wash = mix(fill, t.text, 0.08);
        ui.painter().add(Shape::convex_polygon(
            outline(row, ROW_RADIUS, look.softness),
            wash,
            Stroke::NONE,
        ));
        wash
    } else {
        fill
    };
    let ink = if !item.enabled {
        mix(t.muted, fill, 0.5)
    } else if item.danger {
        danger_text(look)
    } else {
        t.text
    };
    let faint = if item.enabled { t.muted } else { ink };
    let cy = row.center().y;
    // From the start side: an icon, then the label.
    let at = |from: f32, w: f32| -> f32 {
        if rtl {
            row.right() - from - w
        } else {
            row.left() + from
        }
    };
    let mut from = 10.0;
    if let Some(name) = item.icon {
        let colour = if item.danger || (active && item.enabled) {
            ink
        } else {
            faint
        };
        let x = at(from, 17.0);
        Icon::new(name).paint_on(
            ui.painter(),
            Rect::from_min_size(pos2(x, cy - 8.5), Vec2::splat(17.0)),
            colour,
            false,
        );
        from += 26.0;
    }
    let trail = trail_width(ui.ctx(), item);
    let room = (row.width() - from - 10.0 - if trail > 0.0 { trail + 24.0 } else { 0.0 }).max(0.0);
    let line = set_line(ui.ctx(), &item.label, &font(), ink, None);
    let shown_w = line.width.min(room);
    let left = if rtl {
        // (A label longer than its room is cut at its far end, which in Hebrew is the left.)
        row.right() - from - line.width.min(room) - (line.width - shown_w)
    } else {
        row.left() + from
    };
    let label_area = Rect::from_min_size(pos2(at(from, room), row.top()), vec2(room, row.height()));
    let painter = ui
        .painter()
        .with_clip_rect(ui.clip_rect().intersect(label_area));
    let top = cy - line.height / 2.0;
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        painter.galley(pos2(left + x, top), galley.clone(), ink);
    }
    crate::record::line(
        ui.ctx(),
        pos2(left, top),
        &line,
        ink,
        Some(behind),
        LABEL,
        false,
        room,
    );
    if !item.enabled {
        crate::record::last_inactive(ui.ctx());
    }
    // At the end side: a shortcut (left to right in any language), a check, or a chevron.
    let end = if rtl {
        row.left() + 10.0
    } else {
        row.right() - 10.0
    };
    if let Some(letter) = &item.shortcut {
        let set = set_line(ui.ctx(), letter, &letter_font(), faint, None);
        let letter_left = if rtl { end + 16.0 } else { end - set.width };
        let ltop = cy - set.height / 2.0;
        for (x, galley) in set.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            ui.painter()
                .galley(pos2(letter_left + x, ltop), galley.clone(), faint);
        }
        crate::record::line(
            ui.ctx(),
            pos2(letter_left, ltop),
            &set,
            faint,
            Some(behind),
            12.0,
            false,
            set.width,
        );
        Icon::new("command").paint_on(
            ui.painter(),
            Rect::from_center_size(pos2(letter_left - 9.0, cy), Vec2::splat(12.5)),
            faint,
            false,
        );
    } else if item.checked {
        let x = if rtl { end + 8.0 } else { end - 8.0 };
        Icon::new("check").paint_on(
            ui.painter(),
            Rect::from_center_size(pos2(x, cy), Vec2::splat(16.0)),
            accent_text(look),
            false,
        );
    } else if item.submenu.is_some() {
        let (name, x) = if rtl {
            ("chevron-left", end + 6.0)
        } else {
            ("chevron-right", end - 6.0)
        };
        Icon::new(name).paint_on(
            ui.painter(),
            Rect::from_center_size(pos2(x, cy), Vec2::splat(14.0)),
            faint,
            false,
        );
    }
}

/// Closes every other open menu: one is open at a time.
fn close_other_menus(ctx: &Context, keep: Id) {
    for other in open_of(ctx, Kind::Menu) {
        if other != keep {
            close(ctx, other);
        }
    }
}

/// Opens the menu `id` from `opener`, with `active` the row the keyboard starts on; the key
/// that opened it is used up, so the menu does not also read it; other menus close.
pub(crate) fn open_menu(ctx: &Context, id: Id, opener: Id, active: Option<usize>) {
    ctx.input_mut(|i| {
        for k in [Key::Enter, Key::Space, Key::ArrowDown] {
            i.consume_key(Modifiers::NONE, k);
        }
    });
    close_other_menus(ctx, id);
    open_as(ctx, id, Some(opener), Kind::Menu);
    set_state(
        ctx,
        id,
        State {
            active,
            ..State::default()
        },
    );
}

/// The id of the menu `dropdown` shows under `response`: `overlay::open(ctx, menu_id(&r))`
/// opens it from code (a check, a preview, a tour).
pub fn menu_id(response: &Response) -> Id {
    response.id.with("photophore-menu")
}

/// A menu under `response` (a button), opened by its click or, while it has the focus,
/// by Enter, Space or Down. Returns the id of the row picked, on the frame it is picked.
pub fn dropdown(response: &Response, menu: Menu) -> Option<String> {
    let ctx = &response.ctx;
    let id = menu_id(response);
    let open = is_open(ctx, id);
    let by_pointer = ctx.input(|i| i.pointer.any_click());
    let by_keys = response.has_focus()
        && ctx.input(|i| {
            i.key_pressed(Key::Enter) || i.key_pressed(Key::Space) || i.key_pressed(Key::ArrowDown)
        });
    if open && response.clicked() && by_pointer {
        close(ctx, id);
    } else if !open && (response.clicked() || by_keys) {
        let active = if by_pointer { None } else { first(&menu) };
        open_menu(ctx, id, response.id, active);
    }
    show_menu(ctx, id, response.rect, Side::Below, 8.0, &menu, None)
}

/// A menu at the pointer, opened by a right click on `response`.
pub fn context_menu(response: &Response, menu: Menu) -> Option<String> {
    let ctx = &response.ctx;
    let id = response.id.with("photophore-context-menu");
    if response.secondary_clicked() {
        let at = ctx
            .input(|i| i.pointer.interact_pos())
            .unwrap_or(response.rect.center());
        close_other_menus(ctx, id);
        close(ctx, id);
        open_as(ctx, id, Some(response.id), Kind::Menu);
        set_state(
            ctx,
            id,
            State {
                at: Some(at),
                ..State::default()
            },
        );
    }
    let at = state(ctx, id).at?;
    show_menu(
        ctx,
        id,
        Rect::from_min_size(at, Vec2::ZERO),
        Side::Below,
        0.0,
        &menu,
        None,
    )
}
