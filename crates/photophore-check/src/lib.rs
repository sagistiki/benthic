//! Renders a screen built with Photophore without a window, in both directions, and reports
//! what is wrong with it: text that does not read, hit areas too small, spacing off the scale,
//! text cut short, controls on top of each other, controls without a name, and a modal dialog
//! (a dialog, a sheet, the command palette) open while the focus is not in it. Floating things
//! are checked when the screen opens them itself.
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
    /// The part of it that can be seen (not scrolled or clipped away).
    pub seen: Rect,
    pub role: Role,
    pub name: String,
    pub enabled: bool,
    /// Inside a table: the table's node, and the row's it is in (none in the header), as their
    /// ids are written. One table's rows repeat a row apart by design.
    pub in_table: Option<(String, Option<String>)>,
}

const CONTROLS: [Role; 12] = [
    Role::Button,
    Role::CheckBox,
    Role::Switch,
    Role::RadioButton,
    Role::Slider,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::ComboBox,
    Role::Link,
    Role::Tab,
    Role::TreeItem,
    Role::SpinButton,
];

/// Checks `screen`. An error when the screen panics.
pub fn check(
    options: Options,
    screen: impl FnMut(&mut Ui) + Clone + 'static,
) -> Result<Report, String> {
    let mut report = Report::default();
    let usable = |v: f32| v.is_finite() && v >= 1.0;
    if !(usable(options.size.x) && usable(options.size.y)) {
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
                    // (The screen may install its own theme: the direction stays the check's.)
                    photophore::theme::hold_direction(ui.ctx(), Some(theme.direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    screen(ui);
                });
            photophore::record::start(&harness.ctx);
            harness.run_steps(4);
            let _ = photophore::record::take(&harness.ctx);
            harness.run_steps(1);
            let texts = photophore::record::take(&harness.ctx);
            let ctx = harness.ctx.clone();
            let controls: Vec<Control> = harness
                .query_all(By::new().predicate(|n| CONTROLS.contains(&n.role())))
                .map(|n| Control {
                    rect: n.rect(),
                    seen: seen(&ctx, &n),
                    role: n.accesskit_node().role(),
                    name: n.accesskit_node().label().unwrap_or_default(),
                    enabled: !n.accesskit_node().is_disabled(),
                    in_table: {
                        let mut up = n.accesskit_node().parent();
                        let (mut row, mut found) = (None, None);
                        while let Some(p) = up {
                            if p.role() == Role::Row && row.is_none() {
                                row = Some(format!("{:?}", p.id()));
                            }
                            if p.role() == Role::Table {
                                found = Some((format!("{:?}", p.id()), row));
                                break;
                            }
                            up = p.parent();
                        }
                        found
                    },
                })
                .filter(|c| c.seen.is_positive())
                .collect();
            let labels: Vec<(Rect, String)> = harness
                .query_all(By::new().predicate(|n| n.role() == Role::Label))
                .map(|n| {
                    // (egui keeps a label's words as its value.)
                    let node = n.accesskit_node();
                    let words = node.value().or_else(|| node.label()).unwrap_or_default();
                    (seen(&ctx, &n), words)
                })
                .filter(|(r, _)| r.is_positive())
                .collect();
            // Modal dialogs on screen, and where the focus is.
            let dialogs: Vec<(Rect, String)> = harness
                .query_all(
                    By::new().predicate(|n| matches!(n.role(), Role::Dialog | Role::AlertDialog)),
                )
                .map(|n| (n.rect(), n.accesskit_node().label().unwrap_or_default()))
                .filter(|(r, _)| r.is_positive())
                .collect();
            let focus: Option<Rect> = harness
                .query_all(By::new().predicate(|n| n.is_focused()))
                .map(|n| n.rect())
                .next();
            let picture = harness.render().map_err(|e| e.to_string())?;
            Ok::<_, String>((texts, controls, labels, picture, dialogs, focus))
        }));
        let (texts, controls, labels, picture, dialogs, focus) = match run {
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
            .extend(judge::judge(name, &texts, &controls, &labels, &picture));
        report
            .findings
            .extend(judge::dialog_focus(name, &dialogs, focus));
        report.pictures.push((name, picture));
    }
    report.sort();
    Ok(report)
}

/// The part of a node egui can still be reached at: its rect cut by what clips it (a scroll view).
fn seen(ctx: &egui::Context, node: &egui_kittest::Node<'_>) -> Rect {
    let rect = node.rect();
    let (id, _) = node.accesskit_node().locate();
    if id.0 == 0 {
        return rect;
    }
    // SAFETY: not about memory. egui made this AccessKit id from its own (high-entropy) widget id,
    // which is what this turns it back into.
    #[allow(unsafe_code)]
    let id = unsafe { egui::Id::from_high_entropy_bits(id.0) };
    ctx.read_response(id)
        .map_or(rect, |r| r.interact_rect.intersect(rect))
}
