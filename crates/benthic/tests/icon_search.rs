//! Finding an icon by what it is for, and the skill's list of every icon.

use benthic::icon::{self, Group};

fn found(query: &str) -> Vec<&'static str> {
    icon::search(query).iter().map(|d| d.name).collect()
}

#[test]
fn a_word_finds_the_icon_it_belongs_to() {
    // "delete" is one of `trash`'s words, not its name.
    assert!(found("delete").contains(&"trash"));
    // A word of one of the new worlds.
    assert!(found("refund").contains(&"refund"));
    assert!(found("money back").contains(&"refund"));
}

#[test]
fn the_exact_name_comes_first() {
    assert_eq!(found("calendar").first(), Some(&"calendar"));
    assert_eq!(found("cloud").first(), Some(&"cloud"));
}

#[test]
fn case_and_spaces_around_do_not_matter() {
    assert_eq!(found("  Calendar "), found("calendar"));
}

#[test]
fn a_part_of_a_word_finds_it_too() {
    assert!(found("calend").contains(&"calendar-plus"));
}

#[test]
fn nothing_found_is_an_empty_list() {
    assert!(found("zzqqxx").is_empty());
    assert!(found("").is_empty());
    assert!(found("   ").is_empty());
}

#[test]
fn every_icon_is_found_by_its_name_and_by_each_word() {
    for d in icon::all() {
        assert!(
            found(d.name).contains(&d.name),
            "{} not found by name",
            d.name
        );
        for w in d.words {
            assert!(found(w).contains(&d.name), "{} not found by {w}", d.name);
        }
    }
}

/// The skill's list: every world, every icon with its words.
fn icons_markdown() -> String {
    let mut out = String::from(
        "# Benthic icons\n\nMade from `benthic::icon::all()`; do not edit by hand. \
         Find one in code with `benthic::icon::search(\"what it is for\")`.\n",
    );
    for g in Group::ALL {
        let icons: Vec<_> = icon::of_group(g).collect();
        out.push_str(&format!("\n## {} ({})\n\n", g.title(), icons.len()));
        for d in icons {
            out.push_str(&format!("- `{}`: {}\n", d.name, d.words.join(", ")));
        }
    }
    out
}

#[test]
fn the_skill_lists_every_icon() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/benthic/reference/icons.md");
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        on_disk,
        icons_markdown(),
        "run: cargo test -p benthic --test icon_search -- --ignored write_the_icons"
    );
}

#[test]
#[ignore = "writes the skill's list of icons"]
fn write_the_icons() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills/benthic/reference/icons.md");
    std::fs::write(path, icons_markdown()).unwrap();
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The queries the site's search is checked against (site/scripts/check-search.js).
const CASES: [&str; 12] = [
    "delete",
    "calendar",
    "cloud",
    "  Calendar ",
    "calend",
    "money back",
    "arrow",
    "play",
    "zzqqxx",
    "",
    "rtl",
    "user",
];

#[test]
#[ignore = "writes the site's icon index and search cases"]
fn write_the_site_index() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/icons");
    std::fs::create_dir_all(&root).unwrap();
    // In the kit's own order, the order icon::search breaks ties by.
    let entries: Vec<String> = icon::all()
        .iter()
        .map(|d| {
            let words: Vec<String> = d.words.iter().map(|w| json_str(w)).collect();
            format!(
                "{{\"name\":{},\"world\":{},\"words\":[{}]}}",
                json_str(d.name),
                json_str(d.group.title()),
                words.join(",")
            )
        })
        .collect();
    std::fs::write(root.join("index.json"), format!("[{}]", entries.join(","))).unwrap();
    let cases: Vec<String> = CASES
        .iter()
        .map(|q| {
            let found: Vec<String> = found(q).iter().map(|n| json_str(n)).collect();
            format!(
                "{{\"query\":{},\"found\":[{}]}}",
                json_str(q),
                found.join(",")
            )
        })
        .collect();
    std::fs::write(
        root.join("search-cases.json"),
        format!("[{}]", cases.join(",")),
    )
    .unwrap();
}
