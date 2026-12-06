//! Icons: the 256 Sagi approved, as a fine line or solid, plain or with a variant.

mod geometry;
mod raster;
mod widget;

use std::collections::HashMap;
use std::sync::OnceLock;

pub use geometry::{Group, IconDef, Kind, Part, solid_stroke};
pub use raster::rasterise;
pub use widget::{Icon, textures_kept};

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
