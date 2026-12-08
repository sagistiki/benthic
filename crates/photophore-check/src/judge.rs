//! The rules.

use egui::accesskit::Role;
use egui::{Color32, Rect};
use photophore::palette::{contrast, mix};
use photophore::record::TextRecord;

use crate::Control;
use crate::report::{Finding, Kind};

/// The spacing scale.
const SCALE: [f32; 7] = [0.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0];

pub(crate) fn judge(
    direction: &'static str,
    texts: &[TextRecord],
    controls: &[Control],
    labels: &[(Rect, String)],
    picture: &image::RgbaImage,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut found = |kind, rect, message: String| {
        out.push(Finding {
            kind,
            direction,
            rect,
            message,
        })
    };
    if texts.is_empty() {
        let screen = Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(picture.width() as f32, picture.height() as f32),
        );
        found(
            Kind::Unknown,
            screen,
            "no Photophore text on this screen: contrast and cut text were not judged".to_owned(),
        );
    } else {
        // Plain egui words beside the kit's: the kit did not paint them, so they were not judged.
        for (rect, text) in labels {
            let covered = texts.iter().any(|t| t.rect.intersect(*rect).is_positive());
            if !covered && !text.trim().is_empty() {
                found(
                    Kind::Unknown,
                    *rect,
                    format!(
                        "\"{}\" is plain egui text: its contrast and cut were not judged",
                        short(text)
                    ),
                );
            }
        }
    }
    for t in texts {
        // (Words of something switched off are exempt from contrast, as WCAG has it.)
        let large = t.size >= 18.0 || (t.strong && t.size >= 14.0);
        let needs = if large { 3.0 } else { 4.5 };
        let unders: Vec<Color32> = match t.under {
            Some(c) => vec![c],
            None => around(picture, t.rect, t.clip),
        };
        let worst = unders
            .iter()
            .map(|u| contrast(over(t.ink, *u), *u))
            .fold(f32::INFINITY, f32::min);
        if !t.inactive && worst.is_finite() && worst < needs {
            found(
                Kind::Contrast,
                t.rect,
                format!(
                    "\"{}\" reads at {worst:.2}:1, needs {needs:.1}:1",
                    short(&t.text)
                ),
            );
        }
        if t.cut > 0.5 {
            found(
                Kind::CutText,
                t.rect,
                format!("\"{}\" is cut by {:.0} points", short(&t.text), t.cut),
            );
        }
    }
    for c in controls.iter().filter(|c| c.enabled) {
        if c.rect.width() < 24.0 - 0.01 || c.rect.height() < 24.0 - 0.01 {
            found(
                Kind::HitArea,
                c.rect,
                format!(
                    "{:?} \"{}\" is {:.0}×{:.0}, less than 24×24",
                    c.role,
                    c.name,
                    c.rect.width(),
                    c.rect.height()
                ),
            );
        }
    }
    for c in controls {
        if c.name.trim().is_empty() {
            found(Kind::NoName, c.rect, format!("a {:?} with no name", c.role));
        }
    }
    let enabled: Vec<&Control> = controls.iter().filter(|c| c.enabled).collect();
    for (i, a) in enabled.iter().enumerate() {
        for b in enabled.iter().skip(i + 1) {
            let both = a.seen.intersect(b.seen);
            // (A button wholly inside a field is the field's own: a clear mark, a stepper's ends.)
            let field = |c: &Control| {
                matches!(
                    c.role,
                    Role::TextInput | Role::MultilineTextInput | Role::SpinButton | Role::ComboBox
                )
            };
            let inside = |outer: &Control, inner: &Control| {
                field(outer) && inner.role == Role::Button && outer.rect.contains_rect(inner.rect)
            };
            if both.is_positive() && both.area() > 1.0 && !inside(a, b) && !inside(b, a) {
                found(
                    Kind::Overlap,
                    both,
                    format!("\"{}\" and \"{}\" overlap", a.name, b.name),
                );
            }
            // Side by side, or one under the other: the gap between them is on the scale.
            // (Only controls of one size that line up are measured: centred ones of other sizes stand apart by design.)
            let same = |x: f32, y: f32| (x - y).abs() < 0.5;
            let rows = same(a.rect.height(), b.rect.height()) && same(a.rect.top(), b.rect.top());
            let cols = same(a.rect.width(), b.rect.width()) && same(a.rect.left(), b.rect.left());
            // (One under the other in a table, in its header and rows: the rows' rhythm, not
            // spacing. Two tables, or two controls of one row, are measured.)
            let one_table = match (&a.in_table, &b.in_table) {
                (Some((t, r)), Some((u, s))) => t == u && r != s,
                _ => false,
            };
            let cols = cols && !one_table;
            let gap = if rows {
                Some((b.rect.left() - a.rect.right()).max(a.rect.left() - b.rect.right()))
            } else if cols {
                Some((b.rect.top() - a.rect.bottom()).max(a.rect.top() - b.rect.bottom()))
            } else {
                None
            };
            // (Only neighbours: a control standing in the gap makes it no gap.)
            let between = |c: &&&Control| {
                let gap_rect = if rows {
                    Rect::from_x_y_ranges(
                        a.rect.right().min(b.rect.right())..=a.rect.left().max(b.rect.left()),
                        a.rect.top()..=a.rect.bottom(),
                    )
                } else {
                    Rect::from_x_y_ranges(
                        a.rect.left()..=a.rect.right(),
                        a.rect.bottom().min(b.rect.bottom())..=a.rect.top().max(b.rect.top()),
                    )
                };
                c.rect.intersect(gap_rect).area() > 1.0
            };
            let neighbours = !enabled
                .iter()
                .any(|c| !std::ptr::eq(*c, *a) && !std::ptr::eq(*c, *b) && between(&c));
            if let Some(gap) = gap
                && neighbours
                && gap > 0.5
                && gap < 40.0
                && !SCALE.iter().any(|s| (gap - s).abs() <= 0.5)
            {
                found(
                    Kind::Spacing,
                    a.rect.union(b.rect),
                    format!(
                        "\"{}\" and \"{}\" are {gap:.1} apart, not on the scale",
                        a.name, b.name
                    ),
                );
            }
        }
    }
    out
}

/// An ink with alpha, as it lands on `under`.
fn over(ink: Color32, under: Color32) -> Color32 {
    let a = ink.a() as f32 / 255.0;
    if a >= 0.999 {
        return Color32::from_rgb(ink.r(), ink.g(), ink.b());
    }
    let opaque = Color32::from_rgb(
        (ink.r() as f32 / a.max(1e-3)).min(255.0) as u8,
        (ink.g() as f32 / a.max(1e-3)).min(255.0) as u8,
        (ink.b() as f32 / a.max(1e-3)).min(255.0) as u8,
    );
    mix(under, opaque, a)
}

/// The colours just outside a rect in the picture: its corners and the middles of its edges.
/// (Only within `clip`: what lies past the edge the words were painted within is not under them.)
fn around(picture: &image::RgbaImage, rect: Rect, clip: Rect) -> Vec<Color32> {
    let (w, h) = (picture.width() as f32, picture.height() as f32);
    let r = rect.expand(1.5);
    let points = [
        r.left_top(),
        r.right_top(),
        r.left_bottom(),
        r.right_bottom(),
        r.center_top(),
        r.center_bottom(),
        r.left_center(),
        r.right_center(),
    ];
    points
        .iter()
        .filter(|p| p.x >= 0.0 && p.y >= 0.0 && p.x < w && p.y < h && clip.contains(**p))
        .map(|p| {
            let px = picture.get_pixel(p.x as u32, p.y as u32);
            Color32::from_rgb(px[0], px[1], px[2])
        })
        .collect()
}

fn short(text: &str) -> String {
    let t: String = text.chars().take(40).collect();
    if text.chars().count() > 40 {
        format!("{t}…")
    } else {
        t
    }
}

/// A modal dialog open on the screen must hold the focus: the focused node stands inside one of
/// the dialogs (by rect: egui does not make a dialog's contents its children in AccessKit).
pub(crate) fn dialog_focus(
    direction: &'static str,
    dialogs: &[(Rect, String)],
    focus: Option<Rect>,
) -> Vec<Finding> {
    let Some((rect, name)) = dialogs.last() else {
        return Vec::new();
    };
    let inside = focus.is_some_and(|f| dialogs.iter().any(|(d, _)| d.expand(0.5).contains_rect(f)));
    if inside {
        return Vec::new();
    }
    vec![Finding {
        kind: Kind::DialogFocus,
        direction,
        rect: *rect,
        message: format!("\"{}\" is open but the focus is not in it", short(name)),
    }]
}
