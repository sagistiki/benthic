//! Icons: every one Sagi approved, in 22 worlds, as a fine line or solid, plain or with a variant.

mod geometry;
mod morph;
mod raster;
mod widget;
mod words;
mod worlds;

use std::collections::HashMap;
use std::sync::OnceLock;

pub use geometry::{Group, IconDef, Kind, Part, solid_stroke};
pub use raster::rasterise;
pub use widget::{Icon, MorphIcon, textures_kept};

/// Every icon, built once.
pub fn all() -> &'static [IconDef] {
    static ALL: OnceLock<Vec<IconDef>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut every = geometry::build();
        every.extend(worlds::all());
        every
    })
}

/// The icons of one world, in the order they were approved.
pub fn of_group(group: Group) -> impl Iterator<Item = &'static IconDef> {
    all().iter().filter(move |d| d.group == group)
}

/// An icon by its name.
pub fn get(name: &str) -> Option<&'static IconDef> {
    static BY_NAME: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    let map = BY_NAME.get_or_init(|| all().iter().enumerate().map(|(i, d)| (d.name, i)).collect());
    map.get(name).map(|i| &all()[*i])
}

/// The icons for what someone typed ("delete" finds `trash`): by name or by one of their
/// words, whole or in part, case and spaces around ignored. The best first: the exact name,
/// then an exact word, then a name that starts with it, then any part of a name or word.
/// Nothing typed finds nothing.
pub fn search(query: &str) -> Vec<&'static IconDef> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let rank = |d: &IconDef| -> Option<u8> {
        if d.name == q {
            Some(0)
        } else if d.words.iter().any(|w| *w == q) {
            Some(1)
        } else if d.name.starts_with(q.as_str()) {
            Some(2)
        } else if d.name.contains(q.as_str()) || d.words.iter().any(|w| w.contains(q.as_str())) {
            Some(3)
        } else {
            None
        }
    };
    let mut hits: Vec<(u8, usize, &'static IconDef)> = all()
        .iter()
        .enumerate()
        .filter_map(|(i, d)| rank(d).map(|r| (r, i, d)))
        .collect();
    hits.sort_by_key(|&(r, i, _)| (r, i));
    hits.into_iter().map(|(_, _, d)| d).collect()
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

/// Icons turned over when the interface reads from the right: directional arrows, reading-order
/// controls, and navigation cues. Media timelines, physical symbols, and explicit left/right
/// alignment buttons stay unmirrored by convention.
pub(crate) const MIRRORED: &[&str] = &[
    // Arrows & navigation
    "arrow-left",
    "arrow-right",
    "arrow-up-left",
    "arrow-up-right",
    "arrow-down-left",
    "arrow-down-right",
    "arrow-left-to-line",
    "arrow-right-to-line",
    "arrow-right-circle",
    "chevron-left",
    "chevron-right",
    "chevrons-left",
    "chevrons-right",
    "chevron-first",
    "chevron-last",
    "caret-left",
    "caret-right",
    "corner-down-left",
    "corner-down-right",
    "corner-left-up",
    "external",
    "undo",
    "redo",
    "undo-all",
    // Reading-order interface & lists
    "sidebar",
    "sidebar-right",
    "sidebar-collapse",
    "sidebar-expand",
    "list",
    "list-ordered",
    "list-tree",
    "indent",
    "outdent",
    "backspace",
    // Communication & transfer
    "reply",
    "reply-all",
    "forward",
    "send",
    "log-in",
    "log-out",
    "file-import",
    "file-export",
    // Code stepping & conversion flows
    "step-into",
    "step-out",
    "step-over",
    "text-to-image",
    "text-to-video",
    "text-to-speech",
    "image-to-image",
    "image-to-video",
    "audio-to-midi",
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

/// An icon by its name as it is drawn: "eye-off" is "eye" with its slash, so the two morph
/// alike.
fn as_drawn(name: &str, variant: Variant) -> (&str, Variant) {
    if variant == Variant::Plain
        && let Some(base) = name.strip_suffix("-off")
        && let Some(def) = get(base)
    {
        return (def.name, Variant::Slashed);
    }
    (name, variant)
}

/// The moment `t` of a morph: its parts and how wide each is drawn.
fn moment(
    from: (&str, Variant),
    to: (&str, Variant),
    t: f32,
    solid: bool,
    rtl: bool,
) -> Option<(Vec<Part>, Vec<f32>)> {
    let (from, to) = (as_drawn(from.0, from.1), as_drawn(to.0, to.1));
    let (da, db) = (get(from.0)?, get(to.0)?);
    let a = turned(from.0, parts(da, from.1), rtl);
    let b = turned(to.0, parts(db, to.1), rtl);
    if t == 0.0 {
        let n = a.len();
        return Some((a, vec![1.0; n]));
    }
    if t == 1.0 {
        let n = b.len();
        return Some((b, vec![1.0; n]));
    }
    let (a, b, plan) = morph::plan_for(from, to, a, b, solid);
    Some(morph::morph(&a, &b, &plan, t))
}

/// The parts of the moment `t` (0 the first icon, 1 the second) of one icon bending into
/// another (Morph), in the fine or the solid style: exactly the icons at 0 and 1. `None` when
/// either is not in the set. (Parts that shrink away are also drawn thinner; `morph_mask`
/// draws them so.)
pub fn morph_parts(
    from: (&str, Variant),
    to: (&str, Variant),
    t: f32,
    solid: bool,
    rtl: bool,
) -> Option<Vec<Part>> {
    moment(from, to, t, solid, rtl).map(|(parts, _)| parts)
}

/// The moment `t` of a morph drawn as `MorphIcon` draws it: an alpha mask of `side` pixels.
pub fn morph_mask(
    from: (&str, Variant),
    to: (&str, Variant),
    t: f32,
    solid: bool,
    rtl: bool,
    side: u32,
) -> Option<Vec<u8>> {
    let (parts, widths) = moment(from, to, t, solid, rtl)?;
    Some(raster::rasterise_widths(&parts, &widths, solid, side))
}
