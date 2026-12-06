# Photophore UI

An open design and motion system for Rust interfaces, as a layer on egui. Soft shapes, quiet colour, spring motion, real right-to-left text, and skills that teach agents to build with it.

## Status

- 2026-12-06: named (the kit is called Photophore UI; the crate is `photophore`), look and motion chosen in option rounds. Phase 1 design approved by Sagi. Build plan for phase 1a (foundations) written.
- 2026-12-06, night: every component's look chosen (`docs/design-decisions.md`, rows 18 to 44); the spec updated and approved again; the 1a plan updated to match.
- 2026-12-06, late: this folder is a local git repository (branch `main`, no remote).
- 2026-12-06: **phase 1a (foundations) done.** The `photophore` crate has colour (OKLCH, the palette of eleven and Mono, tone ramps in three strengths), shapes (squircle, four softnesses), motion (springs, three characters, reduced motion), the theme (install, the gliding look, a floating finish of its own) and surfaces in the three finishes. The gallery shows them. A fresh review of the whole range found three faults, fixed with tests (every accent reads at 4.5:1, greys stay grey, stiff springs stay finite). `cargo test --workspace`: 47 tests pass; clippy and rustfmt are clean. Four minor findings were left, and are fixed in 1c.
- 2026-12-06, later: the colour sets were replaced by his own palette of eleven colours and Mono, and the scope was widened to seven phases. The design doc, the decisions log and the 1a plan are updated to match.
- Next: the look of every component is chosen by him, round by round, before the work is split between agents (each task in its own session, on Opus). No kit code here yet.
- 2026-12-06: **phase 1b (text and languages) done.** `photophore::text` has Manrope and Assistant in a scale of five styles (Title 24/700, Heading 18/620, Body 14/400, Label 13/620, Caption 11.5/400), mixed Hebrew and Latin lines set in the order of the Unicode bidirectional algorithm, a `Text` label, and `TextField` moved from Noctiluca and drawn as the chosen Well. The theme has a direction (Auto from the system's language, Ltr, Rtl). The gallery has a Text page and a Direction control. A fresh review found four faults, fixed with tests (fonts come back if the app sets its own later, words keep their marks, Backspace takes a single point, a single-line field shows a line break it was given as a space). `cargo test --workspace`: 90 tests pass; clippy and rustfmt are clean. Three minor findings were left, and are fixed in 1c.
- 2026-12-06: **phase 1c (layout) done.** `photophore::layout` has `Piece` (measure, then show), the spacing scale (`Space`: 4, 8, 12, 16, 24, 32), `Row` (with `wrapping()` and `stack_below(width)`), `Column`, `Stack`, `Spacer`, and `Egui` for plain egui widgets inside; laid out with `taffy` 0.16, turned over by themselves from the right. `Text` and `TextField` are pieces. The seven minor findings left by the 1a and 1b reviews are fixed (one change of look: the Satin accent no longer lightens toward its top, so white text on it keeps 4.5:1). The gallery has a Layout page. A fresh review found four faults, fixed with tests (a row that stacks below a width now works inside another container, squeezed text is cut at its own edge, a field leaves room for its label, a field keeps its own width). Eight minor findings are left for later: the springs registry is copied on every spring call; an egui widget always wider than its rect is redrawn every frame; children of an off-screen container are not shown (a focused field scrolled away loses focus); padding wider than the room overshoots the measure; two `TextField::id_salt` in sibling containers of one Ui collide; a doc line glued in `surface.rs`; dead code in the gallery's Layout page; the eight-deep timing test is loose. `cargo test --workspace`: 117 tests pass (and one timing test run in release); clippy and rustfmt are clean.
- 2026-12-06: **phase 1d (the components and the icon set) done.** `photophore::icon` holds the 256 approved icons (block H approved the same day), drawn fine or solid, plain, slashed, badged, in a circle or a square, rasterised with `tiny-skia` into cached textures so cut-outs are real holes. `photophore::widgets` has `Surface`, `Button`, `IconButton`, `Toggle`, `Checkbox`, `Radio`, `Slider`, `Segmented`, `Badge`, `Chip`, counts on icons, `Divider` and the Ink `Tooltip`, each in the look he chose (numbers in `docs/component-looks.md`), with states, sizes, AccessKit names and roles, the keyboard and a focus ring, in every scheme, finish, softness, mode and direction. Divider and Chip had no option round; they follow the boards' drawn uses and wait for his word. The gallery has a Components page. A fresh review found four faults, fixed with tests (focus kept when a widget moves, a short slider with ticks, the knob and the chosen segment raised with their shadow, plain egui content cut at its own edge). `cargo test --workspace`: 175 tests pass; clippy and rustfmt are clean. Minor findings left: tooltip text not yet in AccessKit, focus ring 1.4 points wider than the looks, long segment labels cut at both ends, the icon cache bounded by count not bytes, a squeezed chip's close mark, a plain vertical slider's height, the keyboard-walk test, long tooltips past the screen, and a slow gallery test.
- 2026-12-06, end of day: typography closed (Manrope for Latin, Assistant for Hebrew). Icons: 36 approved after rounds 1 and 2 (heart and link settled); round 3, 42 new icons, waits for his marks.

## Where to pick up

1. **Plan 1e, small feedback:** `Toast` (Card), `Loader` (Bars in a Wave), `Progress` (the six kinds with the Soft sheen), `Skeleton`, success and failure states of a button and a field; then **plan 1f, for agents**: `photophore-check` and the skill.
3. Beside the plans: more icon blocks, shown to Sagi as sheets (`../squircle-ui/scripts/03_icon_block_sheet.py`).
- `crates/photophore/` was an empty 0.0.0 package holding the name; it is now the kit (0.1.0-alpha.0, not published). The repository goes public at 0.1.

## Files

- `crates/photophore/`: the kit. `src/palette/` (OKLCH, schemes, tokens, tone ramps), `src/shape.rs`, `src/motion.rs`, `src/theme.rs`, `src/surface.rs`, `src/text/` (fonts and scale, line order, runs, `Text`, the edit model, `TextField`), `src/layout/` (pieces, the scale, rows and columns, stacks, egui inside), `src/icon/` (the 256 icons and their drawing), `src/widgets/` (the components), `assets/fonts/` (Manrope and Assistant with their OFL licences); tests in `src/` and `tests/`, snapshots in `tests/snapshots/`.
- `crates/photophore-gallery/`: the gallery. Run it with `cargo run -p photophore-gallery --release`.
- `crates/photophore-ui/`: an empty 0.0.0 package that holds the full name, published by Sagi's word on 2026-12-06: https://crates.io/crates/photophore-ui
- `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`: the phase 1 design (Hebrew, approved).
- `docs/superpowers/plans/2026-12-06-phase-1a-foundations.md`: the build plan for phase 1a (done).
- `docs/superpowers/plans/2026-12-06-phase-1b-text.md`: the build plan for phase 1b (done).
- `docs/superpowers/plans/2026-12-06-phase-1c-layout.md`: the build plan for phase 1c (done).
- `docs/superpowers/plans/2026-12-06-phase-1d-components.md`: the build plan for phase 1d (done).
- `docs/component-looks.md`: the chosen looks in numbers, read out of the option boards.
- `docs/design-decisions.md`: every design choice made so far, with the sheet it was chosen from.

## Elsewhere

- `../squircle-ui/`: the throwaway spikes and the option sheets (`renders/styles*/sheet.png`). Code moves here from there only through the approved design.
- `../egui-hebrew/`: the Hebrew fixes proposed to egui.
