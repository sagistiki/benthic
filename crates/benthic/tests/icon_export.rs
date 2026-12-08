//! Icons as image files, for the site and the promo: each icon's mask as a grey-level PGM
//! (white is ink), drawn by the kit itself.
//!
//! `ICONS="palette,sparkles" SIDE=96 OUT=site/assets/icons cargo test -p benthic --test icon_export -- --ignored`
//! (`SOLID=1` for the solid style). Turn them into PNGs with any image tool.

use benthic::icon::{Variant, get, parts, rasterise};

#[test]
#[ignore = "writes icon masks to OUT"]
fn export_icons() {
    let names = std::env::var("ICONS").expect("ICONS=a,b");
    let side: u32 = std::env::var("SIDE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(96);
    let solid = std::env::var("SOLID").is_ok_and(|s| s == "1");
    let out = std::env::var("OUT").expect("OUT=folder");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join(out);
    std::fs::create_dir_all(&dir).unwrap();
    for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        let def = get(name).unwrap_or_else(|| panic!("{name} is not drawn"));
        let mask = rasterise(&parts(def, Variant::Plain), solid, side);
        let mut file = format!("P5\n{side} {side}\n255\n").into_bytes();
        file.extend_from_slice(&mask);
        std::fs::write(dir.join(format!("{name}.pgm")), file).unwrap();
    }
}

#[test]
fn a_mask_is_the_side_squared() {
    let mask = rasterise(&parts(get("heart").unwrap(), Variant::Plain), false, 48);
    assert_eq!(mask.len(), 48 * 48);
    assert!(mask.iter().any(|&a| a > 200), "the heart has ink");
}
