//! The combobox (Search in the list, row 50): closed it is the select's field; open, its
//! Wash list has a search Well at the top. Typing filters the rows (letters in order, case
//! folded, Hebrew too), Up and Down move, Enter chooses; Escape clears the search, a second
//! Escape closes; the focus goes back to the field.

use egui::{
    Color32, FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2,
    Widget, WidgetInfo, pos2, vec2,
};

use super::menu::{Head, set_active, show_menu_headed};
use super::palette::rank;
use super::select::paint_field;
use super::{Menu, MenuItem, Side, close, is_open, open_menu};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::text::{install_fonts, set_line};
use crate::widgets::hollow;

const HEIGHT: f32 = 44.0;
/// The head over the rows: one row's height; the search Well 32 high, 7 in from the panel's
/// sides and 6 from its top, radius 10; its icon centred 18 in, the typing 32 in.
const HEAD: f32 = 34.0;
const SEARCH_HIGH: f32 = 32.0;
const SEARCH_IN: Vec2 = vec2(7.0, 6.0);
const SEARCH_RADIUS: f32 = 10.0;

/// `ui.add(Combobox::new(&mut font).option(Font::Manrope, "Manrope").label("Font"))`; its
/// response is `changed()` on the frame a new value is chosen.
pub struct Combobox<'a, T: PartialEq + Clone> {
    selected: &'a mut T,
    options: Vec<(T, String)>,
    label: String,
    width: f32,
    hint: &'a str,
    empty: &'a str,
}

impl<'a, T: PartialEq + Clone> Combobox<'a, T> {
    pub fn new(selected: &'a mut T) -> Self {
        Self {
            selected,
            options: Vec::new(),
            label: String::new(),
            width: 300.0,
            hint: "",
            empty: "Nothing found",
        }
    }
    pub fn option(mut self, value: T, label: impl Into<String>) -> Self {
        self.options.push((value, label.into()));
        self
    }
    /// Its name for screen readers and tests (and its search's).
    pub fn label(self, label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..self
        }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: width.max(HEIGHT),
            ..self
        }
    }
    /// The words in the empty search (none by default).
    pub fn hint(self, hint: &'a str) -> Self {
        Self { hint, ..self }
    }
    /// The line when nothing matches ("Nothing found" by default).
    pub fn empty(self, empty: &'a str) -> Self {
        Self { empty, ..self }
    }

    fn chosen(&self) -> Option<usize> {
        self.options.iter().position(|(v, _)| v == &*self.selected)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let mut response = ui.interact(rect, id, Sense::click());
        let menu_id = id.with("photophore-combobox-menu");
        let query_key = id.with("photophore-combobox-query");
        let was_open = is_open(&ctx, menu_id);
        let chosen = self.chosen();
        let by_pointer = ctx.input(|i| i.pointer.any_click());
        let by_keys = response.has_focus()
            && ctx.input(|i| {
                i.key_pressed(Key::Enter)
                    || i.key_pressed(Key::Space)
                    || i.key_pressed(Key::ArrowDown)
            });
        let mut query: String = ctx.data(|d| d.get_temp(query_key)).unwrap_or_default();
        let mut opening = false;
        if was_open && response.clicked() && by_pointer {
            close(&ctx, menu_id);
        } else if !was_open && (response.clicked() || by_keys) {
            open_menu(&ctx, menu_id, id, if by_pointer { None } else { chosen });
            query.clear();
            opening = true;
        }
        let open = is_open(&ctx, menu_id);
        // The search: typing, Backspace, and an Escape that clears before it closes.
        let mut changed_query = false;
        if open && !opening {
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
            let typed: String = typed.chars().filter(|c| !c.is_control()).collect();
            if !typed.is_empty() {
                query.push_str(&typed);
                changed_query = true;
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace))
                && query.pop().is_some()
            {
                changed_query = true;
            }
            if !query.is_empty() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                query.clear();
                changed_query = true;
            }
        }
        paint_field(
            ui,
            &look,
            rect,
            open,
            response.has_focus(),
            chosen.map(|i| self.options[i].1.as_str()),
        );
        // The rows that match, best first.
        let mut found: Vec<(usize, u8)> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, (_, l))| rank(l, &query).map(|r| (i, r)))
            .collect();
        found.sort_by_key(|&(i, r)| (r, i));
        if changed_query {
            set_active(&ctx, menu_id, (!found.is_empty()).then_some(0));
        }
        let mut menu = Menu::new();
        for &(i, _) in &found {
            menu = menu.item(
                MenuItem::new(self.options[i].1.clone())
                    .id(i.to_string())
                    .checked(chosen == Some(i)),
            );
        }
        // The head: the search Well, and the line when nothing is found.
        let nothing = found.is_empty();
        let (hint, empty, heard) = (self.hint, self.empty, self.label.clone());
        let shown_query = query.clone();
        let search_id = id.with("photophore-combobox-search");
        let head = Head {
            height: if nothing { 2.0 * HEAD } else { HEAD },
            draw: Box::new(move |ui: &mut Ui, area: Rect| {
                let fill = t.well;
                let search = Rect::from_min_size(
                    area.min + SEARCH_IN,
                    vec2(area.width() - 2.0 * SEARCH_IN.x, SEARCH_HIGH),
                );
                hollow(ui, &look, search, SEARCH_RADIUS, fill);
                let from = |x: f32| {
                    if rtl {
                        search.right() - x
                    } else {
                        search.left() + x
                    }
                };
                let cy = search.center().y;
                Icon::new("search").paint_on(
                    ui.painter(),
                    Rect::from_center_size(pos2(from(18.0), cy), Vec2::splat(15.0)),
                    t.muted,
                    false,
                );
                let font = FontId::new(13.0, FontFamily::Name("photophore-620".into()));
                let (words, ink) = if shown_query.is_empty() {
                    // (By day `muted` on the Well reads under 4.5:1; a touch deeper.)
                    (hint, mix(t.muted, t.text, 0.15 * (1.0 - look.night)))
                } else {
                    (shown_query.as_str(), t.text)
                };
                let line = set_line(ui.ctx(), words, &font, ink, None);
                let x = if rtl {
                    from(32.0) - line.width
                } else {
                    from(32.0)
                };
                let top = cy - line.height / 2.0;
                if !words.is_empty() {
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        ui.painter().galley(pos2(x + dx, top), galley.clone(), ink);
                    }
                    crate::record::line(
                        ui.ctx(),
                        pos2(x, top),
                        &line,
                        ink,
                        Some(fill),
                        13.0,
                        true,
                        line.width,
                    );
                }
                let caret = if shown_query.is_empty() {
                    from(32.0)
                } else if rtl {
                    x - 1.5
                } else {
                    x + line.width + 1.5
                };
                ui.painter().line_segment(
                    [pos2(caret, cy - 8.0), pos2(caret, cy + 8.0)],
                    Stroke::new(
                        1.5,
                        mix(t.accent, mix(t.accent, Color32::WHITE, 0.28), look.night),
                    ),
                );
                ui.interact(search, search_id, Sense::hover())
                    .widget_info(|| {
                        let mut info =
                            WidgetInfo::labeled(egui::Role::SearchInput, true, heard.clone());
                        info.current_text_value = Some(shown_query.clone());
                        info
                    });
                if nothing {
                    let ink = mix(t.muted, t.text, 0.15 * (1.0 - look.night));
                    let font = FontId::new(13.0, FontFamily::Name("photophore-400".into()));
                    let line = set_line(ui.ctx(), empty, &font, ink, None);
                    let cy = area.bottom() - HEAD / 2.0;
                    let x = if rtl {
                        area.right() - 17.0 - line.width
                    } else {
                        area.left() + 17.0
                    };
                    let top = cy - line.height / 2.0;
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        ui.painter().galley(pos2(x + dx, top), galley.clone(), ink);
                    }
                    crate::record::line(
                        ui.ctx(),
                        pos2(x, top),
                        &line,
                        ink,
                        Some(t.surface),
                        13.0,
                        false,
                        line.width,
                    );
                    let name = empty.to_owned();
                    ui.interact(
                        Rect::from_min_size(
                            pos2(area.left(), top),
                            vec2(area.width(), line.height),
                        ),
                        search_id.with("empty"),
                        Sense::hover(),
                    )
                    .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, name.clone()));
                }
            }),
        };
        let picked = show_menu_headed(
            &ctx,
            menu_id,
            rect,
            Side::Below,
            8.0,
            &menu,
            Some(rect.width()),
            Some(head),
        )
        .and_then(|p| p.parse::<usize>().ok())
        .and_then(|i| self.options.get(i).map(|(v, _)| v.clone()));
        if let Some(value) = picked
            && value != *self.selected
        {
            *self.selected = value;
            response.mark_changed();
        }
        if is_open(&ctx, menu_id) {
            ctx.data_mut(|d| d.insert_temp(query_key, query));
        } else {
            ctx.data_mut(|d| d.remove::<String>(query_key));
        }
        let (label, value) = (
            self.label.clone(),
            self.chosen()
                .map(|i| self.options[i].1.clone())
                .unwrap_or_default(),
        );
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::ComboBox, true, label.clone());
            info.current_text_value = Some(value.clone());
            info
        });
        let expanded = is_open(&ctx, menu_id);
        ctx.accesskit_node_builder(id, |n| n.set_expanded(expanded));
        response
    }
}

impl<T: PartialEq + Clone> Widget for Combobox<'_, T> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        install_fonts(ui.ctx());
        let (id, rect) = crate::widgets::place(ui, vec2(self.width, HEIGHT));
        self.draw(ui, id, rect)
    }
}

impl<T: PartialEq + Clone> Piece for Combobox<'_, T> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.width.min(max.x.max(0.0)), HEIGHT)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
