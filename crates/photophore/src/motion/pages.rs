//! Moving between pages (Shared axis, row 59) and between tabs (Slide, row 60): while a move
//! runs, the old page is drawn in a layer that takes no input and the new one in its place,
//! each shifted and faded; then only the new one. Forward runs along the reading direction
//! (from the right in English, from the left in Hebrew); back the other way.

use std::hash::Hash;

use egui::{Area, Rect, Response, Sense, Ui, UiBuilder, Vec2, vec2};

use super::spring_from;

/// How a page gives way to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PagesLook {
    /// Both move a short way (30) along the reading direction as they cross-fade (pages).
    #[default]
    SharedAxis,
    /// The content slides the whole width, the way the move goes (tabs).
    Slide,
}

/// Which way a move goes, when the app says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Going {
    Forward,
    Back,
}

/// A page's place, which decides the way of a move.
type Order<'a, K> = Box<dyn Fn(&K) -> i64 + 'a>;

/// How far a Shared axis move shifts each page.
const SHIFT: f32 = 30.0;

/// What a container of pages keeps between frames.
#[derive(Clone)]
struct Kept<K> {
    /// The page shown (or arriving).
    to: K,
    /// The page leaving, while a move runs.
    from: Option<K>,
    forward: bool,
    /// Which move this is: each starts its spring afresh.
    move_nr: u64,
    /// How far the last frame had come (0 to 1).
    q: f32,
    /// How tall the page was last frame (the old page's layer starts that size).
    height: f32,
}

/// `Pages::new(&page).order(|p| p.depth()).show(ui, |ui, page| { .. })`.
pub struct Pages<'a, K> {
    current: &'a K,
    look: PagesLook,
    order: Option<Order<'a, K>>,
    going: Option<Going>,
    salt: u64,
}

impl<'a, K: Clone + PartialEq + Hash + Send + Sync + 'static> Pages<'a, K> {
    pub fn new(current: &'a K) -> Self {
        Self {
            current,
            look: PagesLook::SharedAxis,
            order: None,
            going: None,
            salt: hashed(&"photophore-pages"),
        }
    }
    /// Shared axis (pages, the default) or Slide (tabs).
    pub fn look(self, look: PagesLook) -> Self {
        Self { look, ..self }
    }
    /// A page's place: a move to a greater one goes forward, to a smaller one back.
    pub fn order(self, order: impl Fn(&K) -> i64 + 'a) -> Self {
        Self {
            order: Some(Box::new(order)),
            ..self
        }
    }
    /// The way the next move goes, when the app knows it (back from a "back" button).
    pub fn going(self, going: Going) -> Self {
        Self {
            going: Some(going),
            ..self
        }
    }
    /// For two containers of pages in one place.
    pub fn id_salt(self, salt: impl Hash) -> Self {
        let salt = &salt;
        Self {
            salt: hashed(&salt),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui, mut add: impl FnMut(&mut Ui, &K)) -> Response {
        let id = ui.make_persistent_id(self.salt);
        let ctx = ui.ctx().clone();
        let mut kept: Kept<K> = ctx.data(|d| d.get_temp(id)).unwrap_or(Kept {
            to: self.current.clone(),
            from: None,
            forward: true,
            move_nr: 0,
            q: 1.0,
            height: 0.0,
        });
        if kept.to != *self.current {
            let forward = match (self.going, &self.order) {
                (Some(g), _) => g == Going::Forward,
                (None, Some(order)) => order(self.current) >= order(&kept.to),
                (None, None) => true,
            };
            // A change early in a move keeps the page that is still in sight as the old one.
            if kept.from.is_none() || kept.q >= 0.5 {
                kept.from = Some(kept.to.clone());
            }
            kept.to = self.current.clone();
            kept.forward = forward;
            kept.move_nr += 1;
            kept.q = 0.0;
        }
        let look = crate::look(ui);
        let reduced = crate::theme(&ctx).reduced_motion;
        let q = if kept.from.is_some() {
            spring_from(
                ui,
                id.with(("photophore-pages-move", kept.move_nr)),
                0.0,
                1.0,
                look.character.travel(),
            )
        } else {
            1.0
        };
        kept.q = q;
        if (q - 1.0).abs() < 1e-3 {
            kept.from = None;
        }
        let area = ui.available_rect_before_wrap();
        let width = area.width();
        // Along the way: + is where a forward page comes from.
        let way = if kept.forward { 1.0 } else { -1.0 } * if look.rtl { -1.0 } else { 1.0 };
        let (old_dx, old_alpha, new_dx, new_alpha) = if reduced {
            (0.0, 1.0 - q, 0.0, q)
        } else {
            match self.look {
                PagesLook::SharedAxis => (
                    -way * SHIFT * q,
                    1.0 - 2.0 * q,
                    way * SHIFT * (1.0 - q),
                    (q - 0.3) / 0.7,
                ),
                PagesLook::Slide => (-way * width * q, 1.0, way * width * (1.0 - q), 1.0),
            }
        };
        let clip = ui.clip_rect().intersect(Rect::from_x_y_ranges(
            area.x_range(),
            area.top()..=ui.clip_rect().bottom(),
        ));
        // The old page: in a layer of its own that takes no input.
        if let Some(from) = kept.from.clone() {
            let alpha = old_alpha.clamp(0.0, 1.0);
            if alpha > 0.0 {
                let old_id = id.with("photophore-pages-old");
                let pos = area.min + vec2(old_dx, 0.0);
                // (An area egui has not seen spends its first frame unseen, measuring itself:
                // given its size ahead, the old page is in sight from the move's first frame.)
                if egui::AreaState::load(&ctx, old_id).is_none() {
                    let layer = egui::LayerId::new(egui::Order::Middle, old_id);
                    let state = egui::AreaState {
                        pivot_pos: Some(pos),
                        pivot: egui::Align2::LEFT_TOP,
                        size: Some(vec2(width, kept.height.max(1.0))),
                        interactable: false,
                        last_became_visible_at: None,
                    };
                    ctx.memory_mut(|m| m.areas_mut().set_state(layer, state));
                }
                Area::new(old_id)
                    .order(egui::Order::Middle)
                    .interactable(false)
                    .fixed_pos(pos)
                    .show(&ctx, |ui| {
                        ui.set_clip_rect(clip);
                        ui.set_width(width);
                        ui.multiply_opacity(alpha);
                        ui.scope_builder(UiBuilder::new().id_salt(page_salt(&from)), |ui| {
                            add(ui, &from)
                        });
                    });
            }
        }
        // The new page, in its place (shifted while it arrives).
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(page_salt(self.current))
                .max_rect(area.translate(vec2(new_dx, 0.0)))
                .layout(*ui.layout()),
        );
        child.set_clip_rect(clip);
        child.multiply_opacity(new_alpha.clamp(0.0, 1.0));
        add(&mut child, self.current);
        let used = child.min_rect();
        kept.height = used.height().max(0.0);
        ctx.data_mut(|d| d.insert_temp(id, kept));
        ui.allocate_rect(
            Rect::from_min_size(area.min, Vec2::new(width, used.height().max(0.0))),
            Sense::hover(),
        )
    }
}

fn hashed<T: Hash + ?Sized>(v: &T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// Each page's own ids: two pages drawn by the same code do not clash.
fn page_salt<K: Hash>(page: &K) -> (&'static str, u64) {
    ("photophore-page", hashed(page))
}
