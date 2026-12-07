//! Icons: the 256 Sagi approved, as a fine line or solid, plain or with a variant.

mod geometry;
mod morph;
mod raster;
mod widget;

use std::collections::HashMap;
use std::sync::OnceLock;

pub use geometry::{Group, IconDef, Kind, Part, solid_stroke};
pub use raster::rasterise;
pub use widget::{Icon, MorphIcon, textures_kept};

/// Every icon, built once.
pub fn all() -> &'static [IconDef] {
    static ALL: OnceLock<Vec<IconDef>> = OnceLock::new();
    ALL.get_or_init(geometry::build)
}

/// An icon by its name.
pub fn get(name: &str) -> Option<&'static IconDef> {
    static BY_NAME: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    let map = BY_NAME.get_or_init(|| all().iter().enumerate().map(|(i, d)| (d.name, i)).collect());
    map.get(name).map(|i| &all()[*i])
}

/// Every icon's name, in the order they were approved.
pub fn names() -> impl Iterator<Item = &'static str> {
    all().iter().map(|d| d.name)
}

/// What can be done to any icon: switched off (a line across), with something new (a dot),
/// or held in a circle or the kit's square.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Variant {
    #[default]
    Plain,
    Slashed,
    Badged,
    Circle,
    Square,
}

/// An icon's parts in a variant.
pub fn parts(def: &IconDef, variant: Variant) -> Vec<Part> {
    let parts = def.parts.clone();
    match variant {
        Variant::Plain => parts,
        Variant::Slashed => geometry::slashed(parts),
        Variant::Badged => geometry::badged(parts),
        Variant::Circle => geometry::contained(parts, false),
        Variant::Square => geometry::contained(parts, true),
    }
}

/// Icons turned over when the interface reads from the right: they point a way.
pub(crate) const MIRRORED: [&str; 6] = [
    "arrow-left",
    "arrow-right",
    "chevron-left",
    "chevron-right",
    "undo",
    "redo",
];

/// An icon's parts as drawn in a language read from the right.
fn turned(name: &str, mut parts: Vec<Part>, rtl: bool) -> Vec<Part> {
    if rtl && MIRRORED.contains(&name) {
        for part in &mut parts {
            for p in &mut part.points {
                p.0 = -p.0;
            }
        }
    }
    parts
}

/// The parts of the moment `t` (0 the first icon, 1 the second) of one icon bending into
/// another (Morph): exactly the icons at 0 and 1. `None` when either is not in the set.
pub fn morph_parts(
    from: (&str, Variant),
    to: (&str, Variant),
    t: f32,
    rtl: bool,
) -> Option<Vec<Part>> {
    let (da, db) = (get(from.0)?, get(to.0)?);
    let a = turned(from.0, parts(da, from.1), rtl);
    let b = turned(to.0, parts(db, to.1), rtl);
    if t == 0.0 {
        return Some(a);
    }
    if t == 1.0 {
        return Some(b);
    }
    let (a, b, plan) = morph::plan_for(from, to, a, b);
    Some(morph::morph(&a, &b, &plan, t))
}
