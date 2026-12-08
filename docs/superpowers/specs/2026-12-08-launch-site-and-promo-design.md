# Benthic's launch: the site and the promo

Status: written 2026-12-08 from Sagi's picks in decisions 71–78 of `docs/design-decisions.md`; waiting for his approval.

## Why

Benthic (the kit renamed from Photophore on 8.12) is ready to be shown: 67 components, 1013 icons, motion, glass, Hebrew, a skill and a check for agents. Sagi wants a launch that shows **how aesthetic the kit is and how much it helps an app look good, with a vibe**: a promo film for Reddit (and X) pointing to the GitHub repository, and a site on GitHub Pages where a developer feels the kit, chooses a look and gets it into a project with one command, the way shadcn's site works.

## Goals

- A site that sells the kit at first sight and lets a visitor **build their look live** and take it home in one line.
- A 40-second promo that shows many components and looks in fast, planned cuts, and ends on the site and the command.
- One brand across both: the name **Benthic**, "A design system for Rust", the **Glass bubbles** logo (74), Manrope, the kit's night blue.
- Everything a developer copies works: the command, the preset, the prompt for an agent.

## Non-goals

- New kit looks for components beyond the ones Sagi picked (the builder offers only what the kit has; more looks per component is a later project, raised with him on 8.12).
- Docs for every function (the skill's generated references are the docs for now; the site links to them).
- A voice in the promo (big words on screen carry it; Reddit plays muted).

## Anti-goals (a failure even if it works)

- Pages crowded like a gallery dump: every page is **icon-first and short** (an icon and one line; the detail behind a click).
- Content about lighting and stages: the site and the promo show **general app content** (projects, tasks, preferences, users).
- A builder whose preview is a picture: the builder's screen is **the real kit, live**.
- Anything public (the repository, the site, crates) without Sagi's word.

## Decided with Sagi

| # | What | Decided |
|---|---|---|
| 71 | Promo direction | The combination: A Cold Blue Neon opens, B The Wall is the fast middle, C Glass and E Night/Day are the wow shots, D Terminal to UI before the end |
| 72 | Name | **Benthic** ("A design system for Rust"); `benthic` 0.0.0 published by him to hold the name |
| 73–74 | Logo | Bubbles, refined as **Glass**: three bubbles of the kit's glass rising (clear fill, rim, highlight) |
| 75 | The copied script | A command-line tool: `cargo install benthic-cli`, then `benthic init --preset <code>` |
| 76 | How the site is built | A regular, light site in the kit's exact look, with **the live kit (WebAssembly) where it matters**: the builder and a playground |
| 77 | Home page | **Glass canvas**: a mesh gradient, the bubbles and a huge "Benthic.", glass cards of components floating, the command and "Build your look", a glass dock of sections |
| 78 | Builder | **A calm panel of choices beside the Studio bento**: one designed screen of the real kit that moves gently in a loop |
| — | Promo shot list | Approved 8.12: 40 s, 24 bars at 144 BPM; he edits his drill track to the final cut in Ableton |

Mockups (real pages): `site/mockups/` (`home-3-glass.html`, `stage-a-bento.html`); pictures beside them.

## Approaches considered

- **The copied script**: a CLI tool (picked; cross-platform, like `npx shadcn init`), a shell one-liner (instant, but Windows needs a second script and many avoid piped scripts), or `cargo add` and a line of code (no shadcn feel).
- **The site**: all of it the kit in WebAssembly (the most "real", but a heavy first load, no selectable text, nothing for search or link previews), a regular site with the live kit where it matters (picked), or images and clips only (the builder could not be live).

## The site

Pages, each icon-first and short, in the kit's look (night by default, day with the system), English first, Hebrew later:

1. **Home** (Glass canvas, 77). The floating cards and the dock are real pictures and clips from the kit; the dock's sections lead to the pages below. Under the first screen: the six "what's inside" cards (an icon and one line each: colour sets, components, motion, glass, icons, for agents) and one short clip per idea.
2. **Builder** (78): the panel (colour set, light, finish, softness, motion; folded: glass on floating surfaces, right to left, the segmented / table / toolbar looks) and the Studio bento, live. At the foot: the command with the preset, a copy button, and **Copy prompt for your agent**.
3. **Components**: the 67 by area, each a short card (a clip or the live piece, one line, the code to use it, a copy button). Areas follow the skill's reference.
4. **Icons**: all 1013, searchable by their words (the same ranking as `icon::search`), by world; a click copies the name and shows fine and solid.
5. **Motion**: one clip per kind of motion (pages, swipes, reorder, icons that bend, springs).
6. **Get started**: the CLI, the preset, what `benthic init` does, the skill and the check, links to the generated references.

**The preset.** A readable code of every builder choice. The five main choices always appear, in a fixed order (so the two meanings of "crisp", softness and motion, never mix): `<colour>-<light>-<finish>-<softness>-<motion>`, for example `blue-night-soft-soft-snappy`. Then a word for each switch that is not at its default: `glass` (glass on floating surfaces), `rtl`, `block` (segmented), `hollow` (table), `floating` (toolbar). Example: `lilac-day-satin-round-bouncy-glass-block`. *(Claude's call: the mockup's `7Kq2-` prefix was a placeholder and is dropped.)*

The kit learns it as a `Preset`, not as `Theme` alone, because the component looks live on each widget: `benthic::Preset { theme: Theme, segmented: SegmentedLook, table: TableLook, toolbar: ToolbarLook }` with `Preset::from_code(&str) -> Result<Preset, PresetError>` and `Preset::code(&self) -> String`, round-tripping every preset the builder can make; an unknown or misplaced word is an error that names it. The widgets keep taking their look per use; the CLI's `theme.rs` exposes the preset's looks as constants the app passes on. *(Claude's call, from the builder check.)*

**The agent prompt** (what "Copy prompt for your agent" copies): the command, the preset in words, where the skill is (`.claude/skills/benthic` after `init`), the kit's rules from the skill in short, and the check to run.

**The live kit on the site.** A web build of the builder's stage as WebAssembly. *(Claude's call: the playground named in decision 76 comes after the launch; the builder is the live part now.)* On phones and narrow screens the builder shows the stage's loop as a clip and the panel's choices still make the command; the live stage is for screens wide enough for it. *(Claude's call: most of Reddit is on phones, but a three-column live app on a phone would be cramped; the clip keeps the feel.)* the kit with its fonts and icons. Glass runs where the browser has WebGPU; elsewhere floating surfaces fall back to the tinted card the kit already draws without glass. A loading state in the kit's skeleton look while it starts.

## The CLI: `benthic-cli`

`cargo install benthic-cli` gives a `benthic` command:

- `benthic init [--preset <code>]` in an **empty folder**: a new app (`cargo init`, the kit as a dependency, a `main.rs` that opens a window in the preset's theme with a small starter screen), the skill copied to `.claude/skills/benthic/`, and the next steps printed.
- In an **existing Rust project**: adds `benthic` (`cargo add`), writes `src/theme.rs` with the preset as a `Theme`, copies the skill, prints the two lines to call from the app. It never overwrites a file it did not make without asking.
- The skill's files are inside the tool (no download), so it works offline.
- `benthic check` runs the kit's check on the project's screens where the project has them (later; not in the first version).

## The Studio bento (the builder's screen)

Built in the kit as a screen of its own (in the gallery crate, so the gallery, the site and the promo use the same one): six cards in the mockup's grid with general content.

| Card | Content |
|---|---|
| A project | "Spring campaign · Landing page", exporting, with Publish, Preview and More; a progress bar with the sheen |
| Number tile | Active users, a change badge, and a line |
| Preferences | Switches, a quality slider, and a segmented control |
| Activity | Solid bars, the highlight walking across them |
| Tasks | Lines table with checks, one row chosen |
| Team capacity | Vertical bar sliders per person, and Week / Month / Year |

A toast comes and goes. Each piece moves in its own slow loop, driven by time, so the screen feels alive without anyone touching it; with reduced motion it stands still. Every builder choice changes it at once.

## The promo

40 seconds, 1920×1080 at 60 fps, rendered from the kit itself (the real components and glass), cut on a 144 BPM grid; delivered silent with a click track for Sagi's edit of his drill track in Ableton. Shot list as approved:

| Time | Shot | What happens |
|---|---|---|
| 0–5 s | A | "Soft." lands; a glass panel slides in, its controls moving on the beat |
| 5–8 s | A | Words change per bar: "1013 icons.", "60+ components." |
| 8–20 s | B | The wall: the camera sweeps, cards light on the beat, colour sets and finishes change |
| 20–26 s | C | "Glass.": the lens over the word, the tab bar bending |
| 26–31 s | E | "Night. Day.": the diagonal wipe, then the colour sets flipping |
| 31–37 s | D | "Three lines. Real UI.": the code types itself, the interface appears |
| 37–40 s | End | The Glass bubbles, "Benthic · a design system for Rust", `cargo install benthic-cli`, the GitHub link |

All labels are general (the boards' "Sync to the music", "Strobe" and the dropped gradient names are replaced), the numbers current (1013 icons, 67 components). *(Claude's call: no square or vertical cut and no sound effects in this round; Sagi brings his own track. Both can follow on his word.)*

## Constraints

- The disk is small (about 3 GB free): test programs run one at a time and are deleted after; builds with `CARGO_INCREMENTAL=0`; ask before deleting build folders.
- Nothing goes public (repository, Pages, crates.io) without Sagi's word; he publishes crates himself.
- Subagents on Opus. Show rendered options for any new look; build the picked design exactly.
- No loose files outside `benthic/`.

## Ready, not public

The work ends at **ready for Sagi to publish**, every part checked locally:

- The CLI adds the kit by version (`benthic = "0.5"`); until he publishes 0.5, local runs use a path dependency, switched by a flag of the CLI's tests.
- The site is built with its base path set once (`/benthic/`, see The address), so every asset, the WebAssembly, the agent prompt's links and the promo's end card follow it.
- Publishing the kit 0.5 and `benthic-cli`, making the repository public and turning on Pages are his steps.

## The address

- The repository: **`github.com/sagistiki/benthic`** (Sagi, 8.12). The site: its project page, **`https://sagistiki.github.io/benthic/`**; every path on the site starts with `/benthic/`.

## Left to the builder

- The web build's tooling (trunk or a plain `wasm-bindgen` script), as long as `site/` stays a static folder GitHub Pages can serve.
- How the static pages are made (hand-written HTML and CSS in the kit's look, as the mockups are, or a small generator); the components and icons pages may be generated from the kit's catalogue and `icon::all()`.
- The clips' exact length and framing; the Components, Icons, Motion and Get started pages' layouts, **shown to Sagi as option boards before they are built**.
