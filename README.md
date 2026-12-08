<p align="center"><img src="site/assets/brand/logo-mark.png" width="112" alt="Benthic"></p>

<h1 align="center">Benthic</h1>

<p align="center">A design system for Rust on egui: looks, components, motion, glass and 1013 icons,<br>with a skill that teaches your agent to build with it.</p>

<p align="center"><a href="https://sagistiki.github.io/benthic/">Site</a> · <a href="https://sagistiki.github.io/benthic/builder/">Build your look</a> · <a href="https://docs.rs/benthic">Docs</a> · <a href="CHANGELOG.md">Changelog</a></p>

```
cargo install benthic-cli
benthic init --preset blue-night-soft-soft-snappy
```

Make the preset on the [builder](https://sagistiki.github.io/benthic/builder/). In an empty folder `benthic init` starts an app; in a Rust project it adds the kit and writes `src/theme.rs`. Either way it puts the agent skill in `.claude/skills/benthic/`, and it never overwrites a file it did not make.

Or by hand:

```toml
[dependencies]
benthic = "0.5"
[dev-dependencies]
benthic-check = "0.5"
```

## In this repository

| | |
|---|---|
| [`crates/benthic`](crates/benthic) | the kit |
| [`crates/benthic-check`](crates/benthic-check) | checks a screen without a window, for agents and tests |
| [`crates/benthic-preset`](crates/benthic-preset) | the builder's preset codes |
| [`crates/benthic-cli`](crates/benthic-cli) | `benthic init` |
| [`crates/benthic-gallery`](crates/benthic-gallery) | every component in every state: `cargo run -p benthic-gallery --release` |
| [`crates/benthic-web`](crates/benthic-web) | the builder in the browser |
| [`skills/benthic`](skills/benthic) | the agent skill |
| [`site`](site) | the site, as it is served |

## License

MIT or Apache-2.0, at your option. The fonts (Manrope, Assistant) are under the SIL Open Font License.

---

How it was made, decision by decision: [`docs/design-decisions.md`](docs/design-decisions.md). The working log: [`docs/status.md`](docs/status.md).
