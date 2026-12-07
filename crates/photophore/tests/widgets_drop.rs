//! The file drop, as Dashed: a dashed hollow with an icon; a file over it turns the dashes to
//! the accent.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{DroppedFile, HoveredFile, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::FileDrop;

#[derive(Debug)]
struct Fake(PathBuf);

impl DroppedFile for Fake {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(Vec::new())
    }
}

#[derive(Default)]
struct S {
    got: Vec<PathBuf>,
    chose: usize,
    over: bool,
}

fn page() -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(500.0, 260.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), Theme::default());
                let d = FileDrop::new("Drop files here", "Drop to add")
                    .choose("or choose files")
                    .show(ui);
                s.got.extend(d.files.iter().map(|f| f.path().to_path_buf()));
                s.chose += usize::from(d.choose);
                s.over = d.over;
            },
            S::default(),
        )
}

#[test]
fn a_file_over_the_window_lights_it() {
    let mut h = page();
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Label, "Drop files here")
            .is_some()
    );
    assert!(!h.state().over);
    h.input_mut().hovered_files.push(HoveredFile {
        path: Some("show.json".into()),
        mime: String::new(),
    });
    h.step();
    assert!(h.state().over);
    assert!(
        h.query_by_role_and_label(Role::Label, "Drop to add")
            .is_some(),
        "its words change"
    );
    assert!(
        h.query_by_label("or choose files").is_none(),
        "the choice hides"
    );
}

#[test]
fn a_dropped_file_is_returned_once() {
    let mut h = page();
    h.run();
    h.input_mut()
        .dropped_files
        .push(Arc::new(Fake("lights.json".into())));
    h.run();
    h.run();
    assert_eq!(h.state().got, vec![PathBuf::from("lights.json")]);
}

#[test]
fn choose_is_a_button() {
    let mut h = page();
    h.run();
    let b = h.get_by_role_and_label(Role::Button, "or choose files");
    assert!(b.rect().height() >= 24.0);
    b.click();
    h.run();
    assert_eq!(h.state().chose, 1);
}

#[test]
fn drop_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, over, name) in [
        (Mode::Dark, Direction::Ltr, false, "drop_night"),
        (Mode::Dark, Direction::Ltr, true, "drop_night_over"),
        (Mode::Light, Direction::Rtl, true, "drop_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(400.0, 220.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                let theme = Theme::default().mode(mode).direction(direction);
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let (prompt, drop, choose) = if rtl {
                    ("גררו קבצים לכאן", "שחררו כדי להוסיף", "או בחרו קבצים")
                } else {
                    ("Drop files here", "Drop to add", "or choose files")
                };
                FileDrop::new(prompt, drop).choose(choose).show(ui);
            });
        h.run();
        if over {
            h.input_mut().hovered_files.push(HoveredFile::default());
            h.step();
        }
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn with_two_zones_and_no_pointer_the_files_stay_for_the_app() {
    let mut h = Harness::builder()
        .with_size(vec2(500.0, 460.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, got: &mut (usize, usize, usize)| {
                photophore::install(ui.ctx(), Theme::default());
                got.0 += FileDrop::new("Receipts", "Drop receipts")
                    .height(150.0)
                    .show(ui)
                    .files
                    .len();
                got.1 += FileDrop::new("Photos", "Drop photos")
                    .height(150.0)
                    .show(ui)
                    .files
                    .len();
                got.2 += ui.ctx().input(|i| i.raw.dropped_files.len());
            },
            (0, 0, 0),
        );
    h.run();
    h.input_mut()
        .dropped_files
        .push(Arc::new(Fake("invoice.pdf".into())));
    h.step();
    let (a, b, left) = *h.state();
    assert_eq!((a, b), (0, 0), "neither zone guesses");
    assert!(left >= 1, "the app still has them");
}
