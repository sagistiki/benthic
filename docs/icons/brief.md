# Brief: the catalogue of new icons (to grow from 256 to about 1000)

Photophore is an open Rust design-and-motion kit for egui, made for desktop creative software: design and graphics tools, photo and video editors, audio and music tools, 3D, developer tools, and the stage-lighting app that started it.

Its 256 icons are listed in `docs/icons/existing-256.tsv` (group, name). They are hand-drawn on a 24-unit grid: a fine line with round ends and eased corners, and a solid version of each.

Every icon also gets four **variants** for free: Slashed (`x-off`), Badged (a dot), Circle and Square. So:
- Never propose a separate `-off`, `-dot`, `-circle` or `-square` icon unless its drawing really differs, beyond a line, a dot or a frame added to the plain icon.
- Never propose a name already in the 256.

## The 20 worlds, with target counts (about 775 new)

| # | World | Target |
|---|---|---|
| 1 | Interface and window (panels, sidebars, split views, fullscreen, tabs, toggles, more-vertical, picture-in-picture, window chrome) | 60 |
| 2 | Arrows and navigation (all arrow and chevron forms, rotate, move, corners, expand and shrink) | 50 |
| 3 | Files and documents (file types, folders, save, duplicate, storage) | 50 |
| 4 | Text and writing (formatting, lists, fonts, spacing, find and replace, translate) | 40 |
| 5 | Design and vector (pen, nodes, boolean ops, align and distribute in both axes, frames, components, masks, constraints, corner radius, shape tools, guides, snapping, transform) | 80 |
| 6 | Colour, paint and photo (brushes, fill, gradients, blend, opacity, photo adjustments, retouch, compare) | 50 |
| 7 | Video and motion editing (razor, trim, ripple, markers, in/out, transitions, speed, easing curves, tracks, render, captions) | 50 |
| 8 | Audio and music production (mute, solo, record-arm, loop, MIDI, piano roll, plugins, tempo, buses, automation) | 40 |
| 9 | 3D (primitives, mesh elements, modifiers, 3D lights and cameras, view gizmos, materials) | 35 |
| 10 | Code, development and git (commit, merge, PR, diff, package, API, deploy, debug, variables) | 45 |
| 11 | Communication and people (phone, reply, forward, reactions, mentions, user states, teams) | 40 |
| 12 | Data and charts (chart types, sheet operations, filters on data) | 30 |
| 13 | Devices and connectivity (computers, mobile, peripherals, storage, signal, bluetooth, cast) | 40 |
| 14 | Security and privacy (shields, fingerprint, face scan, permissions, verified) | 20 |
| 15 | Time and calendar | 20 |
| 16 | Commerce (receipt, coins, shipping, store, discount) | 25 |
| 17 | Maps, travel and transport | 30 |
| 18 | Weather and nature | 25 |
| 19 | Status, feedback and badges (loading, pending, blocked, new, beta, ratings) | 25 |
| 20 | Media playback (rewind, forward, captions, cast, fullscreen, picture-in-picture, podcast) | 20 |

## The rules

- **Each icon earns its place.** It needs a one-line reason: the concrete moment an app built with the kit shows it ("the boolean Subtract button in a vector editor's toolbar"). Leave out anything you cannot give such a reason for, and leave out anything only a rare app would need. No fillers to reach a number: aim within about 10% of the target, and say if a world deserves fewer.
- **Check coverage against the big, well-made sets** (WebSearch or WebFetch where useful):
  - Lucide: lucide.dev/icons, and its categories.
  - Phosphor: phosphoricons.com.
  - Material Symbols: fonts.google.com/icons.
  - Apple SF Symbols: its categories.
  - Use these to find what a world commonly needs. Copy no drawings: we only need names and ideas.
- **Name in kebab-case**, in the existing style (`arrow-up-right`, `align-center-v`, `file-image`). Keep the name short and clear. A family shares a prefix: `file-*`, `align-*`, `arrow-*`, `layer-*`.
- **Pairs and families:** give a family a consistent set, for example all four `align-*` and both `distribute-*`. Mark which icon a new one pairs with, especially existing ones such as `align-top` and `sort-up`.
- **Stay in your worlds.** When an icon could sit in another world too, keep it only in the world where it is used most, and list it once under "Borderline" at the end of your file. The person merging the four files removes duplicates.
- **Drawing note:** one line on what the drawing shows on a 24 grid, in plain words (for example "a square, its right half filled" for `opacity-half`). That way two icons in the catalogue are never the same picture.

## Output

A markdown file with one section per world. Each section is a table:

| name | reason (when an app shows it) | search words | drawing | pairs with |

After the tables, add a short note per world: what you left out, and why.

Write only to your own file in `docs/icons/`. Do not edit anything else, and do not build or run cargo.
