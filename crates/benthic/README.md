<p align="center"><img src="https://sagistiki.github.io/benthic/assets/brand/logo-mark.png" width="96" alt="Benthic"></p>

# Benthic

A design system for Rust on [egui](https://github.com/emilk/egui): looks, components, motion, glass and 1013 icons, with a skill that teaches your agent to build with it.

**[Build your look on the site](https://sagistiki.github.io/benthic/builder/)**, then:

```
cargo install benthic-cli
benthic init --preset blue-night-soft-soft-snappy
```

Or add it by hand:

```toml
[dependencies]
benthic = "0.5"
```

```rust
use benthic::{palette::Scheme, theme::Theme, widgets::Button};

benthic::install(ui.ctx(), Theme::new(Scheme::BLUE)); // every frame is fine
ui.add(Button::new("Save"));
```

- **Looks:** eleven colours and Mono, three finishes, four softnesses, night and day; a preset code turns the site's choices into a theme (`benthic::Preset::from_code`).
- **Components:** buttons to tables, menus, dialogs, date pickers, charts, a node graph; each with its states, the keyboard, a focus ring and screen-reader names.
- **Motion:** springs, pages that move along the reading line, swipes, reordering, icons that change state; all of it still with reduced motion.
- **Right to left:** real Hebrew and Arabic text, layouts that turn over by themselves.
- **Glass** (feature `glass`, on by default, needs wgpu): a finish for floating surfaces, a lens, a tab bar.
- **Icons:** 1013 in 22 worlds, fine or solid, found by their words (`icon::search`).
- **For agents:** [`benthic-check`](https://crates.io/crates/benthic-check) renders a screen without a window and reports what is wrong with it.

The site: https://sagistiki.github.io/benthic/

## License

MIT or Apache-2.0, at your option. The fonts (Manrope, Assistant) are under the SIL Open Font License, in `assets/fonts/`.
