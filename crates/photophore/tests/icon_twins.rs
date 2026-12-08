//! No two icons alike. Each icon is drawn at 48 pixels (half a grid unit a pixel) in black and
//! white; two icons are compared at their best alignment (one moved up to a unit either way, in
//! half units), so a drawing that is only shifted is still caught, while a small real
//! difference (`lock` and `lock-open`) is not.

use photophore::icon::{Part, all, rasterise};

/// The fewest pixels two icons may differ by at their best alignment, in either style.
/// Measured on the 256 (8.12, `measure_the_closest_pairs`): the closest are `lock` and
/// `lock-open`, 23 apart fine and 36 solid; a shifted copy of `plus` is under 12.
const FEWEST: u32 = 12;

const SIDE: usize = 48;

/// An icon as 48 rows of 48 bits (inked where alpha > 128).
fn bits(parts: &[Part], solid: bool) -> [u64; SIDE] {
    let mask = rasterise(parts, solid, SIDE as u32);
    let mut rows = [0u64; SIDE];
    for (i, a) in mask.iter().enumerate() {
        if *a > 128 {
            rows[i / SIDE] |= 1 << (i % SIDE);
        }
    }
    rows
}

/// How many pixels differ at the best of the 25 alignments.
fn apart(a: &[u64; SIDE], b: &[u64; SIDE]) -> u32 {
    let full = (1u64 << SIDE) - 1;
    let mut best = u32::MAX;
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            let mut n = 0;
            for y in 0..SIDE as i32 {
                let row_b = b
                    .get((y + dy) as usize)
                    .copied()
                    .filter(|_| y + dy >= 0)
                    .unwrap_or(0);
                let moved = if dx >= 0 {
                    (row_b >> dx) & full
                } else {
                    (row_b << -dx) & full
                };
                n += (a[y as usize] ^ moved).count_ones();
            }
            best = best.min(n);
        }
    }
    best
}

fn every(solid: bool) -> Vec<(&'static str, [u64; SIDE])> {
    all()
        .iter()
        .map(|d| (d.name, bits(&d.parts, solid)))
        .collect()
}

#[test]
#[ignore]
fn measure_the_closest_pairs() {
    for solid in [false, true] {
        let m = every(solid);
        let mut pairs: Vec<(u32, &str, &str)> = Vec::new();
        for i in 0..m.len() {
            for j in i + 1..m.len() {
                pairs.push((apart(&m[i].1, &m[j].1), m[i].0, m[j].0));
            }
        }
        pairs.sort();
        println!("solid {solid}:");
        for p in pairs.iter().take(12) {
            println!("  {} {} {}", p.0, p.1, p.2);
        }
    }
}

#[test]
fn no_two_icons_alike() {
    for solid in [false, true] {
        let m = every(solid);
        for i in 0..m.len() {
            for j in i + 1..m.len() {
                let n = apart(&m[i].1, &m[j].1);
                assert!(
                    n >= FEWEST,
                    "{} and {} are alike ({n} pixels apart{})",
                    m[i].0,
                    m[j].0,
                    if solid { ", solid" } else { "" }
                );
            }
        }
    }
}

#[test]
fn near_twins_are_caught() {
    // `plus` moved by a unit across and half a unit down is the same picture.
    let plus = photophore::icon::get("plus").unwrap();
    let moved: Vec<Part> = plus
        .parts
        .iter()
        .map(|p| Part {
            points: p.points.iter().map(|(x, y)| (x + 1.0, y + 0.5)).collect(),
            ..p.clone()
        })
        .collect();
    for solid in [false, true] {
        let n = apart(&bits(&plus.parts, solid), &bits(&moved, solid));
        assert!(n < FEWEST, "a shifted copy is {n} pixels apart");
    }
}
