//! The preset codes of Benthic's builder and CLI.
//!
//! A code names every choice of a look: the colour set, the light, the finish, the softness
//! and the motion, always in that order (so "crisp" is read by its place: a softness fourth, a
//! motion fifth), then a word for each switch that is not at its default (`glass`, `rtl`,
//! `block`, `hollow`, `floating`) in any order. For example `lilac-day-satin-round-bouncy-glass`.

use std::fmt;

macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($variant:ident => $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }
        impl $name {
            /// Every value, in the builder's order.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            /// The value's word in a code.
            pub fn word(self) -> &'static str {
                match self { $($name::$variant => $word),+ }
            }
            fn from_word(word: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|v| v.word() == word)
            }
        }
    };
}

words!(
    /// The colour set: the kit's eleven colours and Mono.
    Colour {
        Blue => "blue", Purple => "purple", Lilac => "lilac", Pink => "pink", Rose => "rose",
        Red => "red", Yellow => "yellow", Banana => "banana", Green => "green", Mint => "mint",
        Sky => "sky", Mono => "mono",
    }
);
words!(
    /// Night, day, or as the system is.
    Light { Night => "night", Day => "day", System => "system" }
);
words!(
    /// How surfaces are lifted from the page.
    Finish { Soft => "soft", Satin => "satin", Clay => "clay" }
);
words!(
    /// How round the corners are.
    Softness { Crisp => "crisp", Soft => "soft", Softer => "softer", Round => "round" }
);
words!(
    /// The character of the springs.
    Motion { Snappy => "snappy", Bouncy => "bouncy", Crisp => "crisp" }
);

/// Every choice a code holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Words {
    pub colour: Colour,
    pub light: Light,
    pub finish: Finish,
    pub softness: Softness,
    pub motion: Motion,
    /// Glass on floating surfaces.
    pub glass: bool,
    /// The interface read from the right.
    pub rtl: bool,
    /// Segmented controls as a block of the accent.
    pub block: bool,
    /// Tables sunk into the page.
    pub hollow: bool,
    /// Toolbars floating over the work.
    pub floating: bool,
}

impl Default for Words {
    fn default() -> Words {
        Words {
            colour: Colour::Blue,
            light: Light::Night,
            finish: Finish::Soft,
            softness: Softness::Soft,
            motion: Motion::Snappy,
            glass: false,
            rtl: false,
            block: false,
            hollow: false,
            floating: false,
        }
    }
}

impl Words {
    /// The code of these choices: the five main words, then the switches that are on.
    pub fn code(&self) -> String {
        let mut parts = vec![
            self.colour.word(),
            self.light.word(),
            self.finish.word(),
            self.softness.word(),
            self.motion.word(),
        ];
        for (on, word) in self.switches() {
            if on {
                parts.push(word);
            }
        }
        parts.join("-")
    }

    fn switches(&self) -> [(bool, &'static str); 5] {
        [
            (self.glass, "glass"),
            (self.rtl, "rtl"),
            (self.block, "block"),
            (self.hollow, "hollow"),
            (self.floating, "floating"),
        ]
    }
}

/// Why a code could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetError {
    /// The code ends before this choice.
    Missing(&'static str),
    /// A word that is not one of the choices its place holds (`place` counts from 1).
    Unknown {
        word: String,
        place: usize,
        expected: &'static str,
    },
    /// A switch named twice.
    Repeated(String),
}

impl fmt::Display for PresetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PresetError::Missing(what) => write!(f, "the code ends before the {what}"),
            PresetError::Unknown {
                word,
                place,
                expected,
            } => write!(f, "word {place}, \"{word}\", is not {expected}"),
            PresetError::Repeated(word) => write!(f, "\"{word}\" is named twice"),
        }
    }
}

impl std::error::Error for PresetError {}

const MAIN: [(&str, &str); 5] = [
    (
        "colour",
        "a colour set: blue, purple, lilac, pink, rose, red, yellow, banana, green, mint, sky or mono",
    ),
    ("light", "a light: night, day or system"),
    ("finish", "a finish: soft, satin or clay"),
    ("softness", "a softness: crisp, soft, softer or round"),
    ("motion", "a motion: snappy, bouncy or crisp"),
];
const SWITCHES: &str = "a switch: glass, rtl, block, hollow or floating";

/// Reads a code; spaces around it, capitals and empty words (a trailing dash) are forgiven.
pub fn parse(code: &str) -> Result<Words, PresetError> {
    let lower = code.trim().to_lowercase();
    let words: Vec<&str> = lower
        .split('-')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .collect();
    let at = |i: usize| words.get(i).copied().ok_or(PresetError::Missing(MAIN[i].0));
    let unknown = |i: usize, expected: &'static str| PresetError::Unknown {
        word: words[i].to_string(),
        place: i + 1,
        expected,
    };
    let mut out = Words {
        colour: Colour::from_word(at(0)?).ok_or_else(|| unknown(0, MAIN[0].1))?,
        light: Light::from_word(at(1)?).ok_or_else(|| unknown(1, MAIN[1].1))?,
        finish: Finish::from_word(at(2)?).ok_or_else(|| unknown(2, MAIN[2].1))?,
        softness: Softness::from_word(at(3)?).ok_or_else(|| unknown(3, MAIN[3].1))?,
        motion: Motion::from_word(at(4)?).ok_or_else(|| unknown(4, MAIN[4].1))?,
        ..Words::default()
    };
    for i in 5..words.len() {
        let flag = match words[i] {
            "glass" => &mut out.glass,
            "rtl" => &mut out.rtl,
            "block" => &mut out.block,
            "hollow" => &mut out.hollow,
            "floating" => &mut out.floating,
            _ => return Err(unknown(i, SWITCHES)),
        };
        if *flag {
            return Err(PresetError::Repeated(words[i].to_string()));
        }
        *flag = true;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_words() -> Vec<Words> {
        let mut out = Vec::new();
        for &colour in Colour::ALL {
            for &light in Light::ALL {
                for &finish in Finish::ALL {
                    for &softness in Softness::ALL {
                        for &motion in Motion::ALL {
                            for bits in 0..32u8 {
                                out.push(Words {
                                    colour,
                                    light,
                                    finish,
                                    softness,
                                    motion,
                                    glass: bits & 1 != 0,
                                    rtl: bits & 2 != 0,
                                    block: bits & 4 != 0,
                                    hollow: bits & 8 != 0,
                                    floating: bits & 16 != 0,
                                });
                            }
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_preset_round_trips() {
        for w in all_words() {
            assert_eq!(parse(&w.code()), Ok(w), "{}", w.code());
        }
    }

    #[test]
    fn the_codes_read_as_the_spec_says() {
        assert_eq!(Words::default().code(), "blue-night-soft-soft-snappy");
        let w = parse("lilac-day-satin-round-bouncy-glass-block").unwrap();
        assert_eq!(
            (w.colour, w.light, w.finish, w.softness, w.motion),
            (
                Colour::Lilac,
                Light::Day,
                Finish::Satin,
                Softness::Round,
                Motion::Bouncy
            )
        );
        assert!(w.glass && w.block && !w.rtl && !w.hollow && !w.floating);
        assert_eq!(w.code(), "lilac-day-satin-round-bouncy-glass-block");
    }

    #[test]
    fn crisp_is_read_by_its_place() {
        let w = parse("blue-night-soft-crisp-crisp").unwrap();
        assert_eq!(w.softness, Softness::Crisp);
        assert_eq!(w.motion, Motion::Crisp);
    }

    #[test]
    fn forgiving_and_named_errors() {
        assert_eq!(
            parse(" Blue-Night-Soft-Soft-Snappy- "),
            Ok(Words::default())
        );
        assert_eq!(parse("blue-night"), Err(PresetError::Missing("finish")));
        match parse("blue-night-soft-crispy-snappy") {
            Err(PresetError::Unknown { word, place, .. }) => {
                assert_eq!(word, "crispy");
                assert_eq!(place, 4);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(
            parse("blue-night-soft-soft-snappy-glass-glass"),
            Err(PresetError::Repeated("glass".into()))
        );
        let said = parse("blue-night-soft-crispy-snappy")
            .unwrap_err()
            .to_string();
        assert!(
            said.contains("crispy") && said.contains("softness"),
            "{said}"
        );
    }
}
