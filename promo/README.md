# Benthic promo

The teaser for Reddit and X (pointing to the GitHub repository and its site). No voice:
big words on screen carry it; the sound is Sagi's drill (`../assets/promo/`, fitted in
Ableton to 144 BPM) and sound effects synthesized with Tymbal.

- `boards/`: style frames for the directions (A Cold Blue Neon, B The Wall, C Glass Stage,
  D Terminal to UI, E night to day), drawn by the real kit with GPU glass:
  `cargo test -p benthic-gallery --test promo_boards -- --ignored`.

Status (8.12): all five shown; he picked **the combination** (row 71 of `docs/design-decisions.md`):
A opens, B is the fast middle, C and E are the wow shots, D closes before the link. The
boards' numbers change in the film (1013 icons), and their segmented control no longer names
the gradients the kit dropped (row 68).

- `film/`: the 40-second promo, recorded from the kit (`cargo test -p benthic-gallery --test promo_film -- --ignored`):
  `benthic-promo.mp4` (1920×1080, 60 fps, silent; made by the test, not kept in git), `click-144.wav` (a click a beat,
  the bars accented) and `shots.md` (where each shot starts, in seconds and bars). Type: Editorial (row 79).
