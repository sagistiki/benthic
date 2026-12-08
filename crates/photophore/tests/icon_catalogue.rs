//! The catalogue (`docs/icons/catalogue.md`) is the source of the icons drawn after the 256:
//! every new icon is a row of it, in its world, and a world marked done has every row drawn.

use std::collections::{HashMap, HashSet};

use photophore::icon::{Group, all};

const CATALOGUE: &str = include_str!("../../../docs/icons/catalogue.md");
const APPROVALS: &str = include_str!("../../../docs/icons/approvals.md");
const EXISTING: &str = include_str!("../../../docs/icons/existing-256.tsv");

/// Every catalogue row: its name and world.
fn rows() -> Vec<(String, Group)> {
    let mut world = None;
    let mut out = Vec::new();
    for line in CATALOGUE.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            world = head
                .split('.')
                .next()
                .and_then(|n| n.trim().parse::<usize>().ok())
                .map(|n| Group::ALL[n - 1]);
            continue;
        }
        let Some(w) = world else { continue };
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if line.starts_with('|')
            && cells.len() >= 4
            && cells[0] != "name"
            && !cells[0].starts_with("---")
        {
            out.push((cells[0].to_owned(), w));
        }
    }
    out
}

/// The names of the 256 as they were before the worlds (renames applied).
fn first_256() -> HashSet<String> {
    let renamed: HashMap<&str, &str> = [
        ("align-left", "text-align-left"),
        ("align-center", "text-align-center"),
        ("align-right", "text-align-right"),
        ("justify", "text-align-justify"),
        ("distribute", "distribute-h"),
    ]
    .into();
    EXISTING
        .lines()
        .filter_map(|l| l.split('\t').nth(1))
        .map(|n| {
            renamed
                .get(n.trim())
                .copied()
                .unwrap_or(n.trim())
                .to_owned()
        })
        .collect()
}

#[test]
fn the_catalogue_has_no_twins() {
    let rows = rows();
    assert!(rows.len() > 700, "the catalogue is read: {}", rows.len());
    let mut seen = HashSet::new();
    let old = first_256();
    for (name, _) in &rows {
        assert!(seen.insert(name.clone()), "{name} twice in the catalogue");
        assert!(!old.contains(name), "{name} is one of the 256");
    }
}

#[test]
fn every_new_icon_is_in_the_catalogue() {
    let rows: HashMap<String, Group> = rows().into_iter().collect();
    let old = first_256();
    for def in all() {
        if old.contains(def.name) {
            continue;
        }
        match rows.get(def.name) {
            Some(world) => assert_eq!(*world, def.group, "{} is drawn in another world", def.name),
            None => panic!("{} is not in the catalogue", def.name),
        }
    }
}

#[test]
fn done_worlds_are_whole() {
    let done: Vec<Group> = APPROVALS
        .lines()
        .find_map(|l| l.strip_prefix("Worlds done:"))
        .unwrap_or("")
        // Semicolons: some world titles have commas in them.
        .split(';')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map(|w| {
            Group::ALL
                .iter()
                .copied()
                .find(|g| g.title() == w)
                .unwrap_or_else(|| panic!("\"{w}\" under Worlds done is not a world"))
        })
        .collect();
    let drawn: HashSet<&str> = all().iter().map(|d| d.name).collect();
    for (name, world) in rows() {
        if done.contains(&world) {
            assert!(
                drawn.contains(name.as_str()),
                "{name} of {} is not drawn",
                world.title()
            );
        }
    }
}
