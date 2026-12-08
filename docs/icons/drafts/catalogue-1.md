# Icon catalogue, part 1

Worlds 1 (Interface and window), 2 (Arrows and navigation), 3 (Files and documents), 4 (Text and writing) and 20 (Media playback).

Checked against Lucide (full name list, 2181 icons), Phosphor, Material Symbols and SF Symbols. Checked against the 256 by name and, where the name was unclear, by the drawing in `crates/photophore/src/icon/geometry.rs`. What that showed:

- `expand` is four corner brackets pointing out and `collapse` is four pointing in. They already are enter and exit fullscreen, so this file has no `fullscreen` icons.
- `resize` is one diagonal line with a head at each end. `move` is a four-way cross, `swap` is two opposite horizontal arrows, `sort` is two opposite vertical arrows, `refresh` is a single arc with one head, and `copy` is two overlapping squares.
- `grip` is two columns of three dots (vertical), `more` is three dots in a row, `select` is a dashed marquee, and `sidebar` is a frame with a strip on the left.

| World | Target | Proposed |
|---|---|---|
| 1 Interface and window | 60 | 38 |
| 2 Arrows and navigation | 50 | 36 |
| 3 Files and documents | 50 | 35 |
| 4 Text and writing | 40 | 36 |
| 20 Media playback | 20 | 16 |
| **Total** | **220** | **161** |

---

## 1. Interface and window

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| sidebar-right | Shows or hides the inspector or properties panel on the right of an editor's window | inspector, properties, panel, right | A rounded frame with a vertical line near its right edge, which makes a strip on the right | sidebar |
| sidebar-collapse | The button at the top of a navigator sidebar that folds it away | hide sidebar, close panel, fold | A rounded frame with its left strip, and a small chevron pointing left in the open area | sidebar-expand, sidebar |
| sidebar-expand | Brings a folded sidebar back | show sidebar, open panel, unfold | Like sidebar-collapse, with the chevron pointing right | sidebar-collapse |
| sidebars | Hides or shows all side panels at once, like Tab in Photoshop or the clean canvas view in Figma | panels, hide UI, both sides | A rounded frame with a strip on the left and a strip on the right | sidebar, sidebar-right |
| panel-bottom | Shows or hides the bottom dock (timeline, console, mixer) | dock, console, bottom panel, status | A rounded frame with a horizontal line near its bottom, which makes a strip along the bottom | panel-top |
| panel-top | Shows or hides the top toolbar or ribbon strip | toolbar, header, ribbon | A rounded frame with a horizontal line near its top | panel-bottom |
| panel-float | Pops a docked panel out into its own floating window (Blender, DaVinci and VS Code all offer this) | undock, detach, float, pop out | A rounded frame, and a smaller frame raised off its upper-right corner and offset from it | panel-bottom, external |
| columns-2 | Splits the editor side by side, or opens a two-up compare view | split right, side by side, two panes | A rounded frame with one vertical line down the middle | rows-2, columns-3 |
| columns-3 | A three-pane layout, or the column view in a file browser | column view, three panes | A rounded frame with two vertical lines that make three equal columns | columns-2 |
| rows-2 | Splits the editor top and bottom | split down, stacked, two rows | A rounded frame with one horizontal line across the middle | columns-2 |
| dashboard | The home or overview screen made of tiles of different sizes | overview, tiles, widgets, home | Four rounded tiles: tall top-left, short bottom-left, short top-right, tall bottom-right | grid |
| workspace | The workspace switcher (Edit, Colour, Audio) in a video editor's title bar | layout, workspace, arrangement, preset | A rounded frame divided into a header band, a left column and a bottom band around an empty middle | sidebar, panel-bottom |
| grid-dense | The small-thumbnails end of a thumbnail-size slider in an asset browser, or a 3×3 grid view | thumbnails small, dense grid, 3x3 | Nine small rounded squares in a 3×3 block | grid |
| gallery | The filmstrip view in a photo editor: one large image over a row of thumbnails | filmstrip, loupe, carousel, preview | A large rounded rectangle above a row of three small squares | grid, list |
| list-tree | The outliner or scene-hierarchy tab, or a nested layers list | outliner, hierarchy, tree, nested | A short line at the top, with two shorter lines below it, indented and joined by an elbow line | list, layers |
| window | The Window menu, or "Show in a new window" | app window, window menu | A rounded frame with a band across the top that holds three small dots on its left | window-plus |
| window-plus | File → New Window | new window, open window | The window drawing with a plus in its empty area | window, folder-plus |
| window-maximize | The maximise button on a custom title bar (borderless egui window on Windows or Linux) | maximize, zoom window, title bar | A single rounded square with a thicker band along its top edge | window-restore, minus, close |
| window-restore | The restore-down button on the same custom title bar, shown while the window is maximised | restore, unmaximize, title bar | Two offset rounded squares, each with a top band. The front one hides the corner of the back one, and the bands set it apart from `copy` | window-maximize |
| tabs | The tab bar, or "Show all tabs" | tab bar, documents, tabbed | A rounded frame whose top edge rises into one raised tab on the left, with a shorter tab beside it | window |
| more-vertical | The overflow menu at the end of a list row or panel header, where a vertical kebab fits better than `more` | kebab, overflow, options, ellipsis vertical | Three dots in a vertical column | more |
| grip-horizontal | The drag handle on a horizontal sheet, bottom panel or row whose grip runs sideways | drag handle, reorder, horizontal | Two rows of three dots | grip |
| resize-corner | The resize grip in the bottom-right corner of a floating panel or window | resize handle, corner, drag size | Three short diagonal lines in the bottom-right corner, each one shorter than the one before | resize |
| toggle-left | A switch in its off state, used as the icon for a boolean setting in a menu or command list | switch, off, boolean | A rounded pill outline with a round knob at its left end | toggle-right |
| toggle-right | The same switch in its on state | switch, on, enabled | A rounded pill outline with a solid knob at its right end | toggle-left |
| apps | The app or tool launcher, or "All plugins" | launcher, waffle, all apps | Nine dots in a 3×3 grid | grid-dense, grid |
| puzzle | The extensions or plugins manager | plugin, extension, add-on | A jigsaw piece: a rounded square with a knob on its top and right sides | package |
| minimap | Toggles the navigator or minimap overlay in a code editor, node editor or Photoshop's Navigator | navigator, overview, minimap | A rounded frame with a small filled rectangle in its bottom-right corner, and inside that rectangle a smaller outlined rectangle | zoom-fit |
| zoom-fit | View → Fit to Window (Cmd+0) on a canvas, timeline or image | fit screen, zoom to fit, fit all | The four corner brackets of `expand`, with a small rounded rectangle inside them | zoom-in, zoom-out, expand |
| zoom-actual | View → Actual Size, 100 % or 1:1 pixels | 100%, actual pixels, 1:1 | A rounded frame with "1:1" inside | zoom-fit |
| zoom-selection | Zooms to the selection, or frames the selected object (Shift+2 in Figma, Numpad . in Blender) | frame selected, zoom to selection | A magnifier lens with a small dashed square inside it | zoom-in, select |
| drop-zone | The empty import panel that says "Drop files here" | drag and drop, drop files, import area | A dashed rounded rectangle with an arrow coming down into it from above | upload, file-import |
| paste | Edit → Paste, or "Paste in Place" in a vector editor | paste, clipboard | A clipboard with a small sheet in front of its lower-right half | clipboard, copy |
| contrast | Sets light, dark or system appearance in Preferences | theme, appearance, dark mode, auto | A circle with its left half filled | sun, moon |
| present | Present or Play prototype in design tools, slide and storyboard apps | present, presentation, projector, play | A wide rectangle screen on a short centre stand with two splayed legs, and a small play triangle on the screen | play |
| option | The ⌥ glyph in menu shortcuts and the command palette | alt, option key, modifier | The ⌥ shape: a line falls from the top left to the bottom right, a short line runs across the top right | command, shift |
| shift | The ⇧ glyph in menu shortcuts | shift key, modifier | An outlined upward arrow with a wide head and a square stem | command, option |
| backspace | The ⌫ glyph in shortcuts, and the delete key on an on-screen number pad | delete key, erase left | A pentagon pointing left (a tag shape) with a small x inside | command |

**Left out:**
- `fullscreen` and `fullscreen-exit`, because `expand` and `collapse` already draw them.
- `window-minimize`, because `minus` is the same picture. Pair `minus` with window-maximize and window-restore.
- `window-close`, because it is `close`.
- `layout-quad` and `split-2x2`, because `grid` (four squares) is that picture.
- `ellipsis` and `menu`, which exist.
- `checkbox`, `radio`, `dropdown`, `tooltip`, `dialog`, `toast`, `context-menu` and `density`. They are pictures of components, which a component kit draws as the real thing, and few apps show them as icons.
- `picture-in-picture`, kept in world 20.
- `keyboard` and `mouse`, kept for world 13 (Devices).
- A control-key ⌃ glyph, because a small `chevron-up` already is that picture.
- Right and bottom versions of sidebar-collapse. Mirror and rotate the left one, or add them if the merge wants the full set.

This world deserves about 40, not 60: the 256 already hold its core (menu, more, grid, list, sidebar, expand, collapse, resize, settings, search, filter, sliders, external, pin and layers).

---

## 2. Arrows and navigation

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| arrow-up-right | Opens or jumps to a linked item inside the app, or shows that a value went up | diagonal, northeast, go to | A diagonal line from the bottom left to the top right, with an open corner head at the top right | arrow-right, external |
| arrow-up-left | The diagonal family, for corner-anchored moves and "back to parent" corner links | diagonal, northwest | The same line from the bottom right to the top left, with its head at the top left | arrow-up-right |
| arrow-down-right | Shows that a value went down, or places an item into the corner | diagonal, southeast | The line from the top left to the bottom right, with its head at the bottom right | arrow-up-right |
| arrow-down-left | The diagonal family, for corner moves | diagonal, southwest | The line from the top right to the bottom left, with its head at the bottom left | arrow-up-right |
| arrow-left-right | The width field in a transform panel, or horizontal stretch | width, horizontal, both ways | One horizontal line with a head at each end | arrow-up-down, swap |
| arrow-up-down | The height field in a transform panel, or vertical stretch | height, vertical, both ways | One vertical line with a head at each end | arrow-left-right, sort |
| arrow-up-to-line | Scroll to top, or move a layer or track to the top of its stack | to top, first, top | An upward arrow under a horizontal bar | arrow-down-to-line |
| arrow-down-to-line | Scroll to end, or move a layer or track to the bottom of its stack | to bottom, last, end | A downward arrow over a horizontal bar | arrow-up-to-line |
| arrow-left-to-line | Go to the start of a line or row (Home), or snap to the left edge | to start, home, beginning | A leftward arrow that ends at a vertical bar on the left | arrow-right-to-line |
| arrow-right-to-line | The Tab key glyph ⇥ in shortcut hints, or go to the end (End) | tab key, to end | A rightward arrow that ends at a vertical bar on the right | arrow-left-to-line |
| chevrons-left | The « at the start of a pager, or collapse a panel to the left | double chevron, first, rewind | Two chevrons pointing left, side by side | chevrons-right, chevron-left |
| chevrons-right | The » overflow button at the end of a toolbar too narrow for all its tools | overflow, more tools, double chevron | Two chevrons pointing right, side by side | chevrons-left |
| chevrons-up | Collapses a section upward, or "Move to top" in a priority list | double up, raise | Two chevrons pointing up, one above the other | chevrons-down |
| chevrons-down | "Show more" below a cut-off list, or expands a section downward | double down, show more | Two chevrons pointing down, one above the other | chevrons-up |
| chevrons-horizontal | The ‹ › ends of a draggable number field (Blender's value fields), or horizontal scrub | scrub, stepper, horizontal | A chevron pointing left and one pointing right, back to back with a gap | chevrons-vertical |
| chevrons-vertical-in | Collapse all groups in a layers or outliner panel | collapse all, fold, inward | Two chevrons pointing toward each other: one pointing down above, one pointing up below | chevrons-vertical |
| chevron-first | Go to the first page in a long asset list or multipage viewer | first page, start | A chevron pointing left with a vertical bar to its left | chevron-last, chevron-left |
| chevron-last | Go to the last page | last page, end | A chevron pointing right with a vertical bar to its right | chevron-first |
| caret-right | The disclosure triangle of a closed row in an outliner or tree | disclosure, expand row, triangle | A small solid triangle pointing right | caret-down |
| caret-down | The disclosure triangle of an open row, or the dropdown caret on a picker button | disclosure open, dropdown | A small solid triangle pointing down | caret-right, caret-up |
| caret-up | The sort-ascending marker in a table header, or a stepper up | sort indicator, increase | A small solid triangle pointing up | caret-down, sort-up |
| caret-left | The disclosure triangle in right-to-left layouts, or a stepper back | disclosure rtl, decrease | A small solid triangle pointing left | caret-right |
| corner-down-left | The Return ⏎ glyph in shortcut hints, or "insert line break" | return, enter, newline | A line that runs down, then turns left into an arrowhead | corner-down-right |
| corner-down-right | Marks a child row ("nested under") in an outliner, or "move into group" | child, nested, sub-item | A line that runs down, then turns right into an arrowhead | corner-down-left |
| corner-left-up | Go up to the enclosing folder or parent level (Cmd+↑) | parent, up a level, enclosing | A line that runs left, then turns up into an arrowhead | folder-up |
| rotate-cw | Image → Rotate 90° clockwise in a photo editor or viewer | rotate right, 90, clockwise | A rounded square, with a curved arrow over its top-right corner turning clockwise | rotate-ccw, flip-h |
| rotate-ccw | Rotate 90° counter-clockwise | rotate left, 90, counter-clockwise | The same drawing mirrored, with the arrow turning counter-clockwise | rotate-cw |
| rotate | The free-rotate tool or the rotation field in a transform panel | rotate tool, angle, spin | An open arc around a small centre dot, with a head at each end of the arc | rotate-cw, move, resize |
| fit-width | Fit to width in a timeline, or fit page width in a viewer | fit width, stretch horizontal | Two arrows pointing out from the centre to short vertical bars at the left and right | fit-height, zoom-fit |
| fit-height | Fit to height in a waveform, track or page view | fit height, stretch vertical | Two arrows pointing out from the centre to short horizontal bars at the top and bottom | fit-width |
| shrink | Restore a maximised pane back to its slot, or scale down | minimize, reduce, inward | Two short diagonal arrows that point in toward the centre from opposite corners | resize, collapse |
| arrows-merge | Merge layers, merge cells, merge down | merge, join, combine | Two arrows from the top left and top right that meet and continue down as one | arrows-split |
| arrows-split | Split a cell or group into parts | split, fork, divide | One arrow up from the bottom that branches into two at the top left and top right | arrows-merge |
| sort-az | Sort by name A→Z in a layers panel or file browser | alphabetical, ascending, name | A downward arrow on the left, and a small "A" above a small "Z" on the right | sort-za, sort-down |
| sort-za | Sort by name Z→A | reverse alphabetical, descending | A downward arrow, with "Z" above "A" | sort-az, sort-up |
| undo-all | File → Revert to Saved, or reset a panel to its defaults | reset, revert, restore defaults | A long counter-clockwise arc nearly closing into a circle, with its head pointing back to a short vertical stop line at its start | undo, history |

**Left out:**
- `arrow-big-*` (fat outline arrows), because outside the `shift` glyph they are fillers.
- `arrow-*-from-line`, rare outside git push and pull, which belongs to world 10.
- `move-horizontal` and `move-vertical`, because arrow-left-right and arrow-up-down cover axis-constrained moves.
- `arrows-out` and `arrows-in` (four diagonal arrows), the same idea as `expand` and `collapse`.
- `step-into`, `step-over` and `step-out`, kept for world 10 (debugger).
- `rotate-3d` and `orbit`, kept for world 9.
- `navigation` and `locate`, kept for world 17.
- `reply` and `forward` curved arrows, kept for world 11.
- `iteration` and `cycle`, because `refresh`, `sync` and `repeat` cover them.

This world deserves about 35, not 50: the 256 already hold the four straight arrows, the four chevrons, undo, redo, move, swap, sort, refresh, sync, resize, expand and collapse.

---

## 3. Files and documents

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| save | File → Save, and the save button in every editor's toolbar | save, floppy, disk | A floppy disk: a rounded square with its top-right corner cut, a shutter rectangle at the top and a label rectangle at the bottom | save-all, save-as |
| save-all | File → Save All when several documents are open | save all, floppies | Two floppy disks offset, the front one hiding part of the back one | save |
| save-as | File → Save As… or Save a Copy | save as, save copy, new name | The floppy disk with a small pencil across its bottom-right corner | save, rename |
| files | Several files selected, or batch actions on files | multiple, documents, batch | Two pages with folded corners, offset like `copy` | file, copy |
| duplicate | Edit → Duplicate (Cmd+D) on a layer, clip, file or node | duplicate, clone, copy plus | Two overlapping rounded squares like `copy`, with a small plus in the front one | copy |
| rename | Rename a file, layer or track | rename, edit name, label | A wide rounded text field with an I-beam cursor standing inside it near the right | edit, text-cursor |
| file-image | An image asset in a file browser, or Import Image | picture file, png, jpg | A page with a folded corner, holding a small mountain and sun | image, file |
| file-video | A video clip in a media pool or project bin | movie file, clip, mp4 | A page with a folded corner, holding a small play triangle in a frame | video, file |
| file-audio | An audio file in a sample browser or bin | sound file, wav, sample | A page with a folded corner, holding a short waveform of three bars | music, waveform |
| file-code | A script or source file in a project tree | source, script, code file | A page with a folded corner, holding `< >` brackets | code, braces |
| file-archive | A .zip in a browser, or "Export as archive" | zip, compressed, bundle | A page with a folded corner, with a zip line of short alternating dashes running down its middle | archive |
| file-pdf | Export as PDF, or a PDF asset in a list | pdf, export pdf, print file | A page with a folded corner, with "PDF" in small capitals across its lower half | file-text |
| file-font | A font file in a font manager, or the missing-fonts dialog | font file, ttf, otf | A page with a folded corner, holding a capital "A" | font |
| file-3d | A 3D model asset (.glb, .obj) in an asset browser | model file, mesh, glb | A page with a folded corner, holding a small cube | cube |
| file-spreadsheet | A CSV or sheet import, for data-driven designs or subtitle tables | csv, sheet file, table | A page with a folded corner, holding a 2×3 grid | table |
| file-vector | An SVG or vector asset in a list | svg, vector file, eps | A page with a folded corner, holding a small curve with two square anchor points | bezier |
| file-settings | Import or export preferences or a preset file | preset, config, preferences file | A page with a folded corner, holding a small cog | settings |
| file-missing | Offline or missing media in a video editor's bin, or a broken linked asset | offline, missing, not found | A page with a folded corner, holding a question mark | file, help |
| file-minus | Remove from project, without deleting from disk | remove, exclude | A page with a folded corner, holding a minus | file-plus |
| file-search | Find in files, or search the asset library | find file, search files | A page with a folded corner, with a magnifier overlapping its bottom-right corner | search |
| file-lock | A read-only or locked file in a project | read-only, locked, protected | A page with a folded corner, with a small padlock over its bottom-right corner | lock |
| file-import | File → Import… | import, bring in, place | A page with a folded corner, and an arrow coming in from the left that points into the page | file-export |
| file-export | File → Export…, the main output command in creative apps | export, output, save out | A page with a folded corner, and an arrow leaving from its right side | file-import, share |
| file-link | A linked (not embedded) asset: Illustrator linked files, Blender library links | linked, reference, alias | A page with a folded corner, with a small chain link over its bottom-right corner | link |
| file-clock | File → Open Recent, or the autosave versions list | recent, versions, autosave | A page with a folded corner, with a small clock over its bottom-right corner | history |
| file-revert | File → Revert to Saved | revert, discard changes | A page with a folded corner, with a small counter-clockwise arc arrow over its bottom-right corner | undo-all, undo |
| file-template | New from Template | template, starter, preset document | A page with a folded corner, holding a dashed header block and two dashed blocks below | file-plus |
| file-info | The File Info or metadata panel (EXIF, author, copyright) | metadata, properties, exif | A page with a folded corner, holding a small "i" | info |
| folder-up | Go to the parent folder in a file browser | parent folder, up, enclosing | A folder with an upward arrow inside it | corner-left-up, folder |
| folder-move | Move to Folder… | move to, relocate | A folder with a rightward arrow inside it | folder |
| folder-minus | Remove a folder from a library or watched list (Lightroom: Remove Folder) | remove folder, unwatch | A folder with a minus inside it | folder-plus |
| library | The asset or media library panel | library, assets, collection | Three book spines standing, the last one leaning | book, book-open |
| book-open | Opens the user manual or documentation from the Help menu | manual, docs, read, guide | An open book seen from the front: two pages curving down from a middle spine | book |
| hard-drive | Choose a scratch or cache disk, or "Save to disk" | disk, drive, storage, local | A wide rounded rectangle with a line across its lower third and a small dot on the right of the lower part | server, database |
| trash-restore | Put Back or Restore from the app's own bin | restore, undelete, put back | The trash can with an upward arrow inside it | trash |

**Left out:**
- `folder-search`, because file-search covers it.
- `folder-star` and `folder-favorite`, because `bookmark` and `star` cover favourite places.
- `folder-sync` and `folder-cloud`, because `sync` and `cloud` cover them.
- `folder-tree`, because list-tree is in world 1.
- `file-check`, `file-x` and `file-warning`, because a variant on `file` or a toast says this.
- `file-diff`, kept for world 10.
- `file-midi` and `file-subtitle`, kept for worlds 8 and 7 if they want them.
- `file-json` and `file-markdown`, because file-code covers them.
- `file-sequence`, too rare.
- `sd-card` and `usb`, kept for world 13.
- `autosave` and `backup`, because file-clock and history cover them.

This world deserves about 35, not 50. Most file icons beyond these are a page with a letter, and only a rare app needs them.

---

## 4. Text and writing

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| strikethrough | The strikethrough button in a rich-text or character panel | strike, cross out, deleted | A capital "S" with a horizontal line through its middle | underline, bold |
| superscript | The superscript button in a character panel | superscript, exponent, raised | A capital "X" with a small "2" raised at its top right | subscript |
| subscript | The subscript button in a character panel | subscript, lowered, index | A capital "X" with a small "2" sunk at its bottom right | superscript |
| font | The font family picker, or the Fonts panel | typeface, font family | A capital "A" with short serif feet, standing alone | font-size, file-font |
| font-size | The font size field | text size, size, points | A large "T" with a smaller "T" beside it on the same baseline | font |
| text-case | Format → Change Case, or the "Match case" toggle in a find bar | case, match case, Aa | "Aa": a capital A and a small a side by side | all-caps |
| all-caps | The All Caps toggle in a character panel | uppercase, caps, TT | Two capital "T"s side by side, the same height | small-caps, text-case |
| small-caps | The Small Caps toggle in a character panel | small capitals, Tt | A capital "T" and a smaller capital "T" on the same baseline | all-caps |
| line-height | The leading or line-height field | leading, line spacing | Three short text lines on the right, and a vertical two-headed arrow on the left | letter-spacing, paragraph-spacing |
| letter-spacing | The tracking or letter-spacing field | tracking, spacing, character spacing | "AB", with a horizontal two-headed arrow beneath it | line-height, kerning |
| kerning | The kerning field (pair spacing) | kerning, pair, AV | "AV" with two small arrows above it pointing toward each other | letter-spacing |
| paragraph-spacing | Space before and after a paragraph | paragraph space, gap | Two blocks of two lines each, with a small vertical two-headed arrow in the gap between them | line-height |
| baseline-shift | The baseline-shift field in a character panel (Illustrator, Affinity, Photoshop) | baseline, shift, raise text | A capital "A" sitting above a horizontal line, with a small upward arrow beside it | superscript |
| text-wrap | Soft-wrap toggle in a script editor, or wrap text in a cell or frame | wrap, word wrap, soft wrap | Two lines: the top one turns down at the right and curls back left into an arrowhead under itself | pilcrow |
| pilcrow | Show invisibles or paragraph marks | paragraph mark, invisibles, ¶ | The ¶ mark: a filled bowl on the left of two vertical stems | text-wrap |
| list-ordered | The numbered list button | numbered, ordered list, 1 2 3 | Three lines, each with a small digit 1, 2 or 3 before it | list |
| outdent | Decrease indent | outdent, dedent, decrease indent | Like `indent`, with the dot or arrow pointing left and the middle lines shifted left | indent |
| heading-1 | The H1 button in a rich-text toolbar (notes, docs, comments) | h1, title, heading 1 | An "H" with a small "1" at its bottom right | heading |
| heading-2 | The H2 button | h2, subtitle | An "H" with a small "2" | heading-1 |
| heading-3 | The H3 button | h3, subheading | An "H" with a small "3" | heading-1 |
| text-color | The text colour button in a text toolbar | font colour, text colour, fill | A capital "A" over a thick horizontal bar, which takes the chosen colour | highlighter |
| highlighter | Highlight text in notes or review comments | highlight, marker, mark | A slanted chisel-tip marker over a short thick line | text-color, edit |
| replace | Find and Replace | replace, substitute, find | A small outlined square at the top left, a curved arrow, and a small filled square at the bottom right | search |
| whole-word | The "Match whole word" toggle in a find bar | whole word, word match | "ab" over a bracket line that has upturned ends, like a tray under the word | text-case, regex |
| regex | The "Use regular expression" toggle in a find bar | regex, regular expression, pattern | ".*": a small dot at the bottom left and an asterisk at the upper right | whole-word |
| translate | Translate captions or text, or the language of a text layer | translate, language, localize | A Latin "A" at the bottom right and a simple ideogram stroke at the top left, crossed by a slant | globe |
| spell-check | The spell-check toggle | spelling, proofing, abc | "abc" in small letters with a small check mark beneath it | check |
| text-cursor | The text insertion (I-beam) cursor or edit-text mode | i-beam, caret, insert text | An I-beam: a vertical line with short curved serifs at the top and bottom | text, rename |
| text-box | The area-type or text-frame tool, as opposed to point text | text frame, area type, text box | A "T" inside a dashed rounded frame | text |
| text-path | The type-on-a-path tool | text on path, curve text | A small "T" sitting on a gentle S curve that runs across the grid | text, bezier |
| text-rtl | Right-to-left paragraph direction, for a Hebrew or Arabic text panel | rtl, right to left, direction | A pilcrow on the right, with an arrow under it pointing left | text-ltr |
| text-ltr | Left-to-right paragraph direction | ltr, left to right, direction | A pilcrow on the left, with an arrow under it pointing right | text-rtl |
| text-auto-width | Figma-style "Auto width" text resizing | auto width, hug, fit text | A "T" with a two-headed horizontal arrow below it | text-auto-height, arrow-left-right |
| text-auto-height | "Auto height" text resizing | auto height, grow down | A "T" with a two-headed vertical arrow to its right | text-auto-width |
| sticky-note | Adds a note or annotation to a canvas or timeline | note, annotation, memo | A rounded square with its bottom-right corner folded over, and no lines inside (unlike `file-text`) | file-text, chat |
| glyphs | The Glyphs or special-characters panel | special character, symbol, Ω | The Ω symbol | text |

**Left out:**
- `clear-formatting`, because the Slashed variant of `text` (T with a slash) is that picture.
- `list-bulleted`, which is `list`.
- `text-align-*` vertical in a box, because the design world's `align-*` draws it.
- `justify-left`, `justify-center` and `justify-right` (justify-last-line variants), too rare.
- `drop-cap`, `vertical-text`, `signature`, `table-of-contents`, `text-search` (`search` covers it), `font-size-up` and `font-size-down` (font-size covers them), and `divider`.

At 36 this world is close to its target.

---

## 20. Media playback

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| fast-forward | Shuttle forward faster (the L key in an editor's transport) | fast forward, ff, shuttle | Two solid triangles pointing right, touching | rewind, skip-next |
| rewind | Shuttle backward (the J key) | rewind, rw, back | Two solid triangles pointing left, touching | fast-forward, skip-prev |
| frame-next | Step one frame forward | next frame, step forward | A small film frame (a rounded rectangle with perforation dots on its top and bottom edges), with a small triangle to its right | frame-prev, skip-next |
| frame-prev | Step one frame back | previous frame, step back | The same film frame, with a small triangle pointing left on its left | frame-next |
| forward-10 | Jump forward 10 seconds in a player, podcast or review tool | skip 10, seek forward, +10 | A clockwise arc arrow, nearly a circle, with a small "10" inside | back-10, redo |
| back-10 | Jump back 10 seconds | back 10, seek back, −10 | A counter-clockwise arc arrow with a small "10" inside | forward-10 |
| repeat-one | Repeat the current track or clip only | repeat once, loop one | The `repeat` loop drawing with a small "1" in its centre | repeat |
| play-pause | The single play/pause toggle in a shortcut list or a compact transport | toggle play, space | A small solid triangle and two short bars side by side | play, pause |
| replay | Play again from the start after playback ends | replay, again, restart | A counter-clockwise circular arrow with a small solid play triangle in its centre | refresh, play |
| captions | Toggles subtitles or captions in a player | cc, subtitles | A rounded rectangle with "CC" inside | — |
| picture-in-picture | Pops the video into a small floating player | pip, mini player, float video | A rounded frame with a small filled rounded rectangle in its bottom-right corner (no inner outline, unlike `minimap`) | expand |
| cast | Sends playback to a TV or external display | cast, airplay, external display | A rounded screen outline open at the bottom left, where three growing arcs come up from the corner | broadcast, monitor |
| podcast | A podcast episode in an audio app, or a podcast export preset | podcast, show, episode | A round mic head on a short stem, inside two open arcs that radiate out to its sides | mic, broadcast |
| eject | Ejects a disc or unmounts a drive, or ejects a track from a DJ deck | eject, unload, unmount | A solid triangle pointing up over a short thick bar | stop, turntable |
| playback-speed | The playback speed menu (0.5×, 1×, 2×) | speed, rate, 2x | A speedometer: an open arc across the top with a needle from the centre pointing up and right | stopwatch |
| lyrics | Toggles the lyrics panel in a music player or karaoke host | lyrics, words, sing along | A speech bubble with a small music note inside | music, chat |

**Left out:**
- `fullscreen`, which is `expand`.
- `volume-up` and `volume-down`, because `volume` and `volume-low` cover them.
- `airplay`, because cast covers it.
- `audio-track`, `quality` (HD/4K), `theater-mode`, `queue-add` and `chapters`, which are web-player features that are rare in desktop creative apps.
- `loop-ab`, kept for world 8 (loop).
- `live`, because `broadcast` covers it.

This world deserves about 16, because the 256 already hold its core: play, pause, stop, record, skip, repeat, shuffle, volume and playlist.

---

## Borderline (kept here once; the merge removes duplicates)

| icon | kept in | could also sit in |
|---|---|---|
| contrast | 1 Interface (appearance) | 6 Colour/photo (contrast adjustment). Same drawing, so keep one name |
| present | 1 Interface | 5 Design (prototype), 20 Media |
| puzzle | 1 Interface | 8 Audio (plugins), 10 Code (extensions) |
| zoom-fit, zoom-actual, zoom-selection | 1 Interface | 5 Design, 9 3D (frame selected) |
| minimap | 1 Interface | 10 Code |
| list-tree | 1 Interface | 9 3D (outliner), 10 Code |
| drop-zone, paste | 1 Interface | 3 Files |
| option, shift, backspace | 1 Interface | 13 Devices (keyboard) |
| rotate, rotate-cw, rotate-ccw | 2 Arrows | 5 Design (transform), 6 Photo |
| arrows-merge, arrows-split | 2 Arrows | 12 Data (merge cells), 6 Photo (merge layers) |
| sort-az, sort-za, chevron-first, chevron-last, caret-up | 2 Arrows | 12 Data |
| fit-width, fit-height | 2 Arrows | 7 Video (fit timeline) |
| undo-all | 2 Arrows | 3 Files (revert). Close to file-revert, so keep both only if the merge wants a page-free reset |
| hard-drive | 3 Files (storage) | 13 Devices |
| file-3d, file-audio, file-video, file-code, file-spreadsheet, file-font | 3 Files | 9, 8, 7, 10, 12, 4 |
| library | 3 Files | 5 Design (component library), 8 Audio (sample library) |
| duplicate | 3 Files | 5 Design |
| rename | 3 Files | 4 Text |
| text-color, highlighter | 4 Text | 6 Colour |
| text-path, text-box, text-auto-width, text-auto-height | 4 Text | 5 Design |
| sticky-note, translate | 4 Text | 11 Communication |
| regex, whole-word | 4 Text | 10 Code |
| picture-in-picture | 20 Media | 1 Interface |
| cast, eject | 20 Media | 13 Devices |
| playback-speed | 20 Media | 7 Video (clip speed). Same speedometer picture, so keep one name |
| captions | 20 Media | 7 Video (captions track) |
| podcast | 20 Media | 8 Audio, 11 Communication |
