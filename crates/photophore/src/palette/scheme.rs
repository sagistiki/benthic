//! Schemes: one colour, and the interface's colours planned from it.

use egui::Color32;

use super::{Tokens, contrast, fit, oklch, to_oklch};

/// The page a colour is measured against by day.
pub const DAY_PAGE: Color32 = Color32::from_rgb(0xf3, 0xf3, 0xf7);

/// `colour`, deepened until it stands out from `page` by `target` to one, gaining colour as it goes.
/// A colour that already stands out is returned as it is.
pub fn deepen(colour: Color32, page: Color32, target: f32) -> Color32 {
    walk(colour, page, target, -1.0)
}

/// `colour` moved darker (`way` -1) or lighter (+1) in steps of 0.004 of lightness until it
/// stands out from `page` by `target` to one, its chroma rising toward 0.135 over the first 0.28.
/// Below this chroma a colour has no hue worth keeping: black, white, the greys.
const NEUTRAL: f32 = 0.02;

fn walk(colour: Color32, page: Color32, target: f32, way: f32) -> Color32 {
    let [l, c, h] = to_oklch(colour);
    let mut out = colour;
    let mut moved = 0.0_f32;
    while contrast(out, page) < target && moved < 0.6 {
        moved += 0.004;
        let gain = (moved / 0.28).min(1.0);
        // A colour with no hue of its own stays without one: it gains no colour as it moves.
        let chroma = if c < NEUTRAL {
            c
        } else {
            c + (0.135 - c).max(0.0) * gain
        };
        out = oklch(l + way * moved, chroma, h);
    }
    out
}

/// A colour with its alpha dropped: a transparent colour is treated as its opaque self.
fn opaque(c: Color32) -> Color32 {
    if c.a() == 255 { c } else { c.to_opaque() }
}

/// One colour, the two that go with it, and the interface's colours planned from them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme {
    colour: Color32,
    second: Option<Color32>,
    third: Option<Color32>,
    mono: bool,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

const fn wheel(colour: u32, next: u32, previous: u32) -> Scheme {
    Scheme::from_colour(hex(colour)).companions(hex(next), hex(previous))
}

impl Scheme {
    pub const BLUE: Scheme = wheel(0x3e7da0, 0x8e7dbe, 0xa9def9);
    pub const PURPLE: Scheme = wheel(0x8e7dbe, 0xe4c1f9, 0x3e7da0);
    pub const LILAC: Scheme = wheel(0xe4c1f9, 0xf7d6e0, 0x8e7dbe);
    pub const PINK: Scheme = wheel(0xf7d6e0, 0xd88c9a, 0xe4c1f9);
    pub const ROSE: Scheme = wheel(0xd88c9a, 0xee6055, 0xf7d6e0);
    pub const RED: Scheme = wheel(0xee6055, 0xffd97d, 0xd88c9a);
    pub const YELLOW: Scheme = wheel(0xffd97d, 0xede7b1, 0xee6055);
    pub const BANANA: Scheme = wheel(0xede7b1, 0x60d394, 0xffd97d);
    pub const GREEN: Scheme = wheel(0x60d394, 0xd3f8e2, 0xede7b1);
    pub const MINT: Scheme = wheel(0xd3f8e2, 0xa9def9, 0x60d394);
    pub const SKY: Scheme = wheel(0xa9def9, 0x3e7da0, 0xd3f8e2);
    /// No colour: the accent is the text itself.
    pub const MONO: Scheme = Scheme {
        colour: hex(0x808080),
        second: None,
        third: None,
        mono: true,
    };

    /// The eleven colours round the wheel from the main blue, by name.
    pub const PALETTE: [(&'static str, Scheme); 11] = [
        ("Blue", Self::BLUE),
        ("Purple", Self::PURPLE),
        ("Lilac", Self::LILAC),
        ("Pink", Self::PINK),
        ("Rose", Self::ROSE),
        ("Red", Self::RED),
        ("Yellow", Self::YELLOW),
        ("Banana", Self::BANANA),
        ("Green", Self::GREEN),
        ("Mint", Self::MINT),
        ("Sky", Self::SKY),
    ];
    /// `PALETTE`, then `("Mono", MONO)`.
    pub const ALL: [(&'static str, Scheme); 12] = [
        Self::PALETTE[0],
        Self::PALETTE[1],
        Self::PALETTE[2],
        Self::PALETTE[3],
        Self::PALETTE[4],
        Self::PALETTE[5],
        Self::PALETTE[6],
        Self::PALETTE[7],
        Self::PALETTE[8],
        Self::PALETTE[9],
        Self::PALETTE[10],
        ("Mono", Self::MONO),
    ];

    /// A scheme planned from any colour. Its companions are its hue turned by +34 and -40 degrees.
    pub const fn from_colour(colour: Color32) -> Scheme {
        Scheme {
            colour,
            second: None,
            third: None,
            mono: false,
        }
    }

    /// A scheme from a hue in degrees, at a clear strength. Any hue wraps round the wheel; NaN and infinity are 0.
    pub fn from_hue(hue: f32) -> Scheme {
        let hue = if !hue.is_finite() {
            0.0
        } else {
            hue.rem_euclid(360.0)
        };
        Self::from_colour(oklch(0.70, 0.15, hue))
    }

    /// The same scheme with these two colours beside its own.
    pub const fn companions(self, second: Color32, third: Color32) -> Scheme {
        Scheme {
            second: Some(second),
            third: Some(third),
            ..self
        }
    }

    /// The colour the scheme was planned from.
    pub fn colour(&self) -> Color32 {
        opaque(self.colour)
    }

    /// The scheme's own three colours as given: its colour and its two companions.
    fn given(&self) -> [Color32; 3] {
        let colour = self.colour();
        let [l, c, h] = to_oklch(colour);
        let turn = |by: f32| oklch(l, c, (h + by).rem_euclid(360.0));
        [
            colour,
            self.second.map_or_else(|| turn(34.0), opaque),
            self.third.map_or_else(|| turn(-40.0), opaque),
        ]
    }

    /// The interface's colours, by night (`dark`) or by day. Three rules hold: text against a
    /// surface at 7:1 or more, what is written on the accent at 4.5:1 or more, the accent
    /// against the page at 1.6:1 or more.
    pub fn tokens(&self, dark: bool) -> Tokens {
        // Mono, and a colour with no hue of its own, have greys with no tint.
        let [_, chroma, hue] = to_oklch(self.colour());
        let tinted = !self.mono && NEUTRAL <= chroma;
        let h = if tinted { hue } else { 0.0 };
        let n = if tinted { 0.016 * 0.6 } else { 0.0 }; // how colourful a grey is
        let grey = |l: f32, k: f32| oklch(l, n * k, h);
        let (bg, surface, raised, well, line, mut text_l, muted) = if dark {
            (
                grey(0.17, 1.0),
                grey(0.225, 1.1),
                grey(0.285, 1.2),
                grey(0.125, 1.0),
                grey(0.34, 1.2),
                0.965,
                grey(0.72, 1.2),
            )
        } else {
            (
                grey(0.965, 0.6),
                grey(0.995, 0.3),
                Color32::WHITE,
                grey(0.925, 0.8),
                grey(0.875, 0.9),
                0.22,
                grey(0.52, 1.2),
            )
        };
        let away = if dark { 0.02 } else { -0.02 };
        for _ in 0..12 {
            if 7.0 <= contrast(grey(text_l, 0.4), surface) {
                break;
            }
            text_l += away;
        }
        let text = grey(text_l, 0.4);
        let (edge_top, edge_bottom, shadow) = if dark {
            (
                Color32::from_white_alpha(30),
                Color32::from_white_alpha(6),
                1.0,
            )
        } else {
            (
                Color32::from_black_alpha(10),
                Color32::from_black_alpha(26),
                0.42,
            )
        };
        let (accent, on_accent, second, third) = if self.mono {
            (text, bg, muted, muted)
        } else {
            // By night as given, lightened only if it does not stand out from the page;
            // by day deepened until it stands out from the day page.
            let shown = |c: Color32| {
                if dark {
                    walk(c, bg, 1.6, 1.0)
                } else {
                    deepen(c, DAY_PAGE, 1.6)
                }
            };
            let [accent, second, third] = self.given().map(shown);
            // White or the scheme's ink, whichever reads better. On an accent of middle
            // lightness neither reaches 4.5:1, and the ink goes darker until it does.
            let mut ink_l = 0.2;
            let mut ink = oklch(ink_l, 0.02, h);
            while contrast(ink, accent) < 4.5
                && contrast(Color32::WHITE, accent) < 4.5
                && 0.0 < ink_l
            {
                ink_l = (ink_l - 0.02_f32).max(0.0);
                ink = oklch(ink_l, 0.02 * ink_l / 0.2, h);
            }
            let on_accent = if contrast(Color32::WHITE, accent) > contrast(ink, accent) {
                Color32::WHITE
            } else {
                ink
            };
            (accent, on_accent, second, third)
        };
        Tokens {
            bg,
            surface,
            raised,
            well,
            line,
            text,
            muted,
            accent,
            on_accent,
            second,
            third,
            edge_top,
            edge_bottom,
            shadow,
        }
    }

    /// Four colours for a background gradient, in OKLab: the deep base, the second colour,
    /// the main colour, a highlight.
    pub fn stops(&self, dark: bool) -> [[f32; 3]; 4] {
        let [h, h2, h3] = self.given().map(|c| to_oklch(c)[2]);
        let c = if self.mono {
            0.0
        } else {
            to_oklch(self.colour())[1]
        };
        if dark {
            [
                fit(0.19, c * 0.45, h3),
                fit(0.40, c * 0.95, h2),
                fit(0.60, c, h),
                fit(0.80, c * 0.75, h3),
            ]
        } else {
            [
                fit(0.95, c * 0.22, h),
                fit(0.86, c * 0.55, h2),
                fit(0.76, c * 0.85, h),
                fit(0.91, c * 0.45, h3),
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{DAY_PAGE, contrast, deepen, to_oklch};
    use egui::Color32;

    fn hex(c: Color32) -> String {
        format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    }

    #[test]
    fn the_palette_as_chosen() {
        let chosen = [
            ("Blue", "3e7da0", "3e7da0"),
            ("Purple", "8e7dbe", "8e7dbe"),
            ("Lilac", "e4c1f9", "dab4f0"),
            ("Pink", "f7d6e0", "eab3c5"),
            ("Rose", "d88c9a", "d88c9a"),
            ("Red", "ee6055", "ee6055"),
            ("Yellow", "ffd97d", "e4bd5c"),
            ("Banana", "ede7b1", "cdc47a"),
            ("Green", "60d394", "60d394"),
            ("Mint", "d3f8e2", "89d1a9"),
            ("Sky", "a9def9", "88cbec"),
        ];
        for ((name, scheme), (want, night, day)) in Scheme::PALETTE.iter().zip(chosen) {
            assert_eq!(*name, want);
            assert_eq!(hex(scheme.tokens(true).accent), night, "{name} by night");
            assert_eq!(hex(scheme.tokens(false).accent), day, "{name} by day");
        }
        assert_eq!(Scheme::ALL[11].0, "Mono");
    }
    #[test]
    fn every_set_keeps_the_three_rules() {
        for (name, s) in Scheme::ALL {
            for dark in [true, false] {
                let t = s.tokens(dark);
                assert!(
                    contrast(t.text, t.surface) >= 7.0,
                    "{name} dark={dark}: text"
                );
                assert!(
                    contrast(t.on_accent, t.accent) >= 4.5,
                    "{name} dark={dark}: on accent"
                );
                assert!(
                    contrast(t.accent, t.bg) >= 1.5,
                    "{name} dark={dark}: accent against its page"
                );
            }
            assert!(
                contrast(s.tokens(false).accent, DAY_PAGE) >= 1.6,
                "{name}: accent against the day page"
            );
        }
    }
    #[test]
    fn white_is_written_on_the_blue_and_ink_on_the_rest() {
        assert_eq!(Scheme::BLUE.tokens(true).on_accent, Color32::WHITE);
        for (name, s) in &Scheme::PALETTE[1..] {
            assert_ne!(s.tokens(true).on_accent, Color32::WHITE, "{name}");
        }
    }
    #[test]
    fn companions_are_the_neighbours_on_the_wheel() {
        let blue = Scheme::BLUE.tokens(true);
        assert_eq!(
            (hex(blue.second), hex(blue.third)),
            ("8e7dbe".into(), "a9def9".into())
        );
        let sky = Scheme::SKY.tokens(true);
        assert_eq!(
            (hex(sky.second), hex(sky.third)),
            ("3e7da0".into(), "d3f8e2".into())
        );
        assert_eq!(
            hex(Scheme::BLUE.tokens(false).third),
            "88cbec",
            "a companion is deepened by day too"
        );
    }
    #[test]
    fn mono_writes_with_its_ink() {
        for dark in [true, false] {
            let t = Scheme::MONO.tokens(dark);
            assert_eq!(t.accent, t.text);
            assert_eq!(t.on_accent, t.bg);
            assert_eq!(t.bg.r(), t.bg.g(), "no tint in its greys");
        }
    }
    #[test]
    fn deepen_leaves_alone_what_already_stands_out() {
        let red = Color32::from_rgb(0xee, 0x60, 0x55);
        assert_eq!(deepen(red, DAY_PAGE, 1.6), red);
        let mint = deepen(Color32::from_rgb(0xd3, 0xf8, 0xe2), DAY_PAGE, 1.6);
        assert_eq!(hex(mint), "89d1a9");
        assert!(to_oklch(mint)[1] > 0.048, "it gained colour as it deepened");
    }
    #[test]
    fn odd_colours_still_give_a_usable_set() {
        // Review Focus 3
        assert_eq!(
            Scheme::from_hue(460.0).tokens(true),
            Scheme::from_hue(100.0).tokens(true)
        );
        assert_eq!(
            Scheme::from_hue(-260.0).tokens(true),
            Scheme::from_hue(100.0).tokens(true)
        );
        assert_eq!(
            Scheme::from_hue(f32::NAN).tokens(true),
            Scheme::from_hue(0.0).tokens(true)
        );
        for odd in [
            Color32::BLACK,
            Color32::WHITE,
            Color32::from_gray(128),
            Color32::TRANSPARENT,
        ] {
            for dark in [true, false] {
                let t = Scheme::from_colour(odd).tokens(dark);
                assert!(contrast(t.accent, t.bg) >= 1.5, "{odd:?} dark={dark}");
                assert!(
                    contrast(t.on_accent, t.accent) >= 4.5,
                    "{odd:?} dark={dark}"
                );
                assert!(contrast(t.text, t.surface) >= 7.0, "{odd:?} dark={dark}");
            }
        }
    }
    #[test]
    fn muted_text_reads_on_the_page_and_on_a_surface() {
        // Found by photophore-check: a caption in muted on the day page read at 4.47:1.
        for (name, scheme) in Scheme::ALL {
            for dark in [true, false] {
                let t = scheme.tokens(dark);
                for (under, what) in [(t.bg, "page"), (t.surface, "surface")] {
                    let ratio = contrast(t.muted, under);
                    assert!(ratio >= 4.5, "{name} dark={dark} on the {what}: {ratio:.2}");
                }
            }
        }
    }
    #[test]
    fn every_colour_keeps_the_three_rules() {
        // Review finding: an accent of middle luminance read at under 4.5:1 with white and with the ink.
        let steps = [
            0u8, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255,
        ];
        for r in steps {
            for g in steps {
                for b in steps {
                    let colour = Color32::from_rgb(r, g, b);
                    for dark in [true, false] {
                        let t = Scheme::from_colour(colour).tokens(dark);
                        assert!(
                            contrast(t.on_accent, t.accent) >= 4.5,
                            "{colour:?} dark={dark}: on accent"
                        );
                        assert!(
                            contrast(t.text, t.surface) >= 7.0,
                            "{colour:?} dark={dark}: text"
                        );
                        assert!(
                            contrast(t.accent, t.bg) >= 1.5,
                            "{colour:?} dark={dark}: accent against its page"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_colour_without_hue_stays_without_hue() {
        // Review finding: black, white and greys picked up a hue of their own.
        let grey = |c: Color32| c.r().abs_diff(c.g()) <= 2 && c.g().abs_diff(c.b()) <= 2;
        for odd in [Color32::BLACK, Color32::WHITE, Color32::from_gray(128)] {
            for dark in [true, false] {
                let t = Scheme::from_colour(odd).tokens(dark);
                assert!(grey(t.accent), "{odd:?} dark={dark}: accent {:?}", t.accent);
                assert!(grey(t.bg), "{odd:?} dark={dark}: page {:?}", t.bg);
            }
        }
        for odd in [f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                Scheme::from_hue(odd).tokens(true),
                Scheme::from_hue(0.0).tokens(true)
            );
        }
    }

    #[test]
    fn text_changes_sides_late() {
        let (light, dark) = (Scheme::BLUE.tokens(false), Scheme::BLUE.tokens(true));
        assert_eq!(light.lerp(dark, 0.3).text, light.text);
        assert_eq!(light.lerp(dark, 0.7).text, dark.text);
        assert_ne!(light.lerp(dark, 0.3).bg, light.bg);
    }
}
