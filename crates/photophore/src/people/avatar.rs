//! A person as a disc: initials on a tint of their colour (Disc, row 39), a dot for who is
//! here now, and a group drawn one over the other with how many more.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{
    Color32, ColorImage, Context, Id, Pos2, Rect, Response, Sense, TextureHandle, TextureOptions,
    Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use crate::palette::{Scheme, contrast, mix};
use crate::text::paint_line_centred;
use crate::theme::Look;

/// A name, or anything written down, as a number: the same text always gives the same number,
/// in every run and on every machine (FNV-1a, as the approved avatar engine has it).
pub fn seed_of(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// A name's initials: the first letters of its first and last words, or the first two of a
/// single word, as capitals; "?" for no name.
pub fn initials_of(name: &str) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let words: Vec<&str> = name.split_whitespace().collect();
    // Whole letters (a flag, a joined emoji, a letter with its points), not single chars.
    let first = |w: &str| w.graphemes(true).next().map(str::to_owned);
    let letters: Vec<String> = match words.as_slice() {
        [] => return "?".to_owned(),
        [one] => one.graphemes(true).take(2).map(str::to_owned).collect(),
        [a, .., b] => first(a).into_iter().chain(first(b)).collect(),
    };
    letters
        .concat()
        .chars()
        .flat_map(char::to_uppercase)
        .collect()
}

/// Black or white, whichever reads better on `ground`.
fn clearer_on(ground: Color32) -> Color32 {
    if contrast(Color32::BLACK, ground) >= contrast(Color32::WHITE, ground) {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// The green of who is here now.
const HERE: Color32 = Color32::from_rgb(0x60, 0xd3, 0x94);

/// `Avatar::of_name("Maya Cohen").size(40.0).here(true)`.
#[derive(Clone, Debug)]
pub struct Avatar {
    initials: String,
    /// Read aloud: the name when there is one, else the initials.
    name: String,
    colour: Option<Color32>,
    size: f32,
    here: bool,
    ground: Option<Color32>,
    /// A blob character (row 41) instead of initials.
    blob: Option<u64>,
    /// The app's words for being here now, read after the name.
    here_label: Option<String>,
}

/// Most blob textures kept at once; the least recently drawn go first.
const BLOBS: usize = 256;

#[derive(Default)]
struct Blobs {
    kept: HashMap<(u64, u32), (TextureHandle, u64)>,
    tick: u64,
}

fn blob_texture(ctx: &Context, seed: u64, side: u32) -> Option<TextureHandle> {
    let shared = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Blobs>>>(Id::unique("photophore-blob-textures"))
            .clone()
    });
    let mut t = shared.lock().ok()?;
    t.tick += 1;
    let tick = t.tick;
    if let Some((handle, used)) = t.kept.get_mut(&(seed, side)) {
        *used = tick;
        return Some(handle.clone());
    }
    let rgba = super::blob_rgba(seed, side);
    let image = ColorImage::from_rgba_premultiplied([side as usize, side as usize], &rgba);
    let handle = ctx.load_texture(
        format!("photophore-blob-{seed:x}-{side}"),
        image,
        TextureOptions::LINEAR,
    );
    t.kept.insert((seed, side), (handle.clone(), tick));
    if t.kept.len() > BLOBS {
        let mut by_age: Vec<((u64, u32), u64)> =
            t.kept.iter().map(|(k, (_, u))| (*k, *u)).collect();
        by_age.sort_by_key(|(_, u)| *u);
        for (old, _) in by_age.into_iter().take(t.kept.len() - BLOBS) {
            t.kept.remove(&old);
        }
    }
    Some(handle)
}

impl Avatar {
    /// Initials as given, the colour from them.
    pub fn initials(initials: &str) -> Self {
        Self {
            initials: initials.to_owned(),
            name: initials.to_owned(),
            colour: None,
            size: 32.0,
            here: false,
            ground: None,
            blob: None,
            here_label: None,
        }
    }
    /// A blob character made from a number: always the same one for the same number.
    /// Read aloud by the name the app gives it (`.name(..)`); nothing of the kit's own.
    pub fn blob(seed: u64) -> Self {
        Self {
            blob: Some(seed),
            ..Self::initials("")
        }
    }
    /// What it is read aloud as: the person's name.
    pub fn name(self, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            ..self
        }
    }
    /// The app's words for being here now ("here now"), read after the name while `here`.
    pub fn here_label(self, words: &str) -> Self {
        Self {
            here_label: Some(words.to_owned()),
            ..self
        }
    }
    /// What a screen reader hears: the name, and being here in the app's words.
    fn spoken(&self) -> String {
        match (&self.here_label, self.here) {
            (Some(words), true) if !self.name.is_empty() => format!("{}, {words}", self.name),
            (Some(words), true) => words.clone(),
            _ => self.name.clone(),
        }
    }
    /// A blob character from a name: the same name keeps its face.
    pub fn blob_of(name: &str) -> Self {
        Self {
            blob: Some(seed_of(name)),
            name: name.to_owned(),
            ..Self::initials("")
        }
    }
    /// A person by name: the initials and the colour come from it, always the same.
    pub fn of_name(name: &str) -> Self {
        Self {
            initials: initials_of(name),
            name: name.to_owned(),
            ..Self::initials("")
        }
    }
    /// Their own colour, instead of the one from the name.
    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }
    /// The disc's side in points (the board's 24, 32, 40, 56; 32 by default).
    pub fn size(self, size: f32) -> Self {
        Self { size, ..self }
    }
    /// Here now: a green dot at the bottom end.
    pub fn here(self, here: bool) -> Self {
        Self { here, ..self }
    }
    /// What it sits on (the page by default; a card's surface on a card).
    pub fn on(self, ground: Color32) -> Self {
        Self {
            ground: Some(ground),
            ..self
        }
    }
    /// Its colour: its own, or one of the eleven from its name.
    pub fn colour_of(&self) -> Color32 {
        self.colour.unwrap_or_else(|| {
            let palette = Scheme::PALETTE;
            palette[(seed_of(&self.name) % palette.len() as u64) as usize]
                .1
                .colour()
        })
    }

    fn side(&self) -> f32 {
        if self.size.is_finite() {
            self.size.clamp(8.0, 512.0)
        } else {
            32.0
        }
    }

    /// Paints it centred at `c`.
    pub(crate) fn paint(&self, ui: &Ui, look: &Look, c: Pos2, ground: Color32) {
        let painter = ui.painter();
        let size = self.side();
        let night = look.night;
        if let Some(seed) = self.blob {
            let side = (size * ui.ctx().pixels_per_point())
                .round()
                .clamp(1.0, 1024.0) as u32;
            if let Some(texture) = blob_texture(ui.ctx(), seed, side) {
                painter.image(
                    texture.id(),
                    Rect::from_center_size(c, Vec2::splat(size)),
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            self.paint_here(ui, look, c, ground);
            return;
        }
        let hue = self.colour_of();
        let fill = mix(ground, hue, 0.24 + 0.10 * night);
        painter.circle_filled(c, size / 2.0, fill);
        let ink = mix(
            mix(hue, Color32::BLACK, 0.4),
            mix(hue, Color32::WHITE, 0.45),
            night,
        );
        // The board's ink, deepened (toward black by day, white by night) where it would not
        // read at 4.5:1 on the disc.
        let toward = clearer_on(fill);
        let mut ink = ink;
        let mut k = 0.0;
        while contrast(ink, fill) < 4.5 && k < 1.0 {
            k += 0.05;
            ink = mix(ink, toward, k);
        }
        paint_line_centred(
            painter,
            c,
            &self.initials,
            (size * 0.36).max(9.5),
            700,
            ink,
            Some(fill),
        );
        self.paint_here(ui, look, c, ground);
    }

    /// The green dot of who is here now, at the bottom end.
    fn paint_here(&self, ui: &Ui, look: &Look, c: Pos2, ground: Color32) {
        let (painter, size, night) = (ui.painter(), self.side(), look.night);
        if self.here {
            let d = (size * 0.28).max(8.0);
            let off = size / 2.0 - d * 0.36;
            let end = if look.rtl { -1.0 } else { 1.0 };
            let at = c + vec2(end * off, off);
            painter.circle_filled(at, d / 2.0 + 2.0, ground);
            painter.circle_filled(
                at,
                d / 2.0,
                mix(mix(HERE, Color32::BLACK, 0.15), HERE, night),
            );
        }
    }
}

impl Widget for Avatar {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.side();
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            let ground = self.ground.unwrap_or(look.tokens.bg);
            self.paint(ui, &look, rect.center(), ground);
        }
        let name = self.spoken();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, name.clone()));
        response
    }
}

/// People one over the other, the first at the reading start, and how many more:
/// `AvatarGroup::new(&team).most(4)`.
pub struct AvatarGroup<'a> {
    people: &'a [Avatar],
    most: usize,
    size: f32,
    ground: Option<Color32>,
}

impl<'a> AvatarGroup<'a> {
    pub fn new(people: &'a [Avatar]) -> Self {
        Self {
            people,
            most: 4,
            size: 36.0,
            ground: None,
        }
    }
    /// How many are drawn before "+N" (4 by default).
    pub fn most(self, most: usize) -> Self {
        Self {
            most: most.max(1),
            ..self
        }
    }
    pub fn size(self, size: f32) -> Self {
        Self { size, ..self }
    }
    pub fn on(self, ground: Color32) -> Self {
        Self {
            ground: Some(ground),
            ..self
        }
    }
}

impl Widget for AvatarGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = if self.size.is_finite() {
            self.size.clamp(8.0, 512.0)
        } else {
            36.0
        };
        // The board: 36 in rings of 40, 26 apart.
        let (ring, step) = (size * 40.0 / 36.0, size * 26.0 / 36.0);
        // (One more than the most is drawn, not counted: "+1" would take its place.)
        let shown = if self.people.len() <= self.most + 1 {
            self.people.len()
        } else {
            self.most
        };
        let more = self.people.len() - shown;
        let count = shown + usize::from(more > 0);
        let width = if count == 0 {
            0.0
        } else {
            ring + step * (count - 1) as f32
        };
        let (rect, response) = ui.allocate_exact_size(vec2(width, ring), Sense::hover());
        let look = crate::look(ui);
        let ground = self.ground.unwrap_or(look.tokens.bg);
        // The k-th place from the reading start.
        let place = |k: usize| {
            let from_start = ring / 2.0 + step * k as f32;
            let x = if look.rtl {
                rect.right() - from_start
            } else {
                rect.left() + from_start
            };
            pos2(x, rect.center().y)
        };
        for (k, person) in self.people.iter().take(shown).enumerate() {
            let c = place(k);
            ui.painter().circle_filled(c, ring / 2.0, ground);
            person.clone().size(size).paint(ui, &look, c, ground);
            let id = response.id.with(("person", k));
            let name = person.spoken();
            ui.interact(
                Rect::from_center_size(c, Vec2::splat(size)),
                id,
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, name.clone()));
        }
        if more > 0 {
            let c = place(shown);
            ui.painter().circle_filled(c, ring / 2.0, ground);
            ui.painter()
                .circle_filled(c, size / 2.0, mix(ground, look.tokens.text, 0.12));
            let words = format!("+{more}");
            let plate = mix(ground, look.tokens.text, 0.12);
            let ink = if contrast(look.tokens.text, plate) >= 4.5 {
                look.tokens.text
            } else {
                clearer_on(plate)
            };
            paint_line_centred(ui.painter(), c, &words, size / 3.0, 700, ink, Some(plate));
            ui.interact(
                Rect::from_center_size(c, Vec2::splat(size)),
                response.id.with("more"),
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words.clone()));
        }
        response
    }
}
