# Photophore UI

An open design and motion system for Rust interfaces, as a layer on egui. Soft shapes, quiet colour, spring motion, real right-to-left text, and skills that teach agents to build with it.

## Status

- 2026-12-06: named (the kit is called Photophore UI; the crate is `photophore`), look and motion chosen in option rounds. Phase 1 design approved by Sagi. Build plan for phase 1a (foundations) written.
- 2026-12-06, night: every component's look chosen (`docs/design-decisions.md`, rows 18 to 44); the spec updated and approved again; the 1a plan updated to match.
- 2026-12-06, late: this folder is a local git repository (branch `main`, no remote). Task 1 of plan 1a is done and checked (commit `ce02464`: the workspace and OKLCH colour; `cargo test -p photophore palette`, 4 pass). Tasks 2, 4 and 5 can start.
- 2026-12-06, later: the colour sets were replaced by his own palette of eleven colours and Mono, and the scope was widened to seven phases. The design doc, the decisions log and the 1a plan are updated to match.
- Next: the look of every component is chosen by him, round by round, before the work is split between agents (each task in its own session, on Opus). No kit code here yet.
- 2026-12-06, end of day: typography closed (Manrope for Latin, Assistant for Hebrew). Icons: 36 approved after rounds 1 and 2 (heart and link settled); round 3, 42 new icons, waits for his marks.

## Where to pick up

1. Icons go by blocks now: he looks at a sheet in the conversation and approves a block by its letter. 241 icons are approved; no block is waiting. Next blocks to draw: weather and people, and what a serious set still lacks. What he turns down is redrawn and shown again as options. He is strict about precision: look at every icon large before showing it.
2. When a block is approved, move its icons into the standing groups in `../squircle-ui/src/icon_set.rs`, and draw the next blocks (D to G and the ideas are listed in `docs/design-decisions.md`; same rules: fine line and solid, every corner a true arc, `tests/icons.rs` passes; look at every sheet before showing it).
3. Component rounds, each as rendered options for him to choose from. Settled: buttons (Solid), switches (Inset), text field (Well), slider (Bar), card (Raised). Also settled: the sheen (Soft), the loading wheel (Bars, moving as Wave), the progress bars (all six). Also settled: the segmented control and tabs (Raised, with Block as an option). Menus (Wash), dialogs (Leading), toasts (Card), badges (Solid) and the tooltip (Ink) the sidebar (Plain, see below), the table (Lines, with Hollow as an option) the toolbar (Floating), the command palette (Bare) and the inspector (Plain) are settled too; the sidebar changed to Plain with the inspector, after he saw a whole window (`../squircle-ui/renders/windows/`). The date picker (Block) and the avatar shape (Disc) are settled. The tone ramps are approved (ten steps of lightness, three strengths, for every colour). The blob avatars are approved (`../squircle-ui/src/avatar_set.rs`, `../squircle-ui/renders/avatars/sheet.png`). Charts (Solid bars, Soft lines), the node graph (Band) and glass (a finish for floating surfaces, row 44) are settled. Left of the scope without options shown: dialog and sheet, toast, badges, tooltip, then the larger pieces; the order is in `docs/design-decisions.md`.
4. The looks are settled (2026-12-06): every piece of the scope has a chosen look, glass included (a finish any floating surface can take, and its own pieces). The spec is brought up to date and he approved the update (2026-12-06). The 1a plan is brought up to date against it (eight tasks now: tone ramps are a task of their own; a floating surface has a finish of its own; a Sessions section at its end gives the brief for each task). Before the first session he has to decide two things: `git init` in this folder (every task ends in a commit), and whether tasks run one at a time or in lanes with a worktree each. Still running beside this: more icon blocks, shown to him as sheets.
- `crates/photophore/` is an empty 0.0.0 package that only holds the name on crates.io. Published by Sagi on 2026-12-06: https://crates.io/crates/photophore
- The repository goes public at 0.1.
- The site (GitHub Pages) must have a builder for the install command, in the way of shadcn's site, and a button that copies a prompt for an agent: see `docs/design-decisions.md`, "The site on GitHub Pages". Not in the spec yet; add it when the spec is brought up to date.

## Files

- `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`: the phase 1 design (Hebrew, approved).
- `docs/superpowers/plans/2026-12-06-phase-1a-foundations.md`: the build plan for the first of phase 1's five parts.
- `crates/photophore/`: the name-holding package.
- `crates/photophore-ui/`: an empty 0.0.0 package that holds the full name, published by Sagi's word on 2026-12-06: https://crates.io/crates/photophore-ui
- `docs/design-decisions.md`: every design choice made so far, with the sheet it was chosen from.

## Elsewhere

- `../squircle-ui/`: the throwaway spikes and the option sheets (`renders/styles*/sheet.png`). Code moves here from there only through the approved design.
- `../egui-hebrew/`: the Hebrew fixes proposed to egui.
