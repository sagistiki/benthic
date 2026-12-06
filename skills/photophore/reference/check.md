# photophore-check

Renders a screen without a window, from the left and from the right, and reports what is wrong.

```rust
use photophore_check::{check, Options};
let report = check(Options { size: egui::vec2(900.0, 640.0), ..Default::default() }, |ui| my_screen(ui))?;
```

| kind | means | fix |
|---|---|---|
| `contrast` | words under 4.5:1 (3:1 at 18 pt, or 14 pt strong) against what is under them | use `tokens.text`/`muted` on the page; never a custom grey; switched-off words are exempt |
| `hit_area` | something clickable under 24×24 points | a bigger size, or the kit's piece instead of a drawn one |
| `spacing` | two like controls side by side (or stacked) with a gap off the scale | put them in a `Row`/`Column` with a `Space` gap |
| `cut_text` | words that did not fit | more room, a shorter word, or let the container wrap |
| `overlap` | two controls on top of each other (only the parts that can be seen: a list scrolled under a bar is fine) | lay them out with containers, not fixed rects |
| `no_name` | a control screen readers and agents cannot name | a label, `IconButton::new(icon, label)`, or `.name(..)` |
| `unknown` | words the kit did not paint (plain egui labels, or no kit text at all): their contrast and cut were not judged | use `Text`, or accept that only names and areas were checked there |

`report.json()` is stable (same screen, same report); a finding about the whole screen has `"rect": null`. The check holds each run's direction even when the screen installs its own theme (`photophore::theme::hold_direction`). `report.write(dir)` writes `ltr.png`, `rtl.png`, `report.json`.
