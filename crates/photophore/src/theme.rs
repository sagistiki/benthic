//! The theme: the choices an app makes once, and the look drawing code reads every frame.

use egui::{Color32, Context, Id, Ui};

use crate::motion::{Character, SMOOTH, Spring, THEME};
use crate::palette::{Scheme, Tokens};
use crate::shape::Softness;

/// How a surface is lifted from the page. Sagi chose three (`docs/design-decisions.md` row 3).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Finish {
    /// A flat surface, a soft shadow, a line of light along its edge.
    #[default]
    Soft,
    /// The same, with a sheen from above.
    Satin,
    /// Surfaces of the page's own colour, pressed out of it.
    Clay,
    /// Glass (phase 5): a lens over what is beneath it. A finish of floating surfaces only:
    /// as the theme's `finish` it reaches only floating surfaces and the page stays `Soft`.
    /// Needs `photophore::glass::install`; without it a tinted card stands in.
    Glass,
}

/// Night or day.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Mode {
    /// As the operating system is; night when it does not say.
    #[default]
    System,
    Dark,
    Light,
}

/// Which side an interface starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Direction {
    /// By the system's language.
    #[default]
    Auto,
    Ltr,
    Rtl,
}

/// Whether a language tag (en-US, he-IL, ar, fa, ur, yi, ...) is written from the right.
pub fn rtl_language(tag: &str) -> bool {
    let language = tag.split(['-', '_', '.', '@']).next().unwrap_or("");
    [
        "he", "iw", "ar", "fa", "ur", "yi", "ji", "ps", "sd", "ug", "dv", "ckb",
    ]
    .iter()
    .any(|rtl| language.eq_ignore_ascii_case(rtl))
}

/// Whether the system's language is written from the right, asked once per context.
fn system_rtl(ctx: &Context) -> bool {
    let id = Id::unique("photophore-system-rtl");
    if let Some(rtl) = ctx.data(|d| d.get_temp::<bool>(id)) {
        return rtl;
    }
    let rtl = sys_locale::get_locale().is_some_and(|tag| rtl_language(&tag));
    ctx.data_mut(|d| d.insert_temp(id, rtl));
    rtl
}

/// Everything an app chooses about how it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub scheme: Scheme,
    pub finish: Finish,
    pub softness: Softness,
    pub mode: Mode,
    pub character: Character,
    /// Every spring becomes a short glide with no bounce.
    pub reduced_motion: bool,
    /// The finish of floating surfaces (toolbar, menu, dialog, toast, command palette). `None` follows `finish`.
    pub floating_finish: Option<Finish>,
    /// Which side the interface starts from.
    pub direction: Direction,
}

impl Default for Theme {
    fn default() -> Theme {
        Theme {
            scheme: Scheme::BLUE,
            finish: Finish::Soft,
            softness: Softness::Soft,
            mode: Mode::System,
            character: Character::Snappy,
            reduced_motion: false,
            floating_finish: None,
            direction: Direction::Auto,
        }
    }
}

impl Theme {
    /// A theme of this scheme; the rest as in `Default`.
    pub fn new(scheme: Scheme) -> Theme {
        Theme {
            scheme,
            ..Theme::default()
        }
    }
    pub fn finish(self, finish: Finish) -> Theme {
        Theme { finish, ..self }
    }
    pub fn floating_finish(self, finish: Finish) -> Theme {
        Theme {
            floating_finish: Some(finish),
            ..self
        }
    }
    pub fn softness(self, softness: Softness) -> Theme {
        Theme { softness, ..self }
    }
    pub fn mode(self, mode: Mode) -> Theme {
        Theme { mode, ..self }
    }
    pub fn character(self, character: Character) -> Theme {
        Theme { character, ..self }
    }
    pub fn reduced_motion(self, reduced: bool) -> Theme {
        Theme {
            reduced_motion: reduced,
            ..self
        }
    }
    pub fn direction(self, direction: Direction) -> Theme {
        Theme { direction, ..self }
    }
}

/// What drawing code reads: the theme as it is on screen this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub tokens: Tokens,
    pub finish: Finish,
    /// The theme's `floating_finish`, or its `finish` when that is `None`.
    pub floating_finish: Finish,
    pub softness: Softness,
    pub character: Character,
    pub reduced_motion: bool,
    /// 0 by day, 1 by night, in between while it changes.
    pub night: f32,
    /// The interface starts from the right.
    pub rtl: bool,
}

fn installed_id() -> Id {
    Id::unique("photophore-theme")
}

fn glide_id() -> Id {
    Id::unique("photophore-look")
}

/// Sets the theme. Safe to call every frame.
pub(crate) fn install(ctx: &Context, theme: Theme) {
    ctx.data_mut(|d| d.insert_temp(installed_id(), theme));
}

/// What was installed, or `Theme::default()`; its direction is the held one, if any.
pub(crate) fn installed(ctx: &Context) -> Theme {
    let theme: Theme = ctx.data(|d| d.get_temp(installed_id())).unwrap_or_default();
    match ctx.data(|d| d.get_temp::<Direction>(held_id())) {
        Some(direction) => theme.direction(direction),
        None => theme,
    }
}

fn held_id() -> Id {
    Id::unique("photophore-held-direction")
}

/// Holds the direction, whatever theme the app installs, until released with `None`:
/// for checks and previews that show an app's own screen from both sides.
pub fn hold_direction(ctx: &Context, direction: Option<Direction>) {
    ctx.data_mut(|d| match direction {
        Some(direction) => {
            d.insert_temp(held_id(), direction);
        }
        None => {
            d.remove::<Direction>(held_id());
        }
    });
}

const COLOURS: usize = 13;
const CHANNELS: usize = COLOURS * 4 + 1;

/// A set of tokens as numbers from 0 to 1, each of which can follow a spring.
fn channels(t: &Tokens) -> [f32; CHANNELS] {
    let colours = [
        t.bg,
        t.surface,
        t.raised,
        t.well,
        t.line,
        t.text,
        t.muted,
        t.accent,
        t.on_accent,
        t.second,
        t.third,
        t.edge_top,
        t.edge_bottom,
    ];
    let mut out = [0.0; CHANNELS];
    for (i, c) in colours.iter().enumerate() {
        for (k, v) in c.to_array().iter().enumerate() {
            out[i * 4 + k] = f32::from(*v) / 255.0;
        }
    }
    out[CHANNELS - 1] = t.shadow;
    out
}

fn tokens_of(c: &[f32; CHANNELS]) -> Tokens {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let colour = |i: usize| {
        Color32::from_rgba_premultiplied(
            byte(c[i * 4]),
            byte(c[i * 4 + 1]),
            byte(c[i * 4 + 2]),
            byte(c[i * 4 + 3]),
        )
    };
    Tokens {
        bg: colour(0),
        surface: colour(1),
        raised: colour(2),
        well: colour(3),
        line: colour(4),
        text: colour(5),
        muted: colour(6),
        accent: colour(7),
        on_accent: colour(8),
        second: colour(9),
        third: colour(10),
        edge_top: colour(11),
        edge_bottom: colour(12),
        shadow: c[CHANNELS - 1],
    }
}

/// The look on screen: night, and the scheme's day and night tokens, each channel on its own spring.
#[derive(Clone)]
struct Glide {
    pass: u64,
    night: Spring,
    day: [Spring; CHANNELS],
    dark: [Spring; CHANNELS],
}

impl Glide {
    fn at(scheme: &Scheme, night: f32) -> Glide {
        Glide {
            pass: u64::MAX,
            night: Spring::at(night),
            day: channels(&scheme.tokens(false)).map(Spring::at),
            dark: channels(&scheme.tokens(true)).map(Spring::at),
        }
    }

    fn tokens(&self) -> Tokens {
        let (day, dark) = (
            tokens_of(&self.day.map(|s| s.x)),
            tokens_of(&self.dark.map(|s| s.x)),
        );
        day.lerp(dark, self.night.x)
    }
}

/// The look this frame, gliding toward the installed theme.
pub(crate) fn look(ui: &Ui) -> Look {
    look_of(ui.ctx())
}

/// The same, from the context: for what draws on a layer of its own (a tooltip).
pub(crate) fn look_of(ctx: &Context) -> Look {
    let theme = installed(ctx);
    let dark = match theme.mode {
        Mode::Dark => true,
        Mode::Light => false,
        Mode::System => ctx.system_theme() != Some(egui::Theme::Light),
    };
    let night_target = if dark { 1.0 } else { 0.0 };
    let pass = ctx.cumulative_pass_nr();
    let mut glide = ctx
        .data(|d| d.get_temp::<Glide>(glide_id()))
        .unwrap_or_else(|| Glide::at(&theme.scheme, night_target));
    // However often it is asked for in one frame, the look moves once a frame.
    if glide.pass != pass {
        glide.pass = pass;
        let dt = ctx.input(|i| i.stable_dt);
        let (day, dark) = (
            channels(&theme.scheme.tokens(false)),
            channels(&theme.scheme.tokens(true)),
        );
        let mut resting = glide.night.step(night_target, dt, THEME);
        for i in 0..CHANNELS {
            resting &= glide.day[i].step(day[i], dt, SMOOTH);
            resting &= glide.dark[i].step(dark[i], dt, SMOOTH);
        }
        if !resting {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(glide_id(), glide.clone()));
    }
    Look {
        tokens: glide.tokens(),
        finish: match theme.finish {
            Finish::Glass => Finish::Soft,
            f => f,
        },
        floating_finish: theme.floating_finish.unwrap_or(theme.finish),
        softness: theme.softness,
        character: theme.character,
        reduced_motion: theme.reduced_motion,
        night: glide.night.x,
        rtl: match theme.direction {
            Direction::Ltr => false,
            Direction::Rtl => true,
            Direction::Auto => system_rtl(ctx),
        },
    }
}
