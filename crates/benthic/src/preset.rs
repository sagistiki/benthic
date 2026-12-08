//! A builder's preset: every choice of a look, as the kit's theme and the looks of the pieces that
//! have more than one. Its code is `benthic-preset`'s (`lilac-day-satin-round-bouncy-glass`).

use benthic_preset::{Colour, Light, Motion, PresetError, Words};

use crate::data::TableLook;
use crate::motion::Character;
use crate::navigation::ToolbarLook;
use crate::palette::Scheme;
use crate::shape::Softness;
use crate::theme::{Direction, Finish, Mode, Theme};
use crate::widgets::SegmentedLook;

/// A look as the site's builder makes it: the theme to install, and the looks to give the
/// segmented controls, tables and toolbars that take one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub theme: Theme,
    pub segmented: SegmentedLook,
    pub table: TableLook,
    pub toolbar: ToolbarLook,
}

impl Default for Preset {
    fn default() -> Preset {
        Preset::from_words(Words::default())
    }
}

impl Preset {
    /// Reads a code (`blue-night-soft-soft-snappy`, then `glass`, `rtl`, `block`, `hollow`,
    /// `floating` for what is on); the error names the word that is wrong and its place.
    pub fn from_code(code: &str) -> Result<Preset, PresetError> {
        benthic_preset::parse(code).map(Preset::from_words)
    }

    /// The code of this look. A theme whose scheme is not one of the kit's twelve is written
    /// as `blue`, and a theme set to read from the left as nothing (both read as the default).
    pub fn code(&self) -> String {
        self.words().code()
    }

    fn from_words(w: Words) -> Preset {
        let name = |c: Colour| {
            let word = c.word();
            Scheme::ALL
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(word))
                .map_or(Scheme::BLUE, |(_, s)| *s)
        };
        let theme = Theme {
            scheme: name(w.colour),
            mode: match w.light {
                Light::Night => Mode::Dark,
                Light::Day => Mode::Light,
                Light::System => Mode::System,
            },
            finish: match w.finish {
                benthic_preset::Finish::Soft => Finish::Soft,
                benthic_preset::Finish::Satin => Finish::Satin,
                benthic_preset::Finish::Clay => Finish::Clay,
            },
            softness: match w.softness {
                benthic_preset::Softness::Crisp => Softness::Crisp,
                benthic_preset::Softness::Soft => Softness::Soft,
                benthic_preset::Softness::Softer => Softness::Softer,
                benthic_preset::Softness::Round => Softness::Round,
            },
            character: match w.motion {
                Motion::Snappy => Character::Snappy,
                Motion::Bouncy => Character::Bouncy,
                Motion::Crisp => Character::Crisp,
            },
            floating_finish: w.glass.then_some(Finish::Glass),
            direction: if w.rtl {
                Direction::Rtl
            } else {
                Direction::Auto
            },
            ..Theme::default()
        };
        Preset {
            theme,
            segmented: if w.block {
                SegmentedLook::Block
            } else {
                SegmentedLook::Raised
            },
            table: if w.hollow {
                TableLook::Hollow
            } else {
                TableLook::Lines
            },
            toolbar: if w.floating {
                ToolbarLook::Floating
            } else {
                ToolbarLook::Plain
            },
        }
    }

    fn words(&self) -> Words {
        let t = &self.theme;
        let colour = Scheme::ALL
            .iter()
            .find(|(_, s)| *s == t.scheme)
            .and_then(|(n, _)| {
                Colour::ALL
                    .iter()
                    .copied()
                    .find(|c| n.eq_ignore_ascii_case(c.word()))
            })
            .unwrap_or(Colour::Blue);
        Words {
            colour,
            light: match t.mode {
                Mode::Dark => Light::Night,
                Mode::Light => Light::Day,
                Mode::System => Light::System,
            },
            finish: match t.finish {
                Finish::Satin => benthic_preset::Finish::Satin,
                Finish::Clay => benthic_preset::Finish::Clay,
                Finish::Soft | Finish::Glass => benthic_preset::Finish::Soft,
            },
            softness: match t.softness {
                Softness::Crisp => benthic_preset::Softness::Crisp,
                Softness::Soft => benthic_preset::Softness::Soft,
                Softness::Softer => benthic_preset::Softness::Softer,
                Softness::Round => benthic_preset::Softness::Round,
            },
            motion: match t.character {
                Character::Snappy => Motion::Snappy,
                Character::Bouncy => Motion::Bouncy,
                Character::Crisp => Motion::Crisp,
            },
            glass: t.floating_finish == Some(Finish::Glass),
            rtl: t.direction == Direction::Rtl,
            block: self.segmented == SegmentedLook::Block,
            hollow: self.table == TableLook::Hollow,
            floating: self.toolbar == ToolbarLook::Floating,
        }
    }
}
