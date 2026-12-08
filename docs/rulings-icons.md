# Icons to 1000: rulings and deferred findings

Plan `docs/superpowers/plans/2026-12-08-icons-1000.md`, design `docs/superpowers/specs/2026-12-08-icons-1000-design.md`.

- Task 1: Ruling: the 256's worlds and words are one table (`icon/words.rs`); their old approval blocks stay as a private `Block` (history) — none.
- Task 1: Ruling: a world's file is made when that world is first drawn (only `design.rs` now), not 22 empty files — none.
- Task 3: Ruling: a fill inside a variant's circle or square is a kind of its own, `CutFill` (filled in fine, cut out of the container when solid), as `Dot` and `CutDot` — one more kind.
- Task 3: Ruling: in an icon with a fill, solid bodies and cuts are heavy outlines and solid cut bodies heavy hole outlines; the test checks the meaning at points (the body empty, the fill full), not a share of pixels (7% of a 20 px picture differ, which says little) — none.
- Task 4: Ruling: the worlds that are done are read from `approvals.md` ("Worlds done:"), not a constant in the code — none.
- Task 5: Ruling: the twins check draws at 48 pixels in black and white and compares at the best of 25 alignments (up to a unit either way, in half units). A share of pixels at 20 px could not tell `lock` from `lock-open` (3 pixels) apart from a copy shifted half a unit. Floor 12; the closest of the 256 are 23 apart — a twin drawn a little differently (not just moved) is for the sheet's eye, not the check.
