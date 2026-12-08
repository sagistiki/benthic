# Phase 5: rulings and deferred findings

Materials and glass (`photophore::glass`), picked by Sagi with the option boards (rows 64–70 of `docs/design-decisions.md`) and built in a session of its own (branch `materials-5`), merged 8.12. Design `docs/superpowers/specs/2026-12-08-phase-5-materials-design.md`, plan `docs/superpowers/plans/2026-12-08-phase-5-materials.md`. Try it: `cargo run -p photophore-gallery --example glass` (`PHOTOPHORE_RTL=1`, `PHOTOPHORE_DAY=1`).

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
