//! Renders a screen built with Photophore without a window, in both directions, and reports
//! what is wrong with it: text that does not read, hit areas too small, spacing off the scale,
//! text cut short, controls on top of each other, controls without a name.
//!
//! ```no_run
//! let report = photophore_check::check(Default::default(), |ui| {
//!     ui.add(photophore::widgets::Button::new("Save"));
//! }).unwrap();
//! println!("{}", report.json());
//! ```

mod judge;
mod report;

use std::panic::{AssertUnwindSafe, catch_unwind};

use egui::accesskit::Role;
use egui::{Rect, Ui, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use photophore::theme::{Direction, Theme};

pub use report::{Finding, Kind, Report};

/// What to check, and how.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The screen's size in points.
    pub size: Vec2,
    /// The theme; its direction is set by the check.
    pub theme: Theme,
    /// Checked from the left and from the right.
    pub both_directions: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            size: vec2(900.0, 640.0),
            theme: Theme::default(),
            both_directions: true,
        }
    }
}

/// A control as AccessKit tells it.
#[derive(Clone, Debug)]
pub(crate) struct Control {
    pub rect: Rect,
    pub role: Role,
    pub name: String,
    pub enabled: bool,
}

const CONTROLS: [Role; 9] = [
    Role::Button,
    Role::CheckBox,
    Role::Switch,
    Role::RadioButton,
    Role::Slider,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::ComboBox,
    Role::Link,
];

/// Checks `screen`. An error when the screen panics.
pub fn check(
    options: Options,
    screen: impl FnMut(&mut Ui) + Clone + 'static,
) -> Result<Report, String> {
    let mut report = Report::default();
    if !(options.size.x >= 1.0 && options.size.y >= 1.0)
        || !options.size.x.is_finite()
        || !options.size.y.is_finite()
    {
        return Ok(report);
    }
    let size = options.size.min(vec2(4096.0, 4096.0));
    let directions: &[(&'static str, Direction)] = if options.both_directions {
        &[("ltr", Direction::Ltr), ("rtl", Direction::Rtl)]
    } else {
        &[("ltr", Direction::Ltr)]
    };
    for (name, direction) in directions {
        let theme = options.theme.direction(*direction);
        let mut screen = screen.clone();
        let run = catch_unwind(AssertUnwindSafe(|| {
            let mut harness = Harness::builder()
                .with_size(size)
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(move |ui| {
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    screen(ui);
                });
            photophore::record::start(&harness.ctx);
            harness.run_steps(4);
            let _ = photophore::record::take(&harness.ctx);
            harness.run_steps(1);
            let texts = photophore::record::take(&harness.ctx);
            let controls: Vec<Control> = harness
                .query_all(By::new().predicate(|n| CONTROLS.contains(&n.role())))
                .map(|n| Control {
                    rect: n.rect(),
                    role: n.accesskit_node().role(),
                    name: n.accesskit_node().label().unwrap_or_default(),
                    enabled: !n.accesskit_node().is_disabled(),
                })
                .collect();
            let picture = harness.render().map_err(|e| e.to_string())?;
            Ok::<_, String>((texts, controls, picture))
        }));
        let (texts, controls, picture) = match run {
            Ok(Ok(found)) => found,
            Ok(Err(e)) => return Err(e),
            Err(panic) => {
                let why = panic
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| panic.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "the screen panicked".to_owned());
                return Err(why);
            }
        };
        report
            .findings
            .extend(judge::judge(name, &texts, &controls, &picture));
        report.pictures.push((name, picture));
    }
    report.sort();
    Ok(report)
}
