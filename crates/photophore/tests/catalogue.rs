//! The catalogue: every public piece is in it, and the skill's list is made from it.

use photophore::catalogue::{catalogue, components_markdown};

/// Every public piece of the kit, by its type or function name. A new one goes here and in the catalogue.
const PUBLIC: [&str; 24] = [
    "Text",
    "TextField",
    "Icon",
    "Surface",
    "Button",
    "IconButton",
    "Toggle",
    "Checkbox",
    "Radio",
    "Slider",
    "Segmented",
    "Badge",
    "Chip",
    "count_on",
    "Divider",
    "tooltip",
    "Row",
    "Column",
    "Stack",
    "Spacer",
    "Egui",
    "Progress",
    "Loader",
    "Toasts",
];

#[test]
fn every_component_is_in_the_catalogue() {
    let names: Vec<&str> = catalogue().iter().map(|e| e.name).collect();
    for name in PUBLIC {
        assert!(names.contains(&name), "{name} is not in the catalogue");
    }
    for e in catalogue() {
        assert!(!e.what.is_empty() && !e.example.is_empty(), "{}", e.name);
    }
}

#[test]
fn the_skill_lists_what_the_code_has() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/photophore/reference/components.md");
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        on_disk,
        components_markdown(),
        "run: cargo test -p photophore --test catalogue -- --ignored write_the_list"
    );
}

#[test]
#[ignore = "writes the skill's list of components"]
fn write_the_list() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/photophore/reference/components.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, components_markdown()).unwrap();
}
