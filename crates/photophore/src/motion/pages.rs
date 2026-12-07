//! Moving between pages (Shared axis, row 59), between tabs (Slide, row 60), and swiping back
//! and forward with two fingers (Follow, row 61). While a move runs the old page is drawn as it
//! was but takes nothing (in Shared axis and Slide, in a layer of its own just over the page's),
//! and the new one in its place, each shifted and faded; then only the new one. Forward runs
//! along the reading direction (from the right in English, from the left in Hebrew); back the
//! other way.

use std::hash::Hash;

use egui::{
    Align2, AreaState, Color32, LayerId, MouseWheelSource, Rect, Response, Sense, Ui, UiBuilder,
    Vec2, vec2,
};

use super::{Spring, as_set, spring_from};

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

/// How far a Shared axis move shifts each page, and how far back the page under a swipe waits.
const SHIFT: f32 = 30.0;
/// How dark the page under a swipe waits (black over it).
const VEIL: f32 = 0.35;
/// A throw this fast (points a second) the way of a swipe finishes it before half.
const THROW: f32 = 800.0;
/// A swipe starts on a scroll at least this much more across than up or down.
const ACROSS: f32 = 1.5;
/// How many pages a history keeps each way.
const HISTORY: usize = 16;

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
    /// A move a swipe let go of: drawn as Follow, on its own spring (it keeps the throw).
    follow: Option<Spring>,
    /// With a history: the pages behind (the last is the one before) and ahead.
    back: Vec<K>,
    ahead: Vec<K>,
    /// Fingers pulling a page, or a page springing back after them.
    swipe: Option<Swipe<K>>,
    /// What this container makes of the scroll under way.
    gesture: Gesture,
    /// A swipe was let go: the momentum that follows is its own.
    after_swipe: bool,
    /// How tall the pages were last frame (the taller one while two are drawn).
    tall: f32,
    /// A scroll not yet decided: the fingers' way so far, and what nothing under them used.
    pending: Vec2,
    pending_x: f32,
}

/// How far the fingers go (points) before a scroll is decided to be a swipe or not.
const DECIDE: f32 = 4.0;

#[derive(Clone)]
struct Swipe<K> {
    /// The page pulled in: the one before (back) or after it.
    peek: K,
    back: bool,
    /// How far along (0 to 1 of the width) and how fast (widths a second).
    at: Spring,
    /// The fingers are down.
    held: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Gesture {
    /// No scroll under way, or none decided yet.
    #[default]
    Idle,
    /// This scroll is a swipe of these pages (and its momentum is theirs too).
    Ours,
    /// This scroll is something else's (up and down, an inner area's, a wheel's).
    NotOurs,
}

fn push_kept<K>(list: &mut Vec<K>, page: K) {
    list.push(page);
    if list.len() > HISTORY {
        list.remove(0);
    }
}

/// The page shown: only read, or the app's own (with a history, a swipe sets it).
enum Current<'a, K> {
    Shown(&'a K),
    Kept(&'a mut K),
}

/// `Pages::new(&page).order(|p| p.depth()).show(ui, |ui, page| { .. })`.
pub struct Pages<'a, K> {
    current: Current<'a, K>,
    look: PagesLook,
    order: Option<Order<'a, K>>,
    going: Option<Going>,
    salt: Option<u64>,
    backing: Option<Color32>,
}

/// One page to draw this frame.
struct Drawn<'k, K> {
    page: &'k K,
    dx: f32,
    alpha: f32,
    /// Drawn as it is but taking nothing (a page leaving, or under a swipe).
    inert: bool,
    /// In a layer of its own over the page's (the old page of a Shared axis or Slide move).
    over: bool,
    /// A sheet behind it, so it covers the page under it (the top page of a swipe).
    sheet: bool,
}

impl<'a, K: Clone + PartialEq + Hash + Send + Sync + 'static> Pages<'a, K> {
    pub fn new(current: &'a K) -> Self {
        Self {
            current: Current::Shown(current),
            look: PagesLook::SharedAxis,
            order: None,
            going: None,
            salt: None,
            backing: None,
        }
    }
    /// The same, keeping a short history: going to the page before is a move back (and to
    /// the one after it again, forward), and two fingers on the trackpad pull the page back
    /// (or the one after it in), setting `current` when they let go past half.
    pub fn with_history(current: &'a mut K) -> Self {
        Self {
            current: Current::Kept(current),
            look: PagesLook::SharedAxis,
            order: None,
            going: None,
            salt: None,
            backing: None,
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
    /// The colour behind a page pulled by a swipe, which covers the page under it: the
    /// theme's background unless set (pages on a surface give the surface's colour).
    pub fn backing(self, colour: Color32) -> Self {
        Self {
            backing: Some(colour),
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

    pub fn show(mut self, ui: &mut Ui, mut add: impl FnMut(&mut Ui, &K)) -> Response {
        let id = match self.salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => {
                let id = ui.next_auto_id().with("photophore-pages");
                ui.skip_ahead_auto_ids(1);
                id
            }
        };
        let ctx = ui.ctx().clone();
        let history = matches!(self.current, Current::Kept(_));
        let mut now: K = match &self.current {
            Current::Shown(k) => (*k).clone(),
            Current::Kept(k) => (**k).clone(),
        };
        let mut kept: Kept<K> = ctx.data(|d| d.get_temp(id)).unwrap_or(Kept {
            to: now.clone(),
            from: None,
            forward: true,
            move_nr: 0,
            q: 1.0,
            follow: None,
            back: Vec::new(),
            ahead: Vec::new(),
            swipe: None,
            gesture: Gesture::Idle,
            after_swipe: false,
            tall: 0.0,
            pending: Vec2::ZERO,
            pending_x: 0.0,
        });
        let look = crate::look(ui);
        let reduced = crate::theme(&ctx).reduced_motion;
        // The reading end of the page: + in English, - in Hebrew.
        let end = if look.rtl { -1.0 } else { 1.0 };
        let width = ui.available_rect_before_wrap().width().max(1.0);
        let dt = ctx.input(|i| i.stable_dt).clamp(1e-3, 0.05);

        // ---- The fingers ----
        let (scrolling, source, before) =
            ctx.input(|i| (i.is_scrolling(), i.scroll_source(), i.smooth_scroll_delta));
        // Only fingers the system names as such: elsewhere a wheel is "Unknown" too.
        let fingers = scrolling && source == Some(MouseWheelSource::Trackpad);
        if kept.gesture == Gesture::Ours && !fingers {
            // The fingers lifted from a swipe (finished, or dropped by a page change): what
            // momentum follows is the swipe's.
            kept.after_swipe = true;
        }
        if !scrolling {
            kept.gesture = Gesture::Idle;
            kept.pending = Vec2::ZERO;
            kept.pending_x = 0.0;
        }
        let momentum = scrolling && source == Some(MouseWheelSource::Momentum);
        if fingers {
            kept.after_swipe = false;
        }
        if history && (kept.gesture == Gesture::Ours || (kept.after_swipe && momentum)) {
            // A swipe (or its momentum) takes the whole scroll before the page sees it.
            ctx.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
        }
        let mut let_go = None;
        if let Some(s) = kept.swipe.as_mut().filter(|s| s.held) {
            if fingers {
                let along = before.x * end * if s.back { 1.0 } else { -1.0 } / width;
                s.at.x = (s.at.x + along).clamp(0.0, 1.0);
                s.at.v = 0.5 * s.at.v + 0.5 * along / dt;
            } else {
                s.held = false;
                kept.after_swipe = true;
                let_go = Some(s.at.x > 0.5 || s.at.v * width > THROW);
            }
        }
        if let_go == Some(true)
            && let Some(s) = kept.swipe.take()
        {
            // Past half (or thrown): the page pulled in is the page now, and the move goes on
            // from where the fingers left it.
            if let Current::Kept(k) = &mut self.current {
                **k = s.peek.clone();
            }
            if s.back {
                kept.back.pop();
                push_kept(&mut kept.ahead, now.clone());
            } else {
                kept.ahead.pop();
                push_kept(&mut kept.back, now.clone());
            }
            kept.from = Some(now.clone());
            kept.to = s.peek.clone();
            kept.forward = !s.back;
            kept.move_nr += 1;
            kept.q = s.at.x;
            kept.follow = Some(s.at);
            now = s.peek;
        }

        // ---- The app changing the page ----
        if kept.to != now {
            kept.swipe = None;
            kept.follow = None;
            // With a history: back to the page before, on to the one after it, or a new page.
            let mut by_history = None;
            if history {
                if kept.back.last() == Some(&now) {
                    kept.back.pop();
                    push_kept(&mut kept.ahead, kept.to.clone());
                    by_history = Some(Going::Back);
                } else if kept.ahead.last() == Some(&now) {
                    kept.ahead.pop();
                    push_kept(&mut kept.back, kept.to.clone());
                    by_history = Some(Going::Forward);
                } else {
                    push_kept(&mut kept.back, kept.to.clone());
                    kept.ahead.clear();
                }
            }
            let forward = match (self.going, &self.order, by_history) {
                (Some(g), _, _) => g == Going::Forward,
                (None, Some(order), _) => order(&now) >= order(&kept.to),
                (None, None, Some(g)) => g == Going::Forward,
                (None, None, None) => true,
            };
            let start = if kept.from.as_ref() == Some(&now) {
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
            kept.to = now.clone();
            kept.forward = forward;
            kept.move_nr += 1;
            kept.q = start;
        }

        // ---- Where things are ----
        let travel = as_set(ui, look.character.travel());
        let q = match (&mut kept.follow, kept.from.is_some()) {
            (_, false) => 1.0,
            (Some(spring), true) => {
                if !spring.step(1.0, dt, travel) {
                    ctx.request_repaint();
                }
                spring.x
            }
            (None, true) => spring_from(
                ui,
                id.with(("photophore-pages-move", kept.move_nr)),
                kept.q,
                1.0,
                look.character.travel(),
            ),
        };
        kept.q = q;
        if (q - 1.0).abs() < 1e-3 {
            kept.from = None;
            kept.follow = None;
        }
        if let Some(s) = kept.swipe.as_mut().filter(|s| !s.held) {
            // Let go before half: back where it was.
            if s.at.step(0.0, dt, travel) {
                kept.swipe = None;
            } else {
                ctx.request_repaint();
            }
        }

        // ---- What is drawn ----
        let (pages, veil): (Vec<Drawn<K>>, f32) = if let Some(s) = &kept.swipe {
            let pages = if s.back {
                follow(&now, false, &s.peek, true, s.at.x, reduced, end, width)
            } else {
                follow(
                    &s.peek,
                    true,
                    &now,
                    false,
                    1.0 - s.at.x,
                    reduced,
                    end,
                    width,
                )
            };
            let veil = 1.0 - if s.back { s.at.x } else { 1.0 - s.at.x };
            (pages.into(), veil)
        } else if let (Some(from), Some(_)) = (&kept.from, &kept.follow) {
            let pages = if kept.forward {
                follow(&now, false, from, true, 1.0 - q, reduced, end, width)
            } else {
                follow(from, true, &now, false, q, reduced, end, width)
            };
            let veil = 1.0 - if kept.forward { 1.0 - q } else { q };
            (pages.into(), veil)
        } else if let Some(from) = &kept.from {
            // Along the way: + is where a forward page comes from.
            let way = if kept.forward { 1.0 } else { -1.0 } * end;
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
            (
                vec![
                    Drawn {
                        page: &now,
                        dx: new_dx,
                        alpha: new_alpha,
                        inert: false,
                        over: false,
                        sheet: false,
                    },
                    Drawn {
                        page: from,
                        dx: old_dx,
                        alpha: old_alpha,
                        inert: true,
                        over: true,
                        sheet: false,
                    },
                ],
                0.0,
            )
        } else {
            (
                vec![Drawn {
                    page: &now,
                    dx: 0.0,
                    alpha: 1.0,
                    inert: false,
                    over: false,
                    sheet: false,
                }],
                0.0,
            )
        };
        let veil = if reduced { 0.0 } else { veil.clamp(0.0, 1.0) };
        let backing = self.backing.unwrap_or(look.tokens.bg);

        // One container for the pages, so the page's content sits inside what this returns.
        let tall_before = kept.tall;
        // With a history the pages are a scrolling parent, so an inner scroll area at its edge
        // lets the rest of a scroll through (egui chains only to a scroll area's ancestors).
        let mut scope = UiBuilder::new().id_salt(id);
        if history {
            let mut info = egui::UiStackInfo::new(egui::UiKind::ScrollArea);
            info.tags.insert(PAGES, None);
            scope = scope.ui_stack_info(info);
        }
        let inner = ui.scope_builder(scope, |ui| {
            let area = ui.available_rect_before_wrap();
            // The pages' own rect: the room below them is not theirs.
            let mut tall_now: f32 = 0.0;
            let own = |tall: f32| Rect::from_min_size(area.min, vec2(area.width(), tall));
            let clip = ui.clip_rect().intersect(Rect::from_x_y_ranges(
                area.x_range(),
                area.top()..=ui.clip_rect().bottom(),
            ));
            let mut used = Rect::from_min_size(area.min, Vec2::ZERO);
            for (i, d) in pages.iter().enumerate() {
                let alpha = d.alpha.clamp(0.0, 1.0);
                if d.inert && alpha <= 0.0 {
                    continue;
                }
                let mut builder = UiBuilder::new()
                    .id_salt(page_salt(d.page))
                    .max_rect(area.translate(vec2(d.dx, 0.0)))
                    .layout(*ui.layout());
                if d.over {
                    // A layer just over the page's, that clicks go through.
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
                    builder = builder.layer_id(layer);
                }
                if d.inert {
                    builder = builder.ui_stack_info(inert(ui.opacity() * alpha));
                }
                if d.sheet {
                    ui.painter().with_clip_rect(clip).rect_filled(
                        own(tall_before.max(tall_now))
                            .translate(vec2(d.dx, 0.0))
                            .intersect(clip),
                        0.0,
                        backing,
                    );
                }
                let mut page = ui.new_child(builder);
                page.set_clip_rect(clip);
                if d.inert {
                    // Inert: no clicks (nor blocking the live page's), no keyboard focus, no
                    // keys or scrolls, hidden from screen readers; it keeps its look (the kit's
                    // controls read the tag and do not grey themselves, and the opacity is
                    // set back).
                    let opacity = page.opacity() * alpha;
                    page.disable();
                    page.set_opacity(opacity);
                    ctx.accesskit_node_builder(page.unique_id(), |node| node.set_hidden());
                    let (events, keys, scroll, pointer, modifiers) = ctx.input_mut(|i| {
                        (
                            std::mem::take(&mut i.events),
                            std::mem::take(&mut i.keys_down),
                            std::mem::take(&mut i.smooth_scroll_delta),
                            std::mem::take(&mut i.pointer),
                            std::mem::take(&mut i.modifiers),
                        )
                    });
                    add(&mut page, d.page);
                    tall_now = tall_now.max(page.min_rect().height());
                    ctx.input_mut(|i| {
                        i.events = events;
                        i.keys_down = keys;
                        i.smooth_scroll_delta = scroll;
                        i.pointer = pointer;
                        i.modifiers = modifiers;
                    });
                } else {
                    page.multiply_opacity(alpha);
                    add(&mut page, d.page);
                    tall_now = tall_now.max(page.min_rect().height());
                    // What the live page takes, where it rests (not the whole width: a page
                    // in a row leaves the rest of the row).
                    let rect = page.min_rect().translate(vec2(-d.dx, 0.0));
                    if rect.is_positive() {
                        used = rect;
                    }
                }
                // The page under a swipe waits dimmed.
                if i == 0 && veil > 0.0 && pages.len() == 2 {
                    ui.painter().with_clip_rect(clip).rect_filled(
                        own(tall_before.max(tall_now)),
                        0.0,
                        Color32::BLACK.gamma_multiply(VEIL * veil),
                    );
                }
            }
            ui.allocate_rect(used, Sense::hover());
            (ui.rect_contains_pointer(own(tall_now)), tall_now)
        });
        let (pointer_over, tall_now) = inner.inner;
        kept.tall = tall_now;

        // ---- A swipe starting ----
        let after = ctx.input(|i| i.smooth_scroll_delta);
        let quiet = kept.swipe.is_none() && kept.from.is_none();
        if history && kept.gesture == Gesture::Idle && scrolling && before != Vec2::ZERO {
            if !fingers || (before.x != 0.0 && after.x == 0.0) {
                // A wheel or momentum, or something under the fingers used the scroll.
                kept.gesture = Gesture::NotOurs;
            } else if !quiet {
                // A move still runs: the swipe waits for it (what was gathered is forgotten).
                kept.pending = Vec2::ZERO;
                kept.pending_x = 0.0;
            } else {
                kept.pending += before;
                kept.pending_x += after.x;
            }
        }
        if history && kept.gesture == Gesture::Idle && quiet && kept.pending.length() >= DECIDE {
            // Decided on the fingers' way so far, not on a first shaky event.
            let (way, x) = (kept.pending, kept.pending_x);
            kept.pending = Vec2::ZERO;
            kept.pending_x = 0.0;
            let mostly_across = way.x.abs() >= ACROSS * way.y.abs();
            // Toward the reading end is back, the other way forward (if there is a page).
            let back = x * end > 0.0;
            let peek = if back {
                kept.back.last()
            } else {
                kept.ahead.last()
            };
            match peek {
                Some(peek) if mostly_across && x != 0.0 && pointer_over => {
                    let along = x.abs() / width;
                    kept.swipe = Some(Swipe {
                        peek: peek.clone(),
                        back,
                        at: Spring {
                            x: along.min(1.0),
                            v: along / dt,
                        },
                        held: true,
                    });
                    kept.gesture = Gesture::Ours;
                    ctx.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
                    ctx.request_repaint();
                }
                _ => kept.gesture = Gesture::NotOurs,
            }
        }
        ctx.data_mut(|d| d.insert_temp(id, kept));
        inner.response
    }
}

/// Follow (row 61): the top page `p` of the way off toward the reading end (0 covering, 1
/// gone), the page under it 30 back and coming forward as it shows; with reduced motion only
/// a cross-fade. The page under first: it is drawn first, under the other.
#[allow(clippy::too_many_arguments)]
fn follow<'k, K>(
    top: &'k K,
    top_inert: bool,
    under: &'k K,
    under_inert: bool,
    p: f32,
    reduced: bool,
    end: f32,
    width: f32,
) -> [Drawn<'k, K>; 2] {
    let p = p.max(0.0);
    let shown = p.min(1.0);
    let (under_dx, under_alpha, top_dx, top_alpha) = if reduced {
        (0.0, shown, 0.0, 1.0 - shown)
    } else {
        (-end * SHIFT * (1.0 - shown), 1.0, end * width * p, 1.0)
    };
    [
        Drawn {
            page: under,
            dx: under_dx,
            alpha: under_alpha,
            inert: under_inert,
            over: false,
            sheet: false,
        },
        Drawn {
            page: top,
            dx: top_dx,
            alpha: top_alpha,
            inert: top_inert,
            over: false,
            sheet: !reduced,
        },
    ]
}

/// The tag of pages with a history, which call themselves a scroll area (for egui's chaining)
/// but scroll nothing.
pub(crate) const PAGES: &str = "photophore-pages";

/// The tag of an inert page: disabled only so that it takes nothing, not to look disabled.
pub(crate) const INERT: &str = "photophore-inert";

fn inert(opacity: f32) -> egui::UiStackInfo {
    let mut info = egui::UiStackInfo::default();
    info.tags.insert(INERT, Some(std::sync::Arc::new(opacity)));
    info
}

/// In an inert page: drawn as it was, taking nothing.
pub(crate) fn is_inert(ui: &Ui) -> bool {
    ui.stack().iter().any(|frame| frame.tags().contains(INERT))
}

/// In an inert page, and not disabled by the app inside it: egui's `disable` fades a Ui by
/// `disabled_alpha`, and the inert page's own fade is set back, so a further fade that deep
/// is the app's.
pub(crate) fn inert_but_enabled(ui: &Ui) -> bool {
    let Some(page) = ui
        .stack()
        .iter()
        .find_map(|frame| frame.tags().get_downcast::<f32>(INERT).copied())
    else {
        return false;
    };
    let fade = ui.visuals().disabled_alpha();
    if fade > 0.99 {
        // Disabled things do not fade in this app: nothing tells the app's own apart, so
        // the leaving page keeps its look throughout.
        return true;
    }
    ui.opacity() > page * fade * 1.001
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
