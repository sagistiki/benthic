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
- Task 4: Ruling: the select's label is Body 14 (as the text field's text), not the board's 14.5 — **confirmed by Sagi 7.12 ("14 בסדר")**.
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
- Final: Ruling: the dialog's button gap stays 12, not the board's 10 — **confirmed by Sagi 7.12 ("12 כמו הסולם")**.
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

## 2b: sidebar, toolbar, tabs, breadcrumbs, tree, the whole window (7.12)

- Task 1: Ruling: deleted old copies of test programs in target/debug/deps with Sagi's yes (9.6 GB; CARGO_INCREMENTAL=0 had changed every hash) — none.
- Task 1: Ruling: the sidebar has no search field in 2b; SearchField comes in 2c and the window page adds it then — the window page lacks search until 2c.
- Task 1: Ruling: folded, the app's mark is the button that opens it again (the board's rail shows no other control); the fold and open buttons are named "Fold the sidebar" / "Open the sidebar" unless the app gives its own words (fold_labels) — two English strings in the kit.
- Task 1: Ruling: Up and Down move between rows by the sidebar's own handling (egui's own arrow movement is cancelled for that frame) — none.
- Task 2: Ruling: tool buttons are 32 × 32 hit areas that touch, drawn 30 wide (the board's 30 on a 32 step); a touching gap is on the check's scale (0), the board's 2-point gap would not be — none to the eye.
- Task 2: Ruling: the toolbar's pieces are inset 8 at both ends (the board had 9 at the end, 14–16 before the breadcrumbs); the app adds Spacer::fixed(S8) where it wants more — a point off the board at the end.
- Task 2: Ruling: a tool in use is told to screen readers as a pressed button (egui maps `selected` to AccessKit's toggled) — none.
- Task 2: Ruling: the main button in the page bar is Medium (38), not the board's 34 — the kit has no 34 size — 4 points taller.
- Task 3: Ruling: the arrows between tabs are Segmented's own (already mirrored in Hebrew); Tabs only switches the segments' role to Tab and names the panel — none.
- Task 4: Ruling: steps are 24 apart with the chevron in the middle (the board's 8 + 18 = 26 is off the scale the check measures between links) — 2 points tighter than the board.
- Task 4: Ruling: Breadcrumbs has show(ui) -> Option<usize> and is a Piece (with .picked(&mut slot) for a layout), not a Widget: a click index does not fit a Response — none.
- Task 4: Ruling: the fold step is named "…" for screen readers (the kit has no words of its own); a hit area at least 24 wide for short steps — a screen reader says "ellipsis".
- Task 5: Ruling: tree rows tell screen readers their choice (selected) but not whether they are open: egui 0.38's WidgetInfo has no expanded field — a screen reader does not hear "expanded"/"collapsed".
- Task 5: Ruling: the chevron is part of the row's hit area (a click within 10 of its centre opens or closes; elsewhere it chooses), not a node of its own — none.
- Task 6: Ruling: sidebar rows take the whole 38-point step to the pointer (they touch; drawn 36 high), and a section's space after its rows is 10, not 12, so rows are 32 apart across a section title: the check found the board's 2-point and 36-point gaps off the scale — 2 points tighter between sections.
- Task 6: Ruling: the check measured spacing between any two lined-up controls, also with a third between them; it now measures neighbours only (only_neighbours_are_measured_for_spacing RED→GREEN) — a real off-scale gap hidden behind a control in between is no longer reported (it was never a gap).
- Task 6: Ruling: the Window page shows the settings column only in windows at least 1000 wide (the work would be too narrow for the bars beside it); the check runs it at 800 and 1200 — narrow windows show no settings.
- Task 6: Ruling: Plain toolbars inset their pieces 24 (the board's 26), 52 high for the page bar, 46 for tools, as the toolbar board's option 1 — 2 points.
- Task 6: Ruling: tools take their tint from the ground of the toolbar they stand in (page by default, card when floating) through a value the toolbar sets while it draws them — a ToolButton outside a toolbar tints against the card colour.
- Final: Ruling: the tab list has no AccessKit parent of its own (Role::TabList): Segmented has no node for the whole group to hang it on — a screen reader does not announce "tab list, 3 tabs".
- Final: Ruling: the reviewer was right that egui can set expanded (my Task 5 ruling was wrong); fixed as above.
- Final: Ruling: the fold menu step stays named "…" for now — the reviewer would prefer English words with an override; left for Sagi's word on kit strings.

### Minor findings left

- a toolbar inside a toolbar removes the outer one's ground; a panic between insert and remove leaves it; a ToolButton outside a toolbar tints against the card colour (no .ground()).
- the judge's neighbour test runs for every pair (O(n³)); check it after the gap and scale tests.
- the tree clones every node id into a set each frame and lays out rows out of sight.
- dropping a removed tree choice does not raise changed().
- ids that move: sidebar rows by entry index, Toolbar::show by auto id, duplicate TreeNode ids clash silently.
- Tabs' 16-point gap comes out about 19 with egui's item spacing, and in a horizontal parent the panel stands beside the tabs.
- sidebar and tree icons are painted unmirrored in Hebrew (directional icons do not flip).
- the default Toolbar height (48) matches neither ruled bar (52 page, 46 tools); the long-label sidebar test has no Hebrew case.

## 2c: search field, number field and stepper, command palette, date and time (7.12)

- Task 4: Ruling: the month panel holds the keyboard while open (as menus do); its days are buttons named by their full date — none.
- Task 5: Ruling: AM/PM stands 12 after the minute (the board had 20), the hour and minute Wells 12 apart — 8 points closer than the board.
- Task 5: Ruling: hour and minute are SpinButtons named "Hour"/"Minute" unless the app names them — two English words.
- Task 6: Ruling: a button wholly inside a field (TextInput, MultilineTextInput, SpinButton, ComboBox) is not an overlap for the check — a real overlap inside a field would go unseen.
- Task 6: Ruling: SpinButton joins the check's controls — none.
- Task 6: Ruling: palette section titles 32 high (was 28), the shortcut chip's key ink mix(muted, text, 0.3) — the palette sits 4 lower than the board.
- Task 6: Ruling: `muted` on the Well is deepened by day only (0.15 toward text) for the number field's letter and the field hint (4.41:1 → 4.5) — a shade darker than the boards by day.
- Task 6: Ruling: Sagi moved the stepper to Stack (row 58); Ends kept as StepperLook::Ends; Stack 48 high (board 44) so each half is 36 × 24 — 4 points taller than his mock.
- Task 6: Ruling: sidebar search 24 above its rows (was 18), each row's 38 hit area from the row's own top — the search sits 6 lower.
- Final: six faults fixed with tests: a click puts the focus in a number or time field; the Enter that opens the palette from a button picks nothing; typed hours keep AM/PM; a fresh palette closes what floats under it (not a dialog); screen readers hear the palette's query and active row; a half step moves by halves.
- Final: Ruling: the palette leaves a dialog under it open — closing a question being answered would lose it — none seen.
- Final: Ruling: a focused NumberField gives up the focus on Enter without consuming it — an app's own Enter handler may also fire.

### Minor findings left

- a reversed or NaN range, or a Date built with month 0, panics.
- a half-typed number can commit later if its field disappears mid-edit.
- the palette lays the query out by the window's direction, not the text's.
- TimeField: Escape commits a half-typed digit, no Backspace, Enter waits for leaving; its value reads 0–23 while it shows 1–12.
- choosing a range cannot be cancelled once the first day is clicked.
- the DatePicker's field does not report expanded; NumberField has no min/max/step for screen readers.
- a stepper end that turns disabled while focused drops the focus; clicking the clear mark cannot be undone; long number text is not clipped.

## 2d: the picked pieces (7.12)

- Task 1: Ruling: the popover has .label() and is a Group of that name for screen readers — without a label it has no node of its own.
- Task 2: Ruling: the sheet's first focus goes to its close button (the safe answer, as the Dialog's Cancel) — a keyboard user tabs once more to reach the content.
- Task 2: Ruling: added Sheet::confirm, a Medium button at the bottom end, as the board's Apply — none.
- Task 3: Ruling: a menu's forward arrow is taken only by a row with a submenu, so the menu bar moves on with it — none for menus.
- Task 4: Ruling: the combobox is the 2a menu with a Head (its search) over the rows; the select's field became a shared paint_field — none.
- Task 5: Ruling: the range's plate is checked by pictures (it has no node); it also shows over the handle with the keyboard; no ring while the pointer holds a handle — none.
- Task 6: Ruling: the tag field's chips are the kit's own Chip (text 12, close ~20 from the end; the board 13 and 15); chips and lines 8 apart (the board 6) — a few points off the board.
- Task 7: Ruling: Dropped.files are egui 0.38's DroppedFileHandle; the accent words use the button's accent ink (a touch deeper by day); a file over the window lights every zone — two zones both light up.
- Task 8: Ruling: Shift with a letter is typing, not a shortcut; on a Mac ⌘ reads first (as the board); the modifier words are English key names — an app cannot rename them yet.
- Task 9: Ruling: the shortcut field is a TextInput for screen readers (a Button held the Clear button inside it); the check measures what is around text only inside its clip — text clipped on every side is not judged for contrast.
- Row 58: Sagi moved the stepper to Stack (Ends kept); Stack is 48 high so each half is 36 × 24.
- Final: six faults fixed with tests: lists inside a popover, the menu bar's arrows against a resting pointer, range handles drawn crossed, a click on a range handle moving it, a pointerless drop with two zones, paste in the tag field and combobox search.
- Final: Ruling: a press on any other floating layer does not close a popover — another popover over it would not close it either.

### Minor findings left

- tag repeats are case-sensitive; removing the last chip by keyboard (or Clear in the shortcut field) leaves the focus on nothing; long typing in the tag field or combobox search is not clipped.
- popover content taller than the window is not scrolled; its point may then sit on the wrong edge.
- the shortcut field holds keys only against code drawn after it.
- the sheet's doc names open, not open_from.
- the range's plate can stand over things outside its scroll area; the range sets no step for screen readers; the combobox search is silent to screen readers.

## 2e: the window frame, Unified (7.12)

- Task 1: Ruling: the drag area takes no keyboard focus; corners are sensed after the edges, so a corner resizes both ways — none.
- Task 2: Ruling: a toolbar under the Mac's lights starts its row so its own inset ends at 78; a title-bar sidebar not under the lights drags by its top 16 — a narrow handle on Windows.
- Task 3: Ruling: at the window's top the page bar runs over the settings column to the far edge and the settings start under it; inside the gallery the Window page is as before — the example's screen differs by that bar.
- Task 3: Ruling: the catalogue reads a one-file module's own pub items; window's helpers are not pieces — none.
- Final: five faults fixed with tests: resize bands no longer take clicks from what stands at the window's edge; only a bar at the window's top moves it; an app margin up to 16 keeps the window's buttons; the toolbar's buttons take the app's names; the Mac's room follows egui's zoom.
- Final: Ruling: the bands stand aside a frame after the pointer reaches a widget at the edge (egui decides a press from the last frame) — a pointer that jumps and presses in one frame resizes; no real mouse does.
- After Sagi ran the example ("fix it first"; then "not on the same start line as the menu on the left"): `window::place_lights` moves the Mac's own buttons to the page bar's middle line and to the sidebar's start line (12 from the left), the system's spacing kept, the strip that holds them the bar's height, set each frame (AppKit lays them out again on a resize). Checked on a real window, captured alone by its window number. Ruling: the kit now depends on objc2 0.6 and objc2-app-kit 0.3 on macOS only (already in the build through winit) — the plan said no new dependency; without them the lights cannot be moved.
- Ruling: switches have their own spring, `Character::switch` (Snappy 1000/0.78, Bouncy 800/0.58, Crisp 2400/1.0): Sagi found them slow on `touch`; they settle in about 0.16 s, 0.25 s, 0.11 s — a press keeps `touch`.

### Minor findings left

- full screen still has resize bands, and the Mac's room stays though its lights are hidden.
- a press on a title-bar tool that moves 6 points drags the window.
- title_bars_pass covers left to right only.
- the restore icon's front square is filled with the page colour (a box on a Floating bar).
- unified decides the platform at build time, the title bar at run time (two sets of buttons on a decorated Windows window with title_bar(true); wrong room on the web).
- a modal dialog or sheet covers the title bar while it is open.
- the folded rail (62) is narrower than the lights' 78; the caption buttons are three Tab stops.

## 2f and the phase's close (7.12)

- Task 1: Ruling: a dialog holds the focus when the focused node's rect is within its rect (egui does not parent a dialog's contents to it in AccessKit) — a control drawn over a dialog from elsewhere would pass.
- Task 3: the full suite ran after a `cargo clean` Sagi ran himself (the version bump relinked every test binary and filled the disk).
- Final (the phase's closing review, across 2a–2e): four faults fixed with tests: a dialog or sheet now gives the focus back to its opener (one shared give-back in `overlay`, asking each frame until egui lets it hold, dropped when something else opens or the person moves the focus); the palette's give-back holds when it is drawn first, opened over a menu, or followed by a dialog; a popover or date month under a dialog closes quietly instead of taking its Escape; a popover inside a sheet closes on a press elsewhere in the sheet.

### Minor findings left

- the check passes the focus in any dialog, not only the top one, and may name the lower one.
- no resizing from the window's edges while something modal is open.

