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

## The final promo (8.12)

Sagi's cinematic film (`remotion/`, the six real screens under a moving camera) and the kit film
(`film/`) met in the middle, with sound and no music. The cut is `remotion/src/final-cut.json` (26 bars at
144 BPM, 43.3 s); the picture and the sound both read it.

1. `cargo test -p benthic-gallery --test promo_film -- --ignored` (the kit's shots), then copy
   `film/parts/*.mp4` to `remotion/public/clips/`.
2. `python3 sound/render.py` (the sound, synthesized: `sound/sound.py`).
3. `python3 final/build.py` gives `final/benthic-promo.mp4`.

**The chosen version (8.12): `final/benthic-promo-drill.mp4`**, with the drill track (`sound/drill.py`:
144 BPM, G minor, Tymbal's trap pack played as UK drill, its form cut to the film's bars, the film's
sounds on top). Build it with `python3 sound/render.py` (the film's sounds, which the track carries),
then `python3 sound/render.py drill` and `python3 final/build.py --audio drill`. The track alone:
`final/benthic-drill-144.mp3`. `final/benthic-promo.mp4` (sounds only, no music) stays as an option.
