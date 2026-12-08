# Benthic's launch: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Everything the launch needs, checked locally and ready for Sagi to publish: a preset code, the `benthic` CLI, the Studio bento screen, the builder running live in the browser, the site, and the 40-second promo.

**Architecture:** A tiny dependency-free crate (`benthic-preset`) owns the preset's words, so the CLI installs fast and the kit and the CLI agree. The kit turns words into a `Preset` (a theme plus component looks). The Studio bento and the builder are screens of `benthic-gallery`, run natively in tests and as WebAssembly in `benthic-web`. The site is static HTML and CSS under `site/` in the kit's look (as the mockups), with the live builder in a canvas. The promo is rendered from the kit frame by frame into ffmpeg.

**Tech Stack:** Rust 1.95, egui/eframe 0.38 (wgpu), egui_kittest, wasm-bindgen + trunk for the web build, ffmpeg, plain HTML/CSS/JS for the site.

**Spec:** `docs/superpowers/specs/2026-12-08-launch-site-and-promo-design.md` (decisions 71–78 in `docs/design-decisions.md`; mockups in `site/mockups/`).

## Global Constraints

- Build with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. The disk has about 3 GB free: run test programs one at a time (`/private/tmp/.../run_tests.sh` pattern: run, then delete the test executable); check `df -h /` before the web build; ask Sagi before deleting any build folder.
- Nothing public: no push, no Pages, no crates.io. The work ends at "ready for Sagi to publish".
- The address: repository `github.com/sagistiki/benthic`, site `https://sagistiki.github.io/benthic/`; every site path starts with `/benthic/` (one `BASE` constant in the site's build).
- Content is general (projects, tasks, preferences, users, team), never lighting or stage words (`feedback-benthic-content-general`).
- The blob avatars (Sagi, 8.12: "cute"): shown in the bento (the project's people and each person of Team capacity as `Avatar::blob_of`), in the promo (a beat of blobs changing in the B section) and on the site (a floating card on the home, and their variety and options on the Components page).
- Pages are icon-first and short; the kit's look: night first, Manrope (Latin) and Assistant (Hebrew), the kit's squircle (`corner-shape: squircle` in CSS), the colours of `kit.css`.
- Build the picked designs exactly (home `site/mockups/home-3-glass.html`, builder `site/mockups/stage-a-bento.html`); compare on screen before calling a page done.
- New page layouts (Components, Icons, Motion, Get started) are shown to Sagi as option boards and built only after his pick.
- Commits as Sagi with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. A preset typed by hand with capitals, spaces or a trailing dash (`" Blue-Night-Soft-Soft-Snappy- "`) is read as the same preset; a wrong word gets an error naming the word and the place (Task 1, `forgiving_and_named_errors`).
2. `benthic init` in a project that already has `src/theme.rs` or `.claude/skills/benthic/` never overwrites them; it stops and says which file is in the way (Task 6, `never_overwrites`).
3. A browser without WebGPU (Safari, Firefox today) still shows the live builder, with floating surfaces as tinted cards instead of glass, never a blank canvas (Task 5, checked in the browser pane with WebGPU off).
4. The builder's right-to-left switch mirrors the whole bento and adds `rtl` to the code (Task 4, `rtl_mirrors_and_is_in_the_code`).
5. Reduced motion (the theme's `reduced_motion`, and `prefers-reduced-motion` on the site) stills every loop of the bento (Task 3, `reduced_motion_stands_still`).

---

### Task 1: `benthic-preset`, the preset's words

**Files:**
- Create: `crates/benthic-preset/Cargo.toml` (no dependencies; `license.workspace`, description "The preset codes of Benthic's builder and CLI.")
- Create: `crates/benthic-preset/src/lib.rs`
- Test: `crates/benthic-preset/src/lib.rs` (`#[cfg(test)]`)

**Interfaces:**
- Produces: `pub struct Words { pub colour: Colour, pub light: Light, pub finish: Finish, pub softness: Softness, pub motion: Motion, pub glass: bool, pub rtl: bool, pub block: bool, pub hollow: bool, pub floating: bool }`, `impl Default` (blue, night, soft, soft, snappy, all switches off), `pub fn parse(code: &str) -> Result<Words, PresetError>`, `impl Words { pub fn code(&self) -> String }`.
- Enums (plain, `Copy`, `ALL` const of each): `Colour` {Blue, Purple, Lilac, Pink, Rose, Red, Yellow, Banana, Green, Mint, Sky, Mono}; `Light` {Night, Day, System}; `Finish` {Soft, Satin, Clay}; `Softness` {Crisp, Soft, Softer, Round}; `Motion` {Snappy, Bouncy, Crisp}; each with `fn word(self) -> &'static str` (lower case).
- `pub enum PresetError { Missing(&'static str), Unknown { word: String, place: usize, expected: &'static str }, Repeated(String) }` with `Display` in plain words ("the 4th word, \"crispy\", is not a softness: crisp, soft, softer or round").

- [ ] **Step 1: Write the failing tests**: `every_preset_round_trips` (every combination of the five main words times each switch on/off: `parse(&w.code()) == Ok(w)`); `the_codes_read_as_the_spec_says` (`Words::default().code() == "blue-night-soft-soft-snappy"`; `parse("lilac-day-satin-round-bouncy-glass-block")` has lilac, day, satin, round, bouncy, glass and block); `crisp_is_read_by_its_place` (`"blue-night-soft-crisp-crisp"` → softness Crisp and motion Crisp); `forgiving_and_named_errors` (`" Blue-Night-Soft-Soft-Snappy- "` parses as the default; `"blue-night"` → `Missing("finish")`; `"blue-night-soft-crispy-snappy"` → `Unknown { word: "crispy", place: 4, expected: .. }`; `"blue-night-soft-soft-snappy-glass-glass"` → `Repeated("glass")`).
- [ ] **Step 2:** `cargo test -p benthic-preset` fails (nothing defined).
- [ ] **Step 3:** Implement: trim, lower-case, split on `-`, drop empty words; the first five by place; the rest switches in any order.
- [ ] **Step 4:** `cargo test -p benthic-preset` passes.
- [ ] **Step 5:** Commit "benthic-preset: the builder's preset codes".

### Task 2: `benthic::Preset` in the kit

**Files:**
- Modify: `crates/benthic/Cargo.toml` (dependency `benthic-preset = { path = "../benthic-preset", version = "0.1" }`), `crates/benthic/src/lib.rs` (`pub mod preset; pub use preset::Preset;`), `crates/benthic/src/catalogue.rs` (an entry for `Preset`)
- Create: `crates/benthic/src/preset.rs`
- Test: `crates/benthic/tests/preset.rs`

**Interfaces:**
- Consumes: Task 1's `parse`, `Words`.
- Produces: `pub struct Preset { pub theme: Theme, pub segmented: SegmentedLook, pub table: TableLook, pub toolbar: ToolbarLook }`; `Preset::from_code(code: &str) -> Result<Preset, benthic_preset::PresetError>`; `Preset::code(&self) -> String`; `impl Default` (= `from_code("blue-night-soft-soft-snappy")`). Mapping: colour → `Scheme::ALL` by name; light night/day/system → `Mode::Dark/Light/System`; `glass` → `floating_finish: Some(Finish::Glass)`; `rtl` → `Direction::Rtl` (else `Auto`); `block` → `SegmentedLook::Block`; `hollow` → `TableLook::Hollow`; `floating` → `ToolbarLook::Floating`.

- [ ] **Step 1: Failing tests**: `presets_become_themes` (`from_code("purple-day-clay-round-bouncy-glass-rtl")` has scheme purple, `Mode::Light`, `Finish::Clay`, `Softness::Round`, `Character::Bouncy`, `floating_finish == Some(Finish::Glass)`, `Direction::Rtl`); `every_builder_preset_round_trips` (every `Words` combination: `Preset::from_code(c)?.code() == c`); `a_wrong_code_is_an_error` (`from_code("teal-night-soft-soft-snappy")` is `Err`).
- [ ] **Step 2:** Run `cargo test -p benthic --test preset`; fails.
- [ ] **Step 3:** Implement `crates/benthic/src/preset.rs`.
- [ ] **Step 4:** Passes; then `cargo test -p benthic --test catalogue` (regenerate the skill's list with `-- --ignored write_the_list` and commit it).
- [ ] **Step 5:** Commit "Preset: a builder's choices as a theme and looks".

### Task 3: The Studio bento, a screen of the kit

**Files:**
- Create: `crates/benthic-gallery/src/bento.rs`; Modify: `crates/benthic-gallery/src/lib.rs` (`pub mod bento;` and a gallery page `Page::Bento` showing it)
- Test: `crates/benthic-gallery/tests/bento.rs` (snapshots night, day, rtl)

**Interfaces:**
- Consumes: Task 2's `Preset` (its looks for the segmented controls and the table).
- Produces: `pub fn studio_bento(ui: &mut egui::Ui, preset: &benthic::Preset, time: f64)`: draws the bento into the space it is given; everything that moves is a pure function of `time` (seconds), so tests and the promo can stop it at any moment.

Content and grid exactly as `site/mockups/stage-a-bento.html` (three columns 1.25 : 1 : 1, rows 218 / 262 / 232 at 1000 wide, gaps 18, cards in the kit's raised surface): the project card spanning two columns (layers icon tile, "Spring campaign · Landing page", "Exporting 12 of 24 frames · 1440 × 900", Synced badge, three avatars with the here dot, a progress bar with the sheen, "48% done" / "about 2 min left", Publish, Preview, a More icon button, the bars loader with "Exporting"); "Active users" stat with +8% and a line; Preferences (Save on its own, Notifications, Quality slider "high", Draft / Balanced / Best); "Activity this week" bars Mo–Su; Tasks (eight rows of the mockup, two checked, "Design review" chosen) spanning two rows; Team capacity (six vertical bar sliders Ana–Fay, Week / Month / Year) spanning two columns; a toast "Changes saved / Everyone on the team sees them now".

The loops (periods from the mockup's CSS): the first switch flips every 3 s; the quality slider eases 38 % ↔ 78 % over 7 s; the segmented choices step every 3 s; the progress fills 8 % → 96 % over 8 s; the activity highlight walks one bar a second; the capacity bars breathe ±25 % over 6 s, each a second apart; the toast arrives at 0.8 s, rests, leaves at 5.6 s, of an 8 s loop; the here dot pulses every 2.4 s. With `theme.reduced_motion`, every loop holds its value at `time = 0`.

- [ ] **Step 1: Failing tests**: `the_bento_looks_like_this` (kittest snapshots at 1040×760: `bento_night`, `bento_day`, `bento_rtl`, at `time = 2.0`); `reduced_motion_stands_still` (render at `time = 0` and `time = 3.7` with `reduced_motion: true`: the two images are equal); `it_moves` (same without reduced motion: the images differ); `content_is_general` (the screen's AccessKit text contains "Spring campaign" and none of "cue", "strobe", "show", "light").
- [ ] **Step 2:** Run (one test program); fails.
- [ ] **Step 3:** Implement with the kit's own pieces (`Button`, `Badge`, `AvatarGroup`, `Progress`, `Loader`, `Stat`, `LineChart`, `Toggle`, `Slider` (vertical for capacity), `Segmented`, `BarChart`, `Table`, `Toasts`).
- [ ] **Step 4:** Accept the snapshots only after putting `bento_night.png` beside `site/mockups/stage-a-bento.png` and matching it (sizes, order, spacing); tests pass.
- [ ] **Step 5:** Commit "The Studio bento: the builder's live screen".

### Task 4: The builder, natively

**Files:**
- Create: `crates/benthic-gallery/src/builder.rs`; Modify: `lib.rs` (`pub mod builder;`)
- Test: `crates/benthic-gallery/tests/builder.rs`

**Interfaces:**
- Consumes: `Preset`, `studio_bento`.
- Produces: `pub struct Builder { pub preset: Preset }`, `impl Builder { pub fn new() -> Builder; pub fn ui(&mut self, ui: &mut Ui, time: f64); pub fn code(&self) -> String }`. The panel as in the mockup (330 wide: "Your look"; Colour set as `Swatches` six a row; Light, Finish, Softness, Motion as `Segmented`; folded at the foot: Glass on floating surfaces, Right to left (עברית), and the segmented / table / toolbar looks behind a chevron), then the stage ("Your look, in a real screen", the live dot) with `studio_bento`. Each change re-installs the theme from `self.preset` at once.

- [ ] **Step 1: Failing tests**: `choosing_changes_the_code` (kittest: click the Lilac swatch, then Day, then Round: `code()` starts `lilac-day-soft-round-`); `rtl_mirrors_and_is_in_the_code` (switch Right to left on: `code()` ends with `rtl`, and the bento's first card's rect is now on the right half); `the_builder_looks_like_this` (snapshot `builder_night`, 1360×860).
- [ ] **Step 2:** Fails. **Step 3:** Implement. **Step 4:** Passes; compare the snapshot with `site/mockups/stage-a-bento.png` (panel and stage only). **Step 5:** Commit "The builder: choices beside the live bento".

### Task 5: The builder in the browser (`benthic-web`)

**Files:**
- Create: `crates/benthic-web/Cargo.toml` (cdylib; `eframe` with `wgpu` and `web`, `wasm-bindgen`, `web-sys`; `benthic`, `benthic-gallery`; `publish = false`), `crates/benthic-web/src/lib.rs`, `crates/benthic-web/index.html` (trunk), `site/scripts/build-web.sh`
- Output: `site/builder/pkg/` (git-ignored? no: committed, as Pages serves it; keep it under 8 MB)

**Interfaces:**
- Consumes: `Builder`.
- Produces: `#[wasm_bindgen] pub fn start(canvas_id: &str)`; `#[wasm_bindgen] pub fn preset_code() -> String` (the builder's current code, for the page's command bar); glass installed when the web renderer is WebGPU, otherwise not (the kit's tinted fallback).

- [ ] **Step 1:** `df -h /` (need 2 GB free); `rustup target add wasm32-unknown-unknown`; `cargo install trunk --locked` (tell Sagi both are being installed).
- [ ] **Step 2:** Build with `site/scripts/build-web.sh` (release, `--public-url /benthic/builder/`, `wasm-opt -Oz` if present); expected: `site/builder/pkg/*.wasm` under 8 MB.
- [ ] **Step 3:** Serve `site/` with the `benthic-site-mockups` server config (add one for `site/`), open the builder in the browser pane: it runs, the loops move, a click on a swatch changes the bento and `preset_code()` (check from the console).
- [ ] **Step 4:** Review Focus 3: with WebGPU unavailable (Chrome flag `--disable-webgpu` in a headless run, screenshot), the builder still draws with tinted floating surfaces.
- [ ] **Step 5:** Commit "benthic-web: the builder live in the browser".

### Task 6: `benthic-cli`

**Files:**
- Create: `crates/benthic-cli/Cargo.toml` (bin `benthic`; dependency `benthic-preset` only), `crates/benthic-cli/src/main.rs`, `crates/benthic-cli/src/init.rs`, `crates/benthic-cli/src/skill.rs` (the skill's files by `include_str!`), `crates/benthic-cli/templates/main.rs.txt`, `crates/benthic-cli/templates/theme.rs.txt`
- Test: `crates/benthic-cli/tests/init.rs`

**Interfaces:**
- Consumes: `benthic_preset::parse`.
- Produces: `benthic init [--preset <code>] [--kit-path <dir>]` and `benthic --version`. In an empty folder: `cargo init`, `cargo add benthic@0.5` (or `--path <dir>` with `--kit-path`), `cargo add eframe@0.38 --no-default-features -F default_fonts,wgpu`, writes `src/main.rs` (a window in the preset's theme, a title and a card with a button and a switch) and `src/theme.rs`, copies the skill to `.claude/skills/benthic/`. In a project (`Cargo.toml` present): adds `benthic`, writes `src/theme.rs`, copies the skill, prints the two lines to call (`mod theme;` and `benthic::install(ctx, theme::preset().theme);`). `theme.rs`: `pub const PRESET: &str = "<code>";` and `pub fn preset() -> benthic::Preset`.

- [ ] **Step 1: Failing tests**: `init_makes_a_new_app` (temp dir, `--kit-path` to `crates/benthic`, `--preset lilac-day-satin-round-bouncy`: `src/main.rs`, `src/theme.rs` containing `"lilac-day-satin-round-bouncy"`, `.claude/skills/benthic/SKILL.md` exist; `Cargo.toml` names `benthic`); `init_joins_a_project` (a temp project from `cargo init`: `main.rs` unchanged, `theme.rs` written, the printed lines present); `never_overwrites` (an existing `src/theme.rs`: exit code 1, the message names `src/theme.rs`, the file unchanged); `a_bad_preset_says_why` (`--preset blue-night` → exit 1, message has "finish"); `every_skill_file_is_inside` (every file under `skills/benthic/` is embedded by `skill.rs`); ignored `the_new_app_compiles` (runs `cargo check` in the new app; run once by hand, disk permitting).
- [ ] **Step 2:** Fails. **Step 3:** Implement (no argument-parsing crate: `std::env::args`). **Step 4:** Passes (one program at a time). **Step 5:** Commit "benthic-cli: benthic init".

### Task 7: Clips from the kit (for the site)

**Files:**
- Create: `crates/benthic-gallery/tests/clips.rs` (ignored), `crates/benthic-gallery/src/film.rs` (shared with Task 10, the promo: `pub fn record(name: &str, size: Vec2, seconds: f32, fps: u32, draw: impl Fn(&mut Ui, f64))` rendering each frame with glass installed and piping raw RGBA to `ffmpeg` → H.264 MP4 and a WebM, no frame files on disk)
- Output: `site/assets/clips/*.mp4|webm` (bento loop 8 s for phones; one per motion kind; the home's floating cards)

- [ ] **Step 1:** `record` writes a 2-second test clip; `ffprobe` shows the length and size.
- [ ] **Step 2:** Record the clips; each under 3 MB; look at a frame of each. **Step 3:** Commit "Clips from the kit for the site".

### Task 8: The site, home and builder

**Files:**
- Create: `site/index.html`, `site/builder/index.html`, `site/assets/site.css` (from `site/mockups/kit.css`, `stage.css` cleaned for production), `site/assets/site.js` (copy buttons, the agent prompt, the preset bar), `site/assets/` (logo, app icon, favicon from the Glass bubbles, the floating cards' pictures, `og.png` 1200×630 for link previews), `site/404.html`
- Test: `site/scripts/check-links.py` (every `href`/`src` resolves under `/benthic/`)

**Interfaces:**
- Consumes: `site/builder/pkg` (Task 5), `preset_code()`.
- Produces: the home exactly as `site/mockups/home-3-glass.html` (the floating cards and the dock linking to `/benthic/components/`, `/benthic/icons/`, `/benthic/motion/`, `/benthic/start/`); under it the six "what's inside" cards. The builder page: the canvas (the live builder), its foot the command `cargo install benthic-cli && benthic init --preset <code>` updated from `preset_code()` every 300 ms, Copy, and Copy prompt for your agent. The agent prompt (exact): "Set up Benthic, a design system for Rust on egui, in this project. Run: `cargo install benthic-cli` then `benthic init --preset <code>`. The look: <colour>, <light>, <finish> finish, <softness> corners, <motion> motion<, glass on floating surfaces><, right to left>. Then read `.claude/skills/benthic/SKILL.md` and follow its rules for every screen; check screens with `benthic-check` as the skill says." On narrow screens (< 900 px) the canvas is replaced by a looping clip of the bento (Task 7) and the panel's choices are HTML selects that still write the command. `prefers-reduced-motion` pauses clips and CSS motion.

- [ ] **Step 1:** `check-links.py` fails (no pages).
- [ ] **Step 2:** Build the two pages; serve `site/` at `/benthic/` locally; compare each with its mockup in the browser pane at 1440×900 and at 390×844.
- [ ] **Step 3:** `check-links.py` passes; the copy buttons put the right text on the clipboard (check in the pane).
- [ ] **Step 4:** Commit "Site: the home and the builder".

### Task 9: The other pages: boards, his pick, then the pages

**Files:**
- Create: `site/mockups/components-*.html`, `icons-*.html`, `motion-*.html`, `start-*.html` (two or three options each, with pictures); then `site/components/index.html`, `site/icons/index.html` (+ `site/icons/index.json` and masks from `icon_export` with a new `ALL=1` mode), `site/motion/index.html`, `site/start/index.html`

**Interfaces:**
- Consumes: the kit's catalogue (`benthic::catalogue()`), `icon::all()`, Task 7's clips.
- Produces: icon search on the page in JS with the same ranking as `icon::search` (exact name, exact word, name prefix, any part), tested against a list of queries exported from the kit (`site/icons/search-cases.json` written by a kit test, checked by `site/scripts/check-search.js` under node).

- [ ] **Step 1:** Make the boards; show them one page at a time in the chat with a pick question each; **stop for each pick**.
- [ ] **Step 2:** Build the picked layouts exactly; the icon page's search passes `check-search.js`.
- [ ] **Step 3:** `check-links.py` passes; compare with the picked boards in the pane. Commit "Site: components, icons, motion, get started".

### Task 10: The promo film

**Files:**
- Create: `crates/benthic-gallery/tests/promo_film.rs` (ignored), shots in `crates/benthic-gallery/src/promo/` (`a_soft.rs`, `b_wall.rs`, `c_glass.rs`, `e_night_day.rs`, `d_code.rs`, `end.rs`), reusing the boards' drawing in `tests/promo_boards.rs` with general labels
- Output: `promo/film/benthic-promo.mp4` (1920×1080, 60 fps, 40.0 s, silent), `promo/film/click-144.wav` (a click on every beat, the bars accented), `promo/film/shots.md` (each shot's start in seconds and bars)

**Interfaces:**
- Consumes: `film::record`, `studio_bento` (for the wall's cards), `Preset`.
- Produces: the shot list of the spec at 144 BPM (a bar = 1.6667 s): A 0–5 s, A words 5–8 s ("1013 icons.", "67 components."), B 8–20 s, C 20–26 s, E 26–31 s, D 31–37 s, End 37–40 s (the Glass bubbles, "Benthic · a design system for Rust", `cargo install benthic-cli`, `github.com/sagistiki/benthic`). Cuts land on beats.

- [ ] **Step 1:** Render each shot alone (a few seconds) and look at frames; fix before the whole film.
- [ ] **Step 2:** Render the film and the click track (`ffmpeg` `aevalsrc` clicks); `ffprobe`: 40.0 s, 60 fps.
- [ ] **Step 3:** Send Sagi the film and the click track. Commit "The promo, 40 seconds from the kit".

### Task 11: Ready to publish

**Files:**
- Modify: `crates/benthic/Cargo.toml` (version `0.5.0`, `repository`, `homepage = "https://sagistiki.github.io/benthic/"`, `documentation`), `crates/benthic-preset/Cargo.toml` (0.1.0), `crates/benthic-cli/Cargo.toml` (0.1.0, depends on `benthic-preset = "0.1"`), `README.md` (the new top: logo, one line, the command, the site), `CHANGELOG.md` (0.5.0), `docs/publish.md` (Sagi's steps in order: create the repository, push, turn on Pages from `site/` by an Actions workflow already in `.github/workflows/pages.yml`, publish `benthic-preset`, `benthic`, `benthic-cli`)
- Create: `.github/workflows/pages.yml` (deploys `site/` as is)

- [ ] **Step 1:** `cargo publish --dry-run` for the three crates (in order) passes locally.
- [ ] **Step 2:** The whole test suite, one program at a time, passes.
- [ ] **Step 3:** Commit "Ready to publish: 0.5.0"; tell Sagi the steps in `docs/publish.md`. Nothing is pushed.
