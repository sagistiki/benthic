//! Motion: springs, and the three characters they come in.
//!
//! Everything that moves is a weight on a spring: it starts at once, settles by itself,
//! and can be sent somewhere else at any moment. Colours and fades never bounce.

pub(crate) mod pages;
pub use pages::{Going, Pages, PagesLook};

use egui::{Id, Ui};

/// How a spring moves: how hard it pulls, and how much it holds back (1 settles without
/// passing its target; lower passes it and comes back).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub stiffness: f32,
    pub damping: f32,
}

/// Colours and fades, in every character.
pub const SMOOTH: Motion = Motion {
    stiffness: 260.0,
    damping: 1.0,
};
/// A whole theme changing: over before the eye dwells on the in-between.
pub const THEME: Motion = Motion {
    stiffness: 620.0,
    damping: 1.0,
};

/// What every spring becomes when the theme asks for reduced motion.
const REDUCED: Motion = Motion {
    stiffness: 1400.0,
    damping: 1.0,
};

/// Where a spring is and how fast it moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    /// A spring resting at `x`.
    pub fn at(x: f32) -> Spring {
        Spring { x, v: 0.0 }
    }

    /// Moves toward `target` for `dt` seconds. True once it rests on the target.
    pub fn step(&mut self, target: f32, dt: f32, motion: Motion) -> bool {
        let rests = |s: &Spring| s.x == target && s.v == 0.0;
        // An empty or broken frame changes nothing; a long one counts as a twentieth of a second.
        if dt.is_nan() || dt <= 0.0 {
            return rests(self);
        }
        let dt = dt.min(0.05);
        let c = 2.0 * motion.damping * motion.stiffness.sqrt();
        // Small enough steps for the stiffness: a stiff spring taken in steps too long for it
        // gains energy every step and runs off to infinity.
        let steps = (dt * 240.0_f32.max(4.0 * motion.stiffness.sqrt()))
            .ceil()
            .clamp(1.0, 10_000.0);
        let h = dt / steps;
        for _ in 0..steps as usize {
            let a = -motion.stiffness * (self.x - target) - c * self.v;
            self.v += a * h;
            self.x += self.v * h;
        }
        // A spring that cannot be followed (a stiffness of infinity, say) is put on its target.
        let lost = !self.x.is_finite() || !self.v.is_finite();
        if lost || ((self.x - target).abs() < 0.0006 && self.v.abs() < 0.006) {
            *self = Spring::at(target);
        }
        rests(self)
    }
}

/// The character of the interface's motion. Sagi chose Snappy (`docs/design-decisions.md` row 9).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Character {
    /// Quick, with a hint of overshoot.
    #[default]
    Snappy,
    /// Passes its target and comes back.
    Bouncy,
    /// No overshoot.
    Crisp,
}

impl Character {
    /// What follows a finger: a press, a switch.
    pub fn touch(self) -> Motion {
        match self {
            Character::Snappy => Motion {
                stiffness: 520.0,
                damping: 0.62,
            },
            Character::Bouncy => Motion {
                stiffness: 380.0,
                damping: 0.40,
            },
            Character::Crisp => Motion {
                stiffness: 1100.0,
                damping: 1.0,
            },
        }
    }

    /// A switch's knob: quicker than a press, so the switch answers at once (Sagi: the
    /// switches felt slow on `touch`).
    pub fn switch(self) -> Motion {
        match self {
            Character::Snappy => Motion {
                stiffness: 1000.0,
                damping: 0.78,
            },
            Character::Bouncy => Motion {
                stiffness: 800.0,
                damping: 0.58,
            },
            Character::Crisp => Motion {
                stiffness: 2400.0,
                damping: 1.0,
            },
        }
    }

    /// What moves across: a selection, a toast.
    pub fn travel(self) -> Motion {
        match self {
            Character::Snappy => Motion {
                stiffness: 520.0,
                damping: 0.80,
            },
            Character::Bouncy => Motion {
                stiffness: 360.0,
                damping: 0.50,
            },
            Character::Crisp => Motion {
                stiffness: 900.0,
                damping: 0.95,
            },
        }
    }

    /// Rows coming in.
    pub fn arrive(self) -> Motion {
        match self {
            Character::Snappy => Motion {
                stiffness: 220.0,
                damping: 0.85,
            },
            Character::Bouncy => Motion {
                stiffness: 170.0,
                damping: 0.58,
            },
            Character::Crisp => Motion {
                stiffness: 520.0,
                damping: 1.0,
            },
        }
    }

    /// Seconds between one row and the next.
    pub fn stagger(self) -> f64 {
        match self {
            Character::Snappy => 0.045,
            Character::Bouncy => 0.060,
            Character::Crisp => 0.025,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Kept {
    spring: Spring,
    started: bool,
    /// The pass it was last asked for in.
    used: u64,
}

/// The springs in egui's memory, and the pass they were last swept in.
#[derive(Clone, Default)]
struct Kepts {
    ids: Vec<Id>,
    swept: u64,
}

/// Passes a spring may go unused before it is let go.
const UNUSED: u64 = 60;

/// Once a pass: lets go of the springs not asked for in the last `UNUSED` passes.
fn sweep(ctx: &egui::Context, pass: u64) {
    let registry = Id::unique("photophore-springs");
    ctx.data_mut(|d| {
        let mut kepts = d.get_temp::<Kepts>(registry).unwrap_or_default();
        if kepts.swept == pass && pass != 0 {
            return;
        }
        kepts.swept = pass;
        kepts.ids.retain(|id| match d.get_temp::<Kept>(*id) {
            Some(kept) if pass.saturating_sub(kept.used) <= UNUSED => true,
            Some(_) => {
                d.remove::<Kept>(*id);
                false
            }
            None => false,
        });
        d.insert_temp(registry, kepts);
    });
}

fn register(ctx: &egui::Context, id: Id) {
    let registry = Id::unique("photophore-springs");
    ctx.data_mut(|d| {
        let mut kepts = d.get_temp::<Kepts>(registry).unwrap_or_default();
        kepts.ids.push(id);
        d.insert_temp(registry, kepts);
    });
}

/// How many springs egui's memory holds.
pub fn springs_kept(ctx: &egui::Context) -> usize {
    ctx.data_mut(|d| d.count::<Kept>())
}

/// A value that follows `target`, kept in egui's memory under `id`. Starts on its target.
pub fn spring(ui: &Ui, id: Id, target: f32, motion: Motion) -> f32 {
    spring_from(ui, id, target, target, motion)
}

/// The motion a spring moves with here: `motion`, or a short glide with reduced motion.
pub(crate) fn as_set(ui: &Ui, motion: Motion) -> Motion {
    if crate::theme(ui.ctx()).reduced_motion {
        REDUCED
    } else {
        motion
    }
}

/// The same, starting at `start`.
pub fn spring_from(ui: &Ui, id: Id, start: f32, target: f32, motion: Motion) -> f32 {
    // With reduced motion every spring is a short glide with no bounce.
    let motion = if crate::theme(ui.ctx()).reduced_motion {
        REDUCED
    } else {
        motion
    };
    let dt = ui.input(|i| i.stable_dt);
    let pass = ui.ctx().cumulative_pass_nr();
    sweep(ui.ctx(), pass);
    let mut kept = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Kept>(id))
        .unwrap_or_default();
    if !kept.started {
        kept = Kept {
            spring: Spring::at(start),
            started: true,
            used: pass,
        };
        register(ui.ctx(), id);
    }
    kept.used = pass;
    if !kept.spring.step(target, dt, motion) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, kept));
    kept.spring.x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(motion: Motion, hz: f32, seconds: f32) -> (f32, f32) {
        // (where it ends, the furthest it got)
        let mut s = Spring::at(0.0);
        let mut peak = 0.0_f32;
        for _ in 0..(seconds * hz) as usize {
            s.step(1.0, 1.0 / hz, motion);
            peak = peak.max(s.x);
        }
        (s.x, peak)
    }
    #[test]
    fn a_switch_is_quick() {
        // Within 0.18 s (Snappy), 0.3 s (Bouncy) and 0.12 s (Crisp) it is within 3% of its
        // place; past it at most 8% (Snappy), 15% (Bouncy, which bounces) and not at all (Crisp).
        for (c, by, past) in [
            (Character::Snappy, 0.18, 1.08),
            (Character::Bouncy, 0.30, 1.15),
            (Character::Crisp, 0.12, 1.001),
        ] {
            let m = c.switch();
            let settled = {
                let mut s = Spring::at(0.0);
                let mut t = 0.0;
                let mut last_out = 0.0;
                while t < 1.0 {
                    s.step(1.0, 1.0 / 240.0, m);
                    t += 1.0 / 240.0;
                    if (s.x - 1.0).abs() > 0.03 {
                        last_out = t;
                    }
                }
                last_out
            };
            assert!(settled <= by, "{c:?} settles at {settled:.3} s");
            assert!(run(m, 240.0, 2.0).1 <= past, "{c:?} overshoots too far");
        }
    }
    #[test]
    fn every_character_arrives() {
        for c in [Character::Snappy, Character::Bouncy, Character::Crisp] {
            for m in [c.touch(), c.travel(), c.arrive()] {
                assert_eq!(run(m, 60.0, 2.0).0, 1.0, "{c:?} {m:?}");
            }
        }
    }
    #[test]
    fn snappy_overshoots_a_little_bouncy_more_crisp_not_at_all() {
        let peak = |m| run(m, 240.0, 2.0).1;
        assert!((1.05..1.12).contains(&peak(Character::Snappy.touch())));
        assert!((1.20..1.30).contains(&peak(Character::Bouncy.touch())));
        assert!(peak(Character::Crisp.touch()) <= 1.001);
        assert!(peak(SMOOTH) <= 1.001);
    }
    #[test]
    fn the_frame_rate_does_not_change_the_motion() {
        let at = |hz: f32| {
            let mut s = Spring::at(0.0);
            for _ in 0..(0.2 * hz) as usize {
                s.step(1.0, 1.0 / hz, Character::Snappy.touch());
            }
            s.x
        };
        assert!((at(60.0) - at(240.0)).abs() < 0.01);
        assert!((at(30.0) - at(240.0)).abs() < 0.02);
    }
    #[test]
    fn a_long_frame_and_an_empty_one() {
        // Review Focus 2
        let mut s = Spring::at(0.0);
        s.step(1.0, 60.0, Character::Bouncy.touch());
        assert!(s.x.is_finite() && s.v.is_finite());
        let before = s;
        s.step(1.0, 0.0, Character::Bouncy.touch());
        assert_eq!(s, before);
        s.step(1.0, f32::NAN, Character::Bouncy.touch());
        assert_eq!(s, before);
        for _ in 0..200 {
            s.step(1.0, 60.0, Character::Bouncy.touch());
        }
        assert_eq!(s.x, 1.0);
    }
    #[test]
    fn a_very_stiff_spring_stays_finite_and_rests() {
        // Review finding: a stiffness far beyond the shipped ones turned the spring into NaN.
        let stiff = Motion {
            stiffness: 1.0e6,
            damping: 1.0,
        };
        let mut s = Spring::at(0.0);
        for _ in 0..60 {
            s.step(1.0, 1.0 / 60.0, stiff);
            assert!(s.x.is_finite() && s.v.is_finite(), "{s:?}");
        }
        assert_eq!(s, Spring::at(1.0));
        let mut broken = Spring::at(0.0);
        assert!(broken.step(
            1.0,
            1.0 / 60.0,
            Motion {
                stiffness: f32::INFINITY,
                damping: 1.0
            }
        ));
        assert_eq!(broken, Spring::at(1.0));
    }

    #[test]
    fn the_default_character_is_snappy() {
        assert_eq!(Character::default(), Character::Snappy);
        assert_eq!(Character::Snappy.stagger(), 0.045);
    }
}
