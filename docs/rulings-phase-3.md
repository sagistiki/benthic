# Phase 3: rulings and deferred findings

Decisions made while building, each with what it costs if wrong, and the review's findings left for later. From the build ledgers.

## 3a: moving between pages (7.12)

- Task 1: Ruling (replaced after the review): the old page was drawn in an egui `Area` (Middle order). The review showed an `Area` pins itself to the window's edge, fades in from nothing in a real app, and leaves the page's layout, ids and layer behind. Now the old page is a child Ui on a layer of its own, a sublayer just over the page's (same order), clicks going through it, with the page's own ids and layout.
- Task 1: Ruling (changed after the review): a change in a move's first half keeps the page still in sight as the old one, and its leaving goes on from where it was; going back to the page that was leaving turns the move around from where it is (no page drawn twice); a change after halfway starts afresh — a change late in a move to a third page restarts that page's arrival.
- Task 1: Ruling: the tests look at the old page in the first frames of a move (Shared axis fades it out in about three) — none.
- Task 2: Ruling: `Tabs::show`'s content is `FnMut` (was `FnOnce`): both pages are drawn while they move — callers that move a value into the closure must clone it.
- Task 3: Ruling: the catalogue test now reads `motion` (and `pub use` in one-file modules); `Motion`, `Spring`, `Character`, `spring`, `spring_from`, `springs_kept`, `Going` and `PagesLook` are listed as not pieces — a later motion export must be listed or catalogued.
- Task 3: Ruling: no gallery test of the moving work: it shows `Pages`, which `motion_pages` tests; the gallery check passes on every page — a fault only in the gallery's wiring would go unseen.
- Final: Ruling: two `Pages` with no `id_salt` are told apart by their place in the Ui (egui's next automatic id) — a `Pages` whose place among its neighbours changes from frame to frame loses its move; give it an `id_salt`.

### Fixed after the review

- The old page stopped at the window's edge (an `Area` keeps itself on screen): `the_old_page_leaves_past_the_window_edge`.
- The old page faded in from nothing on a move's first frame in a real app (egui's fade of new areas, off in tests): `the_old_page_is_seen_from_the_first_frame` (7% → whole).
- Going back mid-move drew the returning page twice and restarted: `going_back_mid_move_turns_around`.
- The old page lost the page's layout (a centred page jumped to the left): `the_old_page_keeps_the_parent_layout`.
- The old page lost its widgets' state (a new Ui id): `the_old_page_keeps_its_state`.
- The tab panel no longer held its content (AccessKit): `the_tab_panel_holds_its_content`.
- Two `Pages` without a salt shared one state and never settled: `two_pages_without_a_salt_keep_apart`.

### Deferred minors (all fixed at the start of 3b)

- From no chosen tab to a tab, the leaving page showed the new tab's content: it now draws nothing (`from_no_tab_the_leaving_page_shows_nothing_new`).
- `Pages` took the whole width it was given: it now takes what its content needs (`pages_in_a_row_take_only_their_width`).
- The old page was in AccessKit, could take keyboard focus, and heard shortcuts: it is now inert (`the_old_page_takes_no_keyboard_focus`, `screen_readers_do_not_read_the_old_page`, `a_shortcut_read_in_a_page_fires_once`).
- No test checked two copies of one page: `two_copies_of_one_page_raise_no_id_warning` (each copy has its own ids, no warning, the new one answers).

## 3b: swiping between pages, dragging to reorder (7.12)

- Leftovers: Ruling: the leaving page is a disabled Ui tagged inert; the kit's controls read the tag and keep their look, but plain egui widgets in a leaving page show egui's disabled look while it leaves — a short grey flash on plain egui pages.
- Leftovers: Ruling: the two-copies test cannot be made to fail by giving both pages the same salt (egui's own unique ids already keep them apart); it guards the outcome, not the salt — none.
- Task 1: Ruling: the history is `Pages::with_history(&mut page)`, not the design's `.history(true)`: a swipe must set the app's page, so the container needs it mutable — the name differs from the design document.
- Task 1: Ruling: the way of a move is decided by `.going`, then `.order`, then the history, then forward — an app that gives an order and a history gets the order's way on a "back".
- Task 2: Ruling: a Follow move draws both pages in the page's own layer (the one under first); Shared axis and Slide keep the old page's layer over the page's — none seen.
- Task 2: Ruling: the top page of a swipe gets a sheet of the theme's background so it covers the page under it (the board's pages were cards); `.backing(colour)` for pages on a surface — pages on a surface that do not set it show a background-coloured sheet while swiped.
- Task 2: Ruling (reversed after the review): only a scroll the system names as fingers (`Trackpad`) swipes; `Unknown`, which every wheel is outside macOS, does not — where a system names no fingers there is no swipe.
- Task 2: Ruling: a scroll that starts as something else (up and down, an inner area's, toward no page) stays something else for its whole length — scrolling an inner area to its end and going on does not swipe in the same gesture.
- Task 2: Ruling: a throw is 800 points a second, from a speed smoothed by half each frame (a still frame halves it) — a throw that stops before letting go springs back.
- Task 3: Ruling: `Reorder` draws each row as the board's card with its grip; the app draws only the row's content, laid in a row (from the reading side), centred by its height the frame before — content wanting a column needs its own `ui.vertical`.
- Task 3: Ruling: the held row goes to the place whose top is nearest its own (a row held still where it was stays there) — none.
- Task 3: Ruling: the lift's 3% is a layer scale, which AccessKit's rects do not show; the test measures the painted card — none.
- Task 4: Ruling: the words of a move are said after a drag too, not only after Alt and the arrows — none.
- Task 4: Ruling: the grip takes clicks (so it can take the focus); a click on it does nothing else — none.
- Task 5: Ruling: no gallery test of the new Motion examples beyond the gallery's own render check — a fault only in the gallery's wiring would go unseen.
- Final: Ruling: the pages' own rect is as tall as their content (the taller page while two are drawn): a swipe starts only over it, and the sheet and veil cover only it — a page shorter than its work area shows the veil and sheet stop at its content's end; such a page should fill its area.
- Final: Ruling: pages with a history are marked as a scroll area in egui's Ui stack, so an inner scroll area at its edge lets the scroll through to them (egui's only way) — anything else that reads that mark would think it is in a scroll area (egui 0.38 reads it only there).
- Final: Ruling: a row the kit moves past an equal one keeps its place, lift, height and focus (carried by place); what the app's own content keeps in egui's memory still goes by the row's key, so it changes hands between equal rows — equal rows with their own widget state swap it on a move.

### Fixed after the review of 3b

- The pages' rect was the rest of the parent's space: a swipe started from widgets under the pages, the veil and sheet ran past them, and far down a scroll area no swipe started (`a_swipe_over_what_is_below_the_pages_is_not_one`, `pages_in_a_scroll_area_swipe_and_cover`).
- An inner sideways scroll area resting at its edge took (rubber-banded) every scroll, so no swipe ever started over it (`a_swipe_back_over_an_inner_area_at_its_start`).
- A row dropped past an equal one flew back and the twin slid down; Alt and an arrow could not move a row past its twin (`a_drop_past_an_equal_row_stays_where_it_was_let_go`, `alt_arrows_carry_a_row_past_its_twin`).
- `Reorder` glided and grew under reduced motion (`reduced_motion_reorders_without_gliding`).
- A wheel of unknown source (Windows, Linux) could swipe pages (`a_wheel_of_unknown_source_is_not_a_swipe`).
- Minors fixed too: Escape during a drag was left for a dialog around (`escape_puts_it_back`); a swipe's first frame left its up-and-down to a scroll area around (`a_swipe_takes_up_and_down_from_its_first_frame`); momentum after the app changed page mid-swipe leaked out (`momentum_after_a_page_change_mid_swipe_moves_nothing`); the README.

### Deferred minors (all fixed at the start of 3c)

- An inert page saw the pointer and modifiers: it no longer does (`the_old_page_hears_no_clicks`), and a `Reorder` in it takes nothing (`a_list_in_a_leaving_page_takes_nothing`; it passes without that guard too, as the leaving copy starts with no drag — the guard is a second lock).
- Controls the app disabled in a leaving page looked enabled: told apart by egui's further `disabled_alpha` fade (`what_the_app_disabled_stays_disabled_as_its_page_leaves`). Ruling: an app's own fade of a part of a page to half or less reads as disabled while that page leaves — such a part greys for the move. The kit's `Button` and `IconButton` now tell screen readers they are disabled when their Ui is (they said their own flag only).
- A swipe was decided on its first shaky event: now on the first 4 points of the fingers' way (`a_shaky_first_touch_still_swipes`); a scroll's first 4 points can reach a scroll area around the pages.
- A swipe during a running move was lost: it now waits for the move to end (`a_second_swipe_right_after_the_first`); while it waits its scroll is not taken.
- An equal row put in front of a held one took its key: rows are matched before and after a change by the longest run of hashes in order, the later of equal rows kept (`the_held_row_stays_itself_when_an_equal_one_comes_in`); past 250 000 row pairs they keep their keys as before.
- A second move within two seconds only changed the alert's words: each move has its own alert (`each_move_is_said_anew`); grips are named "Move row 2 of 4" unless the app names them (`the_grip_has_a_name`).
- No scrolling while dragging near the edge: within 28 of a scroll area's edge it scrolls on, up to 700 a second (`dragging_near_the_edge_scrolls`).

## 3c: icons that change state (8.12)

- Task 1: Ruling: matched parts are resampled to 64 points; a closed part is turned and set (both ways round) to the nearest match; a closed part meeting an open one is drawn open, round to its start — a closed shape bending into a line shows its seam at its start.
- Task 1: Ruling: a morph goes at most a quarter past either end (Snappy's overshoot) — none.
- Task 2: Ruling (changed after the review): play↔pause follows the board in the solid style (two halves folding corner to corner into the bars, corners eased at radius 2 every moment); the board drew only the solid look, and in the fine style two halves showed their seam as a line from the first moment, so there the triangle's outline bends into the left bar and the right bar grows from the tip — the fine play/pause is not the board's fold (frames in `morph_pairs.png`).
- Task 2: Ruling: `morph_parts` is public (a moment's parts, for apps that draw icons themselves) and listed as not a piece — one more public name to keep.
- Task 2: Ruling: each moment is its own texture (64 a change, in the icons' cache of 512) — a page with many morphing icons at once can push still icons out of the cache, which then are drawn again.
- Task 3: Ruling: `IconButton::to_variant(..)` added (not in the plan) so a button can switch its icon off (the eye) — one more method.

### Fixed after the review of 3c

- An app reordering a `Reorder` list made most rows jump to their places (only the rows on the longest common run kept their springs) and could let go of a held row: a row left out now keeps its own key when it is still there (`the_app_reversing_the_list_slides_every_row`, `the_app_sorting_under_a_drag_keeps_the_row_in_hand`); the lookups are sets.
- Edge scrolling scrolled whatever scroll area came next, even with the list in none: it now needs a real scroll area around (pages with a history are tagged, as they only call themselves one) (`edge_scrolling_needs_a_scroll_area`).
- Fine play↔pause flashed a line and popped its tip: its own plan in the fine style (`a_morph_starts_and_ends_near_its_icons` back on the fine style).
- Sun↔moon was a splat at half and its rays ended as dots that popped: the rays draw back by half, and any part shrinking away is drawn thinner as it goes, ending as nothing (`the_rays_are_gone_by_halfway`, `nothing_pops_as_a_morph_ends`; `morph_mask` draws a moment as `MorphIcon` does).
- Minors fixed too: hand corners no longer go past their ends (`overshoot_keeps_the_play_halves_apart`); an app whose disabled things do not fade keeps the leaving page's look (`a_leaving_page_keeps_its_look_whatever_the_disabled_fade`); "x-off" icons morph as "x" with its slash, and any icon to itself switched off draws its slash on from the start (`off_icons_morph_as_the_slash`); the general rule pairs ink with ink and holes with holes (`a_line_never_turns_into_a_hole`); a test of any icons through `morph_mask`, the hand pairs and Hebrew at and past both ends (`any_icons_morph`); the README and the plan's 64 points.
- Final: Ruling: the ink rule (at most 1.3 times the larger end) holds for the hand pairs; under the general rule some pairs go past it (about 15, up to 1.57 solid) — a pair the kit does not know may thicken for a moment mid-change.
- Final: Ruling: `morph_parts` and `morph_mask` take the style (`solid`), as the fine and solid plans of a pair may differ — one more argument.
