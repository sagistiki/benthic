//! The file drop (Dashed, row 54): a dashed hollow with an upload icon and the app's words;
//! a file over the window turns the dashes and the icon to the accent and the words to the
//! app's "drop" words. Dropped files are taken by the zone under the pointer (or by the zone
//! when the pointer is not known).

use egui::{
    DroppedFileHandle, Id, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::button::accent_text;
use super::control::hollow;
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::text::{TextStyle, install_fonts, set_line};

const RADIUS: f32 = 18.0;
/// The dashes: along the outline shrunk by 3 (radius 15), 1.5 wide, 7 long with gaps of 5.
const DASH_IN: f32 = 3.0;
const DASH_RADIUS: f32 = 15.0;
const DASH: f32 = 7.0;
const DASH_GAP: f32 = 5.0;

/// What the zone took this frame.
pub struct Dropped {
    pub files: Vec<DroppedFileHandle>,
    /// Its choose words were clicked: the app opens its own file chooser.
    pub choose: bool,
    /// A file is over the window.
    pub over: bool,
    pub response: Response,
}

/// `let d = FileDrop::new("Drop files here", "Drop to add").choose("or choose files").show(ui);`
pub struct FileDrop<'a> {
    prompt: &'a str,
    over: &'a str,
    choose: Option<&'a str>,
    height: f32,
}

impl<'a> FileDrop<'a> {
    /// The words at rest, and with a file over it.
    pub fn new(prompt: &'a str, over: &'a str) -> Self {
        Self {
            prompt,
            over,
            choose: None,
            height: 190.0,
        }
    }
    /// The accent words under the prompt, a button that asks the app to choose files.
    pub fn choose(self, words: &'a str) -> Self {
        Self {
            choose: Some(words),
            ..self
        }
    }
    /// Its height (190 by default).
    pub fn height(self, height: f32) -> Self {
        Self { height, ..self }
    }

    pub fn show(self, ui: &mut Ui) -> Dropped {
        let size = vec2(ui.available_width(), self.height);
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }

    fn draw(&self, ui: &mut Ui, id: Id, rect: Rect) -> Dropped {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let over = ctx.input(|i| !i.raw.hovered_files.is_empty());
        // How many zones there are: counted as they are drawn, the last frame's count kept.
        let zones = zones(&ctx);
        // Dropped here: under the pointer, or, when the pointer is not known (an OS drag sends
        // no moves), only when this is the one zone; with more, the files stay for the app.
        let here = match ctx.input(|i| i.pointer.latest_pos()) {
            Some(p) => rect.contains(p),
            None => zones <= 1,
        };
        let files = if here {
            ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files))
        } else {
            Vec::new()
        };
        let response = ui.interact(rect, id, Sense::hover());
        let name = self.prompt.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, name.clone()));
        let accent = accent_text(&look);
        let ink = if over { accent } else { t.muted };
        let mut choose = false;
        if ui.is_rect_visible(rect) {
            let fill = if over {
                mix(t.well, t.accent, 0.08)
            } else {
                t.well
            };
            hollow(ui, &look, rect, RADIUS, fill);
            let mut line = outline(rect.shrink(DASH_IN), DASH_RADIUS, look.softness);
            if let Some(first) = line.first().copied() {
                line.push(first);
            }
            ui.painter().extend(Shape::dashed_line(
                &line,
                Stroke::new(1.5, ink),
                DASH,
                DASH_GAP,
            ));
            let c = rect.center();
            Icon::new("upload").paint_on(
                ui.painter(),
                Rect::from_center_size(c - vec2(0.0, 26.0), Vec2::splat(28.0)),
                ink,
                false,
            );
            let words = if over { self.over } else { self.prompt };
            words_at(
                ui,
                id.with("prompt"),
                words,
                TextStyle::Body,
                t.text,
                fill,
                c + vec2(0.0, 12.0),
            );
            if !over && let Some(c_words) = self.choose {
                let r = words_at(
                    ui,
                    id.with("choose-words"),
                    c_words,
                    TextStyle::Label,
                    accent,
                    fill,
                    c + vec2(0.0, 36.0),
                );
                let hit = Rect::from_center_size(
                    r.center(),
                    vec2(r.width() + 16.0, 24.0f32.max(r.height())),
                );
                let b = ui.interact(hit, id.with("photophore-drop-choose"), Sense::click());
                if b.has_focus() {
                    super::focus_ring(ui, &look, hit, 8.0);
                }
                if b.hovered() {
                    ui.painter().line_segment(
                        [pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())],
                        Stroke::new(1.0, accent),
                    );
                }
                let n = c_words.to_owned();
                b.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, n.clone()));
                choose = b.clicked();
            }
        }
        Dropped {
            files,
            choose,
            over,
            response,
        }
    }
}

/// Paints `words` centred on `at`, records them, names them; returns where they stand.
fn words_at(
    ui: &Ui,
    id: Id,
    words: &str,
    style: TextStyle,
    ink: egui::Color32,
    under: egui::Color32,
    at: egui::Pos2,
) -> Rect {
    let line = set_line(ui.ctx(), words, &style.font_id(), ink, None);
    let r = Rect::from_center_size(at, vec2(line.width, line.height));
    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        ui.painter()
            .galley(pos2(r.left() + dx, r.top()), galley.clone(), ink);
    }
    crate::record::line(
        ui.ctx(),
        r.min,
        &line,
        ink,
        Some(under),
        style.size(),
        matches!(style, TextStyle::Label),
        line.width,
    );
    if style != TextStyle::Label {
        let n = words.to_owned();
        ui.interact(r, id, Sense::hover())
            .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, n.clone()));
    }
    r
}

impl Piece for FileDrop<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(max.x.max(0.0), self.height)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let d = self.draw(ui, id, rect);
        if !d.files.is_empty() {
            ui.ctx()
                .data_mut(|m| m.insert_temp(id.with("photophore-drop-files"), d.files));
        }
    }
}

impl FileDrop<'_> {
    /// The files a `FileDrop` shown as a `Piece` under `id` took (once).
    pub fn take(ctx: &egui::Context, id: Id) -> Vec<DroppedFileHandle> {
        ctx.data_mut(|m| {
            m.remove_temp::<Vec<DroppedFileHandle>>(id.with("photophore-drop-files"))
                .unwrap_or_default()
        })
    }
}

/// Counts this zone, and says how many zones the last frame drew.
fn zones(ctx: &egui::Context) -> usize {
    #[derive(Clone, Copy, Default)]
    struct Count {
        frame: u64,
        now: usize,
        last: usize,
    }
    let frame = ctx.cumulative_frame_nr();
    let key = Id::unique("photophore-drop-zones");
    ctx.data_mut(|d| {
        let c = d.get_temp_mut_or_default::<Count>(key);
        if c.frame != frame {
            c.last = c.now;
            c.now = 0;
            c.frame = frame;
        }
        c.now += 1;
        c.last.max(c.now)
    })
}
