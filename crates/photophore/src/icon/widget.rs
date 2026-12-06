//! The `Icon` widget: an icon's mask as an egui texture, tinted when drawn.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{
    Color32, ColorImage, Context, Id, Rect, Response, Sense, TextureHandle, TextureOptions, Ui,
    Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::raster::rasterise;
use super::{Variant, get, parts};

/// Icons turned over when the interface reads from the right: they point a way.
const MIRRORED: [&str; 6] = [
    "arrow-left",
    "arrow-right",
    "chevron-left",
    "chevron-right",
    "undo",
    "redo",
];

/// Most icon textures kept at once; the least recently drawn go first.
const MOST: usize = 512;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    name: &'static str,
    solid: bool,
    variant: Variant,
    side: u32,
}

#[derive(Default)]
struct Textures {
    kept: HashMap<Key, (TextureHandle, u64)>,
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
        let side_pt = rect.width().min(rect.height());
        if !side_pt.is_finite()
            || side_pt <= 0.0
            || !rect.center().x.is_finite()
            || !rect.center().y.is_finite()
        {
            return;
        }
        let side_pt = side_pt.min(512.0);
        let side = (side_pt * painter.ctx().pixels_per_point())
            .round()
            .clamp(1.0, 512.0) as u32;
        let key = Key {
            name: def.name,
            solid: self.solid,
            variant: self.variant,
            side,
        };
        let shared = textures(painter.ctx());
        let texture = {
            let Ok(mut t) = shared.lock() else {
                return;
            };
            t.tick += 1;
            let tick = t.tick;
            if let Some((handle, used)) = t.kept.get_mut(&key) {
                *used = tick;
                handle.clone()
            } else {
                let mask = rasterise(&parts(def, self.variant), self.solid, side);
                let pixels = mask.into_iter().map(Color32::from_white_alpha).collect();
                let image = ColorImage::new([side as usize, side as usize], pixels);
                let handle = painter.ctx().load_texture(
                    format!(
                        "photophore-icon-{}-{}-{:?}-{side}",
                        def.name, self.solid, self.variant
                    ),
                    image,
                    TextureOptions::LINEAR,
                );
                t.kept.insert(key, (handle.clone(), tick));
                if t.kept.len() > MOST {
                    let mut by_age: Vec<(Key, u64)> =
                        t.kept.iter().map(|(k, (_, used))| (*k, *used)).collect();
                    by_age.sort_by_key(|(_, used)| *used);
                    for (old, _) in by_age.into_iter().take(t.kept.len() - MOST) {
                        t.kept.remove(&old);
                    }
                }
                handle
            }
        };
        let at = Rect::from_center_size(rect.center(), Vec2::splat(side_pt));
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
