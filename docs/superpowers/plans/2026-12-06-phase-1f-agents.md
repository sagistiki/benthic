# Photophore Phase 1f: For Agents Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** An agent building a Rust screen with Photophore can render it without a window and get back a picture and a report of what is wrong (text that does not read, hit areas too small, spacing off the scale, text cut short, controls on top of each other, controls without a name, all again from the right), and a skill that teaches it to build with the kit; the kit passes its own check.

**Architecture:** The kit records, only while asked, what it paints and where: each text with its ink, the colour under it and how much of it was cut; each control with its rect, role and name. A new crate, `photophore-check` (a development dependency for apps), renders a screen through egui_kittest in both directions, collects the records and the AccessKit tree, judges them, and returns the picture and a JSON report. The skill lives in `skills/photophore/`; its list of components is generated from a catalogue in the kit and a test keeps it current.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38 (wgpu), `image` 0.25 (png only), egui_inspection 0.38 (named in the skill, not a dependency).

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`, sections "לסוכנים" and "בדיקות" ("photophore-check runs on the gallery itself: the kit must pass its own check").

## Global Constraints

- egui `0.38`, Rust `1.95`; dependencies from crates.io only; `photophore-check` is never a dependency of `photophore`.
- Recording costs nothing when off: one flag read per frame per context.
- The report is plain JSON written by hand (no serde in the kit).
- Names and the skill in English.
- The repository stays local.

## Review Focus

1. A screen that panics, draws nothing, or is 0×0 or 10,000×10,000: the check returns an error or an empty report, never a hang or a crash.
2. Text on a gradient or a picture (no single colour under it): contrast is judged against the worst of what is under it, not skipped.
3. A screen built with plain egui widgets only (no Photophore pieces): names and overlaps still come from AccessKit; contrast and cut text are reported as unknown, not as passed.
4. Two runs of the same screen give the same report (stable order, no timing in it).
5. The generated component list in the skill matches the code; a component added without a catalogue entry fails a test.

---

### Task 1: Recording what the kit paints

**Files:** Create `crates/photophore/src/record.rs`; modify `lib.rs` (`pub mod record;`), `text/label.rs`, `text/field.rs`, `widgets/*.rs`, `feedback/*.rs` (one `record::text` / `record::control` call where each paints its words or senses its control). Test `tests/record.rs`.

**Interfaces:**

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    /// Words painted: their rect, ink, the colour under them (None when not one colour), their size, and how much was cut.
    Text { rect: egui::Rect, ink: Color32, under: Option<Color32>, size: f32, strong: bool, cut: f32, text: String },
    /// Something that takes clicks or focus.
    Control { rect: egui::Rect, role: egui::accesskit::Role, name: String, enabled: bool },
}
pub fn start(ctx: &egui::Context);          // record from the next frame on
pub fn stop(ctx: &egui::Context);
pub fn take(ctx: &egui::Context) -> Vec<Record>;   // this frame's records, in paint order
pub(crate) fn text(ctx: &egui::Context, r: Record); pub(crate) fn control(..);  // no-ops unless started
```

- [ ] **Step 1: Failing tests** (`tests/record.rs`): `nothing_is_kept_unless_asked`; `a_button_records_its_label_and_itself` (the label's ink is the plate's ink, `under` the plate's fill, the control's role Button and name); `a_cut_label_says_how_much` (a 2,000-letter label in a 200-wide button: `cut > 0`); `texts_and_controls_from_every_component` (a frame with each component records at least one Control or Text each).
- [ ] **Steps 2–4**, **Step 5: Commit** "Recording what the kit paints".

### Task 2: photophore-check

**Files:** Create `crates/photophore-check/` (Cargo: `photophore`, `egui`, `egui_kittest` with `wgpu`, `image` png); `src/lib.rs`, `src/judge.rs`, `src/report.rs`. Test `crates/photophore-check/tests/check.rs`.

**Interfaces:**

```rust
pub struct Options { pub size: egui::Vec2 /* 900×640 */, pub theme: photophore::theme::Theme, pub both_directions: bool /* true */ }
#[derive(Clone, Debug, PartialEq)]
pub struct Finding { pub kind: Kind, pub direction: &'static str /* "ltr" | "rtl" */, pub rect: egui::Rect, pub message: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Contrast, HitArea, Spacing, CutText, Overlap, NoName, Unknown }
pub struct Report { pub findings: Vec<Finding>, pub pictures: Vec<(&'static str, image::RgbaImage)> }
impl Report { pub fn json(&self) -> String; pub fn write(&self, dir: &Path) -> std::io::Result<()>; pub fn is_clean(&self) -> bool }
pub fn check(options: Options, screen: impl FnMut(&mut egui::Ui) + Clone) -> Result<Report, String>;
```

Rules (judge.rs): Contrast — a Text whose `under` is known reads at 4.5:1, or 3:1 at 18 points and up (14 bold); when `under` is None the colours under the text's rect in the picture are sampled (its four edges, 1 px outside) and the worst is judged. HitArea — a Control under 24×24 points. Spacing — two Controls side by side or one under the other, less than 40 apart, whose gap is not on the scale (0, 4, 8, 12, 16, 24, 32 ± 0.5). CutText — `cut > 0.5`. Overlap — two enabled Controls whose rects share more than 1 point². NoName — a Control, or an AccessKit node with a button, checkbox, switch, radio, slider or text-input role, with no name. Unknown — a screen with no Text records (built without the kit): "contrast and cut text were not judged". Findings sorted by direction, kind, rect top, rect left.

- [ ] **Step 1: Failing tests:** `a_clean_screen_is_clean` (a Column of a Button and a Toggle with a label); `low_contrast_is_found` (a `Text` coloured like the page); `a_tiny_control_is_found` (an IconButton forced into 16×16 by a `Piece` rect); `overlap_and_no_name_are_found`; `off_scale_spacing_is_found` (two buttons in a plain egui row with `add_space(5.0)`); `plain_egui_is_unknown_not_clean`; `odd_screens` (a panicking screen → Err, a 0×0 size → empty report); `the_report_is_the_same_twice`; `it_writes_a_picture_and_json`.
- [ ] **Steps 2–4**, **Step 5: Commit** "photophore-check".

### Task 3: The kit passes its own check

**Files:** `crates/photophore-gallery/tests/check.rs` (gallery dev-dependency on `photophore-check`).

- [ ] **Step 1:** a test that checks every gallery page (night and day, both directions) and asserts a clean report, printing the findings when not.
- [ ] **Step 2:** run it; every finding is either a fault in the kit (fixed here with a test in the kit's own suite and a ledger line) or a fault in the check (fixed with a test in the check's suite). The bar of plain egui controls at the top of the gallery is the gallery's own; findings that come only from it are filtered by rect with a ruling.
- [ ] **Step 3: Commit** "The kit passes its own check".

### Task 4: The skill

**Files:** Create `skills/photophore/SKILL.md`, `skills/photophore/reference/components.md` (generated), `reference/layout.md`, `reference/check.md`, `reference/inspection.md`; `crates/photophore/src/catalogue.rs` (`pub fn catalogue() -> &'static [Entry]` with name, module, what it is for, a one-line example, and its looks); test `crates/photophore/tests/catalogue.rs`.

The skill: when to use the kit; install (`cargo add photophore`, `photophore::install(ctx, Theme::new(Scheme::BLUE))`); a screen in five lines with `Column`/`Row`; which component for what (from the catalogue); the rules (spacing only from the scale; text only from the scale; Raised is quiet, Block for the one main choice; one primary button per view; a name on every control; right to left is automatic, never place things by hand from the left); running `photophore_check::check` and reading its JSON; the gallery as the place to see everything; egui_inspection for seeing and clicking a running app (`egui_inspection` 0.38 plugin, how to add it, what the names give it). Short, icon-first in spirit: lists and examples, no long prose.

- [ ] **Step 1: Failing tests:** `every_component_is_in_the_catalogue` (each public widget, feedback and layout type name appears in `catalogue()`; the list of public names comes from a constant the test keeps beside the modules); `the_skill_lists_what_the_code_has` (the generated `components.md` equals the file on disk; an ignored test writes it).
- [ ] **Steps 2–4**, **Step 5: Commit** "The skill".

### Task 5: Close phase 1

**Files:** `README.md`, `docs/design-decisions.md` (nothing new decided), the spec's status line if any.

- [ ] Whole workspace: tests, clippy `-D warnings`, fmt check. README: phase 1f done, phase 1 (0.1) complete locally; what waits for Sagi (option boards, Divider and Chip, the disabled Secondary button); next: phase 2's design doc (not written; its looks are mostly chosen already: dialogs Leading, menus Wash, toolbar Floating, command palette Bare, sidebar and inspector Plain, table Lines, date picker Block). Commit "Phase 1 done".
