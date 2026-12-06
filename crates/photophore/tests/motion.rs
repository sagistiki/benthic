//! Springs kept in egui's memory are let go when no longer used.

use egui::{Context, Id, RawInput};
use photophore::motion::{SMOOTH, spring, springs_kept};

fn frames(ctx: &Context, t: &mut f64, n: usize, mut each: impl FnMut(&egui::Ui)) {
    for _ in 0..n {
        *t += 1.0 / 60.0;
        let input = RawInput {
            predicted_dt: 1.0 / 60.0,
            time: Some(*t),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| each(ui));
        out.textures_delta.clear();
    }
}

#[test]
fn springs_no_longer_used_are_let_go() {
    let ctx = Context::default();
    let mut t = 0.0;
    frames(&ctx, &mut t, 1, |ui| {
        for i in 0..100 {
            spring(ui, Id::unique(("passing", i)), 1.0, SMOOTH);
        }
    });
    assert!(springs_kept(&ctx) >= 100);
    let mut last = 0.0;
    frames(&ctx, &mut t, 120, |ui| {
        last = spring(ui, Id::unique("staying"), 5.0, SMOOTH);
    });
    assert_eq!(springs_kept(&ctx), 1);
    assert_eq!(last, 5.0);
    // the one still in use keeps its value as it moves
    let mut moved = 0.0;
    frames(&ctx, &mut t, 2, |ui| {
        moved = spring(ui, Id::unique("staying"), 0.0, SMOOTH);
    });
    assert!(moved > 0.0 && moved < 5.0, "{moved}");
}
