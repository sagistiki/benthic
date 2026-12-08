# Benthic Cinematic Promo (Remotion)

144 BPM · 60 fps · 28 bars (`46.67s`, `2800` frames).

## Preview & Render

```bash
# Open interactive Remotion Studio (live timeline scrubbing)
npm run studio

# Fast 720p preview render
npm run render:preview

# Full 1080p 60fps master render
npm run render
```

## Syncing Your Final UK Drill Track

1. Drop your audio file (e.g. `track.wav` or `track.mp3`) into `public/audio/`.
2. Open `src/beats.ts` and update:
   - `AUDIO.file = 'audio/track.wav'`
   - `AUDIO.startOffsetSec` (trim intro silence so Bar 1 Beat 1 lands on frame `0`)
   - `TIMING.bpm` / `TIMING.totalBars` (if your track length or BPM differs)
3. Re-render with `npm run render`.

## Regenerating the 6 Real Benthic Example Screens

All 6 screens in `public/screens/` are rendered directly at 2x Retina (`2400×1520`) from the real Rust `benthic` crate with GPU `wgpu` glass:

```bash
cargo test -p benthic-gallery --test promo_screens -- --ignored --nocapture
```
