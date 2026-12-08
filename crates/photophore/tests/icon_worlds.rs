//! The icons' worlds (22) and their search words: every icon has one world and words people
//! type to find it.

use photophore::icon::{Group, all, get, of_group};

#[test]
fn twenty_two_worlds() {
    assert_eq!(Group::ALL.len(), 22);
    let mut titles: Vec<&str> = Group::ALL.iter().map(|g| g.title()).collect();
    titles.sort_unstable();
    titles.dedup();
    assert_eq!(titles.len(), 22, "titles of their own");
}

#[test]
fn every_icon_has_a_world_and_words() {
    for def in all() {
        assert!(Group::ALL.contains(&def.group), "{}", def.name);
        assert!(!def.words.is_empty(), "{} has no search words", def.name);
        for w in def.words {
            assert!(
                !w.trim().is_empty() && *w == w.to_lowercase(),
                "{}: {w:?}",
                def.name
            );
        }
    }
}

#[test]
fn icons_are_found_by_their_world() {
    assert_eq!(get("trash").map(|d| d.group), Some(Group::Interface));
    assert!(get("trash").unwrap().words.contains(&"delete"));
    assert_eq!(get("moving-head").map(|d| d.group), Some(Group::Stage));
    assert!(of_group(Group::Stage).any(|d| d.name == "strobe"));
    let total: usize = Group::ALL.iter().map(|g| of_group(*g).count()).sum();
    assert_eq!(total, all().len(), "each icon in one world");
}
