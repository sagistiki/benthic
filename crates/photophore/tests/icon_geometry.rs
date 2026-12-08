//! The icon set's geometry: every icon on its grid, with no sharp point.

use photophore::icon::{Kind, Variant, all, get, names, parts, solid_stroke};

#[test]
fn names_are_their_own() {
    assert!(all().len() >= 256);
    let mut seen: Vec<&str> = names().collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), all().len(), "two icons share a name");
    for name in names() {
        assert!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{name}"
        );
    }
}

#[test]
fn every_part_stays_on_its_grid() {
    for def in all() {
        for part in &def.parts {
            assert!(part.points.len() >= 2, "{}", def.name);
            assert!(
                part.points.iter().all(|(x, y)| x.is_finite()
                    && y.is_finite()
                    && x.abs() <= 10.5
                    && y.abs() <= 10.5),
                "{} leaves its grid",
                def.name
            );
        }
    }
}

#[test]
fn no_icon_has_a_sharp_point() {
    // The tightest bend of every drawn path, as the radius of the circle through three neighbours.
    for def in all() {
        let mut tightest = f32::MAX;
        for part in &def.parts {
            let mut p = part.points.clone();
            p.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3);
            if part.closed
                && 1 < p.len()
                && (p[0].0 - p[p.len() - 1].0).hypot(p[0].1 - p[p.len() - 1].1) < 1e-3
            {
                p.pop();
            }
            let n = p.len();
            if n < 3 {
                continue;
            }
            for i in 0..n {
                if !part.closed && (i == 0 || i == n - 1) {
                    continue;
                }
                let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
                let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
                let cross = u.0 * v.1 - u.1 * v.0;
                if cross.atan2(u.0 * v.0 + u.1 * v.1).to_degrees().abs() < 12.0 {
                    continue;
                }
                let (ab, bc, ca) = (u.0.hypot(u.1), v.0.hypot(v.1), (c.0 - a.0).hypot(c.1 - a.1));
                tightest = tightest.min(ab * bc * ca / (2.0 * cross.abs()).max(1e-6));
            }
        }
        assert!(
            0.2 <= tightest,
            "{} has a sharp point ({tightest:.2})",
            def.name
        );
    }
}

#[test]
fn the_solid_stroke_is_between_1_6_and_2_3() {
    for def in all() {
        for variant in [
            Variant::Plain,
            Variant::Slashed,
            Variant::Badged,
            Variant::Circle,
            Variant::Square,
        ] {
            let w = solid_stroke(&parts(def, variant));
            assert!((1.6..=2.3).contains(&w), "{} {variant:?}: {w}", def.name);
        }
    }
}

#[test]
fn variants_add_what_they_promise() {
    let heart = get("heart").expect("heart");
    let plain = parts(heart, Variant::Plain);
    let slashed = parts(heart, Variant::Slashed);
    assert_eq!(slashed.len(), plain.len() + 2);
    assert_eq!(slashed[plain.len()].kind, Kind::Gap);
    assert_eq!(slashed[plain.len() + 1].kind, Kind::Line);
    let badged = parts(heart, Variant::Badged);
    assert_eq!(
        badged[plain.len()..]
            .iter()
            .map(|p| p.kind)
            .collect::<Vec<_>>(),
        [Kind::Clear, Kind::Dot]
    );
    let plus = get("plus").expect("plus");
    for variant in [Variant::Circle, Variant::Square] {
        let held = parts(plus, variant);
        assert_eq!(held[0].kind, Kind::Body);
        assert!(held[1..].iter().all(|p| p.kind == Kind::Cut), "{variant:?}");
    }
}

#[test]
fn lookup_is_by_name() {
    assert_eq!(get("heart").map(|d| d.name), Some("heart"));
    assert!(get("nope").is_none());
    assert!(get("medal").is_some(), "block H is in");
}

#[test]
fn align_names_are_text_and_objects() {
    for name in [
        "text-align-left",
        "text-align-center",
        "text-align-right",
        "text-align-justify",
        "distribute-h",
        "align-top",
        "align-bottom",
    ] {
        assert!(get(name).is_some(), "{name}");
    }
    for gone in ["justify", "distribute", "align-center"] {
        assert!(get(gone).is_none(), "{gone} is renamed");
    }
    assert_eq!(
        get("text-align-left").unwrap().group,
        photophore::icon::Group::Text
    );
}

#[test]
fn old_names_are_gone_quietly() {
    // An icon asked for by a name it no longer has draws nothing, and nothing panics.
    let mut h = egui_kittest::Harness::new_ui(|ui| {
        photophore::install(ui.ctx(), photophore::theme::Theme::default());
        ui.add(photophore::icon::Icon::new("justify").size(20.0));
    });
    h.run();
}
