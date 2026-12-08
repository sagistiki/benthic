//! Tone ramps: any colour in ten steps of lightness, at three strengths.
//!
//! The steps are even to the eye (OKLCH lightness), the hue is kept, and the colour's
//! strength eases toward white and black and is held inside what a screen can show.
//! This is the method of the sheet Sagi approved (`squircle-ui/scripts/04_tone_ramps.py`).

use egui::Color32;

use super::{Scheme, colour_of, fit, to_oklch};

/// The names of the ten steps, lightest first.
pub const TONE_STEPS: [u16; 10] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900];
/// The OKLCH lightness of each step, even to the eye.
pub const TONE_LIGHTNESS: [f32; 10] = [
    0.975, 0.94, 0.885, 0.815, 0.735, 0.645, 0.55, 0.455, 0.36, 0.27,
];

/// How strong the colour of a ramp is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Strength {
    /// As the colour is.
    #[default]
    Given,
    /// The same hue, quieter.
    Muted,
    /// The same hue, louder, as far as a screen can show.
    Vivid,
}

impl Strength {
    /// What the colour's chroma is multiplied by.
    pub fn factor(self) -> f32 {
        match self {
            Strength::Given => 1.0,
            Strength::Muted => 0.55,
            Strength::Vivid => 1.4,
        }
    }
}

fn opaque(c: Color32) -> Color32 {
    if c.a() == 255 { c } else { c.to_opaque() }
}

/// The step nearest `colour`'s lightness, as an index into `TONE_STEPS` (the lighter one on a tie).
pub fn own_step(colour: Color32) -> usize {
    let l = to_oklch(opaque(colour))[0];
    let mut best = 0;
    for (i, step) in TONE_LIGHTNESS.iter().enumerate() {
        if (step - l).abs() < (TONE_LIGHTNESS[best] - l).abs() {
            best = i;
        }
    }
    best
}

/// Ten steps of `colour`'s hue, lightest first. With `Given`, `colour` itself sits unchanged at `own_step(colour)`.
pub fn tones(colour: Color32, strength: Strength) -> [Color32; 10] {
    let colour = opaque(colour);
    let [l0, c0, h] = to_oklch(colour);
    let mut out = TONE_LIGHTNESS.map(|l| {
        // Strongest at the colour's own lightness, easing away toward white and black.
        let away = if l > l0 {
            (l - l0) / (1.0 - l0)
        } else {
            (l0 - l) / l0
        };
        let chroma = (c0 * strength.factor() * (1.0 - 0.72 * away.powf(1.6))).max(0.0);
        colour_of(fit(l, chroma, h))
    });
    if strength == Strength::Given {
        out[own_step(colour)] = colour;
    }
    out
}

impl Scheme {
    /// The scheme's colour in ten steps of lightness, at `strength`.
    pub fn tones(&self, strength: Strength) -> [Color32; 10] {
        tones(self.colour(), strength)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Scheme, fit, to_oklch};
    use egui::Color32;

    const STRENGTHS: [Strength; 3] = [Strength::Given, Strength::Muted, Strength::Vivid];
    const OWN: [(&str, u16); 11] = [
        ("Blue", 600),
        ("Purple", 500),
        ("Lilac", 200),
        ("Pink", 200),
        ("Rose", 400),
        ("Red", 500),
        ("Yellow", 200),
        ("Banana", 100),
        ("Green", 300),
        ("Mint", 100),
        ("Sky", 200),
    ];
    fn chroma(c: Color32) -> f32 {
        to_oklch(c)[1]
    }
    fn edge(step: usize, hue: f32) -> f32 {
        let lab = fit(TONE_LIGHTNESS[step], 0.5, hue);
        lab[1].hypot(lab[2])
    } // the most sRGB shows there
    fn falls(t: &[Color32; 10]) -> bool {
        t.windows(2).all(|w| to_oklch(w[0])[0] > to_oklch(w[1])[0])
    }

    #[test]
    fn three_strengths_of_ten_steps() {
        assert_eq!(Strength::default(), Strength::Given);
        assert_eq!(STRENGTHS.map(Strength::factor), [1.0, 0.55, 1.4]);
    }
    #[test]
    fn the_given_colour_sits_unchanged_at_its_own_step() {
        for ((name, scheme), (want, step)) in Scheme::PALETTE.iter().zip(OWN) {
            assert_eq!(*name, want);
            let own = own_step(scheme.colour());
            assert_eq!(TONE_STEPS[own], step, "{name}");
            assert_eq!(
                scheme.tones(Strength::Given)[own],
                scheme.colour(),
                "{name}"
            );
        }
    }
    #[test]
    fn lightness_falls_from_50_to_900() {
        for (name, s) in Scheme::PALETTE {
            for strength in STRENGTHS {
                assert!(falls(&s.tones(strength)), "{name} {strength:?}");
            }
        }
    }
    #[test]
    fn every_step_is_shown_as_it_was_meant() {
        // A colour sRGB cannot show comes back clamped, off its lightness and its hue.
        for (name, s) in Scheme::PALETTE {
            let (hue, own) = (to_oklch(s.colour())[2], own_step(s.colour()));
            for strength in STRENGTHS {
                for (i, c) in s.tones(strength).into_iter().enumerate() {
                    if strength == Strength::Given && i == own {
                        continue;
                    }
                    let [l, ch, h] = to_oklch(c);
                    assert!(
                        (l - TONE_LIGHTNESS[i]).abs() < 0.005,
                        "{name} {strength:?} {}",
                        TONE_STEPS[i]
                    );
                    if ch > 0.03 {
                        assert!(
                            ((h - hue + 540.0) % 360.0 - 180.0).abs() < 4.0,
                            "{name} {strength:?} {}",
                            TONE_STEPS[i]
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn muted_is_quieter_and_vivid_louder_as_far_as_srgb_goes() {
        for (name, s) in Scheme::PALETTE {
            let hue = to_oklch(s.colour())[2];
            let [g, m, v] = STRENGTHS.map(|k| s.tones(k));
            for i in 0..10 {
                let (cg, cm, cv, e) = (chroma(g[i]), chroma(m[i]), chroma(v[i]), edge(i, hue));
                assert!(
                    cm < cg || cg >= e - 0.004,
                    "{name} {}: muted",
                    TONE_STEPS[i]
                );
                assert!(
                    cv >= cg - 0.002 || cv >= e - 0.004,
                    "{name} {}: vivid",
                    TONE_STEPS[i]
                );
            }
            let own = own_step(s.colour());
            assert!(
                chroma(m[own]) < 0.6 * chroma(g[own]),
                "{name}: about 55% at its own step"
            );
        }
    }
    #[test]
    fn odd_colours_still_give_ten_steps() {
        // Review Focus 3
        for odd in [
            Color32::BLACK,
            Color32::WHITE,
            Color32::from_gray(128),
            Color32::TRANSPARENT,
        ] {
            for strength in STRENGTHS {
                assert!(falls(&tones(odd, strength)), "{odd:?} {strength:?}");
            }
        }
        assert_eq!(TONE_STEPS[own_step(Color32::BLACK)], 900);
        assert_eq!(TONE_STEPS[own_step(Color32::WHITE)], 50);
        assert_eq!(TONE_STEPS[own_step(Color32::from_gray(128))], 500);
        assert_eq!(tones(Color32::BLACK, Strength::Given)[9], Color32::BLACK);
    }
}
