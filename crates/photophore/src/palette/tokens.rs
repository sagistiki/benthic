//! The interface's colours, by role.

use egui::Color32;

use super::mix;

/// Every colour the interface draws with, by role. A component asks for a role,
/// never for a colour of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub bg: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub well: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub second: Color32,
    pub third: Color32,
    /// The hairline along a surface's top edge, and along its bottom.
    pub edge_top: Color32,
    pub edge_bottom: Color32,
    /// How strong shadows are, 0 to 1.
    pub shadow: f32,
}

impl Tokens {
    /// The way from `self` to `to`, `t` of the way along.
    pub fn lerp(self, to: Tokens, t: f32) -> Tokens {
        // Halfway between a dark and a light theme the page is mid-grey, and text that
        // moved at the same pace would be the same grey. Text changes sides late and fast.
        let ink = ((t - 0.38) / 0.24).clamp(0.0, 1.0);
        let ink = ink * ink * (3.0 - 2.0 * ink);
        Tokens {
            bg: mix(self.bg, to.bg, t),
            surface: mix(self.surface, to.surface, t),
            raised: mix(self.raised, to.raised, t),
            well: mix(self.well, to.well, t),
            line: mix(self.line, to.line, t),
            text: mix(self.text, to.text, ink),
            muted: mix(self.muted, to.muted, ink),
            accent: mix(self.accent, to.accent, t),
            on_accent: mix(self.on_accent, to.on_accent, t),
            second: mix(self.second, to.second, t),
            third: mix(self.third, to.third, t),
            edge_top: mix(self.edge_top, to.edge_top, t),
            edge_bottom: mix(self.edge_bottom, to.edge_bottom, t),
            shadow: self.shadow + (to.shadow - self.shadow) * t.clamp(0.0, 1.0),
        }
    }
}
