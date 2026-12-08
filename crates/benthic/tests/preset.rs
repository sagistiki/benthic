//! A builder's preset code as the kit's theme and component looks.

use benthic::Preset;
use benthic::data::TableLook;
use benthic::motion::Character;
use benthic::navigation::ToolbarLook;
use benthic::palette::Scheme;
use benthic::shape::Softness;
use benthic::theme::{Direction, Finish, Mode};
use benthic::widgets::SegmentedLook;

fn scheme(name: &str) -> Scheme {
    Scheme::ALL.iter().find(|(n, _)| *n == name).unwrap().1
}

#[test]
fn presets_become_themes() {
    let p = Preset::from_code("purple-day-clay-round-bouncy-glass-rtl").unwrap();
    assert_eq!(p.theme.scheme, scheme("Purple"));
    assert_eq!(p.theme.mode, Mode::Light);
    assert_eq!(p.theme.finish, Finish::Clay);
    assert_eq!(p.theme.softness, Softness::Round);
    assert_eq!(p.theme.character, Character::Bouncy);
    assert_eq!(p.theme.floating_finish, Some(Finish::Glass));
    assert_eq!(p.theme.direction, Direction::Rtl);
    assert_eq!(p.segmented, SegmentedLook::Raised);
    let looks = Preset::from_code("mono-night-soft-soft-snappy-block-hollow-floating").unwrap();
    assert_eq!(looks.theme.scheme, scheme("Mono"));
    assert_eq!(looks.theme.mode, Mode::Dark);
    assert_eq!(looks.segmented, SegmentedLook::Block);
    assert_eq!(looks.table, TableLook::Hollow);
    assert_eq!(looks.toolbar, ToolbarLook::Floating);
    assert_eq!(Preset::default().code(), "blue-night-soft-soft-snappy");
}

#[test]
fn every_builder_preset_round_trips() {
    use benthic_preset::{Colour, Finish as F, Light, Motion, Softness as S, Words};
    for &colour in Colour::ALL {
        for &light in Light::ALL {
            for &finish in F::ALL {
                for &softness in S::ALL {
                    for &motion in Motion::ALL {
                        for bits in 0..32u8 {
                            let code = Words {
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
                            }
                            .code();
                            assert_eq!(Preset::from_code(&code).unwrap().code(), code);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_wrong_code_is_an_error() {
    assert!(Preset::from_code("teal-night-soft-soft-snappy").is_err());
}
