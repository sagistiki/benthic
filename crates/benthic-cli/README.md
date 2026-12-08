# benthic-cli

`benthic init` starts a Rust app in the look you made on [Benthic's site](https://sagistiki.github.io/benthic/), or brings Benthic into the project you are in.

```
cargo install benthic-cli
benthic init --preset blue-night-soft-soft-snappy
```

In an empty folder it makes a new app; in a Rust project it adds the kit and writes `src/theme.rs`. Either way it puts the agent skill in `.claude/skills/benthic/`. It never overwrites a file it did not make.
