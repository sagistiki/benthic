# Photophore UI

An open design and motion system for Rust interfaces, as a layer on egui. Soft shapes, quiet colour, spring motion, real right-to-left text, and skills that teach agents to build with it.

## Status

- 2026-12-06: named (the kit is called Photophore UI; the crate is `photophore`), look and motion chosen in option rounds. Phase 1 design approved by Sagi. Build plan for phase 1a (foundations) written.
- 2026-12-06, night: every component's look chosen (`docs/design-decisions.md`, rows 18 to 44); the spec updated and approved again; the 1a plan updated to match.
- 2026-12-06, late: this folder is a local git repository (branch `main`, no remote).
- 2026-12-06: **phase 1a (foundations) done.** The `photophore` crate has colour (OKLCH, the palette of eleven and Mono, tone ramps in three strengths), shapes (squircle, four softnesses), motion (springs, three characters, reduced motion), the theme (install, the gliding look, a floating finish of its own) and surfaces in the three finishes. The gallery shows them. A fresh review of the whole range found three faults, fixed with tests (every accent reads at 4.5:1, greys stay grey, stiff springs stay finite). `cargo test --workspace`: 47 tests pass; clippy and rustfmt are clean. Four minor findings are left for later: the NaN checks in two tests cannot see a NaN; on a Satin accent, white text near the top reads 3.94:1; `corner_radius` passes a negative radius through; spring state is never freed from egui's memory.
- 2026-12-06, later: the colour sets were replaced by his own palette of eleven colours and Mono, and the scope was widened to seven phases. The design doc, the decisions log and the 1a plan are updated to match.
- Next: the look of every component is chosen by him, round by round, before the work is split between agents (each task in its own session, on Opus). No kit code here yet.
- 2026-12-06: **phase 1b (text and languages) done.** `photophore::text` has Manrope and Assistant in a scale of five styles (Title 24/700, Heading 18/620, Body 14/400, Label 13/620, Caption 11.5/400), mixed Hebrew and Latin lines set in the order of the Unicode bidirectional algorithm, a `Text` label, and `TextField` moved from Noctiluca and drawn as the chosen Well. The theme has a direction (Auto from the system's language, Ltr, Rtl). The gallery has a Text page and a Direction control. A fresh review found four faults, fixed with tests (fonts come back if the app sets its own later, words keep their marks, Backspace takes a single point, a single-line field shows a line break it was given as a space). `cargo test --workspace`: 90 tests pass; clippy and rustfmt are clean. Three minor findings are left for later: the Arabic letter mark (U+061C) shows as a box; pasted U+2028/U+2029 and other rare separators are not turned into spaces; a Hebrew stretch under a left-to-right override (U+202D) is drawn reversed.
- 2026-12-06, end of day: typography closed (Manrope for Latin, Assistant for Hebrew). Icons: 36 approved after rounds 1 and 2 (heart and link settled); round 3, 42 new icons, waits for his marks.

## Where to pick up

1. **Plan 1c, layout:** write it from the spec (start and end sides from `look.rtl`, spacing, the window's frame), then run it here as 1a and 1b were.
2. Then plans 1d (the components, with the looks in `docs/design-decisions.md` rows 18 to 44, and the icon set) and 1e (for agents).
3. Beside the plans: more icon blocks, shown to Sagi as sheets (`../squircle-ui/scripts/03_icon_block_sheet.py`).
- `crates/photophore/` was an empty 0.0.0 package holding the name; it is now the kit (0.1.0-alpha.0, not published). The repository goes public at 0.1.

## Files

- `crates/photophore/`: the kit. `src/palette/` (OKLCH, schemes, tokens, tone ramps), `src/shape.rs`, `src/motion.rs`, `src/theme.rs`, `src/surface.rs`, `src/text/` (fonts and scale, line order, runs, `Text`, the edit model, `TextField`), `assets/fonts/` (Manrope and Assistant with their OFL licences); tests in `src/` and `tests/`, snapshots in `tests/snapshots/`.
- `crates/photophore-gallery/`: the gallery. Run it with `cargo run -p photophore-gallery --release`.
- `crates/photophore-ui/`: an empty 0.0.0 package that holds the full name, published by Sagi's word on 2026-12-06: https://crates.io/crates/photophore-ui
- `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`: the phase 1 design (Hebrew, approved).
- `docs/superpowers/plans/2026-12-06-phase-1a-foundations.md`: the build plan for phase 1a (done).
- `docs/superpowers/plans/2026-12-06-phase-1b-text.md`: the build plan for phase 1b (done).
- `docs/design-decisions.md`: every design choice made so far, with the sheet it was chosen from.

## Elsewhere

- `../squircle-ui/`: the throwaway spikes and the option sheets (`renders/styles*/sheet.png`). Code moves here from there only through the approved design.
- `../egui-hebrew/`: the Hebrew fixes proposed to egui.
