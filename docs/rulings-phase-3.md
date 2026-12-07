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

### Deferred minors

- From no chosen tab to a tab, the leaving page shows the new tab's content (`Tabs` has no value for "none").
- `Pages` takes the whole width it is given, so `Tabs` inside `ui.horizontal` takes the rest of the row.
- During a move the old page is still in AccessKit and can take keyboard focus (clicks go through it); a shortcut read inside the page's closure fires for both pages.
- No test checks that two copies of one page (the same widgets) raise no id warning and both answer.
