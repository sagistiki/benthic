//! The icons drawn after the first 256, one file per world, each from its row of
//! `docs/icons/catalogue.md`.

mod design;

use super::{Group, IconDef, Part};

/// A new icon: its name, world, search words and drawing.
#[allow(dead_code)]
pub(crate) fn icon(
    name: &'static str,
    group: Group,
    words: &'static [&'static str],
    parts: Vec<Part>,
) -> IconDef {
    IconDef {
        name,
        group,
        words,
        parts,
    }
}

/// Every icon of the worlds, in the order they were approved.
pub(crate) fn all() -> Vec<IconDef> {
    let mut every = Vec::new();
    every.extend(design::icons());
    every
}
