# Hand-off: 4d charts and number tiles (branch `charts-4d`)

What the main session merges into the shared files. The code is in `crates/photophore/src/data/chart.rs` and `stat.rs`; tests in `crates/photophore/tests/data_chart.rs`, `data_stat.rs` and `crates/photophore-check/tests/charts.rs`; pictures `charts_night.png`, `charts_day_rtl.png`.

**Until these entries are merged, `tests/catalogue.rs` fails on this branch** (`BarChart`, `LineChart`, `Stat`, `series_colour` are exported but not catalogued). That is expected: the catalogue is the main session's.

Not done here: closing the phase (0.4: the version in `Cargo.toml`, `CHANGELOG.md`, the README's "Where to pick up"), since those files are shared.

## Catalogue entries (`crates/photophore/src/catalogue.rs`, after `Table`)

```rust
    e(
        "BarChart",
        "data",
        "Bars (Solid): full colour with the kit's corner on fine grid lines, on the kit's card; the bar under the pointer at full strength and the rest lighter, its value in an ink tooltip; each bar read aloud; from the right in Hebrew",
        "ui.add(BarChart::new(&plays).labels(&days).title(\"Plays this week\").format(|v| format!(\"{v:.0}\")))",
    ),
    e(
        "LineChart",
        "data",
        "Lines (Soft): a soft fill under each line, a dot at the first line's last point, a legend; the nearest point's value under the pointer; each point read aloud; from the right in Hebrew",
        "ui.add(LineChart::new().title(\"This month\").series(\"Shows\", &shows).series(\"Lights\", &lights))",
    ),
    e(
        "Stat",
        "data",
        "A number tile: what it is, the figure, how it moved as a solid badge, the last days as a small line",
        "ui.add(Stat::new(\"Plays\", \"12,480\").moved(\"+8%\", Tone::Good).trend(&last_week))",
    ),
```

`NOT_PIECES` (`crates/photophore/tests/catalogue.rs`): add `"series_colour"` (a helper: the colour of the nth series, for an app's own legend or marks), and raise the array's length by one.

## Skill rule (`skills/photophore/SKILL.md`, at the end of the **Data** rule)

> Numbers over time are a `BarChart` (a few values side by side: days, months) or a `LineChart` (one or more series over many steps), never bars or lines drawn by hand; a figure that matters on its own is a `Stat` tile (`.moved("+8%", Tone::Good)`, `.trend(&last_days)`). Give them the app's words: `.labels(..)` for what each bar or step is, `.title(..)`, the series' names, and `.format(..)` for how a value is written (thousands, units) — the kit writes no words of its own. A tile beside a chart takes the chart's colour with `.colour(n)`; an app's own marks take `series_colour(&look, n)`.

## Looks document (`docs/component-looks.md`, after the Table section)

```markdown
## Charts: Solid for bars, Soft for lines (row 42); number tiles; built in 4d

- On the kit's card (the surface, radius 20, lift 0.3) unless `.card(false)` (then on the page, or `.on(colour)` for a panel's or card's own); the title 14 Strong (620), its middle 24 under the top, 16 in from the reading side. Four grid lines, 1 wide, `line × 0.7`, at the plot's top, thirds and bottom. The scale from zero (lines: from the lowest when below zero), the highest value at 92% of the plot.
- Bars (210 high): the plot from 52 under the top to 34 above the bottom, 16 in at each side, in equal slots; each bar 24 wide (`slot × 0.72` when narrower), the kit's corner 7. With the pointer on the chart the bar under it is the full series colour and the rest `mix(card, colour, 0.55)`; at rest all are full. The names under the bars 11.5, muted (deepened toward the text to 4.5:1), their middle 18 above the bottom; the hot one Strong in the text colour. The hot bar's value in an ink tooltip: the text colour as the plate, the page as the ink, 24 high, corner 8, 12 Strong, at least 48 wide (the words + 18), a point 5 toward the bar, 8 above it (kept 4 inside the screen's top); at once, on the tooltip layer. A bar without a value (NaN, infinity) is not drawn, never hot, and not read.
- Lines (190 high): the plot from 50 under the top to 18 above the bottom; each line 2.2 wide, a fill under it from 26% of its colour (22% for the later series) fading to nothing at the plot's bottom; the first series drawn last, a dot (3.6) at its last point in a ring of the card (5.5). The legend at the reading end of the title's line: for each series a dot (4) 9 before its name (12, muted), 26 between them, in the series' order. The title keeps its width (at most half the line) and ends 16 before the legend's last dot; a legend name without room is cut there (and the check told), and one with less than 12 left is not drawn. Under the pointer: the nearest step, the nearest series there, a dot in a ring and the value's ink tooltip above it. A missing value (NaN) breaks the line.
- Colours: the accent (by night lifted 16% toward white), the board's second (`0xa99ad6` by night, `0x8e7dbe` by day), then the palette in order as the theme shows it (not lifted); a colour within 0.1 (OKLab) of one already taken is skipped; past the last distinct one they come round again.
- Tile (104 high): what it is 12 Strong muted (middle 22 down), the figure 26 Strong (52), how it moved a solid badge 20 high (82), all 16 from the start; the trend a Soft line (2.2, fill 28%) from 18 after the badge (at least 78 from the start) to 16 from the end, 68 to 92 down, scaled from zero with its highest at 92%; no trend when there is no room after the badge.
- Hebrew: everything from the right; bars and points run from the right, the legend at the left.
- Screen readers: a chart is a figure named by its title; each bar an image named by its label (its number without one) and each point "series, step" (the step's number without labels), the value as the app writes it as the node's value. The tile's words are read as labels.
```

## Gallery (`crates/photophore-gallery/src/lib.rs`, `data_page`, inside the scroll area after the long list)

```rust
        ui.add_space(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        caption(ui, rect.left_top(), "charts and number tiles", t.muted);
        {
            use photophore::data::{BarChart, LineChart, Stat};
            let grouped = |v: f32| {
                let n = v.round() as i64;
                let digits = n.abs().to_string();
                let mut out = String::new();
                for (i, c) in digits.chars().enumerate() {
                    if i > 0 && (digits.len() - i).is_multiple_of(3) {
                        out.push(',');
                    }
                    out.push(c);
                }
                if n < 0 { format!("-{out}") } else { out }
            };
            let width = ui.available_width().min(440.0);
            let half = (width - 14.0) / 2.0;
            let top = ui.cursor().min;
            let rtl = look.rtl;
            for (i, (what, figure, moved, tone, trend)) in [
                ("Plays", "12,480", "+8%", Tone::Good, [30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0]),
                ("Errors", "3", "-2", Tone::Bad, [80.0, 60.0, 66.0, 40.0, 46.0, 28.0, 20.0]),
            ]
            .into_iter()
            .enumerate()
            {
                // The first tile at the reading start.
                let k = if rtl { 1 - i } else { i } as f32;
                let tile = Rect::from_min_size(top + vec2(k * (half + 14.0), 0.0), vec2(half, 104.0));
                ui.new_child(UiBuilder::new().max_rect(tile)).add(
                    Stat::new(what, figure).moved(moved, tone).trend(&trend).colour(i),
                );
            }
            ui.allocate_rect(Rect::from_min_size(top, vec2(width, 104.0)), Sense::hover());
            ui.add_space(16.0);
            ui.allocate_ui(vec2(width, 210.0), |ui| {
                ui.add(
                    BarChart::new(&[1055.0, 1456.0, 1255.0, 1858.0, 2310.0, 1657.0, 904.0])
                        .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                        .title("Plays this week")
                        .format(grouped),
                );
            });
            ui.add_space(16.0);
            ui.allocate_ui(vec2(width, 190.0), |ui| {
                ui.add(
                    LineChart::new()
                        .title("This month")
                        .series("Shows", &[20.0, 28.0, 24.0, 40.0, 46.0, 42.0, 60.0, 56.0, 70.0, 78.0, 74.0, 90.0])
                        .series("Lights", &[50.0, 44.0, 52.0, 48.0, 36.0, 42.0, 30.0, 38.0, 34.0, 26.0, 32.0, 22.0]),
                );
            });
        }
```

(The gallery's `use` list needs `Rect`, `UiBuilder`, `Sense`, `vec2`, which `data_page` already uses. Update the page's doc line to "Data (rows 34, 42): … and the chart board's tiles, bars and lines.")

## Rulings (to add to `docs/rulings-phase-4.md` under a "4d" heading)

- Ruling: a value is written by the app's `.format(|v| ..)` (default: Rust's plain `{v}`), not a slice of ready strings — one closure serves bars, lines and every series — cost if wrong: an app holding ready strings writes a closure that looks them up.
- Ruling: at rest every bar is full colour; with the pointer on the chart, the bar under it stays full and the rest go 55% toward the card (the board shows the hover state only) — cost if wrong: one line, if he wants the rest lighter at rest too.
- Ruling: charts and tiles stand on the kit's card (`Role::Surface`, radius 20, lift 0.3: the board's card is the surface colour with a 0.3 shadow), `.card(false)` for the page, `.on(colour)` for a panel's or card's own ground (as the empty state) — none.
- Ruling: Strong is the kit's 620 (the board's Strong face), not 700 — none.
- Ruling: the tooltip takes the board's sizes (24 high, corner 8, 12 Strong, point 5, 8 above the bar), the Ink tooltip's colours, no shadow and no delay, painted here rather than through `widgets::tooltip` (30 high, 12.5 Body, under its anchor, after a delay) — cost if wrong: a second ink tooltip in the kit; folding them into one changes the general tooltip's size.
- Ruling: the scale runs from zero (lines from the lowest when it is below zero) with the highest at 92% of the plot, as the board; the tile's trend the same, not stretched from its lowest to its highest — cost if wrong: a series of large values with small changes looks flat (no `.range(..)` yet).
- Ruling: the tile's trend has the Soft fill (28%, the board's Soft tile), since lines are Soft — cost if wrong: one line, if he wanted the Solid tile's bare line.
- Ruling: only the first series gets the dot at its last point; the first fill is 26%, later ones 22% (the board) — none.
- Ruling: series colours skip one within 0.1 (OKLab) of a colour already taken, so the Purple scheme's accent is not followed by the board's purple (its second line is then the next distinct palette colour); only the accent is lifted by night (the board), the palette's colours are as the theme shows them — cost if wrong: under some schemes the second line is not purple.
- Ruling: a chart is an AccessKit figure named by its title; each bar an image node named by its label, each point "series, step" (the comma is the kit's, the words the app's), the value as written as the node's value (once, not in the name too); a bar or step without a label is read by its number from 1; names and values are made only when screen readers ask — cost if wrong: the joining comma reads oddly in some language.
- Ruling: lines show the nearest point's value under the pointer (the nearest step, then the nearest series there), with a dot in a ring; the board draws no hover on lines — cost if wrong: an extra he did not see on the board; remove one block.
- Ruling: a NaN or infinite value is not drawn, never hot and not read (a bar), and breaks a line; the app's format is never asked to write it — none.
- Ruling: the line chart's title keeps its own width up to half the line, the legend takes the rest; a legend name is cut first — cost if wrong: on a narrow chart with long series names the legend is cut rather than the title.
- Ruling: a bar is 24 wide or `slot × 0.72` when the slots are narrower — none.
- Ruling: the tile's trend starts 18 after the badge, at least 78 from the start (the board's 78), at 16 without a badge; `Stat::colour(n)` picks its series colour so a tile matches a chart's line — none.

## Fixed after the review of 4d

- A bar without a value (NaN, infinity) could be hot and wrote "NaN"/"inf" (or the app's format of it) in the tooltip and for screen readers: never hot, not read, never written (`a_missing_value_is_not_written`).
- A long legend ran out of the card unclipped and the title vanished: clipped to the card, cut and recorded, the title keeps its room (`a_long_legend_stays_in_the_card`).
- `.card(false)` assumed the page as the ground: `.on(colour)` on the three (`off_the_card_on_the_apps_ground`).
- Minors fixed too: the value read once (the name holds the label, the node's value the value; tests now assert the value); names and values made only when screen readers ask; the tooltip 48 wide for "2,310" as the board (words + 18); the tooltip kept on the screen (`the_tip_stays_on_the_screen`); the title's 16 measured from the legend's dot; the palette not lifted by night (`later_colours_are_the_palette_as_shown`); no trend in the tile's padding when the badge leaves no room (`no_room_no_trend`); the trend test checks the inner room.

## Deferred minors

- Which bar is under the pointer is not returned (a click on a bar to open its day needs it): a `ChartResponse` with `hovered`/`clicked` index.
- No axis values or grid labels (the board has none).
- A line chart of thousands of points makes thousands of AccessKit nodes; a long series may want one node per series with a summary.
- The keyboard cannot move through the bars or points (screen readers read them as nodes; the tooltip shows only under the pointer).
- `series_colour` allocates a small Vec per call, and `soft_line` clones each run for its stroke (a few per frame; cheap at the board's sizes).
- Very large magnitudes (around 1e38) overflow the scale to infinity and the chart lies flat (nothing NaN drawn): the scale in f64.
- `BarChart` has no `.colour(n)` (it always takes the accent); `labels` takes `&[&str]`, so an app holding `Vec<String>` makes a `Vec<&str>`; the tile has no group name and its trend is not read.
- `series_are_told_apart` checks the first four series at 0.08 (the code skips below 0.1); the check test (`photophore-check/tests/charts.rs`) does not hover, so the tooltip's words are checked only by the unit tests; `common::bad_points` looks for NaN, not infinity.
- The catalogue test is red on this branch until the entries above are merged (expected).
