# Phase 4a: people, the avatar engine, the empty state

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** People shown as Disc avatars (initials on a tint of their colour, a dot for who is here, a group with "+N"), the approved blob characters made from a number or a name, and the empty state, as on the boards.

**Architecture:** `photophore::people` holds `Avatar` and `AvatarGroup`, painted with the painter, and `blob`: each character is described once as marks (circles, ellipses, rounded rectangles, paths of lines and quadratic curves, each filled and/or stroked, in groups moved and scaled) and drawn from that description both as SVG and into a mask with tiny-skia, cut to the disc; the masks are textures in a cache like the icons'. `EmptyState` lives in `photophore::feedback`.

**Tech Stack:** Rust 1.95, egui 0.38, tiny-skia (already used), egui_kittest 0.38. `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-08-phase-4-information-design.md`; rows 39 and 41 of `docs/design-decisions.md`; the boards' code: `../squircle-ui/src/people_board.rs` (`avatar`, the group, the empty state), `../squircle-ui/src/avatar_set.rs` (the engine as approved, with `FACE = 1.6`); his sheets `../squircle-ui/renders/people/sheet.png`, `../squircle-ui/renders/avatars/sheet.png`.

## Global Constraints

- egui 0.38, no new dependency.
- The look is the board's: avatar fill `mix(ground, hue, 0.34 night / 0.24 day)`, initials `mix(hue, white, 0.45)` by night and `mix(hue, black, 0.4)` by day at `max(size × 0.36, 9.5)` Strong; the dot `max(size × 0.28, 8)` in a ring of the ground 2 wide, green `0x60d394` (deepened 15% by day), at `size/2 − d × 0.36` from the centre toward the bottom end. A group: 36 in rings of 40, 26 apart, "+N" on `mix(ground, text, 0.12)` at 12 Strong.
- The engine is the approved one, unchanged: same seed, same character; `seed_of(name)` as in `avatar_set.rs`; the face at 1.6; the body large and cut by the disc's bottom; a hat never on the eyes.
- The empty state: a raised card (radius 20) 196 high; a tile 52 (radius 15.6) tinted `mix(surface, accent, 0.26 night / 0.15 day)` with a 26 icon; the title at 96 (16 Strong), the detail at 118 (13 muted), the primary button 126 × 40 at 160. All words from the app.
- Hebrew: the dot goes to the other bottom corner; a group runs from the right.

## Review Focus

1. The same name gives the same avatar (initials, colour, blob) in every run and on every platform: no `HashMap` order, no `DefaultHasher` (Task 1 `the_same_name_is_the_same_person`).
2. Names that are empty, one letter, Hebrew, emoji or spaces only give sensible initials and never panic (Task 1 `initials_of_any_name`).
3. A blob at 24 points still shows a face (Task 2 `a_small_blob_still_has_a_face`).
4. A group of 1 000 people draws four and "+996" (Task 1 `a_large_group`).
5. The empty state's button is a real primary button: keyboard focus, Enter, read aloud (Task 3 `the_action_is_a_button`).

---

### Task 1: `Avatar` and `AvatarGroup`

**Files:**
- Create: `crates/photophore/src/people/mod.rs`, `people/avatar.rs`; `pub mod people;` in `lib.rs`
- Test: `crates/photophore/tests/people_avatar.rs`; snapshots `avatars_night.png`, `avatars_day_rtl.png` (the board's sizes and group)

**Interfaces:**
- Produces: `Avatar::initials(&str)`, `Avatar::of_name(&str)` (initials of the first and last word, the colour from `seed_of(name)` over the eleven), `.colour(Color32)`, `.size(f32)` (default 32), `.here(bool)`, `Widget` (an `Image` node named by the name or initials); `AvatarGroup::new(&[Avatar])` `.most(usize)` (default 4) `.size(f32)` (36); `pub fn seed_of(&str) -> u64`.
- [ ] Steps: failing tests `the_same_name_is_the_same_person` (RF 1), `initials_of_any_name` (RF 2: "Maya Cohen" → "MC", "דנה לוי" → "דל", "x" → "X", "" and "  " → "?"), `the_dot_is_at_the_bottom_end` (English right, Hebrew left), `a_large_group` (RF 4), `avatars_look_like_this`; implement; commit "Avatars".

### Task 2: the avatar engine

**Files:**
- Create: `crates/photophore/src/people/blob.rs` (the marks, `character(seed) -> Vec<Mark>` ported from `avatar_set.rs`, `svg(seed, id) -> String`, `rasterise(seed, side) -> Vec<u8>` RGBA); `Avatar::blob(seed)`, `Avatar::blob_of(name)` drawing it (textures cached by seed and side, at most 256).
- Test: `crates/photophore/tests/people_blob.rs`; snapshot `blobs.png` (sixty characters from 0, ten from names, and one at 88, 40 and 24 — the approved sheet's layout).
- [ ] Steps: failing tests `a_seed_is_always_the_same_character`, `seeds_differ`, `the_svg_is_the_character` (the SVG has the body, the face group scaled 1.6, the disc clip), `a_small_blob_still_has_a_face` (RF 3: at 24 points there are dark face pixels inside the disc), `outside_the_disc_is_empty`, `blobs_look_like_this` (compared by eye with `../squircle-ui/renders/avatars/sheet.png`); implement; commit "Blob avatars".

### Task 3: `EmptyState`

**Files:**
- Create: `crates/photophore/src/feedback/empty.rs`; export in `feedback/mod.rs`.
- Test: `crates/photophore/tests/feedback_empty.rs`; snapshots `empty_night.png`, `empty_day_rtl.png`.
- Produces: `EmptyState::new(icon: &str, title: &str)`, `.detail(&str)`, `.action(label, icon)`, `.card(bool)` (default true), `.show(ui) -> bool` (the action was pressed).
- [ ] Steps: failing tests `the_action_is_a_button` (RF 5), `words_are_the_apps`, `without_a_card`, `empty_looks_like_this`; implement; commit "Empty state".

### Task 4: gallery, catalogue, skill

- A "People" page in the gallery (sizes, group, the team on a card as on the board, a sheet of blobs, an empty state); the catalogue and its test; the skill (people as `Avatar`, never a hand-drawn circle; `Avatar::of_name` so a name keeps its face; an empty list shows an `EmptyState` with one action); `docs/component-looks.md`; README.
- [ ] Steps: gallery and check suites pass; commit "People in the gallery".
