//! What the kit painted, recorded only while asked: each run of words, its ink, the colour
//! under it (when the kit knows it), its size, and how much of it was cut. `photophore-check`
//! reads it; controls themselves are read from AccessKit, which knows every one.

use std::sync::{Arc, Mutex};

use egui::{Color32, Context, Id, Pos2, Rect, vec2};

use crate::text::SetLine;

/// Words the kit painted.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRecord {
    pub rect: Rect,
    pub ink: Color32,
    /// The colour under the words, when the kit painted it; None over anything else.
    pub under: Option<Color32>,
    pub size: f32,
    /// Weight 600 and up.
    pub strong: bool,
    /// How many points of the line did not fit.
    pub cut: f32,
    pub text: String,
    /// The words of something switched off: exempt from contrast, as WCAG has it.
    pub inactive: bool,
    /// What of the screen they were painted within: only there is what lies around them seen.
    pub clip: Rect,
}

#[derive(Default)]
struct Recorder {
    on: bool,
    texts: Vec<TextRecord>,
}

type Shared = Arc<Mutex<Recorder>>;

fn recorder(ctx: &Context) -> Shared {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Shared>(Id::unique("photophore-record"))
            .clone()
    })
}

/// Starts recording.
pub fn start(ctx: &Context) {
    if let Ok(mut r) = recorder(ctx).lock() {
        r.on = true;
    }
}

/// Stops recording, and forgets what was kept.
pub fn stop(ctx: &Context) {
    if let Ok(mut r) = recorder(ctx).lock() {
        r.on = false;
        r.texts.clear();
    }
}

/// What was recorded since the last take, in the order it was painted.
pub fn take(ctx: &Context) -> Vec<TextRecord> {
    recorder(ctx)
        .lock()
        .map(|mut r| std::mem::take(&mut r.texts))
        .unwrap_or_default()
}

/// Whether recording is on (a cheap read for callers that would do work to record).
pub(crate) fn on(ctx: &Context) -> bool {
    recorder(ctx).lock().is_ok_and(|r| r.on)
}

/// Marks the words recorded last as those of something switched off.
pub(crate) fn last_inactive(ctx: &Context) {
    if let Ok(mut r) = recorder(ctx).lock()
        && let Some(t) = r.texts.last_mut()
    {
        t.inactive = true;
    }
}

/// Records words painted some other way.
pub(crate) fn push(ctx: &Context, record: TextRecord) {
    if let Ok(mut r) = recorder(ctx).lock()
        && r.on
    {
        r.texts.push(record);
    }
}

/// Records a line laid by `set_line`, painted with its top left at `at`, in `room` points of width.
#[allow(clippy::too_many_arguments)]
pub(crate) fn line(
    ctx: &Context,
    at: Pos2,
    line: &SetLine,
    ink: Color32,
    under: Option<Color32>,
    size: f32,
    strong: bool,
    room: f32,
) {
    if !on(ctx) {
        return;
    }
    let text: String = line
        .runs
        .iter()
        .map(|(_, g)| g.text().to_owned())
        .collect::<Vec<_>>()
        .join("");
    let text = if line.map.from_right {
        visual_to_typed(line)
    } else {
        text
    };
    let record = TextRecord {
        rect: egui::Rect::from_min_size(at, vec2(line.width, line.height)),
        ink,
        under,
        size,
        strong,
        cut: (line.width - room).max(0.0),
        text,
        inactive: false,
        clip: Rect::EVERYTHING,
    };
    if let Ok(mut r) = recorder(ctx).lock() {
        r.texts.push(record);
    }
}

/// The colour a line was laid in.
pub(crate) fn ink_of(line: &SetLine) -> Color32 {
    line.runs
        .first()
        .and_then(|(_, g)| g.job.sections.first().map(|s| s.format.color))
        .unwrap_or(Color32::PLACEHOLDER)
}

/// The size a line was laid at, and whether it is strong (weight 600 and up).
pub(crate) fn font_of(line: &SetLine) -> (f32, bool) {
    line.runs
        .first()
        .and_then(|(_, g)| g.job.sections.first().map(|s| s.format.font_id.clone()))
        .map_or((0.0, false), |f| {
            let strong =
                matches!(&f.family, egui::FontFamily::Name(n) if n.as_ref() != "photophore-400");
            (f.size, strong)
        })
}

/// The words of a line set from the right, back in the order they were typed.
fn visual_to_typed(line: &SetLine) -> String {
    let mut runs: Vec<String> = line.runs.iter().map(|(_, g)| g.text().to_owned()).collect();
    runs.reverse();
    runs.join("")
}
