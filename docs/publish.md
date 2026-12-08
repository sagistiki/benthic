# Publishing Benthic

Everything is ready locally: the versions, the READMEs, the site in `site/` and its workflow. Nothing has been pushed or published. The steps, in order, each one yours to run.

## 1. The repository

Create `github.com/sagistiki/benthic`, public and empty (no README, licence or .gitignore), then from this folder:

```bash
git remote add origin https://github.com/sagistiki/benthic.git
git push -u origin main
```

The commits carry your GitHub no-reply address, not your email. The local tags (`v0.2.0` to `v0.4.0`) stay local until step 4.

## 2. The site

On GitHub: **Settings → Pages → Build and deployment → Source: GitHub Actions**. Then **Actions → Pages → Run workflow** (or any push that changes `site/`). It serves `site/` as it is at https://sagistiki.github.io/benthic/. Check the home, the builder (it loads `builder/pkg/benthic_bg.wasm`) and one page of each kind.

## 3. crates.io

Log in once with your own token (`cargo login`), then publish the four crates in one command; cargo publishes them in dependency order and waits for each:

```bash
cargo publish -p benthic-preset -p benthic -p benthic-check -p benthic-cli
```

The order, if one at a time: `benthic-preset` 0.1.0, `benthic` 0.5.0 (replaces the empty 0.0.0 that holds the name), `benthic-check` 0.5.0, `benthic-cli` 0.1.0. A version on crates.io cannot be taken back, only yanked. Cargo prints `ignoring test … is not included in the published package` for each of `benthic`'s tests: expected, the tests and their snapshots stay in the repository.

## 4. After

In a new empty folder:

```bash
cargo install benthic-cli
benthic init --preset blue-night-soft-soft-snappy
cargo run
```

Then tag the release and push the tags:

```bash
git tag -a v0.5.0 -m "Benthic 0.5.0: the launch"
git push origin --tags
```

If the publish day is not 2026-12-09, change the date on 0.5.0 in `CHANGELOG.md` first.
