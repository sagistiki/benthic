# Photophore Phase 1a: Foundations Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The `photophore` crate gets its foundations (colour and tone ramps, shape, motion, theme, surfaces) and a gallery app shows them in every scheme, finish, softness and mode.

**Architecture:** One library crate that draws through egui's painter only, plus a gallery app that is also the smoke test. Colour comes from a palette engine in OKLCH; a `Theme` is installed on the egui context and every drawing function reads the resolved `Look` from it, never a colour of its own. Floating surfaces read a finish of their own from the theme, so glass can become one in phase 5 without changing a component. Code is moved from the spike in `../squircle-ui/src/` where the spec says so, not rewritten.

**Tech Stack:** Rust 1.95, egui 0.38, eframe 0.38 (gallery), egui_kittest 0.38 with `wgpu` and `snapshot` (tests).

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md` (Hebrew). Choices and the sheets they were made from: `docs/design-decisions.md`.

**Scope:** Phase 1 is five plans, each ending in working software. This is the first.

| Plan | Covers | Needs |
|---|---|---|
| **1a Foundations (this)** | workspace, palette and tone ramps, shape, motion, theme, surfaces (with the floating finish), gallery shell | nothing |
| 1b Text and languages | text styles, fonts (Manrope for Latin, Assistant for Hebrew; variable, OFL, packed in the kit, fallback by script), bidirectional text, `TextField` (moved from Noctiluca) | 1a |
| 1c Layout | measure-then-show, `Row`, `Column`, `Stack`, `Wrap`, `Spacer` on taffy | 1a |
| 1d Components and feedback | the 14 components, each in the look Sagi chose (the spec's table "המראה שנבחר לכל רכיב", `docs/design-decisions.md` rows 18 to 44, phase-1 pieces only); the approved set of 241 icons moved from `../squircle-ui/src/icon_set.rs` with its two styles (fine line, solid) and three modifiers (`slashed`, `badged`, `contained`); `Toast` (Card), `Loader` (Bars moving as Wave), `Progress` (six kinds: Fill, Tall, Sweep, Shimmer, Steps, Ring; Soft sheen), `Skeleton`, success and failure states. What a round did not settle (a size, a state, an edge case) is rendered and shown to Sagi before it closes | 1a, 1b, 1c |
| 1e For agents | `photophore-check`, the skill | 1d |

## Global Constraints

- egui `0.38`, Rust `1.95`, licence `MIT OR Apache-2.0`.
- Dependencies from crates.io only. No git or path dependencies outside this workspace.
- Names, docs and gallery text in English.
- Draw only through egui's painter. No shaders, no wgpu callbacks in the library.
- A component never holds a colour of its own; it asks the theme for a role.
- `photophore` on crates.io is at `0.0.0` (name only). Do not publish from this plan.
- The repository stays private until 0.1. Commit locally; do not push or create a remote. Commits carry Sagi's GitHub noreply address, never his personal one.
- No look is final until Sagi picks it from rendered options. This plan only uses looks he already picked (see `docs/design-decisions.md` rows 2 to 5, 9 to 15, 40 for the tone ramps, and 44 for the floating finish's slot only; glass itself is phase 5).

## Review Focus

1. A rectangle with zero or negative size, or a radius larger than half of it, reaches `squircle` or `surface`: nothing is drawn or the radius is clamped; no panic, no NaN point. (Task 4, Task 7)
2. A frame takes very long (window hidden for a minute) or no time at all: a spring stays finite and lands on its target; `dt` of 0 changes nothing. (Task 5)
3. An odd colour is given: a hue outside 0 to 360 or NaN to `Scheme::from_hue` (it wraps; NaN falls back to hue 0), or black, white, a pure grey or a transparent colour to `Scheme::from_colour` or `tones`: the scheme still keeps the three colour rules, and `tones` still gives ten steps falling in lightness, without a panic. (Task 2, Task 3)
4. A drawing function is called on a context where no theme was installed: it draws with `Theme::default()`, it does not panic. (Task 6)
5. The theme is changed again while the last change is still gliding: colours move from where they are now, with no jump back. (Task 6)

---

### Task 1: Workspace and OKLCH colour

**Files:**
- Create: `Cargo.toml` (workspace), `Cargo.lock` (written by cargo), `rust-toolchain.toml`, `.gitignore`
- Modify: `crates/photophore/Cargo.toml` (version `0.1.0-alpha.0`, dependency `egui = "0.38"`, dev-dependency `egui_kittest = { version = "0.38", features = ["wgpu", "snapshot"] }`)
- Modify: `crates/photophore/src/lib.rs` (declares every module of 1a: `palette`, `shape`, `motion`, `theme`, `surface`)
- Create: `crates/photophore/src/palette/mod.rs`, `crates/photophore/src/palette/oklch.rs`
- Create, empty: `crates/photophore/src/shape.rs`, `motion.rs`, `theme.rs`, `surface.rs` (plan's call: so that Tasks 4, 5 and 7 never write `lib.rs` and can run beside the palette tasks; see Sessions)

**Interfaces:**
- Consumes: nothing.
- Produces, in `photophore::palette`:
  - `pub fn oklab_to_linear(lab: [f32; 3]) -> [f32; 3]`
  - `pub fn fit(l: f32, c: f32, h: f32) -> [f32; 3]` (OKLab of that lightness and hue, with as much of chroma `c` as sRGB can show)
  - `pub fn oklch(l: f32, c: f32, h: f32) -> egui::Color32`
  - `pub fn colour_of(lab: [f32; 3]) -> egui::Color32`
  - `pub fn contrast(a: Color32, b: Color32) -> f32` (WCAG ratio, 1 to 21)
  - `pub fn mix(a: Color32, b: Color32, t: f32) -> Color32` (`lerp_to_gamma`, `t` clamped to 0..1)

- [ ] **Step 1: Set up the workspace.** Root `Cargo.toml` with `[workspace] members = ["crates/*"]`, `resolver = "3"`, and `[workspace.package]` carrying `edition = "2024"`, `rust-version = "1.95"`, `license = "MIT OR Apache-2.0"`. `rust-toolchain.toml` with `channel = "1.95.0"`. `.gitignore` with `target/`. `git status` must show a repository on `main`; Sagi initialises it beforehand (see Sessions). If it is not one, stop and ask him; do not run `git init`.

- [ ] **Step 2: Write the failing tests** in `oklch.rs`:

```rust
#[test] fn white_and_black() {
    assert_eq!(oklch(1.0, 0.0, 0.0), Color32::WHITE);
    assert_eq!(oklch(0.0, 0.0, 0.0), Color32::BLACK);
}
#[test] fn srgb_red_round_trips() {
    let c = oklch(0.6280, 0.2577, 29.23);
    assert!(c.r() >= 253 && c.g() <= 3 && c.b() <= 3, "{c:?}");
}
#[test] fn fit_brings_a_colour_no_screen_can_show_into_range() {
    let lab = fit(0.7, 0.5, 140.0);
    assert!(oklab_to_linear(lab).iter().all(|v| (-0.001..=1.001).contains(v)));
    assert!((lab[1].hypot(lab[2])) < 0.5);
    assert!((lab[0] - 0.7).abs() < 1e-6, "lightness is kept");
}
#[test] fn contrast_of_black_on_white_is_21() {
    assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
    assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 1e-6);
}
```

- [ ] **Step 3: Run them.** `cargo test -p photophore palette` Expected: FAIL, the functions do not exist.

- [ ] **Step 4: Move the colour functions** from `../squircle-ui/src/palette.rs` (everything above the `// Schemes` rule) into `oklch.rs`, and `mix` from `../squircle-ui/src/lib.rs`. Re-export them from `palette/mod.rs`.

- [ ] **Step 5: Run them.** `cargo test -p photophore palette` Expected: PASS, 4 tests.

- [ ] **Step 6: Commit.** `git add -A && git commit -m "Workspace and OKLCH colour"`

---

### Task 2: Schemes and tokens

**Files:**
- Create: `crates/photophore/src/palette/tokens.rs`, `crates/photophore/src/palette/scheme.rs`
- Modify: `crates/photophore/src/palette/mod.rs`, `crates/photophore/src/palette/oklch.rs` (`to_oklch`)

**Interfaces:**
- Consumes: Task 1's `oklch`, `fit`, `contrast`, `mix`.
- Produces, in `photophore::palette`:

```rust
pub fn to_oklch(colour: Color32) -> [f32; 3];   // lightness, chroma, hue in degrees
/// The page a colour is measured against by day.
pub const DAY_PAGE: Color32 = Color32::from_rgb(0xf3, 0xf3, 0xf7);
/// `colour`, deepened until it stands out from `page` by `target` to one, gaining colour as it goes.
pub fn deepen(colour: Color32, page: Color32, target: f32) -> Color32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub bg: Color32, pub surface: Color32, pub raised: Color32, pub well: Color32,
    pub line: Color32, pub text: Color32, pub muted: Color32,
    pub accent: Color32, pub on_accent: Color32,
    pub second: Color32, pub third: Color32,
    pub edge_top: Color32, pub edge_bottom: Color32,
    pub shadow: f32,
}
impl Tokens { pub fn lerp(self, to: Tokens, t: f32) -> Tokens }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme { /* private: the colour, its two companions, whether it is Mono */ }
impl Scheme {
    pub const BLUE: Scheme;   pub const PURPLE: Scheme; pub const LILAC: Scheme; pub const PINK: Scheme;
    pub const ROSE: Scheme;   pub const RED: Scheme;    pub const YELLOW: Scheme; pub const BANANA: Scheme;
    pub const GREEN: Scheme;  pub const MINT: Scheme;   pub const SKY: Scheme;
    pub const MONO: Scheme;
    /// The eleven colours round the wheel from the main blue, by name.
    pub const PALETTE: [(&'static str, Scheme); 11];
    /// `PALETTE`, then `("Mono", MONO)`.
    pub const ALL: [(&'static str, Scheme); 12];
    pub const fn from_colour(colour: Color32) -> Scheme;
    pub fn from_hue(hue: f32) -> Scheme;                       // from_colour(oklch(0.70, 0.15, hue))
    pub const fn companions(self, second: Color32, third: Color32) -> Scheme;
    pub fn colour(&self) -> Color32;
    pub fn tokens(&self, dark: bool) -> Tokens;
    pub fn stops(&self, dark: bool) -> [[f32; 3]; 4];          // OKLab, for gradients in phase 5
}
```

The palette, as Sagi chose it (`docs/design-decisions.md` rows 10 to 15). The accent by night is the colour exactly; by day it is `deepen(colour, DAY_PAGE, 1.6)`:

| Name | by night | by day | on it |
|---|---|---|---|
| Blue | 3e7da0 | 3e7da0 | white |
| Purple | 8e7dbe | 8e7dbe | ink |
| Lilac | e4c1f9 | dab4f0 | ink |
| Pink | f7d6e0 | eab3c5 | ink |
| Rose | d88c9a | d88c9a | ink |
| Red | ee6055 | ee6055 | ink |
| Yellow | ffd97d | e4bd5c | ink |
| Banana | ede7b1 | cdc47a | ink |
| Green | 60d394 | 60d394 | ink |
| Mint | d3f8e2 | 89d1a9 | ink |
| Sky | a9def9 | 88cbec | ink |

How a scheme becomes tokens:
- **Greys:** as `Scheme::tokens` in `../squircle-ui/src/palette.rs`, with the colour's own hue and a tint of 0.6. In light mode `raised` is white.
- **Accent:** by night the colour; by day the deepened colour. A colour that does not stand out from its page by 1.6 to one at night (a near-black) is lightened the same way until it does.
- **`on_accent`:** white or the scheme's ink (`oklch(0.2, 0.02, hue)`), whichever has more contrast with the accent.
- **`second`, `third`:** the companions, treated as the accent is (as given by night, deepened by day). In `PALETTE` each colour's companions are the next and the previous colour on the wheel (Blue: Purple and Sky). Without companions they are the colour's hue turned by +34 and -40 degrees.
- **Mono:** greys with no tint; `accent` is `text`, `on_accent` is `bg`, `second` and `third` are `muted`.
- **`deepen`:** exactly the function of that name in `../squircle-ui/src/styles.rs` (steps of 0.004 in lightness; chroma rises toward 0.135 over the first 0.28).
- **`Tokens::lerp`:** `text` and `muted` move late and fast (smoothstep of `t` between 0.38 and 0.62), everything else linearly; see `Tokens::lerp` in the spike's `lib.rs`.

- [ ] **Step 1: Write the failing tests** in `scheme.rs`:

```rust
fn hex(c: Color32) -> String { format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()) }

#[test] fn the_palette_as_chosen() {
    let chosen = [
        ("Blue", "3e7da0", "3e7da0"), ("Purple", "8e7dbe", "8e7dbe"), ("Lilac", "e4c1f9", "dab4f0"),
        ("Pink", "f7d6e0", "eab3c5"), ("Rose", "d88c9a", "d88c9a"), ("Red", "ee6055", "ee6055"),
        ("Yellow", "ffd97d", "e4bd5c"), ("Banana", "ede7b1", "cdc47a"), ("Green", "60d394", "60d394"),
        ("Mint", "d3f8e2", "89d1a9"), ("Sky", "a9def9", "88cbec"),
    ];
    for ((name, scheme), (want, night, day)) in Scheme::PALETTE.iter().zip(chosen) {
        assert_eq!(*name, want);
        assert_eq!(hex(scheme.tokens(true).accent), night, "{name} by night");
        assert_eq!(hex(scheme.tokens(false).accent), day, "{name} by day");
    }
    assert_eq!(Scheme::ALL[11].0, "Mono");
}
#[test] fn every_set_keeps_the_three_rules() {
    for (name, s) in Scheme::ALL {
        for dark in [true, false] {
            let t = s.tokens(dark);
            assert!(contrast(t.text, t.surface) >= 7.0, "{name} dark={dark}: text");
            assert!(contrast(t.on_accent, t.accent) >= 4.5, "{name} dark={dark}: on accent");
            assert!(contrast(t.accent, t.bg) >= 1.5, "{name} dark={dark}: accent against its page");
        }
        assert!(contrast(s.tokens(false).accent, DAY_PAGE) >= 1.6, "{name}: accent against the day page");
    }
}
#[test] fn white_is_written_on_the_blue_and_ink_on_the_rest() {
    assert_eq!(Scheme::BLUE.tokens(true).on_accent, Color32::WHITE);
    for (name, s) in &Scheme::PALETTE[1..] {
        assert_ne!(s.tokens(true).on_accent, Color32::WHITE, "{name}");
    }
}
#[test] fn companions_are_the_neighbours_on_the_wheel() {
    let blue = Scheme::BLUE.tokens(true);
    assert_eq!((hex(blue.second), hex(blue.third)), ("8e7dbe".into(), "a9def9".into()));
    let sky = Scheme::SKY.tokens(true);
    assert_eq!((hex(sky.second), hex(sky.third)), ("3e7da0".into(), "d3f8e2".into()));
    assert_eq!(hex(Scheme::BLUE.tokens(false).third), "88cbec", "a companion is deepened by day too");
}
#[test] fn mono_writes_with_its_ink() {
    for dark in [true, false] {
        let t = Scheme::MONO.tokens(dark);
        assert_eq!(t.accent, t.text);
        assert_eq!(t.on_accent, t.bg);
        assert_eq!(t.bg.r(), t.bg.g(), "no tint in its greys");
    }
}
#[test] fn deepen_leaves_alone_what_already_stands_out() {
    let red = Color32::from_rgb(0xee, 0x60, 0x55);
    assert_eq!(deepen(red, DAY_PAGE, 1.6), red);
    let mint = deepen(Color32::from_rgb(0xd3, 0xf8, 0xe2), DAY_PAGE, 1.6);
    assert_eq!(hex(mint), "89d1a9");
    assert!(to_oklch(mint)[1] > 0.048, "it gained colour as it deepened");
}
#[test] fn odd_colours_still_give_a_usable_set() {             // Review Focus 3
    assert_eq!(Scheme::from_hue(460.0).tokens(true), Scheme::from_hue(100.0).tokens(true));
    assert_eq!(Scheme::from_hue(-260.0).tokens(true), Scheme::from_hue(100.0).tokens(true));
    assert_eq!(Scheme::from_hue(f32::NAN).tokens(true), Scheme::from_hue(0.0).tokens(true));
    for odd in [Color32::BLACK, Color32::WHITE, Color32::from_gray(128), Color32::TRANSPARENT] {
        for dark in [true, false] {
            let t = Scheme::from_colour(odd).tokens(dark);
            assert!(contrast(t.accent, t.bg) >= 1.5, "{odd:?} dark={dark}");
            assert!(contrast(t.on_accent, t.accent) >= 4.5, "{odd:?} dark={dark}");
            assert!(contrast(t.text, t.surface) >= 7.0, "{odd:?} dark={dark}");
        }
    }
}
#[test] fn text_changes_sides_late() {
    let (light, dark) = (Scheme::BLUE.tokens(false), Scheme::BLUE.tokens(true));
    assert_eq!(light.lerp(dark, 0.3).text, light.text);
    assert_eq!(light.lerp(dark, 0.7).text, dark.text);
    assert_ne!(light.lerp(dark, 0.3).bg, light.bg);
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore scheme` Expected: FAIL, `Scheme` does not exist.

- [ ] **Step 3: Implement `to_oklch`, `deepen`, `Tokens` and `Scheme`.** Move `to_oklch` from `../squircle-ui/src/palette.rs` and `deepen` from `../squircle-ui/src/styles.rs`. A `Scheme` only stores colours and a flag, so its constants are `const`; all the colour maths happens in `tokens`. A transparent colour is treated as its opaque self.

- [ ] **Step 4: Run them.** `cargo test -p photophore scheme` Expected: PASS, 8 tests. If `the_palette_as_chosen` or `deepen_leaves_alone_what_already_stands_out` is off by one step in a channel, the port changed the maths: find the difference, do not edit the expected value.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Schemes, tokens and the palette of eleven"`

---

### Task 3: Tone ramps

**Files:**
- Create: `crates/photophore/src/palette/tones.rs`
- Modify: `crates/photophore/src/palette/mod.rs` (re-export), `crates/photophore/src/palette/scheme.rs` (`Scheme::tones`)

**Interfaces:**
- Consumes: Task 1's `fit`, `colour_of`; Task 2's `to_oklch`, `Scheme`, `Scheme::colour`, `Scheme::PALETTE`.
- Produces, in `photophore::palette`:

```rust
/// The names of the ten steps, lightest first.
pub const TONE_STEPS: [u16; 10] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900];
/// The OKLCH lightness of each step, even to the eye.
pub const TONE_LIGHTNESS: [f32; 10] = [0.975, 0.94, 0.885, 0.815, 0.735, 0.645, 0.55, 0.455, 0.36, 0.27];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Strength { #[default] Given, Muted, Vivid }
impl Strength { pub fn factor(self) -> f32 }   // 1.0, 0.55, 1.4

/// Ten steps of `colour`'s hue, lightest first. With `Given`, `colour` itself sits unchanged at `own_step(colour)`.
pub fn tones(colour: Color32, strength: Strength) -> [Color32; 10];
/// The step nearest `colour`'s lightness, as an index into `TONE_STEPS` (the lighter one on a tie).
pub fn own_step(colour: Color32) -> usize;
impl Scheme { pub fn tones(&self, strength: Strength) -> [Color32; 10] }   // tones(self.colour(), strength)
```

The method is `ramp` in `../squircle-ui/scripts/04_tone_ramps.py`, which drew the sheet Sagi approved (`docs/design-decisions.md` row 40). With `[l0, c0, h] = to_oklch(colour)` and a step's lightness `l`: `away` is `(l - l0) / (1 - l0)` above the colour and `(l0 - l) / l0` below it; the step's chroma is `c0 * factor * (1 - 0.72 * away^1.6)`, never below 0; its colour is `colour_of(fit(l, chroma, h))`. A transparent colour is treated as its opaque self, as in Task 2. Plan's call: sRGB is held with Task 1's `fit` (the most chroma that fits), not the script's loop of 0.94 steps, so a clipped step can differ from the sheet by a little; the tests below pin what the sheet shows, not its hex values.

- [ ] **Step 1: Write the failing tests** in `tones.rs`:

```rust
const STRENGTHS: [Strength; 3] = [Strength::Given, Strength::Muted, Strength::Vivid];
const OWN: [(&str, u16); 11] = [
    ("Blue", 600), ("Purple", 500), ("Lilac", 200), ("Pink", 200), ("Rose", 400), ("Red", 500),
    ("Yellow", 200), ("Banana", 100), ("Green", 300), ("Mint", 100), ("Sky", 200),
];
fn chroma(c: Color32) -> f32 { to_oklch(c)[1] }
fn edge(step: usize, hue: f32) -> f32 { let lab = fit(TONE_LIGHTNESS[step], 0.5, hue); lab[1].hypot(lab[2]) } // the most sRGB shows there
fn falls(t: &[Color32; 10]) -> bool { t.windows(2).all(|w| to_oklch(w[0])[0] > to_oklch(w[1])[0]) }

#[test] fn three_strengths_of_ten_steps() {
    assert_eq!(Strength::default(), Strength::Given);
    assert_eq!(STRENGTHS.map(Strength::factor), [1.0, 0.55, 1.4]);
}
#[test] fn the_given_colour_sits_unchanged_at_its_own_step() {
    for ((name, scheme), (want, step)) in Scheme::PALETTE.iter().zip(OWN) {
        assert_eq!(*name, want);
        let own = own_step(scheme.colour());
        assert_eq!(TONE_STEPS[own], step, "{name}");
        assert_eq!(scheme.tones(Strength::Given)[own], scheme.colour(), "{name}");
    }
}
#[test] fn lightness_falls_from_50_to_900() {
    for (name, s) in Scheme::PALETTE { for strength in STRENGTHS { assert!(falls(&s.tones(strength)), "{name} {strength:?}"); } }
}
#[test] fn every_step_is_shown_as_it_was_meant() {
    // A colour sRGB cannot show comes back clamped, off its lightness and its hue.
    for (name, s) in Scheme::PALETTE {
        let (hue, own) = (to_oklch(s.colour())[2], own_step(s.colour()));
        for strength in STRENGTHS {
            for (i, c) in s.tones(strength).into_iter().enumerate() {
                if strength == Strength::Given && i == own { continue; }
                let [l, ch, h] = to_oklch(c);
                assert!((l - TONE_LIGHTNESS[i]).abs() < 0.005, "{name} {strength:?} {}", TONE_STEPS[i]);
                if ch > 0.03 { assert!(((h - hue + 540.0) % 360.0 - 180.0).abs() < 4.0, "{name} {strength:?} {}", TONE_STEPS[i]); }
            }
        }
    }
}
#[test] fn muted_is_quieter_and_vivid_louder_as_far_as_srgb_goes() {
    for (name, s) in Scheme::PALETTE {
        let hue = to_oklch(s.colour())[2];
        let [g, m, v] = STRENGTHS.map(|k| s.tones(k));
        for i in 0..10 {
            let (cg, cm, cv, e) = (chroma(g[i]), chroma(m[i]), chroma(v[i]), edge(i, hue));
            assert!(cm < cg || cg >= e - 0.004, "{name} {}: muted", TONE_STEPS[i]);
            assert!(cv >= cg - 0.002 || cv >= e - 0.004, "{name} {}: vivid", TONE_STEPS[i]);
        }
        let own = own_step(s.colour());
        assert!(chroma(m[own]) < 0.6 * chroma(g[own]), "{name}: about 55% at its own step");
    }
}
#[test] fn odd_colours_still_give_ten_steps() {               // Review Focus 3
    for odd in [Color32::BLACK, Color32::WHITE, Color32::from_gray(128), Color32::TRANSPARENT] {
        for strength in STRENGTHS { assert!(falls(&tones(odd, strength)), "{odd:?} {strength:?}"); }
    }
    assert_eq!(TONE_STEPS[own_step(Color32::BLACK)], 900);
    assert_eq!(TONE_STEPS[own_step(Color32::WHITE)], 50);
    assert_eq!(TONE_STEPS[own_step(Color32::from_gray(128))], 500);
    assert_eq!(tones(Color32::BLACK, Strength::Given)[9], Color32::BLACK);
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore tones` Expected: FAIL, `tones` does not exist.

- [ ] **Step 3: Implement `Strength`, `tones`, `own_step` and `Scheme::tones`** as described above. No division can meet zero: the lightest step is below 1 and the darkest above 0.

- [ ] **Step 4: Run them.** `cargo test -p photophore tones` Expected: PASS, 6 tests. Then `cargo test -p photophore palette` Expected: everything passes. If an own step in `OWN` or a bound is missed, the port changed the maths: compare with the script, do not edit the expected value.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Tone ramps in three strengths"`

---

### Task 4: Shapes

**Files:**
- Modify: `crates/photophore/src/shape.rs` (created empty in Task 1)

**Interfaces:**
- Consumes: nothing.
- Produces, in `photophore::shape`:
  - `#[derive(Clone, Copy, Debug, PartialEq, Default)] pub enum Softness { Crisp, #[default] Soft, Softer, Round }` with `pub fn scale(self) -> Option<f32>`: `Some(0.55)`, `Some(1.0)`, `Some(1.5)`, `None` for `Round`.
  - `pub fn squircle(rect: Rect, radius: f32) -> Vec<Pos2>` (clockwise, convex; empty for a rect with no area)
  - `pub fn outline(rect: Rect, radius: f32, softness: Softness) -> Vec<Pos2>` (`squircle(rect, radius * scale)`; for `Round`, circular corners of `min(half the short side, 28.0)`)
  - `pub fn corner_radius(rect: Rect, radius: f32, softness: Softness) -> f32` (what a rounded-rect shadow under that outline should use)
  - `pub fn icon_tile(rect: Rect) -> Vec<Pos2>`

- [ ] **Step 1: Write the failing tests** in `shape.rs`:

```rust
fn convex(points: &[Pos2]) -> bool {
    let n = points.len();
    (0..n).all(|i| {
        let (a, b, c) = (points[i], points[(i + 1) % n], points[(i + 2) % n]);
        (b - a).x * (c - b).y - (b - a).y * (c - b).x >= -1e-3
    })
}
#[test] fn a_squircle_is_finite_convex_and_inside_its_rect() {
    let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 60.0));
    for radius in [0.0, 4.0, 14.0, 30.0, 500.0] {
        let p = squircle(rect, radius);
        assert!(p.iter().all(|q| q.x.is_finite() && q.y.is_finite()), "radius {radius}");
        assert!(p.iter().all(|q| rect.expand(0.01).contains(*q)), "radius {radius}");
        assert!(convex(&p), "radius {radius}");
    }
}
#[test] fn a_squircle_is_the_same_on_both_sides() {
    let rect = Rect::from_center_size(pos2(0.0, 0.0), vec2(120.0, 80.0));
    let p = squircle(rect, 20.0);
    for q in &p {
        assert!(p.iter().any(|m| (m.x + q.x).abs() < 1e-3 && (m.y - q.y).abs() < 1e-3));
    }
}
#[test] fn it_passes_where_a_circle_of_that_radius_would() {
    // On the corner's diagonal, within a third of a point.
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
    let r = 20.0_f32;
    let on_circle = r * (1.0 - std::f32::consts::FRAC_1_SQRT_2);
    let nearest = squircle(rect, r).iter().map(|q| (q.x - q.y).abs() + (q.x - on_circle).abs()).fold(f32::MAX, f32::min);
    assert!(nearest < 0.7, "{nearest}");
}
#[test] fn nothing_for_a_rect_with_no_area() {              // Review Focus 1
    assert!(squircle(Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 40.0)), 10.0).is_empty());
    assert!(squircle(Rect::from_min_max(pos2(10.0, 10.0), pos2(0.0, 0.0)), 10.0).is_empty());
    assert!(squircle(Rect::NAN, 10.0).is_empty());
}
#[test] fn softness_scales_the_radius() {
    assert_eq!(Softness::default(), Softness::Soft);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
    assert_eq!(outline(rect, 20.0, Softness::Soft), squircle(rect, 20.0));
    assert_eq!(outline(rect, 20.0, Softness::Crisp), squircle(rect, 20.0 * 0.55));
    assert_eq!(corner_radius(rect, 20.0, Softness::Softer), 30.0);
    assert_eq!(corner_radius(rect, 20.0, Softness::Round), 28.0);
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(120.0, 40.0));
    assert_eq!(corner_radius(small, 20.0, Softness::Round), 20.0);
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore shape` Expected: FAIL.

- [ ] **Step 3: Move `squircle`, `superellipse` and `icon_tile`** from `../squircle-ui/src/lib.rs`, with the `.max(0.0)` before each `powf` (without it the quarter-turn cosine is a hair below zero and the point is NaN). Add the empty result for a rect whose width or height is not a positive finite number, and write `outline` and `corner_radius` from `Style::outline` and `Style::corner_radius` in `../squircle-ui/src/styles.rs`.

- [ ] **Step 4: Run them.** `cargo test -p photophore shape` Expected: PASS, 5 tests.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Squircle and the four softnesses"`

---

### Task 5: Motion

**Files:**
- Modify: `crates/photophore/src/motion.rs` (created empty in Task 1)

**Interfaces:**
- Consumes: nothing.
- Produces, in `photophore::motion`:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion { pub stiffness: f32, pub damping: f32 }
pub const SMOOTH: Motion = Motion { stiffness: 260.0, damping: 1.0 };   // colours and fades, in every character
pub const THEME: Motion = Motion { stiffness: 620.0, damping: 1.0 };    // a whole theme changing

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring { pub x: f32, pub v: f32 }
impl Spring {
    pub fn at(x: f32) -> Spring;
    /// Moves toward `target` for `dt` seconds. True once it rests on the target.
    pub fn step(&mut self, target: f32, dt: f32, motion: Motion) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Character { #[default] Snappy, Bouncy, Crisp }
impl Character {
    pub fn touch(self) -> Motion;   // what follows a finger
    pub fn travel(self) -> Motion;  // what moves across
    pub fn arrive(self) -> Motion;  // rows coming in
    pub fn stagger(self) -> f64;    // seconds between one row and the next
}

/// A value that follows `target`, kept in egui's memory under `id`. Starts on its target.
pub fn spring(ui: &egui::Ui, id: egui::Id, target: f32, motion: Motion) -> f32;
/// The same, starting at `start`.
pub fn spring_from(ui: &egui::Ui, id: egui::Id, start: f32, target: f32, motion: Motion) -> f32;
```

The characters, as in the film Sagi chose from (`../squircle-ui/src/motion_board.rs`):

| | touch | travel | arrive | stagger |
|---|---|---|---|---|
| Snappy | 520, 0.62 | 520, 0.80 | 220, 0.85 | 0.045 |
| Bouncy | 380, 0.40 | 360, 0.50 | 170, 0.58 | 0.060 |
| Crisp | 1100, 1.0 | 900, 0.95 | 520, 1.0 | 0.025 |

`step` integrates in sub-steps of at most 1/240 s, treats `dt` above 0.05 as 0.05, and rests when it is within 0.0006 of the target with speed under 0.006. Reduced motion is a flag on the theme (Task 6): with it, `spring` and `spring_from` use `Motion { stiffness: 1400.0, damping: 1.0 }` whatever they were given.

- [ ] **Step 1: Write the failing tests** in `motion.rs`:

```rust
fn run(motion: Motion, hz: f32, seconds: f32) -> (f32, f32) { // (where it ends, the furthest it got)
    let mut s = Spring::at(0.0);
    let mut peak = 0.0_f32;
    for _ in 0..(seconds * hz) as usize { s.step(1.0, 1.0 / hz, motion); peak = peak.max(s.x); }
    (s.x, peak)
}
#[test] fn every_character_arrives() {
    for c in [Character::Snappy, Character::Bouncy, Character::Crisp] {
        for m in [c.touch(), c.travel(), c.arrive()] {
            assert_eq!(run(m, 60.0, 2.0).0, 1.0, "{c:?} {m:?}");
        }
    }
}
#[test] fn snappy_overshoots_a_little_bouncy_more_crisp_not_at_all() {
    let peak = |m| run(m, 240.0, 2.0).1;
    assert!((1.05..1.12).contains(&peak(Character::Snappy.touch())));
    assert!((1.20..1.30).contains(&peak(Character::Bouncy.touch())));
    assert!(peak(Character::Crisp.touch()) <= 1.001);
    assert!(peak(SMOOTH) <= 1.001);
}
#[test] fn the_frame_rate_does_not_change_the_motion() {
    let at = |hz: f32| { let mut s = Spring::at(0.0); for _ in 0..(0.2 * hz) as usize { s.step(1.0, 1.0 / hz, Character::Snappy.touch()); } s.x };
    assert!((at(60.0) - at(240.0)).abs() < 0.01);
    assert!((at(30.0) - at(240.0)).abs() < 0.02);
}
#[test] fn a_long_frame_and_an_empty_one() {                  // Review Focus 2
    let mut s = Spring::at(0.0);
    s.step(1.0, 60.0, Character::Bouncy.touch());
    assert!(s.x.is_finite() && s.v.is_finite());
    let before = s;
    s.step(1.0, 0.0, Character::Bouncy.touch());
    assert_eq!(s, before);
    s.step(1.0, f32::NAN, Character::Bouncy.touch());
    assert_eq!(s, before);
    for _ in 0..200 { s.step(1.0, 60.0, Character::Bouncy.touch()); }
    assert_eq!(s.x, 1.0);
}
#[test] fn the_default_character_is_snappy() {
    assert_eq!(Character::default(), Character::Snappy);
    assert_eq!(Character::Snappy.stagger(), 0.045);
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore motion` Expected: FAIL.

- [ ] **Step 3: Implement.** `Spring::step` is the loop inside `spring_from` in `../squircle-ui/src/lib.rs`, taken out of egui so it can be tested; `spring_from` keeps a `Spring` and a "started" flag in `ctx.data_mut` under `id`, calls `step` with `ui.input(|i| i.stable_dt)`, and requests a repaint until `step` returns true.

- [ ] **Step 4: Run them.** `cargo test -p photophore motion` Expected: PASS, 5 tests.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Springs and the three characters"`

---

### Task 6: Theme

**Files:**
- Create: `crates/photophore/tests/theme.rs`
- Modify: `crates/photophore/src/theme.rs` (created empty in Task 1), `crates/photophore/src/lib.rs` (`install`, `theme`, `look`), `crates/photophore/src/motion.rs` (reduced motion)

**Interfaces:**
- Consumes: `Scheme`, `Tokens` (Task 2); `Softness` (Task 4); `Character`, `spring`, `THEME`, `SMOOTH` (Task 5).
- Produces:

```rust
// photophore::theme
#[derive(Clone, Copy, Debug, PartialEq, Default)] pub enum Finish { #[default] Soft, Satin, Clay }
#[derive(Clone, Copy, Debug, PartialEq, Default)] pub enum Mode { #[default] System, Dark, Light }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub scheme: Scheme, pub finish: Finish, pub softness: Softness,
    pub mode: Mode, pub character: Character, pub reduced_motion: bool,
    /// The finish of floating surfaces (toolbar, menu, dialog, toast, command palette). `None` follows `finish`.
    pub floating_finish: Option<Finish>,
}
impl Default for Theme { /* BLUE, Soft, Softness::Soft, Mode::System, Snappy, false, None */ }
impl Theme {
    pub fn new(scheme: Scheme) -> Theme;                  // the rest as in Default
    pub fn finish(self, finish: Finish) -> Theme;
    pub fn floating_finish(self, finish: Finish) -> Theme; // sets Some(finish)
    pub fn softness(self, softness: Softness) -> Theme;
    pub fn mode(self, mode: Mode) -> Theme;
    pub fn character(self, character: Character) -> Theme;
    pub fn reduced_motion(self, reduced: bool) -> Theme;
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
}

// photophore (crate root)
pub fn install(ctx: &egui::Context, theme: Theme);   // sets the theme; safe to call every frame
pub fn theme(ctx: &egui::Context) -> Theme;          // what was installed, or Theme::default()
pub fn look(ui: &egui::Ui) -> Look;                  // call once per frame per place; glides to the installed theme
```

`look` resolves `Mode::System` from `ctx.system_theme()` (dark when it is `None`), glides `night` with `THEME`, and glides every token toward the installed scheme's tokens with `SMOOTH` (each channel its own spring, started where it is now), so a change made mid-glide continues from the colours on screen. `tokens` at any moment is `light.lerp(dark, night)` of the gliding scheme, which keeps the late change of text. Finish, floating finish, softness and character switch at once.

Phase 1 has no glass: the floating finish is one of the same three (Soft, Satin, Clay). It exists so that in phase 5 glass becomes one more `Finish` that floating surfaces take, with no component changed (spec, "צורות, צללים וגימורים"; `docs/design-decisions.md` row 44).

The spec asks reduced motion to follow the operating system's setting "when it is known". egui 0.38 does not report that setting, so in this plan the flag is the app's to set; following the system is left for when egui reports it.

- [ ] **Step 1: Write the failing tests** in `tests/theme.rs` (drive a bare `egui::Context` with `ctx.run_ui(RawInput { predicted_dt: 1.0 / 60.0, time: Some(t), system_theme, ..Default::default() }, |ui| ..)`, and call `full_output.textures_delta.clear()` on what it returns):

```rust
#[test] fn without_install_the_default_theme_is_used() {       // Review Focus 4
    // look(ui) on a fresh context: tokens == Scheme::BLUE.tokens(true), finish Soft, softness Soft, character Snappy
}
#[test] fn install_is_read_back() {
    // install(&ctx, Theme::new(Scheme::PURPLE).finish(Finish::Clay)); theme(&ctx) == that
}
#[test] fn system_mode_follows_the_system() {
    // system_theme Some(Light): after 60 frames look.night == 0.0 and tokens == BLUE.tokens(false)
    // system_theme None: night == 1.0
    // Mode::Light with system_theme Some(Dark): night == 0.0
}
#[test] fn a_change_of_scheme_glides() {
    // BLUE dark, settle. install PURPLE. One frame later the accent is neither BLUE's nor PURPLE's.
    // 90 frames later tokens == PURPLE.tokens(true).
}
#[test] fn a_change_made_mid_glide_starts_from_where_it_is() { // Review Focus 5
    // BLUE dark, settle. install YELLOW, run 6 frames, note the accent `mid`. install GREEN, run 1 frame.
    // The accent is within 12 per channel of `mid` (it did not jump back to BLUE or ahead to YELLOW).
}
#[test] fn finish_softness_and_character_switch_at_once() {
    // install with Finish::Satin, Softness::Round, Character::Crisp: the next frame's look has them.
}
#[test] fn the_floating_finish_follows_the_theme_unless_set() {
    // Theme::default().floating_finish == None.
    // install(.finish(Finish::Clay)): look.floating_finish == Clay.
    // install(.finish(Finish::Clay).floating_finish(Finish::Satin)): look.finish == Clay, look.floating_finish == Satin.
    // install(.floating_finish(Finish::Satin).finish(Finish::Soft)): look.floating_finish is still Satin.
}
#[test] fn reduced_motion_makes_springs_plain() {
    // install(.reduced_motion(true)); spring_from(ui, id, 0.0, 1.0, Character::Bouncy.touch()) over 30 frames never exceeds 1.0005 and ends at 1.0
}
```

Write each as real assertions on the values named in its comment.

- [ ] **Step 2: Run them.** `cargo test -p photophore --test theme` Expected: FAIL.

- [ ] **Step 3: Implement** `theme.rs`, `install`, `theme`, `look`. The installed `Theme` lives in `ctx.data_mut` under one fixed `Id`. `spring` and `spring_from` in `motion.rs` read the installed theme's `reduced_motion`.

- [ ] **Step 4: Run them.** `cargo test -p photophore --test theme` Expected: PASS, 8 tests. Then `cargo test -p photophore` Expected: everything passes.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Theme, install and the gliding look"`

---

### Task 7: Surfaces and the three finishes

**Files:**
- Create: `crates/photophore/tests/surface.rs`, `crates/photophore/tests/snapshots/` (written by the test)
- Modify: `crates/photophore/src/surface.rs` (created empty in Task 1)

**Interfaces:**
- Consumes: `look`, `Look`, `Finish` (Task 6); `outline`, `corner_radius` (Task 4); `mix` (Task 1).
- Produces, in `photophore::surface`:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role { Surface, Raised, Well, Accent }

/// What `surface` painted, for callers that put something on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Painted { pub fill: Color32, pub ink: Color32 }

/// A surface of `role` in `rect`, drawn in the theme's finish. `lift` 0 rests on the page, 1 floats.
pub fn surface(ui: &egui::Ui, look: &Look, rect: Rect, radius: f32, role: Role, lift: f32) -> Painted;
/// A floating surface (toolbar, menu, dialog, toast, command palette): as `surface`, in `look.floating_finish`.
pub fn floating(ui: &egui::Ui, look: &Look, rect: Rect, radius: f32, role: Role, lift: f32) -> Painted;
/// The fill a role gets in this look, before any finish is applied.
pub fn fill_of(look: &Look, role: Role) -> Color32;
```

`surface` and `floating` share one drawing function that takes the finish; only which finish they pass differs. A floating surface never reads `look.finish`, and a resting one never reads `look.floating_finish`.

How each finish draws, as on the sheet Sagi chose from (`renders/styles2/sheet.png`; code in `Style::plate`, `Style::hollow`, `Style::fill_sheen` of `../squircle-ui/src/styles.rs` and `shadow`, `hairline` of `../squircle-ui/src/lib.rs`):

- **Soft:** flat fill; for `lift > 0` two shadows (a tight one and a wide one that grows with `lift`); a one-pixel hairline from `edge_top` to `edge_bottom`.
- **Satin:** as Soft, with the fill 7.5% lighter at the top and 9.75% darker at the bottom.
- **Clay:** `Surface` takes the page's colour and `Raised` a slightly lighter one; lifted surfaces are lit from the upper left and shaded to the lower right (two blurred shadows: by night white at alpha 20 and black at 150, by day white at 210 and black at 46); no hairline.
- **`Well`** in every finish is a hollow: `well` fill with a one-pixel `line` edge; in Clay, shaded along its upper left instead of the edge.
- **`Accent`** fills with `accent`; `ink` is `on_accent`. For the other roles `ink` is `text`.
- `fill_of(look, Role::Surface)` is `tokens.bg` in Clay and `tokens.surface` otherwise.

- [ ] **Step 1: Write the failing tests** in `tests/surface.rs`:

```rust
#[test] fn clay_is_made_of_the_page() {
    // look with Finish::Clay: fill_of(Surface) == tokens.bg; with Soft: == tokens.surface
}
#[test] fn floating_surfaces_take_their_own_finish() {
    // look with finish Clay, floating_finish Clay: floating(.., Role::Surface, 1.0).fill == surface(.., Role::Surface, 0.3).fill == tokens.bg
    // finish Clay, floating_finish Soft: surface(..).fill == tokens.bg, floating(..).fill == tokens.surface
    // finish Soft, floating_finish Clay: surface(..).fill == tokens.surface, floating(..).fill == tokens.bg
}
#[test] fn the_ink_reads_on_its_surface() {
    // for all 12 sets x dark/light x 3 finishes x 4 roles: contrast(painted.ink, painted.fill) >= 4.5
}
#[test] fn odd_rects_draw_nothing_and_do_not_panic() {        // Review Focus 1
    // surface() and floating() with a zero-size rect, an inverted rect, Rect::NAN, radius 500.0, radius -3.0, lift -1.0 and lift 9.0:
    // returns, and the frame's shapes contain no NaN position
}
#[test] fn the_six_approved_looks() {
    // A 440x240 board: one Surface (lift 0.3) holding a Raised (lift 0.3), a Well and an Accent, radius 22 and 14.
    // harness.snapshot("surface_{finish}_{mode}") for Soft, Satin, Clay x night, day (BLUE).
}
```

Write the first four as real assertions. The fifth uses `egui_kittest::Harness::builder().with_size(..).with_pixels_per_point(2.0).wgpu()` and `snapshot`.

- [ ] **Step 2: Run them.** `cargo test -p photophore --test surface` Expected: FAIL.

- [ ] **Step 3: Implement `surface.rs`.**

- [ ] **Step 4: Run them, writing the snapshots.** `UPDATE_SNAPSHOTS=true cargo test -p photophore --test surface` Expected: PASS, six PNGs in `tests/snapshots/`.

- [ ] **Step 5: Compare with what was approved.** Open the six PNGs beside `../squircle-ui/renders/styles2/sheet.png`. The card, the raised marker, the hollow field and the primary button on that sheet are these four roles: the depth, edges and fills must match board for board (1 Soft and 5 Soft light, 2 Satin, 3 Deep clay and 4 Clay). If one does not, fix `surface.rs` and repeat Step 4. Do not go on with a mismatch.

- [ ] **Step 6: Run them once more without updating.** `cargo test -p photophore --test surface` Expected: PASS.

- [ ] **Step 7: Commit.** `git add -A && git commit -m "Surfaces in the three finishes"`

---

### Task 8: Gallery shell

**Files:**
- Create: `crates/photophore-gallery/Cargo.toml` (`publish = false`; `photophore = { path = "../photophore" }`, `eframe = { version = "0.38", default-features = false, features = ["default_fonts", "wgpu"] }`; dev-dependency `egui_kittest` as in Task 1)
- Create: `crates/photophore-gallery/src/lib.rs` (the pages), `crates/photophore-gallery/src/main.rs` (the window), `crates/photophore-gallery/tests/gallery.rs`
- Modify: `Cargo.lock`, `README.md`

**Interfaces:**
- Consumes: everything Tasks 1 to 7 produce.
- Produces, in `photophore_gallery`:
  - `pub struct Gallery { pub theme: photophore::Theme, pub page: Page }` with `Default`
  - `#[derive(Clone, Copy, Debug, PartialEq, Default)] pub enum Page { #[default] Colour, Shape, Surface, Motion }`
  - `impl Gallery { pub fn ui(&mut self, ui: &mut egui::Ui) }` (installs `self.theme`, draws the bar and the page)

The bar: six plain egui `ComboBox`es (Scheme by name from `Scheme::ALL`, twelve of them, Finish, Floating with "As finish" for `None` and the three finishes, Softness, Mode, Character) and the four pages as `selectable_label`s. Plain egui controls and egui's default font are right here: Photophore's own components and text arrive in plans 1b to 1d and replace them then.

The pages:
- **Colour:** the scheme's `tones` in the three strengths, ten steps each labelled 50 to 900, a dot on the given colour's own step (as on `../squircle-ui/renders/tones/sheet.png`); and one swatch per token with its name. For `text`, `accent` and `on_accent` the label is `"{name}  {has:.1} : 1  (needs {needs:.1})"`, with `"  FAILS"` appended when it has less than it needs. What each needs: `text` 7.0 against `surface`, `on_accent` 4.5 against `accent`, `accent` 1.6 against the day page (by night, against `bg`).
- **Shape:** the same 200x64 rectangle at radius 14 in the four softnesses, labelled.
- **Surface:** the four roles at `lift` 0, 0.3 and 1, then one row drawn with `floating` at `lift` 1, labelled with the floating finish in use.
- **Motion:** a dot that follows the pointer's x with `touch`, `travel` and `arrive` on three rows, and a button (plain egui) that restarts a staggered arrival of five rows.

- [ ] **Step 1: Write the failing tests** in `tests/gallery.rs`:

```rust
#[test] fn every_combination_draws() {
    // for each of 12 schemes x 3 finishes x 4 softnesses x {Dark, Light} x 4 pages:
    // a Harness (no renderer) runs Gallery::ui for 3 frames without panicking,
    // and no shape of the frame has a NaN or infinite coordinate
}
#[test] fn the_colour_page_reports_the_rules_as_kept() {
    // BLUE, Dark, Page::Colour: harness.get_by_label_contains("7.0") exists for the text swatch,
    // and no label contains "FAILS"
}
#[test] fn the_default_gallery_looks_like_this() {
    // 900x640 at 2 pixels per point, wgpu: harness.snapshot("gallery_colour_blue_soft_night")
}
```

Write them as real code. For the first, gather the frame's shapes from `harness.ctx` output via `egui::Context::run_ui` if the harness does not expose them.

- [ ] **Step 2: Run them.** `cargo test -p photophore-gallery` Expected: FAIL.

- [ ] **Step 3: Implement `Gallery` and `main.rs`** (`eframe::run_native("Photophore", ..)` with an 900x640 window, calling `gallery.ui(ui)` from `App::ui`).

- [ ] **Step 4: Run them, writing the snapshot.** `UPDATE_SNAPSHOTS=true cargo test -p photophore-gallery` then `cargo test -p photophore-gallery` Expected: PASS, 3 tests.

- [ ] **Step 5: Run the whole workspace's checks.** `cargo test --workspace` Expected: all pass. `cargo clippy --workspace --all-targets -- -D warnings` Expected: no output. `cargo fmt --all -- --check` Expected: no output.

- [ ] **Step 6: See it.** `cargo run -p photophore-gallery --release`: the window opens; switching Scheme glides the colours; switching Mode changes the page without the text vanishing midway; the Motion page moves in the chosen character.

- [ ] **Step 7: Update `README.md`** (Status: phase 1a done, with the date; Files: the two crates and how to run the gallery; Where to pick up: plan 1b) and commit. `git add -A && git commit -m "Gallery shell"`

---

## Sessions

Each task runs in its own session, on Opus, with all context taken from this folder.

**Sagi's to decide before the first session, not a session's:**
- The folder is not a git repository yet, and every task ends in a commit. It needs `git init -b main` here first, with `user.email` set in this repository to his GitHub noreply address, never his personal one. No session runs `git init` or changes git config.
- Nothing is pushed or published from this plan: no remote, no `git push`, no `cargo publish`.

**Paste this to start any session, then the task's row below:**

> Implement one task of `docs/superpowers/plans/2026-12-06-phase-1a-foundations.md` in `/Users/admin/Documents/vs projects 2026/photophore/`, with superpowers:executing-plans, for that task only. Read first: the plan's header, Global Constraints and Review Focus, then your task in full; then `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md` (Hebrew) and the rows of `docs/design-decisions.md` your row names. `../squircle-ui/` is read-only: move code from it as the task says, never edit it. Write only the files your row lists; if another must change, stop and ask Sagi. Never touch `crates/photophore-ui/`. No push, publish, remote or git config. Done means every run step of the task printed what it expects and the task's commit is made.

| Task | Needs | Read also | Writes only | Done when |
|---|---|---|---|---|
| 1 Workspace, OKLCH | Sagi's `git init` | `../squircle-ui/src/palette.rs`, `../squircle-ui/src/lib.rs` | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`, `crates/photophore/Cargo.toml`, `crates/photophore/src/lib.rs`, `src/palette/mod.rs`, `src/palette/oklch.rs`, empty `src/shape.rs`, `src/motion.rs`, `src/theme.rs`, `src/surface.rs` | `cargo test -p photophore palette`: 4 pass |
| 2 Schemes, tokens | 1 | rows 10 to 15; `../squircle-ui/src/palette.rs`, `styles.rs` (`deepen`), `lib.rs` (`Tokens::lerp`) | `src/palette/tokens.rs`, `scheme.rs`, `mod.rs`, `oklch.rs` | `cargo test -p photophore scheme`: 8 pass |
| 3 Tone ramps | 2 | row 40; `../squircle-ui/scripts/04_tone_ramps.py`, `../squircle-ui/renders/tones/sheet.png` | `src/palette/tones.rs`, `mod.rs`, `scheme.rs` (only `Scheme::tones`) | `cargo test -p photophore tones`: 6 pass; `cargo test -p photophore palette`: all pass |
| 4 Shapes | 1 | row 5; `../squircle-ui/src/lib.rs`, `styles.rs` | `src/shape.rs` | `cargo test -p photophore shape`: 5 pass |
| 5 Motion | 1 | row 9; `../squircle-ui/src/motion_board.rs`, `lib.rs` | `src/motion.rs` | `cargo test -p photophore motion`: 5 pass |
| 6 Theme | 2, 4, 5 | rows 3 and 44 | `src/theme.rs`, `src/lib.rs`, `src/motion.rs` (reduced motion only), `tests/theme.rs` | `cargo test -p photophore --test theme`: 8 pass; `cargo test -p photophore`: all pass |
| 7 Surfaces | 6 | rows 3 and 44; `../squircle-ui/renders/styles2/sheet.png`, `../squircle-ui/src/styles.rs`, `lib.rs` | `src/surface.rs`, `tests/surface.rs`, `tests/snapshots/` | Step 5's comparison holds board for board; `cargo test -p photophore --test surface` passes without `UPDATE_SNAPSHOTS` |
| 8 Gallery | 1 to 7 | the whole plan's Interfaces blocks | `crates/photophore-gallery/`, `Cargo.lock`, `README.md` | Step 5's three commands are clean; Step 6's window behaves as described |

Paths under `src/` and `tests/` are in `crates/photophore/`.

**What can run at the same time.** After Task 1 there are three lanes: Tasks 2 then 3; Task 4; Task 5. Task 6 waits for 2, 4 and 5; Task 3 can still run beside 6 and 7. Task 8 runs alone, last. Never together: 2 and 3 (both write `palette/mod.rs` and `scheme.rs`), 5 and 6 (`motion.rs`), and Task 1 or 8 with anything.

Sessions that run at the same time need a git worktree each (plan's call): the library's unit tests compile as one crate, so one session's half-written failing test stops the other's `cargo test`. Each such session works on a branch `1a/task-N` cut from `main` once the tasks it needs are merged, and Sagi merges it when it is done; no two tasks write the same file, so the merges are clean. Only Tasks 1 and 8 commit `Cargo.lock`. Where worktrees live is Sagi's call: the workspace's `../AGENTS.md` forbids both nested copies inside a project and loose folders at its root. Without worktrees, run the tasks one at a time, 1 to 8.
