import { interpolate, spring, Easing } from 'remotion';

/**
 * ============================================================================
 * BENTHIC PROMO — MASTER TEMPO & AUDIO SYNC CONFIG
 * ============================================================================
 * Drop your final UK Drill track into `public/audio/track.wav` (or .mp3),
 * set `AUDIO.file` below, and adjust `BPM`, `START_OFFSET_SEC`, or `SECTIONS`
 * to lock every single cut, spring hit, and camera move to the exact beat.
 */
export const TIMING = {
  fps: 60,
  bpm: 144,
  beatsPerBar: 4,
  totalBars: 28,
} as const;

export const AUDIO = {
  /** Set to e.g. 'audio/track.wav' once the drill track is placed in `public/audio/`. */
  file: null as string | null,
  /** Positive trims the start of the audio file (seconds) to align Bar 1 Beat 1 to frame 0. */
  startOffsetSec: 0,
  volume: 1.0,
};

/** At 144 BPM & 60 fps: 1 beat = exactly 25 frames, 1 bar = exactly 100 frames. */
export const FRAMES_PER_BEAT = (60 / TIMING.bpm) * TIMING.fps;
export const FRAMES_PER_BAR = FRAMES_PER_BEAT * TIMING.beatsPerBar;
export const DURATION_IN_FRAMES = Math.round(TIMING.totalBars * FRAMES_PER_BAR);

/** Convert 1-indexed musical bar (and optional 0-indexed beat offset) to a frame index. */
export const bar = (barNumber: number, beatOffset = 0): number =>
  Math.round((barNumber - 1) * FRAMES_PER_BAR + beatOffset * FRAMES_PER_BEAT);

/**
 * 5-Act Musical Structure (28 bars = 46.67s @ 144 BPM):
 * - Act 1 (Bars 1–4):   Intro + "The Turn" + Bar 4.3–4.4 silence/breath before Drop A
 * - Act 2 (Bars 5–12):  Drop A — Dark Craft (Aether Modular synth graph + Tide GPU Glass)
 * - Act 3 (Bars 13–16): Drumless Breakdown — Daylight Alabaster (Meridian + Kanso Clay)
 * - Act 4 (Bars 17–24): Drop B — Range & Precision (Monolith Mono + Canopy + 6-Screen Wall)
 * - Act 5 (Bars 25–28): Signature Outro — 3 Glass Bubbles + Benthic. + cargo add benthic
 */
export const ACTS = {
  act1: { from: bar(1), duration: bar(5) - bar(1) },
  act2: { from: bar(5), duration: bar(13) - bar(5) },
  act3: { from: bar(13), duration: bar(17) - bar(13) },
  act4: { from: bar(17), duration: bar(25) - bar(17) },
  act5: { from: bar(25), duration: DURATION_IN_FRAMES - bar(25) },
} as const;

/** Benthic spring presets matching crates/benthic/src/motion.rs */
export const SPRINGS = {
  snappy: { stiffness: 360, damping: 28, mass: 0.9 },
  bouncy: { stiffness: 280, damping: 19, mass: 1.0 },
  cinematic: { stiffness: 130, damping: 24, mass: 1.15 },
  luxurious: { stiffness: 90, damping: 22, mass: 1.3 },
} as const;

export const springAt = (
  frame: number,
  triggerFrame: number,
  preset: keyof typeof SPRINGS = 'snappy'
): number =>
  spring({
    fps: TIMING.fps,
    frame: Math.max(0, frame - triggerFrame),
    config: SPRINGS[preset],
  });

/**
 * Beat-synced decay envelope (1.0 on each beat hit, smoothly decaying to 0).
 * Use `everyBeats = 2` for UK Drill half-time snare/808 pulse, `1` for quarter notes, `4` for downbeats.
 */
export const beatEnvelope = (
  frame: number,
  everyBeats = 2,
  phaseBeats = 0,
  decaySharpness = 4.2
): number => {
  const period = FRAMES_PER_BEAT * everyBeats;
  const shifted = frame - phaseBeats * FRAMES_PER_BEAT;
  if (shifted < 0) return 0;
  const phase = ((shifted % period) + period) % period;
  const norm = phase / period;
  return Math.exp(-norm * decaySharpness);
};

/** Smooth ease-out interpolation clamped to [0, 1]. */
export const easeOut = (frame: number, start: number, end: number): number =>
  interpolate(frame, [start, end], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.out(Easing.cubic),
  });

/** Smooth ease-in-out interpolation clamped to [0, 1]. */
export const easeInOut = (frame: number, start: number, end: number): number =>
  interpolate(frame, [start, end], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.inOut(Easing.cubic),
  });
