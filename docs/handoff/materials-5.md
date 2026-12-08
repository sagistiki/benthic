# Phase 5 (materials and glass): hand-over to the main session

Branch `materials-5` (worktree `.superpowers/worktrees/materials-5`), from `main` at `02594df`. Nothing pushed. Sagi's picks: `docs/handoff/materials-5-picks.md` (rows 5.1–5.7, to become rows of `docs/design-decisions.md`). Design (approved by Sagi): `docs/superpowers/specs/2026-12-08-phase-5-materials-design.md`; plan: `docs/superpowers/plans/2026-12-08-phase-5-materials.md`.

Try it: `cargo run -p photophore-gallery --example glass` (`PHOTOPHORE_RTL=1`, `PHOTOPHORE_DAY=1`).

## What is in the branch

- `photophore::glass` (cargo feature `glass`, on by default; brings `egui-wgpu` 0.38):
  - `install(ctx, &render_state)`, `install_msaa(ctx, &render_state, samples)` (an app whose window draws with MSAA, eframe's `multisampling`, must give its samples), `installed(ctx)`, `share(&render_state, id, &view)`.
  - `GlassLook` (`regular`, `marker`, `lens`), `pane`, `pane_ex`: a pane of glass, the boards' lens shader.
  - What is beneath: an egui plugin (`output_hook`) finds each pane among the frame's shapes and the shapes before it; our own egui-wgpu renderer, fed every texture change, draws them into a backdrop blurred to three levels before egui's pass. Glass sees words, pictures, materials and other glass. Up to 8 backdrops a frame.
  - `Material` (`mesh`, `of_theme`, `grain`, `still`, `paint`, `Material::ALL`), `Grain` (`None`, `Fine`): the Mesh on the GPU with Fine grain, or on the CPU (no grain) without glass.
  - `TabBar` (Liquid), `Lens` (Clear).
- `Finish::Glass` (`theme.rs`): a floating finish only; `surface::floating`/`floating_in` draw Regular glass for `Role::Surface`; raised things inside stay Soft; a tinted card at 0.92 without `install`.
- Morph (`overlay/mod.rs`): things opened from a control (menu, select, combobox, popover, date) grow out of it in glass and go back into it when they close; dialogs, sheets, the palette and toasts keep their arrival.
- Tests: `crates/photophore/tests/glass.rs` (31), unit tests in `glass/material.rs` and `glass/tab_bar.rs`; snapshots `tests/snapshots/glass_*.png`. Boards: `crates/photophore-gallery/tests/options_5.rs` (ignored tests) and `options/`.

## Catalogue entries (for `crates/photophore/src/catalogue.rs`)

Add `"glass"` to the module list in `tests/catalogue.rs::every_component_is_in_the_catalogue`.

```rust
e(
    "Material",
    "glass",
    "A living background: the Mesh gradient of the colour set with a fine grain, drifting slowly (on the GPU with glass installed, on the CPU without)",
    "Material::of_theme(ctx).paint(ui, ui.max_rect())",
),
e(
    "TabBar",
    "glass",
    "A floating bar of icon-and-name tabs in glass, its marker clear glass that stretches toward where it goes (Liquid); arrows move between tabs",
    "TabBar::new(\"places\", &mut tab).tab(\"image\", \"Albums\").tab(\"map\", \"Places\").show(ui)",
),
e(
    "Lens",
    "glass",
    "A disc of clear glass the user drags over what is beneath it (Clear); arrows move it, Shift ten",
    "Lens::new(&mut at).name(\"Magnifier\").show(ui)",
),
```

The examples need `let mut tab = 0_usize;` and `let mut at = egui::pos2(100.0, 100.0);` among the examples' locals.

NOT_PIECES (glass): `"GlassLook"`, `"pane"`, `"pane_ex"`, `"Grain"`, `"TAB_BAR_HEIGHT"`, `"marker_of"` (the test reads a folder module's `pub use` lines only, so the `pub fn`s in `glass/mod.rs` — `install`, `install_msaa`, `installed`, `share`, `stats`, `draw_test_pass` — and overlay's hidden `morph_of` and `closing_rects` need nothing). The array's type in `tests/catalogue.rs` goes from `[&str; 96]` to `[&str; 102]`.

## The skill (`skills/photophore/SKILL.md`, Rules)

- **Glass and materials** (`photophore::glass`): glass is a finish of floating surfaces: `Theme::floating_finish(Finish::Glass)` puts every toolbar (Floating), menu, dialog, toast, popover, sheet and the palette in glass at once; never draw glass by hand. Call `photophore::glass::install(&cc.egui_ctx, cc.wgpu_render_state.as_ref().unwrap())` once in the app's creation, before the first frame (`install_msaa(.., n)` when the window has `multisampling: n`); without it a tinted card stands in. Glass sees what is beneath it, words and pictures loaded through egui included; a texture the app made with wgpu itself needs `glass::share`. A page under glass looks best on a `Material` (`Material::of_theme(ctx).paint(ui, rect)`). A bottom bar of a few places is a `TabBar`; a magnifier the user drags is a `Lens`. Things opened from a control grow out of it in glass by themselves (Morph).

## The looks (`docs/component-looks.md`, a new section)

## Glass (rows 5.1–5.7, built in phase 5)

- A pane is a lens: flat on top, its rim falling like a quarter circle; what is beneath the rim is bent toward the middle (magnified); red and blue sampled `1 ∓ disperse` of the bend from green; light from the upper left in both directions: `rim_line × (0.10 + 0.85 spec) + fresnel × (0.05 + 0.30 spec)`, `spec = max(facing,0)³ + 0.65 max(−facing,0)³`, `fresnel = s⁵`, by day × 0.65; the rim's far side × (1 − 0.10 curve); by day the unlit rim × (1 − 0.14). Vibrancy mixes from grey by `saturation`. Tint `mix(rgb 250,250,252, rgb 18,18,22, night)` at `tint_amount + adapt × (Δ lightness to the deep blur)²` (at most 0.9). Words floor: by night what shows is never lighter than 0.42 luma, by day never darker than 0.58 (only `for_words`). Shadow: the shape 6 points lower, falling from −12 to 26 points, `0.8 × shadow`.
- Blur levels: 0 sharp, 1 about 4 points, 2 about 10, 3 about 38 (a quarter-size texture, 9-tap Gaussians across and down with strides 1, 2.2, 4.5, 8); the rim's blur thins by `1 − 0.7 curve`.
- Regular (every floating surface): blur 2.1, rim 16, bend 20, disperse 0.07, saturation 1.5, tint 0.30, adapt 0.55, rim light 1.0, shadow 0.42, for words.
- Morph: the travel spring (Snappy 520/0.80); the glass from the opener's rect, corners 9 → own; glass alpha `min(5o, 1)`; content clipped to the glass, alpha `smoothstep(0.55, 0.9, o)`; closing: the glass alone back to the opener, alpha `min(o / 0.2, 1)`.
- TabBar: 62 high, up to 320 wide, a stadium of Regular glass; tabs equal, icon 22 eight above the middle, Caption name 14 below; colour `mix(text × 0.72, accent ink, nearness)`, accent ink `mix(accent→black 0.25, accent→white 0.48, night)`; marker cell − 8 × 52, radius 26, clear glass (blur 0, rim 12, bend 10, tint 0.06, disperse 0.08, saturation 1.15, rim light 1.2, shadow 0.25) drawn over the marks; spring 380/0.55; stretch `min(|v| × 9, 0.7 cell)`, 0.4 ahead, 0.07 behind, thinner by `min(stretch / cell × 6, 6)` each side.
- Lens: radius 50; blur 0, rim 42, bend 46, tint white 0.03, disperse 0.10, saturation 1.1, rim light 1.1, shadow 0.45.
- Material: the four `Scheme::stops` (night or day) each pulling with weight `1 / (d² + 0.015)^1.7` around drifting places (the shader's `mesh`); grain Fine 0.25 (0.0275 in the shader), two sizes of noise, strongest in the mid tones; 30 frames a second while drifting; still with reduced motion.

## The gallery

`crates/photophore-gallery/src/lib.rs` is shared, so the page is in `examples/glass.rs`. To make it a gallery page "Materials": the body of `App::ui` in that example, with the gallery's theme in place of its own, and `photophore::glass::install` in the gallery's `main` creation closure (the gallery's eframe already runs on wgpu).

## Rulings, with their cost if wrong

- Glass re-draws the shapes beneath each pane with a second egui-wgpu renderer (not the material only, not the last frame). Cost: the shapes under glass are drawn twice in frames with glass; textures are held twice on the GPU.
- The app's own paint callbacks (a wgpu view of its own) are not seen by glass: the page's colour is seen there. Cost: glass over such a view looks like glass over an empty page until the app draws it to a texture and `share`s it.
- Panes right after one another with nothing between and not touching share a backdrop; at most 8 backdrops; later panes use the last. Cost: a ninth pane may not see the glass beneath it.
- `Theme::finish(Finish::Glass)` makes only floating surfaces glass; the page stays Soft. Cost: one line to make it mean something else.
- Words floor on Regular glass (beyond Sagi's picked tint): only over very bright (night) or very dark (day) backdrops; found by the test of 4.5:1 over a white picture by night (4.47 before). Cost: glass there is a little more opaque than picked.
- Round glass corners take the radius asked for (the theme's Round cap of 28 is for surfaces): the lens is a disc, the tab bar a stadium.
- Morph follows the theme's character (`travel()`): Snappy is the board's 520/0.80; Bouncy and Crisp move as their travel springs do.
- A thing opened without an opener (`overlay::open`) arrives with Grow, as before.
- Material drift requests 30 frames a second while a moving material is visible.

## The review (Opus, read only) and what was done

One critical and five important findings, all fixed test-first in `60ef93a`:
- MSAA apps failed on the first glass frame: `install_msaa` (tests `glass_draws_into_a_multisampled_pass`, and `one_sample_glass_fails_in_a_multisampled_pass` showing the fault).
- Tab bar arrows skipped a tab, the lens lost the focus to its neighbours: arrows kept while focused (`tab_bar_arrows_step_one_tab_each`, `lens_keeps_the_focus_among_neighbours`).
- Glass in a layer moved partly off the screen: the pane sets the whole screen as its viewport (`glass_in_a_layer_moved_off_screen`; in kittest's renderer it passes with or without that line, so it guards placement, not the clamp itself).
- Backdrops never released: kept per viewport, trimmed, let go with the glass (`backdrops_go_when_glass_goes`).
- A partial change of a texture made before `install` panicked: skipped (`a_partial_update_of_a_texture_made_before_install`).
- Minors fixed too: a registry per viewport, stale Morphs let go, closing glass goes if the theme lost its glass (`closing_glass_goes_when_the_theme_has_none`), no hourly jump of materials, `install` recognises its renderer.

## Deferred minors

- Freed textures are let go in our renderer before the backdrops are drawn: an image dropped this frame is missing under glass for that frame (egui-wgpu logs a warning).
- On an sRGB swapchain (egui-wgpu can use one) glass and materials come out too light: they always write gamma values.
- With safe-area insets (a phone's notch) a backdrop is sampled from a little off: `beneath` divides by the content rect's size, not the screen's.
- `share` again for the same id (after a resize) leaves the old copy in our renderer.
- Backdrops stay a full screen each (about 15 MB on a 1440p screen at 2x, five in the example): sizing each to its panes' bounds would save most of it.

- The kit's own icons rasterised before `install` are not seen under glass until they are made again (fonts are taken whole; other textures only from their next change). Install at creation, as the skill says.
- `photophore-check` renders without glass installed: it checks the tinted-card stand-in, not the glass. Glass-aware contrast in the check (reading the pane's mean) is for later.
- The Grow arrival's layer transform is applied to a pane's numbers when the plugin reads the frame; a pane drawn in a layer scaled by an app's own transform is followed the same way, not tested beyond the kit's arrivals.
- A pane's uniform buffer is made each frame (small); a pool would save allocations.
- No glass in plain egui (glow) apps; they get the stand-in.
