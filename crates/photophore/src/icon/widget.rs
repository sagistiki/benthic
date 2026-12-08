//! The `Icon` widget: an icon's mask as an egui texture, tinted when drawn.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{
    Color32, ColorImage, Context, Id, Rect, Response, Sense, TextureHandle, TextureOptions, Ui,
    Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::raster::rasterise;
use super::{MIRRORED, Variant, get, parts};

/// Most icon textures kept from one frame to the next; the least recently drawn go first.
/// A frame that draws more keeps them all until its next frame.
const MOST: usize = 512;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    name: &'static str,
    solid: bool,
    variant: Variant,
    side: u32,
    /// A moment of a morph: the icon it bends into, that one's variant, the moment in 64ths,
    /// and whether it is turned over for Hebrew (`""`, `Plain`, 0 and false for an icon).
    to: &'static str,
    to_variant: Variant,
    step: i32,
    rtl: bool,
}

/// The texture of `key`, made with `mask` the first time (the least recently drawn are let go).
fn texture(
    ctx: &Context,
    key: Key,
    label: String,
    mask: impl FnOnce() -> Vec<u8>,
) -> Option<TextureHandle> {
    let shared = textures(ctx);
    let Ok(mut t) = shared.lock() else {
        return None;
    };
    t.tick += 1;
    let tick = t.tick;
    let pass = ctx.cumulative_pass_nr();
    if let Some((handle, used, drawn)) = t.kept.get_mut(&key) {
        *used = tick;
        *drawn = pass;
        return Some(handle.clone());
    }
    let side = key.side as usize;
    let pixels = mask().into_iter().map(Color32::from_white_alpha).collect();
    let image = ColorImage::new([side, side], pixels);
    let handle = ctx.load_texture(label, image, TextureOptions::LINEAR);
    t.kept.insert(key, (handle.clone(), tick, pass));
    if t.kept.len() > MOST {
        // Only what an earlier frame drew may go: a texture drawn in this frame must live
        // until the frame is painted, however many icons the frame draws.
        let mut by_age: Vec<(Key, u64)> = t
            .kept
            .iter()
            .filter(|(_, (_, _, drawn))| *drawn < pass)
            .map(|(k, (_, used, _))| (*k, *used))
            .collect();
        by_age.sort_by_key(|(_, used)| *used);
        let over = t.kept.len() - MOST;
        for (old, _) in by_age.into_iter().take(over) {
            t.kept.remove(&old);
        }
    }
    Some(handle)
}

/// The side of the texture of an icon drawn in `rect`, and the box it is drawn in.
fn sized(painter: &egui::Painter, rect: Rect) -> Option<(u32, Rect)> {
    let side_pt = rect.width().min(rect.height());
    if !side_pt.is_finite()
        || side_pt <= 0.0
        || !rect.center().x.is_finite()
        || !rect.center().y.is_finite()
    {
        return None;
    }
    let side_pt = side_pt.min(512.0);
    let side = (side_pt * painter.ctx().pixels_per_point())
        .round()
        .clamp(1.0, 512.0) as u32;
    Some((
        side,
        Rect::from_center_size(rect.center(), Vec2::splat(side_pt)),
    ))
}

#[derive(Default)]
struct Textures {
    /// Each texture, when it was last drawn (in draws), and in which frame.
    kept: HashMap<Key, (TextureHandle, u64, u64)>,
    tick: u64,
}

type Shared = Arc<Mutex<Textures>>;

fn textures(ctx: &Context) -> Shared {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Shared>(Id::unique("photophore-icon-textures"))
            .clone()
    })
}

/// How many icon textures are kept now.
pub fn textures_kept(ctx: &Context) -> usize {
    textures(ctx).lock().map_or(0, |t| t.kept.len())
}

/// An icon from the set, as a fine line (the default) or solid.
#[derive(Clone, Copy)]
pub struct Icon<'a> {
    name: &'a str,
    size: f32,
    solid: bool,
    variant: Variant,
    colour: Option<Color32>,
}

impl<'a> Icon<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            size: 20.0,
            solid: false,
            variant: Variant::Plain,
            colour: None,
        }
    }
    /// The side of its box, in points.
    pub fn size(self, points: f32) -> Self {
        Self {
            size: points,
            ..self
        }
    }
    pub fn solid(self, solid: bool) -> Self {
        Self { solid, ..self }
    }
    pub fn variant(self, variant: Variant) -> Self {
        Self { variant, ..self }
    }
    /// Its colour; the theme's text colour unless told otherwise.
    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }

    /// The size it is drawn at: nothing below 0 or past 512 points, nothing that is not a number.
    fn points(&self) -> f32 {
        if self.size.is_finite() {
            self.size.clamp(0.0, 512.0)
        } else {
            0.0
        }
    }

    /// Paints the icon centred in `rect`, as big as the smaller side, without allocating.
    pub fn paint(&self, ui: &Ui, rect: Rect, colour: Color32) {
        self.paint_on(ui.painter(), rect, colour, crate::look(ui).rtl);
    }

    /// The same with a painter of the caller's own (clipped, on another layer). `rtl` turns
    /// over the icons that point a way.
    pub fn paint_on(&self, painter: &egui::Painter, rect: Rect, colour: Color32, rtl: bool) {
        let Some(def) = get(self.name) else {
            return;
        };
        let Some((side, at)) = sized(painter, rect) else {
            return;
        };
        let key = Key {
            name: def.name,
            solid: self.solid,
            variant: self.variant,
            side,
            to: "",
            to_variant: Variant::Plain,
            step: 0,
            rtl: false,
        };
        let label = format!(
            "photophore-icon-{}-{}-{:?}-{side}",
            def.name, self.solid, self.variant
        );
        let solid = self.solid;
        let variant = self.variant;
        let Some(texture) = texture(painter.ctx(), key, label, || {
            rasterise(&parts(def, variant), solid, side)
        }) else {
            return;
        };
        let turned = rtl && MIRRORED.contains(&def.name);
        let uv = if turned {
            Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0))
        } else {
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
        };
        painter.image(texture.id(), at, uv, colour);
    }
}

impl Widget for Icon<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.points();
        let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        if ui.is_rect_visible(rect) && size > 0.0 {
            let colour = self.colour.unwrap_or_else(|| crate::look(ui).tokens.text);
            self.paint(ui, rect, colour);
        }
        let name = if get(self.name).is_some() {
            self.name.to_owned()
        } else {
            format!("missing icon: {}", self.name)
        };
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, name.clone()));
        response
    }
}

impl crate::layout::Piece for Icon<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        Vec2::splat(self.points())
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        let colour = self.colour.unwrap_or_else(|| crate::look(ui).tokens.text);
        self.paint(ui, rect, colour);
    }
}

/// How finely a morph's moments are drawn: 64 a change.
const STEPS: f32 = 64.0;

/// One icon bending into another (Morph, row 63) at the moment `t`: 0 is `from`, 1 is `to`
/// (and a little past either, as a spring overshoots). `IconButton::morph` moves it for a
/// button with two states.
#[derive(Clone, Copy)]
pub struct MorphIcon<'a> {
    from: &'a str,
    to: &'a str,
    t: f32,
    variants: (Variant, Variant),
    size: f32,
    solid: bool,
    colour: Option<Color32>,
}

impl<'a> MorphIcon<'a> {
    pub fn new(from: &'a str, to: &'a str, t: f32) -> Self {
        Self {
            from,
            to,
            t,
            variants: (Variant::Plain, Variant::Plain),
            size: 20.0,
            solid: false,
            colour: None,
        }
    }
    /// The variant of each end (an eye to an eye switched off).
    pub fn variants(self, from: Variant, to: Variant) -> Self {
        Self {
            variants: (from, to),
            ..self
        }
    }
    pub fn size(self, points: f32) -> Self {
        Self {
            size: points,
            ..self
        }
    }
    pub fn solid(self, solid: bool) -> Self {
        Self { solid, ..self }
    }
    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }
    /// The moment drawn, in 64ths of the change (0 the first icon, 64 the second).
    fn step(&self) -> i32 {
        if self.t.is_finite() {
            (self.t.clamp(-0.25, 1.25) * STEPS).round() as i32
        } else {
            0
        }
    }
    pub fn paint(&self, ui: &Ui, rect: Rect, colour: Color32) {
        self.paint_on(ui.painter(), rect, colour, crate::look(ui).rtl);
    }
    pub fn paint_on(&self, painter: &egui::Painter, rect: Rect, colour: Color32, rtl: bool) {
        let step = self.step();
        // At its ends it is the icon itself.
        if step == 0 || step == STEPS as i32 {
            let (name, variant) = if step == 0 {
                (self.from, self.variants.0)
            } else {
                (self.to, self.variants.1)
            };
            Icon::new(name)
                .variant(variant)
                .solid(self.solid)
                .paint_on(painter, rect, colour, rtl);
            return;
        }
        let (Some(a), Some(b)) = (get(self.from), get(self.to)) else {
            return;
        };
        let Some((side, at)) = sized(painter, rect) else {
            return;
        };
        let rtl = rtl && (MIRRORED.contains(&a.name) || MIRRORED.contains(&b.name));
        let key = Key {
            name: a.name,
            solid: self.solid,
            variant: self.variants.0,
            side,
            to: b.name,
            to_variant: self.variants.1,
            step,
            rtl,
        };
        let label = format!(
            "photophore-morph-{}-{}-{step}-{}-{side}",
            a.name, b.name, self.solid
        );
        let (from, to, solid) = (
            (a.name, self.variants.0),
            (b.name, self.variants.1),
            self.solid,
        );
        let Some(texture) = texture(painter.ctx(), key, label, || {
            super::morph_mask(from, to, step as f32 / STEPS, solid, rtl, side)
                .unwrap_or_else(|| vec![0; (side * side) as usize])
        }) else {
            return;
        };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(texture.id(), at, uv, colour);
    }
}

impl Widget for MorphIcon<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = if self.size.is_finite() {
            self.size.clamp(0.0, 512.0)
        } else {
            0.0
        };
        let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        if ui.is_rect_visible(rect) && size > 0.0 {
            let colour = self.colour.unwrap_or_else(|| crate::look(ui).tokens.text);
            self.paint(ui, rect, colour);
        }
        let name = if self.t < 0.5 { self.from } else { self.to }.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, name.clone()));
        response
    }
}
