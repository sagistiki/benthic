# Phase 3c: icons that change state (Morph), closing 0.3

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** An icon that changes state bends its own lines into the new icon (Morph, row 63), on the theme's spring; `IconButton::morph` does it for a button with two states; then phase 3 closes as 0.3.0.

**Architecture:** `photophore::icon::morph` turns two icons' parts into the parts of a moment between them: matched parts are resampled to the same number of points along their length (a closed part turned and set the way that keeps its points nearest the other's), then each point goes from one to the other; a part with no match shrinks to a point (its middle, or an end or point a hand-drawn pair names). Eight pairs drawn by hand say which part goes to which, and replace a part when one icon needs more pieces to bend well. `MorphIcon` rasterises the moment like `Icon` (tiny-skia, the same styles), keeping the textures in the same cache by the moment rounded to 1/64. At 0 and 1 it is the icon itself.

**Tech Stack:** Rust 1.95, egui 0.38, tiny-skia (already used), egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-3-motion-design.md` (3c, and "פחות תנועה"); row 63 of `docs/design-decisions.md`; board `crates/photophore-gallery/options/icons_motion.mp4` (option 1; its drawing in `crates/photophore-gallery/tests/options_3.rs`, `morphed`).

## Global Constraints

- egui 0.38, no new dependency. The move on `look.character.travel()`; with reduced motion the icon swaps with no morph.
- An icon in the middle of a change never looks like a blob: its ink stays within the ink of its two ends (at most 1.3 times the larger).
- At 0 and at 1 a morph is exactly the icon (the same mask).
- The pairs drawn by hand (the design): play↔pause, menu↔close, plus↔check, plus↔close, arrow-down↔arrow-up, eye↔eye slashed, volume↔volume-x, sun↔moon; any other two icons morph by the general rule.
- Icons that point a way are mirrored in Hebrew in a morph as they are still.

## Review Focus

1. Any two icons of the set, any variant, any moment (also past 0 and 1, where Snappy overshoots) morph without a panic, NaN or empty mask (Task 1 `every_pair_morphs`).
2. The middle of a hand pair is not a blob, in the fine and the solid style (Task 2 `no_pair_is_a_blob`).
3. A button toggled quickly back and forth turns around from where its icon is, without a jump (Task 3 `a_morph_turns_around`).
4. Reduced motion: no in-between at all (Task 3 `reduced_motion_swaps`).
5. Hebrew: an arrow that is mirrored still is mirrored through its morph (Task 2 `mirrored_through_the_morph`).

---

### Task 1: the morph of parts

**Files:**
- Create: `crates/photophore/src/icon/morph.rs` (`pub(crate) fn morph(a: &[Part], b: &[Part], plan: &Plan, t: f32) -> Vec<Part>`, `Plan`, `Link { Both(usize, usize), Leave(usize, Anchor), Arrive(usize, Anchor) }`, `Anchor { Middle, Start, End, At(f32, f32) }`, `Plan::general(a, b)`); unit tests in it.
- [ ] **Step 1: Failing tests**: `the_ends_are_the_icons` (at 0 the parts are `a`'s, at 1 `b`'s); `a_lone_part_shrinks_to_its_anchor`; `a_closed_part_bends_the_short_way` (a ring to a square: no point travels more than the square's half side); `every_pair_morphs` (RF 1: every pair of the first 40 icons and five variants, t in −0.1, 0.3, 0.5, 1.1: finite points, non-empty mask).
- [ ] **Step 2–4:** run, implement (96 points a part; open parts reversed when nearer; a closed part to an open one is drawn open, its closing segment included), run. **Step 5:** commit "Morph of parts".

### Task 2: the pairs drawn by hand, `MorphIcon`

**Files:**
- Modify: `morph.rs` (`fn plan_for(from: (&str, Variant), to: (&str, Variant)) -> (Vec<Part>, Vec<Part>, Plan)`: the eight pairs either way, else `Plan::general`); `widget.rs` (`MorphIcon::new(from, to, t)`, `.variants(Variant, Variant)`, `.size`, `.solid`, `.colour`, `paint`, `paint_on`, `Widget`; the texture key gains the second icon and the moment); `icon/mod.rs` exports `MorphIcon`.
- Test: `crates/photophore/tests/icon_morph.rs`; snapshot `morph_pairs.png` (the eight pairs at 0, ¼, ½, ¾, 1; fine above, solid below).
- Pairs: play↔pause (the triangle split in two halves, one to each bar, as on the board); menu↔close (top and bottom to the two strokes, the middle shrinks to the centre); plus↔check (across to the short stroke, up to the long one: the check in two strokes); plus↔close (each line to the stroke it turns into); arrows (shaft to shaft, head to head); eye↔eye slashed (the slash and its gap grow from its start); volume↔volume-x (speaker to speaker, the waves to the strokes); sun↔moon (the ring to the moon, the rays shrink to their inner ends).
- [ ] **Step 1: Failing tests**: `a_morph_at_its_ends_is_the_icon` (masks equal to `Icon`'s); `no_pair_is_a_blob` (RF 2); `the_pairs_go_either_way`; `mirrored_through_the_morph` (RF 5); `morphs_look_like_this`.
- [ ] **Step 2–4:** run, implement, run; look at the snapshot frame by frame. **Step 5:** commit "MorphIcon and the pairs".

### Task 3: `IconButton::morph`

**Files:**
- Modify: `crates/photophore/src/widgets/button.rs`: `IconButton::morph(self, to: &'a str, to_label: &'a str, on: bool)`: shows `to` (and says `to_label`) when `on`, its icon bending between them on the travel spring; with reduced motion it swaps.
- Test: `crates/photophore/tests/widgets_icon_morph.rs`.
- [ ] **Step 1: Failing tests**: `the_button_says_its_state`; `the_icon_bends_between` (a frame into a change, a morph texture is drawn); `a_morph_turns_around` (RF 3); `reduced_motion_swaps` (RF 4: no morph texture ever).
- [ ] **Step 2–4:** run, implement, run. **Step 5:** commit "IconButton morph".

### Task 4: gallery, docs, 0.3

**Files:**
- Modify: the gallery's Motion page (the eight pairs as buttons that toggle), catalogue + test (`MorphIcon`; `IconButton` mentions `morph`), skill (an icon button with two states uses `.morph`), `docs/component-looks.md` (row 63), README, CHANGELOG (0.3.0), versions of `photophore` and `photophore-check` to 0.3.0.
- [ ] **Step 1:** gallery, catalogue and check suites pass. **Step 2:** commit "0.3".
