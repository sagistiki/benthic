//! The charts and number tiles pass the check: their words read and are not cut, from the left
//! and from the right, by night and by day.

use egui::{Rect, Ui, UiBuilder, pos2, vec2};
use photophore::data::{BarChart, LineChart, Stat};
use photophore::theme::{Mode, Theme};
use photophore::widgets::Tone;
use photophore_check::{Options, check};

fn screen(ui: &mut Ui) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(w, h));
    let plays = [30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0];
    ui.new_child(UiBuilder::new().max_rect(at(24.0, 24.0, 200.0, 104.0)))
        .add(
            Stat::new("Plays", "12,480")
                .moved("+8%", Tone::Good)
                .trend(&plays),
        );
    ui.new_child(UiBuilder::new().max_rect(at(240.0, 24.0, 200.0, 104.0)))
        .add(
            Stat::new("Errors", "3")
                .moved("-2", Tone::Bad)
                .trend(&plays)
                .colour(1),
        );
    ui.new_child(UiBuilder::new().max_rect(at(24.0, 144.0, 416.0, 210.0)))
        .add(
            BarChart::new(&[1055.0, 1456.0, 1255.0, 1858.0, 2310.0, 1657.0, 904.0])
                .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                .title("Plays this week"),
        );
    ui.new_child(UiBuilder::new().max_rect(at(24.0, 370.0, 416.0, 190.0)))
        .add(
            LineChart::new()
                .title("This month")
                .series("Shows", &[0.2, 0.28, 0.24, 0.4, 0.46, 0.6, 0.9])
                .series("Lights", &[0.5, 0.44, 0.52, 0.36, 0.3, 0.26, 0.22]),
        );
}

#[test]
fn charts_pass_the_check() {
    for mode in [Mode::Dark, Mode::Light] {
        let report = check(
            Options {
                size: vec2(464.0, 584.0),
                theme: Theme::default().mode(mode),
                both_directions: true,
            },
            screen,
        )
        .expect("checked");
        assert!(report.is_clean(), "{mode:?}: {}", report.json());
    }
}
