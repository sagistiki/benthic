//! Moving between pages (Shared axis, row 59) and between tabs (Slide, row 60): while a move
//! runs, the old page is drawn in a layer of its own just over the page's (same order, takes
//! no input) and the new one in its place, each shifted and faded; then only the new one. Forward runs along the reading direction
//! (from the right in English, from the left in Hebrew); back the other way.

use std::hash::Hash;

use egui::{Align2, AreaState, LayerId, Rect, Response, Sense, Ui, UiBuilder, Vec2, vec2};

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
    /// How far the last frame had come (0 to 1); a new move's start.
    q: f32,
}

/// `Pages::new(&page).order(|p| p.depth()).show(ui, |ui, page| { .. })`.
pub struct Pages<'a, K> {
    current: &'a K,
    look: PagesLook,
    order: Option<Order<'a, K>>,
    going: Option<Going>,
    salt: Option<u64>,
}

impl<'a, K: Clone + PartialEq + Hash + Send + Sync + 'static> Pages<'a, K> {
    pub fn new(current: &'a K) -> Self {
        Self {
            current,
            look: PagesLook::SharedAxis,
            order: None,
            going: None,
            salt: None,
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
    /// A lasting name, for pages whose place among their neighbours changes (without it,
    /// each container of pages is told apart by its place in the Ui).
    pub fn id_salt(self, salt: impl Hash) -> Self {
        let salt = &salt;
        Self {
            salt: Some(hashed(&salt)),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui, mut add: impl FnMut(&mut Ui, &K)) -> Response {
        let id = match self.salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => {
                let id = ui.next_auto_id().with("photophore-pages");
                ui.skip_ahead_auto_ids(1);
                id
            }
        };
        let ctx = ui.ctx().clone();
        let mut kept: Kept<K> = ctx.data(|d| d.get_temp(id)).unwrap_or(Kept {
            to: self.current.clone(),
            from: None,
            forward: true,
            move_nr: 0,
            q: 1.0,
        });
        if kept.to != *self.current {
            let forward = match (self.going, &self.order) {
                (Some(g), _) => g == Going::Forward,
                (None, Some(order)) => order(self.current) >= order(&kept.to),
                (None, None) => true,
            };
            let start = if kept.from.as_ref() == Some(self.current) {
                // Back to the page that was leaving: the move turns around from where it is.
                kept.from = Some(kept.to.clone());
                1.0 - kept.q
            } else if kept.from.is_some() && kept.q < 0.5 {
                // Early in a move: the page still in sight goes on leaving from where it is.
                kept.q
            } else {
                kept.from = Some(kept.to.clone());
                0.0
            };
            kept.to = self.current.clone();
            kept.forward = forward;
            kept.move_nr += 1;
            kept.q = start;
        }
        let look = crate::look(ui);
        let reduced = crate::theme(&ctx).reduced_motion;
        let q = if kept.from.is_some() {
            spring_from(
                ui,
                id.with(("photophore-pages-move", kept.move_nr)),
                kept.q,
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
        let current = self.current;
        let page_look = self.look;
        // One container for both pages, so the page's content sits inside what this returns.
        let inner = ui.scope_builder(UiBuilder::new().id_salt(id), |ui| {
            let area = ui.available_rect_before_wrap();
            let width = area.width();
            // Along the way: + is where a forward page comes from.
            let way = if kept.forward { 1.0 } else { -1.0 } * if look.rtl { -1.0 } else { 1.0 };
            let (old_dx, old_alpha, new_dx, new_alpha) = if reduced {
                (0.0, 1.0 - q, 0.0, q)
            } else {
                match page_look {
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
            // The old page: as it was (its ids, the page's layout, style and opacity), in a
            // layer just over the page's that clicks go through.
            if let Some(from) = kept.from.clone() {
                let alpha = old_alpha.clamp(0.0, 1.0);
                if alpha > 0.0 {
                    let layer = LayerId::new(ui.layer_id().order, id.with("photophore-pages-old"));
                    ctx.set_sublayer(ui.layer_id(), layer);
                    ctx.memory_mut(|m| {
                        m.areas_mut().set_state(
                            layer,
                            AreaState {
                                pivot_pos: Some(area.min),
                                pivot: Align2::LEFT_TOP,
                                size: Some(area.size()),
                                interactable: false,
                                last_became_visible_at: None,
                            },
                        )
                    });
                    let mut old = ui.new_child(
                        UiBuilder::new()
                            .layer_id(layer)
                            .id_salt(page_salt(&from))
                            .max_rect(area.translate(vec2(old_dx, 0.0)))
                            .layout(*ui.layout()),
                    );
                    old.set_clip_rect(clip);
                    old.multiply_opacity(alpha);
                    add(&mut old, &from);
                }
            }
            // The new page, in its place (shifted while it arrives).
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(page_salt(current))
                    .max_rect(area.translate(vec2(new_dx, 0.0)))
                    .layout(*ui.layout()),
            );
            child.set_clip_rect(clip);
            child.multiply_opacity(new_alpha.clamp(0.0, 1.0));
            add(&mut child, current);
            let used = child.min_rect();
            ui.allocate_rect(
                Rect::from_min_size(area.min, Vec2::new(width, used.height().max(0.0))),
                Sense::hover(),
            );
        });
        ctx.data_mut(|d| d.insert_temp(id, kept));
        inner.response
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
