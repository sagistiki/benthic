# Phase 4d: charts and number tiles

> Run inline in one session (worktree `charts-4d`), test-first. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the charts and number tiles exactly as Sagi picked them on the chart board (row 42): **Solid for bars**, **Soft for lines**, and the number tile.

**Architecture:** two new files in `photophore::data`. `chart.rs` holds `BarChart`, `LineChart` and `series_colour` (the colours series take, in order); `stat.rs` holds `Stat`. All three are egui `Widget`s drawn on the painter, each on the kit's card (a `Surface`, radius 20, lift 0.3; `.card(false)` to draw straight on what is around). Words go through the kit's recorded painter (`paint_line_in`), so `photophore-check` judges their contrast and cut. Each bar and point is a node screen readers read (its label and its value).

**Spec:** `docs/superpowers/specs/2026-12-08-phase-4-information-design.md` ("4d"); row 42 of `docs/design-decisions.md`; the board's drawing `../squircle-ui/src/chart_board.rs` (Solid for bars, Soft for lines); its sheet `../squircle-ui/renders/charts/sheet.png`.

## Global constraints (from the board)

- Card: the surface, radius 20, lift 0.3. Title 14 Strong, its middle 24 from the top, 16 in from the reading side.
- Grid: four lines, 1 wide, `line × 0.7`, at the plot's top, thirds and bottom.
- Bars (Solid): 24 wide (narrower when the slots are), the kit's corner 7, in the middle of equal slots across the plot (16 in at each side; from 52 under the top to 34 above the bottom). The bar under the pointer the full series colour, the others `mix(ground, colour, 0.55)`; with no pointer on the chart all full. Its value in an Ink tooltip (the text colour as the plate, the page as the ink, 24 high, corner 8, 12 Strong, a point 5 toward the bar) 8 above it. Day names under the bars, 11.5 muted, the hot one Strong in the text colour, their middle 18 above the bottom. Bar chart 210 high.
- Lines (Soft): 2.2 wide; under each line a fill from about 26% of its colour (22% for the later ones) fading to nothing at the plot's bottom; the first series drawn last (on top), a dot at its last point (3.6) in a ring of the ground (5.5). A legend at the reading end of the title's line: a dot (4) and the name (12, muted) for each series, 26 between them. Plot from 50 under the top to 18 above the bottom. Line chart 190 high.
- Scale: from zero (or the lowest value, when below zero) to the highest value at 92% of the plot.
- Colours: the accent (by night lifted 16% toward white, as the board), then the board's second (`0xa99ad6` by night, `0x8e7dbe` by day), then the palette in order, each as the theme shows it; a colour too close to one already taken is skipped.
- Tile: 104 high on the card; what it is 12 Strong muted (middle 22 down), the figure 26 Strong (middle 52 down), how it moved a solid badge 20 high (middle 82 down), the last days as a small Soft line from 18 after the badge (at least 78 from the start) to 16 from the end, 68 to 92 down.
- Hebrew: everything from the right; bars and points run from the right.
- Every word from the app (values through the app's `.format(..)`).

## Tasks

- [ ] **1. Bars.** Tests (`tests/data_chart.rs`): each bar read with its label and value; bars from the left, from the right in Hebrew; heights in proportion; the pointer over a bar shows its value in a tooltip above it (recorded on its plate); nothing NaN for empty, NaN, negative or one value; a narrow chart keeps its bars inside. Then `BarChart`.
- [ ] **2. Lines.** Tests: each point read; the first point at the reading start; the legend in reading order (mirrored in Hebrew); series colours told apart in every scheme by day and by night; the pointer shows the nearest point's value; nothing NaN for odd series. Then `LineChart`, `series_colour`.
- [ ] **3. Tiles.** Tests (`tests/data_stat.rs`): words where the board has them, mirrored in Hebrew; read aloud; the trend inside the tile; without a badge or a trend. Then `Stat`.
- [ ] **4. Pictures.** `charts_night` (English, night) and `charts_day_rtl` (Hebrew, day): two tiles, the bars with the pointer on the fifth day, the lines; looked at against the sheet and fixed until they match. A `photophore-check` test of the three: clean in both directions.
- [ ] **5. Hand-off and review.** `docs/handoff/charts-4d.md` (catalogue entries, NOT_PIECES, skill rule, looks section, gallery code, rulings, deferred minors); fmt, clippy; one fresh Opus reviewer over `git diff main...HEAD`; Critical and Important findings fixed test-first.

## Review focus

1. The two series told apart in every scheme, day and night (`series_are_told_apart`).
2. Hebrew: bars and points from the right, the legend and the tile mirrored.
3. Odd data: empty, one value, NaN, negative, all zero: no NaN drawn, no panic.
4. Every word the app's, recorded for the check (the tooltip's too).
