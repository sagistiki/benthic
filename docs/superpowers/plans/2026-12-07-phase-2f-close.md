# Phase 2f: the check for floating things, the skill, and 0.2

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close phase 2: `photophore-check` finds an open dialog the focus is not in; the skill has the phase's rules; version 0.2.

**Architecture:** The check already opens floating things in the screen it checks and judges them (2a–2e tests). It gains one finding, `DialogFocus`: while a node with the role `Dialog` (a dialog, a sheet, the command palette) is on screen, the focused node must stand inside it. Because egui does not make a dialog's contents its children in AccessKit, "inside" is by rect. A popover is a `Group`, not modal, and is not judged.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md`: "לסוכנים" (a new finding: an open dialog the focus is not in; the skill's rules: when a menu and when a `Select`, a dialog only for a question that must be answered, a command palette in every app with more than ten actions) and "חלוקה לתת־שלבים" (2f: the check, catalogue and skill, the review, 0.2).

## Global Constraints

- No new dependency. Nothing pushed; the 0.2 tag stays local.
- A new finding never hides an old one; the gallery and every existing check test still pass.

## Review Focus

1. The command palette is a modal Dialog: when it opens, the focus must go into it (to its search), and back to what opened it when it closes (Task 1 `the_palette_takes_the_focus`).
2. A dialog with nothing focused at all is a finding, not a pass (Task 1 `a_dialog_with_no_focus_is_found`).
3. Two dialogs open (a dialog over a sheet): the focus in the top one passes (Task 1 `the_focus_in_the_top_dialog_passes`).
4. A popover with the focus outside it passes (it is not modal) (Task 1 `a_popover_is_not_judged`).

---

### Task 1: The `DialogFocus` finding

**Files:**
- Modify: `crates/photophore-check/src/report.rs` (`Kind::DialogFocus`, name `dialog_focus`), `crates/photophore-check/src/lib.rs` (read the `Dialog` nodes' rects and the focused node's rect from AccessKit), `crates/photophore-check/src/judge.rs` (the rule), `crates/photophore/src/overlay/palette.rs` (if RF 1 fails: the query is a focusable SearchInput that takes the focus on opening; the focus returns to the opener on closing)
- Test: `crates/photophore-check/tests/check.rs`

**Interfaces:**
- Produces: `Kind::DialogFocus`; the finding's message: `"<name>" is open but the focus is not in it`; its rect the dialog's.
- [ ] **Step 1: Failing tests**: `an_open_dialog_without_the_focus_is_found` (a screen that paints a Dialog-role panel and focuses a button outside it); `a_dialog_with_no_focus_is_found` (RF 2); `the_focus_in_the_top_dialog_passes` (RF 3: a Dialog over a Sheet, the dialog's Cancel focused); `a_popover_is_not_judged` (RF 4); `the_palette_takes_the_focus` (RF 1, in `crates/photophore/tests/overlay_palette.rs`: after Cmd+K the SearchInput is focused; after Escape the opener is).
- [ ] **Step 2–5:** run (compile failure), implement, run the whole check suite and the palette tests, commit "Dialog focus".

### Task 2: The skill, the catalogue, the docs

**Files:**
- Modify: `skills/photophore/SKILL.md` (the rule "a command palette in every app with more than ten actions"; the check's new finding in its list), `skills/photophore/reference/` (if it lists the findings), `crates/photophore-check/README.md` or its doc comment (the findings), `docs/design-decisions.md` (no change unless a pick changed), `README.md`
- [ ] **Step 1:** the catalogue test and the skill-list test still pass (`cargo test -p photophore --test catalogue`). **Step 2:** commit "Skill and docs for 0.2".

### Task 3: Version 0.2

**Files:**
- Modify: `crates/photophore/Cargo.toml`, `crates/photophore-check/Cargo.toml` (`version = "0.2.0"`; the check's dependency on the kit `0.2`), `Cargo.lock`
- Create: `CHANGELOG.md` (0.1: phase 1, foundations; 0.2: phase 2, the structure of an app, by sub-phase, in a few lines each)
- [ ] **Step 1:** full suite, clippy, fmt. **Step 2:** commit "0.2"; a local tag `v0.2.0` (not pushed). **Step 3:** the phase's final review (fresh Opus) over 2f and the joins between 2a–2e; one fix round; rulings and minors into `docs/rulings-phase-2.md`.
