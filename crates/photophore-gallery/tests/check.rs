//! The kit passes its own check: every gallery page, night and day, from the left and the right.

use eframe::egui::vec2;
use photophore::theme::{Direction, Mode, Theme};
use photophore_check::{Options, check};
use photophore_gallery::{Gallery, Page};

/// Where the gallery's own bar of plain egui controls ends: it is the gallery's, not the kit's.
const BAR_BOTTOM: f32 = 96.0;

#[test]
fn every_page_passes_the_check() {
    let pages = [
        Page::Colour,
        Page::Shape,
        Page::Surface,
        Page::Motion,
        Page::Text,
        Page::Layout,
        Page::Components,
        Page::Feedback,
        Page::Overlays,
        Page::Window,
        Page::Input,
        Page::People,
        Page::Data,
        Page::Graph,
    ];
    let mut all = Vec::new();
    for page in pages {
        for mode in [Mode::Dark, Mode::Light] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let theme = Theme::default().mode(mode).direction(direction);
                let gallery = Gallery { page, theme };
                let options = Options {
                    size: vec2(900.0, 640.0),
                    theme,
                    both_directions: false,
                };
                let report = check(options, move |ui| {
                    let mut g = gallery;
                    g.ui(ui);
                })
                .expect("checked");
                for f in report.findings.into_iter().filter(|f| {
                    f.rect.bottom() > BAR_BOTTOM || f.rect == eframe::egui::Rect::NOTHING
                }) {
                    all.push(format!(
                        "{page:?} {mode:?} {direction:?}: {:?} {}",
                        f.kind, f.message
                    ));
                }
            }
        }
    }
    all.sort();
    all.dedup();
    assert!(
        all.is_empty(),
        "{} findings:\n{}",
        all.len(),
        all.join("\n")
    );
}

#[test]
fn the_window_page_passes_at_800() {
    let mut all = Vec::new();
    for (mode, width) in [
        (Mode::Dark, 800.0),
        (Mode::Light, 800.0),
        (Mode::Dark, 1200.0),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let theme = Theme::default().mode(mode).direction(direction);
            let gallery = Gallery {
                page: Page::Window,
                theme,
            };
            let options = Options {
                size: vec2(width, 640.0),
                theme,
                both_directions: false,
            };
            let report = check(options, move |ui| {
                let mut g = gallery;
                g.ui(ui);
            })
            .expect("checked");
            for f in report
                .findings
                .into_iter()
                .filter(|f| f.rect.bottom() > BAR_BOTTOM || f.rect == eframe::egui::Rect::NOTHING)
            {
                all.push(format!(
                    "{width} {mode:?} {direction:?}: {:?} {}",
                    f.kind, f.message
                ));
            }
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}
