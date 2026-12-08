//! OKLCH: lightness, chroma and hue, and the way back to sRGB.

use egui::Color32;

/// OKLab to linear sRGB (may be outside 0..1).
pub fn oklab_to_linear(lab: [f32; 3]) -> [f32; 3] {
    let [l, a, b] = lab;
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3,
        -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3,
    ]
}

fn lab_of(l: f32, c: f32, h: f32) -> [f32; 3] {
    let h = h.to_radians();
    [l, c * h.cos(), c * h.sin()]
}

fn shows(rgb: [f32; 3]) -> bool {
    rgb.iter().all(|v| (-0.0005..=1.0005).contains(v))
}

/// The OKLab colour of lightness `l`, hue `h` (degrees) and as much of chroma `c`
/// as a screen can show at that lightness and hue.
pub fn fit(l: f32, c: f32, h: f32) -> [f32; 3] {
    let l = l.clamp(0.0, 1.0);
    if shows(oklab_to_linear(lab_of(l, c, h))) {
        return lab_of(l, c, h);
    }
    let (mut lo, mut hi) = (0.0, c);
    for _ in 0..18 {
        let mid = (lo + hi) / 2.0;
        if shows(oklab_to_linear(lab_of(l, mid, h))) {
            lo = mid
        } else {
            hi = mid
        }
    }
    lab_of(l, lo, h)
}

/// A colour's lightness, chroma and hue (degrees) in OKLCH.
pub fn to_oklch(c: Color32) -> [f32; 3] {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c.r()), lin(c.g()), lin(c.b()));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let lab = [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ];
    [
        lab[0],
        lab[1].hypot(lab[2]),
        lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0),
    ]
}

fn gamma(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn colour_of(lab: [f32; 3]) -> Color32 {
    let [r, g, b] = oklab_to_linear(lab);
    Color32::from_rgb(
        (gamma(r) * 255.0).round() as u8,
        (gamma(g) * 255.0).round() as u8,
        (gamma(b) * 255.0).round() as u8,
    )
}

/// A colour by lightness (0 to 1), chroma (0 to about 0.3) and hue (degrees).
pub fn oklch(l: f32, c: f32, h: f32) -> Color32 {
    colour_of(fit(l, c, h))
}

fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// The contrast between two colours, 1 (none) to 21 (black on white).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `a` mixed toward `b` by `t` (clamped to 0..1), in gamma space.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    #[test]
    fn white_and_black() {
        assert_eq!(oklch(1.0, 0.0, 0.0), Color32::WHITE);
        assert_eq!(oklch(0.0, 0.0, 0.0), Color32::BLACK);
    }
    #[test]
    fn srgb_red_round_trips() {
        let c = oklch(0.6280, 0.2577, 29.23);
        assert!(c.r() >= 253 && c.g() <= 3 && c.b() <= 3, "{c:?}");
    }
    #[test]
    fn fit_brings_a_colour_no_screen_can_show_into_range() {
        let lab = fit(0.7, 0.5, 140.0);
        assert!(
            oklab_to_linear(lab)
                .iter()
                .all(|v| (-0.001..=1.001).contains(v))
        );
        assert!((lab[1].hypot(lab[2])) < 0.5);
        assert!((lab[0] - 0.7).abs() < 1e-6, "lightness is kept");
    }
    #[test]
    fn contrast_of_black_on_white_is_21() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 1e-6);
    }
}
