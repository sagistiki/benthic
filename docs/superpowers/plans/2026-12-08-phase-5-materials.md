# Phase 5 (materials and glass) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Sagi runs plans inline in one Opus session.

**Goal:** Glass as a fourth, floating-only finish that refracts what is really beneath it, its Morph arrival, the glass tab bar and lens, and the Mesh materials, exactly as Sagi picked on boards 5.1–5.7.

**Architecture:** A `glass` module (cargo feature `glass`, on by default) brings the boards' GPU pass (`crates/photophore-gallery/tests/options_5/`) into the kit. An egui plugin's `output_hook` finds the frame's glass panes in paint order and the shapes before each; inside the first pane's `prepare`, a second `egui_wgpu::Renderer` (ours, kept in `CallbackResources`, fed every frame's `TexturesDelta`) draws those shapes into a backdrop texture that is blurred to three levels; each pane is drawn from its backdrop by the boards' shader. Without the GPU or before `install`, everything falls back to CPU looks.

**Tech Stack:** Rust, egui 0.38, egui-wgpu 0.38 (wgpu 30), WGSL, egui_kittest (wgpu) for tests.

**Spec:** `docs/superpowers/specs/2026-12-08-phase-5-materials-design.md`; the picks with every number: `docs/handoff/materials-5-picks.md`; the boards: `crates/photophore-gallery/options/{glass_finish,glass_arrival,glass_tabbar,glass_lens,gradient,grain,materials}*`.

## Global Constraints

- Build only in this worktree: `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; small test runs (the disk is shared).
- Do not edit: `crates/photophore/src/catalogue.rs`, `crates/photophore/tests/catalogue.rs`, `crates/photophore-gallery/src/lib.rs`, `skills/`, `docs/component-looks.md`, `README.md`, `CHANGELOG.md`, `docs/design-decisions.md`, any `Cargo.toml` `version`. Their changes go into `docs/handoff/materials-5.md`.
- New public items are exported but not catalogued (the catalogue test lists exports): the handoff carries their catalogue entries; to keep `tests/catalogue.rs` passing, glass items live under `photophore::glass` and are added to the catalogue's NOT_PIECES or entries only through the handoff. Check what that test does with a new module before Task 1 and keep it green.
- English API; every word on screen comes from the app; Hebrew mirrored and tested; night and day.
- Glass numbers exactly as picked (5.1 Regular, 5.3 marker, 5.4 lens, 5.6 grain 0.25 = 0.0275 in the shader). Light stays from the upper left in both directions.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` clean before each commit. Commit as Sagi with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Never push.

## Review Focus

1. The window is resized or moved to a screen of another scale: backdrop textures re-fit, nothing stretched or stale (test in Task 3).
2. A pane partly off-screen, zero-sized, or with an opacity of 0: no panic, no wgpu validation error (test in Task 3).
3. More than eight panes with shapes between them: the ninth and later reuse the last backdrop, no panic (test in Task 3).
4. A picture the app loads after `install` (a full `set` mid-run) shows under glass the same frame (test in Task 3).
5. Words on glass over a bright picture by night: the tint deepens (the adaptive term) so they keep 4.5:1 against the pane's mean (test in Task 4).

---

### Task 1: Materials (CPU) and the glass module

**Files:**
- Modify: `crates/photophore/Cargo.toml` (feature `glass = ["dep:egui-wgpu"]`, `default = ["glass"]`, `egui-wgpu = { version = "0.38", optional = true }`)
- Create: `crates/photophore/src/glass/mod.rs`, `crates/photophore/src/glass/material.rs`
- Modify: `crates/photophore/src/lib.rs` (`pub mod glass;`)
- Test: in `material.rs`

**Interfaces:**
- Produces: `pub struct Material { pub stops: [[f32; 3]; 4], pub grain: Grain, pub still: bool }`; `pub enum Grain { None, Fine }` (`Fine` = 0.25); `Material::mesh(scheme: Scheme) -> Material` (stops from `scheme.stops(dark)` chosen at paint by `look.night`, so it keeps the `Scheme`, not stops: field `scheme: Scheme`); `Material::of_theme(ctx) -> Material`; `.grain(Grain)`, `.still()`; `Material::ALL: [(&str, Scheme); 12]` re-exporting `Scheme::ALL` order; `pub fn paint(&self, ui: &Ui, rect: Rect)`; `pub(crate) fn mesh_colour(stops, uv: Vec2, aspect: f32, time: f32) -> [f32; 3]` (OKLab, the shader's `kind 0` formula ported).

- [ ] Step 1: tests `mesh_matches_the_shader_at_its_four_places` (at `time = 0`, uv at each stop's place from `glass.wgsl` mesh `at[i]` gives a colour nearer stop i than any other stop), `all_twelve_materials` (`Material::ALL.len() == 12`, names equal `Scheme::ALL` names), `still_requests_no_repaint` (kittest harness, `Material::mesh(Scheme::BLUE).still().paint(..)`, after 3 steps `ctx.has_requested_repaint()` false), `moving_requests_a_slow_repaint` (not still: a repaint is requested after ≤ 1/30 s and none sooner).
- [ ] Step 2: run, see them fail.
- [ ] Step 3: implement. CPU paint (always the fallback, and the only path in this task): a 24 × 16 grid `Mesh` of vertex colours from `mesh_colour`, clipped to `rect` (squircle not needed: a page background). Drift time = `ctx.input(|i| i.time)` unless `still` or reduced motion, then 0; `request_repaint_after(1/30 s)` while moving and visible.
- [ ] Step 4: run, pass. Step 5: fmt, clippy, commit "Materials: the Mesh, on the CPU".

### Task 2: The GPU pass: install, material on the GPU, a pane over the material

**Files:**
- Create: `crates/photophore/src/glass/glass.wgsl`, `blur.wgsl` (from `tests/options_5/`, the mesh kind only in `gradient()`; keep `Pane` with `other/joint/more`), `crates/photophore/src/glass/gpu.rs` (from `tests/options_5/gpu.rs`), `crates/photophore/src/glass/pane.rs`
- Test: `crates/photophore/tests/glass.rs` (kittest wgpu; a helper `fn harness_with_glass(size, app) -> Harness` that builds a `RenderState` with `egui_kittest::wgpu::create_render_state`, calls `photophore::glass::install`, and passes `WgpuTestRenderer::from_render_state`)

**Interfaces:**
- Produces: `pub fn install(ctx: &Context, state: &egui_wgpu::RenderState)` (inserts `Gpu` into `state.renderer.write().callback_resources`, adds the plugin of Task 3, marks the ctx); `pub fn installed(ctx: &Context) -> bool`; `#[derive(Clone, Copy)] pub struct GlassLook { blur, bend, rim, adapt, shadow, saturation, tint: Color32, tint_amount, disperse, rim_light, zoom }` with `GlassLook::regular(look: &Look)` (5.1: blur 2.1, bend 20, rim 16, adapt 0.55, shadow 0.42, saturation 1.5, tint `mix(rgb(250,250,252), rgb(18,18,22), night)`, tint_amount 0.30, disperse 0.07, rim_light 1.0, zoom 1), `GlassLook::marker(look)` (5.3: blur 0, bend 10, rim 12, tint_amount 0.06, adapt 0, saturation 1.15, disperse 0.08, rim_light 1.2, shadow 0.25), `GlassLook::lens()` (5.4: blur 0, bend 46, rim 42, adapt 0, shadow 0.45, saturation 1.1, tint white, tint_amount 0.03, disperse 0.10, rim_light 1.1); `pub fn pane(ui: &Ui, rect: Rect, radius: f32, softness: Softness, look: GlassLook)` and `pane_ex(.., alpha: f32, other: Option<(Rect, f32, f32)>)`; material paint switches to a GPU callback when installed (grain 0.0275 shown over it; the glass sees it without grain).
- Consumes: `Material`, `mesh_colour` (Task 1).

- [ ] Step 1: tests `install_marks_the_context`, `gpu_material_is_near_the_cpu_one` (render both at 200×120 ppp 1, mean colour difference per channel < 6), `a_pane_over_the_material_is_drawn` (pixel at the pane's middle differs from the material's there; a pixel 30 points outside the pane does not), `pane_corners_follow_softness` (with `Softness::Crisp` vs `Round`, the pixel 3 points in from the corner differs).
- [ ] Step 2: fail. Step 3: implement; panes in this task see the material only (Task 3 widens that). Corner extent/power as `Glass::pane` on the boards, from the kit's `Softness::scale()`.
- [ ] Step 4: pass; save `tests/snapshots/glass_material_{night,day}.png` and look at them against `materials_*.png`. Step 5: commit "Glass: the GPU pass".

### Task 3: What is beneath: the second renderer

**Files:**
- Create: `crates/photophore/src/glass/beneath.rs` (the plugin and the jobs), modify `gpu.rs`
- Test: `crates/photophore/tests/glass.rs`

**Interfaces:**
- Produces: `struct GlassPlugin` (`impl egui::Plugin`, `output_hook`: clone `output.textures_delta` into the shared `Frame`; walk `output.shapes`; a `Shape::Callback` whose `callback` Arc is one the kit registered this frame (`Arc::ptr_eq`) is a pane; for each pane, the shapes before it are tessellated with `ctx.tessellate(.., ppp)` into its job; panes with no shapes between them share a job; at most `MAX_BACKDROPS = 8`); `pub fn share(ctx: &Context, id: TextureId, view: &wgpu::TextureView)`.
- In `prepare` of the frame's first pane: apply the delta to our `egui_wgpu::Renderer` (format `Rgba8Unorm`, `RendererOptions::PREDICTABLE`), then for each job in order: clear to the page bg, draw the job's primitives (our renderer's `update_buffers` + `render` into the job's `sharp`), drawing earlier panes and materials it contains with our own pipelines (an app's own callbacks are skipped), then the blur chain into `hazy`/`mid`/`soft`. Each pane's `paint` binds its job's views.

- [ ] Step 1: tests `glass_sees_the_words_beneath` (a pane over a `Text` "AAAA" vs over nothing: the pane's middle pixel differs), `glass_sees_glass` (a small pane over a large one: its middle pixel differs from the same small pane with the large one absent), `no_pane_no_backdrop` (a frame without panes runs no job: a counter in `Gpu` stays 0), `ninth_backdrop_reuses_the_last` (10 panes with a word between each: no panic, `jobs_this_frame() == 8`), `resize_refits` (harness resized 400→600 wide: the sharp texture's width follows), `odd_panes` (zero-size, half off-screen, alpha 0: no panic), `a_late_picture_shows_at_once` (load a texture at frame 3 under a pane: frame 3's pane middle already differs from frame 2).
- [ ] Step 2: fail. Step 3: implement. Step 4: pass. Step 5: commit "Glass: what is beneath".

### Task 4: Finish::Glass on floating surfaces

**Files:**
- Modify: `crates/photophore/src/theme.rs` (`Finish::Glass`; `Look.finish` is `Soft` when the theme's finish is `Glass`, `Look.floating_finish` stays `Glass`), `crates/photophore/src/surface.rs` (`draw_with`: `finish == Glass && role == Role::Surface` → `glass::pane_ex(.., GlassLook::regular(look), p.opacity(), None)` when installed, else the fallback; other roles drawn as `Soft`)
- Test: `crates/photophore/tests/glass.rs`, snapshots

**Interfaces:**
- Produces: `Painted` for glass: `fill` = the tint over the page bg at the tint amount (`mix(bg, tint, 0.30)` with vibrancy ignored), `ink` = `look.tokens.text`. Fallback: shadow at the given lift, fill `mix(surface, tint, 0.30)` at alpha 0.92 (opaque premultiplied), the usual hairline.

- [ ] Step 1: tests `glass_is_a_floating_finish_only`, `keycaps_stay_soft_under_glass` (a `Role::Raised` floating surface paints no pane), `fallback_without_install` (no pane callback, a convex polygon whose fill alpha is 235), `words_on_glass_read` (Review Focus 5: a menu over a white picture by night: contrast of `Painted.ink` against the pane's mean pixel ≥ 4.5), `arrival_opacity_reaches_the_pane` (a dialog at its first frame: the pane's alpha < 1). Snapshots `glass_floating_{night,day}_{ltr,rtl}.png`: a page like the boards' albums page with a toolbar (Floating look), its menu open, and a toast, in glass; compare by eye with `glass_finish_*.png` column A.
- [ ] Step 2: fail. Step 3: implement. Step 4: pass, look at the snapshots. Step 5: commit "Glass: a finish for floating surfaces".

### Task 5: Morph (5.2)

**Files:**
- Modify: `crates/photophore/src/overlay/mod.rs` (`Arrival::Morph`; chosen in `show_floating_as` when `look.floating_finish == Glass`, the overlay has an opener and `ctx.read_response(opener)` has a rect, and the caller did not ask for `Slide`; a closing record: when an open overlay with an opener closes, remember its last rect, opener rect, radius and generation, and draw the shrinking pane alone in its layer until the spring settles)
- Test: `crates/photophore/tests/glass.rs`

**Interfaces:**
- Morph: progress `o` on `Motion { stiffness: 520.0, damping: 0.80 }` (the travel spring, Snappy); pane rect `lerp(opener, final, o)`, radius `lerp(9, own radius, clamp(o))`, pane alpha `clamp(5 o)`, content clipped to the pane rect and faded by `smoothstep(0.55, 0.9, o)`; closing runs `o` back to 0 with rows already gone, the last 20 % fading. Reduced motion: a fade (the kit's existing reduced arrival).

- [ ] Step 1: tests `morph_starts_at_the_opener` (first frame after `open_from`: the pane rect equals the opener's within 1 point), `morph_midway` (with `ctx.input dt` fixed at 1/60, at frame k the pane rect equals `lerp(opener, final, spring_at(k/60))` within 1 point; rows not painted while `o < 0.55`), `morph_back_on_close` (after close, the pane shrinks toward the opener and is gone after it settles), `no_morph_without_glass`, `no_morph_with_reduced_motion`, `morph_in_hebrew` (the menu grows from the opener's reading-start side corner).
- [ ] Step 2: fail. Step 3: implement. Step 4: pass. Step 5: commit "Glass: Morph".

### Task 6: TabBar (5.3)

**Files:**
- Create: `crates/photophore/src/glass/tab_bar.rs`; Test: in it and `tests/glass.rs`

**Interfaces:**
- Produces: `pub struct TabBar<'a>`; `TabBar::new(id_salt, &'a mut usize)`; `.tab(icon: Icon, label: impl Into<String>)`; `.show(ui) -> Response`. 62 high, fully round, width `min(available, 320)` or `.width(w)`; the bar a Regular pane; the marker `GlassLook::marker` drawn after the icons (so it sees them), cell − 8 wide, bar − 10 high, radius 26; position on a spring `{ stiffness: 380.0, damping: 0.55 }` in tabs; stretch `s = min(|v| × 9, 0.7 cell)`: the leading edge `+0.4 s`, the trailing `+0.07 s`, height `− min(s / cell × 6, 6)` top and bottom; icons 22 and Caption names, `mix(text at 0.72, accent ink, nearness)`. Keyboard: arrows (mirrored in RTL), Home/End, Enter/Space. AccessKit: `TabList`, each `Tab` with `selected`. Fallback: a Soft floating card, the marker a raised plate.

- [ ] Step 1: tests `click_chooses`, `arrows_move_and_mirror`, `stretches_ahead` (mid-move the marker's leading edge is past the target's centre side, LTR and RTL), `still_with_reduced_motion`, `names_for_screen_readers`, snapshots `tab_bar_{night,day}_{ltr,rtl}.png` (compare with `glass_tabbar_still.png` column B).
- [ ] Step 2–5: fail, implement, pass, commit "Glass: the tab bar".

### Task 7: Lens (5.4)

**Files:**
- Create: `crates/photophore/src/glass/lens.rs`; Test: in it and `tests/glass.rs`

**Interfaces:**
- Produces: `pub struct Lens<'a>`; `Lens::new(&'a mut Pos2)`; `.radius(f32)` (default 50); `.within(Rect)` (default the ui's max rect); `.name(impl Into<String>)`; `.show(ui) -> Response`. A disc of `GlassLook::lens()`; drag moves it; arrows 1 point, Shift 10; kept inside `within`; focus ring the kit's; fallback a 1.5-point ring in `line`.

- [ ] Step 1: tests `drag_moves`, `arrows_move`, `kept_inside`, `named`, snapshot `lens_night.png` (compare with `glass_lens_still.png` column A).
- [ ] Step 2–5: fail, implement, pass, commit "Glass: the lens".

### Task 8: Handoff and review

**Files:**
- Create: `docs/handoff/materials-5.md` (catalogue entries for `Material`, `TabBar`, `Lens`, `Finish::Glass`, NOT_PIECES helpers (`install`, `installed`, `share`, `pane`, `pane_ex`, `GlassLook`), the skill rule (when glass, `install` once at start, `share` app textures, never draw glass by hand, words on glass from the app), the looks section for `component-looks.md` (the numbers above), the gallery page code (a "Materials" page: a Material behind, the Floating toolbar with its menu, a toast, a dialog button, a TabBar, a Lens, a finish picker Soft/Satin/Clay/Glass), rulings with costs, deferred minors).
- [ ] Step 1: full `cargo test --workspace` (in the background), fmt, clippy.
- [ ] Step 2: one fresh reviewer on Opus over `git diff main...HEAD`, read only; fix Critical and Important test-first; commit.
