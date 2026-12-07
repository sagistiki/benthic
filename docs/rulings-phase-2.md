# Phase 2: rulings and deferred findings

Decisions made while building, each with what it costs if wrong, and the review's findings left for later. From the build ledgers.

## 2a: floating layer, menus, select, dialog (7.12)

- Task 1: Ruling: builds run with CARGO_INCREMENTAL=0 — the disk filled (errno 28) and Sagi allowed deleting target/debug/incremental; without the cache it cannot regrow — builds a little slower.
- Task 1: Ruling: switch knobs and range knobs on the boards use the kit's knob colours (white when on), and the Hebrew sample words are font names, not people's names — no cost.
- Task 1: Ruling: on the frame board, Windows' window buttons are mirrored (close first, at the left) in Hebrew, as Windows mirrors them; the Mac's stay at the left — if he wants Windows' unmirrored, one line.
- Task 2: Ruling: show_floating and clicked_outside are public, not pub(crate) — tests reach them, and apps can float their own things on the kit's layer — a wider public surface to keep stable.
- Task 2: Ruling: an open thing not drawn in the last frame counts as closed (is_open removes it), keyed on egui's frame number; this is how a menu whose button is gone closes — a thing opened but drawn only every other frame would close.
- Task 2: Ruling: each opening has a generation, and the arrival spring's id includes it, so every opening fades in from the start — old springs are swept by motion's own 60-pass rule.
- Task 3: Ruling: show_menu takes (ctx, id, anchor, side, gap, menu, min_width) instead of a chosen_mark flag — the Select marks its chosen row with MenuItem::checked, and needs the field's width and an 8 gap; a context menu uses gap 0 — none.
- Task 3: Ruling: the open root panel takes the keyboard focus with egui's focus lock (arrows, Tab, Escape kept) so arrow keys do not move focus through the page and Enter does not click the button under it; the key that opened the menu is used up — an app that wants Tab to leave an open menu cannot (it stays until Escape or a pick).
- Task 3: Ruling: the panel uses the kit's floating surface (its hairline and shadow at lift 0.9) with the board's fill; the board's own hairline (white 34→8 / black 10→26) is close to the kit's raised one and was not copied separately — a hair's difference at the edge.
- Task 3: Ruling: the pointer makes a row active only when it moves, so a pointer resting over the menu does not undo the keyboard's choice — none.
- Task 3: Ruling: tests run the harness with up to 64 steps: the arrival spring settles in about 14 — none.
- Task 4: Ruling: the select's label is Body 14 (as the text field's text), not the board's 14.5 — one scale with the field beside it — half a point smaller than the board.
- Task 4: Ruling: it_reads_from_the_right checks the chosen label's place (14 from the right) instead of the chevrons' centre — the label is what the record sees; the chevrons are drawn by the same mirrored rule — none.
- Task 4: Ruling: while closed and focused the select shows the kit's focus ring; while open, the Well's 1.5 accent edge — as the text field — none.
- Task 5: Ruling: the dialog is centred by its height from the last frame (the first frame guesses 200 while it is still fading in from nothing); its content is measured inside its own layer — a first frame placed a little off-centre, unseen at zero opacity.
- Task 5: Ruling: the scrim takes clicks but never the focus (Sense::CLICK without FOCUSABLE): with egui's click() it was a Tab stop — none.
- Task 5: Ruling: the focus ring shows on the cancel button when a dialog opens, also for pointer users, since the kit draws the ring for any focus — a ring some may find busy; egui has no keyboard-only focus flag to tell them apart.
- Task 5: Ruling: the dialog's words wrap at spaces with the kit's bidi line setting (egui's own wrapping would put Hebrew letters in the wrong order) — a word longer than a line is cut, not broken.
- Task 6: Ruling: the dialog's buttons are 12 apart, not the board's 10 — the kit's own check flags 10 as off the spacing scale — 2 points wider than the board.
- Task 6: Ruling: overlay::menu_id(&response) is public so a check, a preview or a tour can open a dropdown's menu from code — one more public name.
- Task 6: Ruling: the catalogue's example matcher ignores a trailing comma before ")" as it ignores spaces, since rustfmt adds one when it splits a call — none.
- Task 6: Ruling: the gallery's "Right-click here" hint is in the text colour: muted on the hollow read 4.41:1 by day — none.
- Final: Ruling: "closing by an outside click pulls the focus back" did not reproduce (a_click_elsewhere_keeps_its_focus passed before any change); no code change, the test stays as a guard — a real mouse with press and release on separate frames might still show it.
- Final: Ruling: the dialog's button gap stays 12, not the board's 10 (the reviewer would exempt the check instead) — two rules of Sagi's meet (exact board, spacing scale); he decides — 2 points.
- Final: Ruling: the focus ring on the dialog's cancel shows for pointer users too — left for Sagi's eye — a ring that may look busy.

### Minor findings left

- opening a menu from code (open(ctx, menu_id)) registers it as a non-menu: another menu does not close it, and its old state is not reset.
- a submenu's entry can linger after its menu closes by an outside click or another menu opening; on reopening it pops in without its arrival.
- focus returns to a context menu's area, which is not in the Tab chain.
- ArrowDown on a focused button may move focus to the widget below for one frame before the menu takes it.
- Tab is held inside an open menu (common platforms close the menu and move on).
- Enter in a dialog's text field does not confirm it.
- the gallery's Rename dialog writes the name as typed, so Cancel keeps the edit (a draft copy would teach better).
- no exit animation (the spec says the exit is quicker); the arrival grows from the top middle even when a menu opened above its anchor; a dialog taller than the window does not scroll.
