import React from 'react';
import { AbsoluteFill, interpolate, useCurrentFrame } from 'remotion';
import { ACTS, beatEnvelope, springAt } from '../beats';
import { Atmosphere } from '../components/Atmosphere';
import { FONT_FAMILY, MONO_FAMILY, PALETTE } from '../tokens';

/**
 * Benthic Signature Brand Mark: Three translucent rising Glass Bubbles
 * (from docs/design-decisions.md #74).
 */
const GlassBubbles: React.FC<{ progress: number; frame: number }> = ({ progress, frame }) => {
  const float1 = Math.sin(frame * 0.045) * 6;
  const float2 = Math.sin(frame * 0.045 + 1.4) * 5;
  const float3 = Math.sin(frame * 0.045 + 2.8) * 4;

  const bubbles = [
    { cx: 52, cy: 76 + float1, r: 32, delay: 0, tint: PALETTE.sky },
    { cx: 102, cy: 42 + float2, r: 22, delay: 0.14, tint: PALETTE.lilac },
    { cx: 92, cy: 96 + float3, r: 14, delay: 0.24, tint: PALETTE.mint },
  ];

  return (
    <svg width={144} height={128} viewBox="0 0 144 128" style={{ overflow: 'visible' }}>
      <defs>
        {bubbles.map((b, i) => (
          <radialGradient key={i} id={`bubble-grad-${i}`} cx="34%" cy="28%" r="70%">
            <stop offset="0%" stopColor="#ffffff" stopOpacity="0.92" />
            <stop offset="28%" stopColor={b.tint} stopOpacity="0.45" />
            <stop offset="76%" stopColor={PALETTE.blue} stopOpacity="0.16" />
            <stop offset="100%" stopColor={b.tint} stopOpacity="0.58" />
          </radialGradient>
        ))}
      </defs>
      {bubbles.map((b, i) => {
        const local = Math.max(0, Math.min(1, (progress - b.delay) / (1 - b.delay)));
        const yOff = (1 - local) * 34;
        return (
          <g
            key={i}
            opacity={local}
            transform={`translate(0, ${yOff})`}
            style={{ filter: `drop-shadow(0 12px 24px ${b.tint}44)` }}
          >
            <circle
              cx={b.cx}
              cy={b.cy}
              r={b.r * (0.72 + local * 0.28)}
              fill={`url(#bubble-grad-${i})`}
              stroke="rgba(255,255,255,0.45)"
              strokeWidth={1.2}
            />
            {/* Specular highlight crescent */}
            <ellipse
              cx={b.cx - b.r * 0.3}
              cy={b.cy - b.r * 0.34}
              rx={b.r * 0.28}
              ry={b.r * 0.14}
              transform={`rotate(-28 ${b.cx - b.r * 0.3} ${b.cy - b.r * 0.34})`}
              fill="rgba(255,255,255,0.78)"
            />
          </g>
        );
      })}
    </svg>
  );
};

/**
 * ACT V — Signature Outro (Bars 25–28, 400 frames)
 * Three rising Glass Bubbles + "Benthic." wordmark (Manrope 800 + accent period)
 * + clean dark glass command pill: `cargo add benthic`
 */
export const Act5Outro: React.FC<{
  durationInFrames?: number;
  tagline?: string;
  command?: string;
  then?: string;
  link?: string;
}> = ({
  durationInFrames = ACTS.act5.duration,
  tagline = 'A quiet, tactile UI design system for Rust.',
  command = 'cargo add benthic',
  then = 'benthic init',
  link,
}) => {
  const frame = useCurrentFrame();
  const total = durationInFrames;
  const linkSpring = springAt(frame, 98, 'cinematic');

  const bubbleSpring = springAt(frame, 8, 'luxurious');
  const titleSpring = springAt(frame, 22, 'cinematic');
  const subSpring = springAt(frame, 44, 'cinematic');
  const pillSpring = springAt(frame, 74, 'snappy');

  const pulse = beatEnvelope(frame, 4, 0, 3.8);

  // Calm fade out on final 28 frames
  const fadeOut = interpolate(frame, [total - 32, total], [1, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  return (
    <AbsoluteFill style={{ opacity: fadeOut }}>
      <Atmosphere
        mode="night"
        accent={PALETTE.blue}
        secondary={PALETTE.purple}
        pulseStrength={0.14}
      />

      <AbsoluteFill
        style={{
          justifyContent: 'center',
          alignItems: 'center',
          fontFamily: FONT_FAMILY,
        }}
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            gap: 26,
          }}
        >
          {/* Brand Mark + Wordmark Lockup */}
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 24,
              transform: `scale(${1 + pulse * 0.012})`,
            }}
          >
            <GlassBubbles progress={bubbleSpring} frame={frame} />

            <div
              style={{
                fontSize: 138,
                fontWeight: 800,
                letterSpacing: '-0.048em',
                lineHeight: 0.95,
                color: PALETTE.nightInk,
                opacity: titleSpring,
                transform: `translateY(${(1 - titleSpring) * 32}px)`,
                textShadow: `0 18px 60px rgba(0,0,0,0.55)`,
              }}
            >
              Benthic
              <span
                style={{
                  color: PALETTE.sky,
                  textShadow: `0 0 36px ${PALETTE.sky}88`,
                }}
              >
                .
              </span>
            </div>
          </div>

          {/* Airy Manrope 300 Sub-line */}
          <div
            style={{
              fontSize: 30,
              fontWeight: 300,
              letterSpacing: '0.03em',
              color: PALETTE.nightMuted,
              opacity: subSpring,
              transform: `translateY(${(1 - subSpring) * 18}px)`,
            }}
          >
            {tagline}
          </div>

          {/* Frosted Dark Glass Install Pill */}
          <div
            style={{
              marginTop: 22,
              display: 'inline-flex',
              alignItems: 'center',
              gap: 22,
              padding: '18px 34px',
              borderRadius: 999,
              backgroundColor: 'rgba(14, 21, 36, 0.72)',
              border: '1px solid rgba(169, 222, 249, 0.24)',
              boxShadow: `0 24px 64px rgba(0,0,0,0.55), inset 0 1px 0 rgba(255,255,255,0.16), 0 0 44px -10px ${PALETTE.sky}33`,
              backdropFilter: 'blur(22px)',
              opacity: pillSpring,
              transform: `translateY(${(1 - pillSpring) * 24}px) scale(${0.95 + pillSpring * 0.05})`,
            }}
          >
            <span
              style={{
                fontFamily: MONO_FAMILY,
                fontSize: 22,
                fontWeight: 500,
                color: PALETTE.nightInk,
                letterSpacing: '0.01em',
              }}
            >
              <span style={{ color: PALETTE.sky, marginRight: 10 }}>$</span>
              {command}
            </span>

            <span
              style={{
                width: 1,
                height: 22,
                backgroundColor: 'rgba(255,255,255,0.16)',
              }}
            />

            <span
              style={{
                fontFamily: MONO_FAMILY,
                fontSize: 22,
                fontWeight: 500,
                color: PALETTE.nightMuted,
              }}
            >
              {then}
            </span>
          </div>

          {link && (
            <div
              style={{
                marginTop: 6,
                fontSize: 24,
                fontWeight: 300,
                letterSpacing: '0.06em',
                color: PALETTE.nightInk,
                opacity: linkSpring * 0.86,
                transform: `translateY(${(1 - linkSpring) * 14}px)`,
              }}
            >
              {link}
            </div>
          )}
        </div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};
