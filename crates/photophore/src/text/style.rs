//! Manrope for Latin, digits and signs, Assistant for Hebrew, in a fixed scale of five styles.

use egui::epaint::text::VariationCoords;
use egui::{
    Context, FontData, FontFamily, FontId, FontInsert, FontPriority, FontTweak, Id,
    InsertFontFamily,
};

static MANROPE: &[u8] = include_bytes!("../../assets/fonts/Manrope.ttf");
static ASSISTANT: &[u8] = include_bytes!("../../assets/fonts/Assistant.ttf");

/// The weights the scale uses, each one family.
const WEIGHTS: [u16; 3] = [400, 620, 700];

/// The five styles of the scale, largest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyle {
    Title,
    Heading,
    Body,
    Label,
    Caption,
}

impl TextStyle {
    /// The size in points.
    pub fn size(self) -> f32 {
        match self {
            Self::Title => 24.0,
            Self::Heading => 18.0,
            Self::Body => 14.0,
            Self::Label => 13.0,
            Self::Caption => 11.5,
        }
    }

    /// The font's `wght` axis.
    pub fn weight(self) -> u16 {
        match self {
            Self::Title => 700,
            Self::Heading | Self::Label => 620,
            Self::Body | Self::Caption => 400,
        }
    }

    /// The size, in the family of this style's weight.
    pub fn font_id(self) -> FontId {
        FontId::new(self.size(), family(self.weight()))
    }
}

/// The kit's face at any size, in one of its weights (400, 620, 700).
pub(crate) fn font_at(size: f32, weight: u16) -> FontId {
    FontId::new(size, family(weight))
}

fn family(weight: u16) -> FontFamily {
    FontFamily::Name(format!("photophore-{weight}").into())
}

/// Adds Photophore's families to the context's fonts when they are not there:
/// at first, and again if the app sets fonts of its own later. Leaves every other
/// font and family as it was. Cheap enough to call every frame.
pub fn install_fonts(ctx: &Context) {
    let ours = family(WEIGHTS[0]);
    let present = ctx.fonts(|f| {
        let defs = f.definitions();
        defs.font_data.contains_key("photophore-Manrope-400") && defs.families.contains_key(&ours)
    });
    if present {
        return;
    }
    // (Fonts asked for arrive at the next pass: ask once a pass, or they would be added twice.)
    let asked = Id::unique("photophore-fonts-asked");
    let pass = ctx.cumulative_pass_nr();
    if ctx.data(|d| d.get_temp::<u64>(asked)) == Some(pass) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(asked, pass));
    for weight in WEIGHTS {
        for (name, bytes) in [("Manrope", MANROPE), ("Assistant", ASSISTANT)] {
            let tweak = FontTweak {
                coords: VariationCoords::new([(b"wght", f32::from(weight))]),
                ..Default::default()
            };
            ctx.add_font(FontInsert {
                name: format!("photophore-{name}-{weight}"),
                data: FontData::from_static(bytes).tweak(tweak),
                families: vec![InsertFontFamily {
                    family: family(weight),
                    priority: FontPriority::Lowest,
                }],
            });
        }
    }
    ctx.request_repaint();
}
