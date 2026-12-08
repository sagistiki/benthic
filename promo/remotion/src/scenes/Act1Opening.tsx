import React from 'react';
import { AbsoluteFill, Easing, interpolate, useCurrentFrame } from 'remotion';
import { ACTS, bar, easeInOut, springAt } from '../beats';
import { Atmosphere } from '../components/Atmosphere';
import { FONT_FAMILY, PALETTE } from '../tokens';

/**
 * ACT I — "The Turn" (Bars 1–4, frames 0–400 @ 144 BPM / 60 fps)
 * - Bars 1–2:   Sharp 90° blueprint frame draws in, then bends smoothly into a glowing Benthic Squircle.
 * - Bars 3–4.2: Clean kinetic Manrope 800 statement: "Soft shapes." / "Quiet power."
 * - Bars 4.3–4.4 (frames 345–400): The Breath / Silence before Drop A explodes at Bar 5.
 */
export const Act1Opening: React.FC = () => {
  const frame = useCurrentFrame();
  const total = ACTS.act1.duration; // 400 frames

  // 1. Blueprint line draw (0 -> 85)
  const drawProgress = interpolate(frame, [6, 82], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.out(Easing.cubic),
  });

  // 2. "The Turn": 90° sharp corner (0) -> Benthic continuous squircle (1) across Bar 2 (frames 95..185)
  const morph = easeInOut(frame, 95, 185);
  const cornerRadius = interpolate(morph, [0, 1], [2, 92]);

  // 3. Squircle moves gently left/scale-down or fades back as typography takes center stage (Bar 3)
  const textPhase = springAt(frame, bar(3) - bar(1), 'cinematic'); // frame 200
  const line2Spring = springAt(frame, bar(3, 2) - bar(1), 'snappy'); // frame 250
  const subSpring = springAt(frame, bar(4) - bar(1) - 12, 'luxurious');

  // 4. Bar 4.3–4.4 Silence / Breath tension contraction (frames 345..400)
  const breath = easeInOut(frame, 345, 392);
  const flashOut = interpolate(frame, [388, total], [1, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  const shapeScale =
    interpolate(textPhase, [0, 1], [1.0, 1.38]) * interpolate(breath, [0, 1], [1, 0.72]);
  const shapeOpacity =
    interpolate(frame, [0, 16], [0, 1], { extrapolateRight: 'clamp' }) *
    interpolate(textPhase, [0, 1], [1, 0.24]) *
    flashOut;

  // Perimeter of 340x340 rect ~ 1360
  const perimeter = 1360;
  const dashOffset = perimeter * (1 - drawProgress);

  // Subtle corner annotation markers that vanish once the shape softens
  const markerOpacity =
    interpolate(frame, [28, 56], [0, 0.65], {
      extrapolateLeft: 'clamp',
      extrapolateRight: 'clamp',
    }) *
    interpolate(morph, [0, 0.5], [1, 0], { extrapolateRight: 'clamp' });

  return (
    <AbsoluteFill>
      <Atmosphere
        mode="night"
        accent={PALETTE.blue}
        secondary={PALETTE.purple}
        pulseStrength={0.12}
        showGrid
      />

      {/* Central Geometric Morph: Sharp Blueprint -> Continuous Squircle */}
      <AbsoluteFill
        style={{
          justifyContent: 'center',
          alignItems: 'center',
          opacity: shapeOpacity,
          transform: `scale(${shapeScale})`,
        }}
      >
        <div
          style={{
            position: 'relative',
            width: 420,
            height: 420,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
          }}
        >
          {/* Ambient glow waking up as the squircle rounds */}
          <div
            style={{
              position: 'absolute',
              width: 340,
              height: 340,
              borderRadius: cornerRadius,
              background: `radial-gradient(circle at 35% 30%, ${PALETTE.sky}33, ${PALETTE.blue}18 60%, transparent 80%)`,
              boxShadow: `0 0 ${40 + morph * 90}px ${PALETTE.sky}${morph > 0.2 ? '44' : '11'}`,
              opacity: morph * 0.9,
              filter: 'blur(4px)',
            }}
          />

          <svg width={420} height={420} viewBox="0 0 420 420" style={{ overflow: 'visible' }}>
            <defs>
              <linearGradient id="squircle-stroke" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stopColor={PALETTE.sky} />
                <stop offset="50%" stopColor={PALETTE.blue} />
                <stop offset="100%" stopColor={PALETTE.lilac} />
              </linearGradient>
            </defs>

            {/* Technical crosshairs that fade out as the shape softens */}
            <g opacity={markerOpacity} stroke={PALETTE.nightMuted} strokeWidth={1}>
              <line x1={20} y1={40} x2={52} y2={40} />
              <line x1={40} y1={20} x2={40} y2={52} />
              <line x1={368} y1={380} x2={400} y2={380} />
              <line x1={380} y1={368} x2={380} y2={400} />
            </g>

            {/* Main morphing shape */}
            <rect
              x={40}
              y={40}
              width={340}
              height={340}
              rx={cornerRadius}
              ry={cornerRadius}
              fill={`rgba(169, 222, 249, ${morph * 0.06})`}
              stroke="url(#squircle-stroke)"
              strokeWidth={2.2 + morph * 1.2}
              strokeDasharray={perimeter}
              strokeDashoffset={dashOffset}
            />
          </svg>

          {/* Subtle corner radius readout during morph */}
          <div
            style={{
              position: 'absolute',
              bottom: -26,
              fontFamily: FONT_FAMILY,
              fontSize: 15,
              fontWeight: 500,
              letterSpacing: '0.18em',
              textTransform: 'uppercase',
              color: PALETTE.nightMuted,
              opacity:
                interpolate(frame, [70, 95], [0, 0.85], {
                  extrapolateLeft: 'clamp',
                  extrapolateRight: 'clamp',
                }) * interpolate(textPhase, [0, 0.45], [1, 0], { extrapolateRight: 'clamp' }),
            }}
          >
            {morph < 0.5 ? 'RIGID · 90°' : 'CONTINUOUS SQUIRCLE'}
          </div>
        </div>
      </AbsoluteFill>

      {/* Editorial Kinetic Statement (Bars 3–4.2) */}
      <AbsoluteFill
        style={{
          justifyContent: 'center',
          alignItems: 'center',
          fontFamily: FONT_FAMILY,
          opacity: flashOut,
          transform: `scale(${interpolate(breath, [0, 1], [1, 0.94])})`,
        }}
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            gap: 14,
          }}
        >
          {/* Line 1: Soft shapes. */}
          <div
            style={{
              fontSize: 108,
              fontWeight: 800,
              letterSpacing: '-0.045em',
              lineHeight: 0.98,
              color: PALETTE.nightInk,
              opacity: textPhase * (1 - breath * 0.85),
              transform: `translateY(${(1 - textPhase) * 42}px)`,
            }}
          >
            Soft shapes
            <span style={{ color: PALETTE.sky }}>.</span>
          </div>

          {/* Line 2: Quiet power. */}
          <div
            style={{
              fontSize: 108,
              fontWeight: 800,
              letterSpacing: '-0.045em',
              lineHeight: 0.98,
              color: PALETTE.nightInk,
              opacity: line2Spring * (1 - breath * 0.85),
              transform: `translateY(${(1 - line2Spring) * 42}px)`,
            }}
          >
            Quiet power
            <span style={{ color: PALETTE.lilac }}>.</span>
          </div>

          {/* Airy Manrope 300 Sub-line */}
          <div
            style={{
              marginTop: 18,
              fontSize: 26,
              fontWeight: 300,
              letterSpacing: '0.04em',
              color: PALETTE.nightMuted,
              opacity: subSpring * (1 - breath),
              transform: `translateY(${(1 - subSpring) * 18}px)`,
            }}
          >
            A native Rust UI design system
          </div>
        </div>
      </AbsoluteFill>

      {/* Pre-Drop Focal Spark (Bar 4.4 — builds tension right into Beat 1 of Bar 5) */}
      {frame >= 352 && (
        <AbsoluteFill
          style={{
            justifyContent: 'center',
            alignItems: 'center',
            pointerEvents: 'none',
          }}
        >
          <div
            style={{
              width: interpolate(frame, [352, 396], [8, 22], {
                extrapolateLeft: 'clamp',
                extrapolateRight: 'clamp',
              }),
              height: interpolate(frame, [352, 396], [8, 22], {
                extrapolateLeft: 'clamp',
                extrapolateRight: 'clamp',
              }),
              borderRadius: '50%',
              backgroundColor: PALETTE.sky,
              boxShadow: `0 0 ${interpolate(frame, [352, 398], [20, 110], {
                extrapolateLeft: 'clamp',
                extrapolateRight: 'clamp',
              })}px ${PALETTE.sky}`,
              opacity: interpolate(frame, [352, 370, 396, 400], [0, 1, 1, 0], {
                extrapolateLeft: 'clamp',
                extrapolateRight: 'clamp',
              }),
            }}
          />
        </AbsoluteFill>
      )}
    </AbsoluteFill>
  );
};
