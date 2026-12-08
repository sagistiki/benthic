import React from 'react';
import {
  AbsoluteFill,
  Img,
  interpolate,
  Sequence,
  staticFile,
  useCurrentFrame,
} from 'remotion';
import { ACTS, beatEnvelope, easeOut, springAt } from '../beats';
import { Atmosphere } from '../components/Atmosphere';
import { ScreenStage } from '../components/ScreenStage';
import { ALL_SCREENS, FONT_FAMILY, PALETTE, SCREENS } from '../tokens';

/**
 * Spacious 3D Curved Perspective Gallery (Bars 21–24) showing all 6 diverse screens
 * gliding calmly across depth without visual clutter.
 */
const DiversityGallery: React.FC<{ durationInFrames: number }> = ({ durationInFrames }) => {
  const frame = useCurrentFrame();
  const enter = springAt(frame, 0, 'cinematic');
  const exit = interpolate(
    frame,
    [durationInFrames - 24, durationInFrames],
    [1, 0],
    { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' }
  );
  const pulse = beatEnvelope(frame, 2, 0, 4.8);

  // Smooth horizontal sweep across all 6 screens in 3D space
  const drift = interpolate(
    easeOut(frame, 0, durationInFrames),
    [0, 1],
    [520, -1580]
  );

  const cardW = 680;
  const cardH = 430;
  const gap = 82;
  const stride = cardW + gap;

  const titleEnter = springAt(frame, 10, 'snappy');

  return (
    <AbsoluteFill style={{ opacity: exit }}>
      {/* Clean top editorial headline with generous breathing room */}
      <div
        style={{
          position: 'absolute',
          top: 76,
          left: 0,
          right: 0,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          gap: 12,
          fontFamily: FONT_FAMILY,
          opacity: titleEnter,
          transform: `translateY(${(1 - titleEnter) * 24}px)`,
        }}
      >
        <div
          style={{
            fontSize: 64,
            fontWeight: 800,
            letterSpacing: '-0.04em',
            color: PALETTE.nightInk,
            lineHeight: 1.02,
          }}
        >
          Every palette. Every finish
          <span style={{ color: PALETTE.sky }}>.</span>
        </div>
        <div
          style={{
            fontSize: 22,
            fontWeight: 300,
            letterSpacing: '0.03em',
            color: PALETTE.nightMuted,
          }}
        >
          67 native Rust components · 12 OKLCH palettes · Soft, Satin, Clay &amp; Glass
        </div>
      </div>

      {/* 3D Perspective Stage */}
      <div
        style={{
          position: 'absolute',
          inset: 0,
          perspective: 2100,
          perspectiveOrigin: '50% 56%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          paddingTop: 150,
        }}
      >
        <div
          style={{
            position: 'relative',
            width: 1920,
            height: cardH + 120,
            transformStyle: 'preserve-3d',
            transform: `rotateX(8deg) scale(${0.92 + enter * 0.08 + pulse * 0.008})`,
          }}
        >
          {ALL_SCREENS.map((screen, idx) => {
            const x = drift + idx * stride + 620;
            // Distance from horizontal center (960) drives subtle 3D arc & depth
            const distFromCenter = (x + cardW / 2 - 960) / 960;
            const rotY = Math.max(-28, Math.min(28, distFromCenter * -22));
            const z = -Math.abs(distFromCenter) * 190;
            const opacity = interpolate(
              Math.abs(distFromCenter),
              [0, 1.05, 1.55],
              [1, 0.88, 0.25],
              { extrapolateRight: 'clamp' }
            );

            return (
              <div
                key={screen.id}
                style={{
                  position: 'absolute',
                  left: 0,
                  top: 20,
                  width: cardW,
                  transformStyle: 'preserve-3d',
                  transform: `translate3d(${x}px, 0px, ${z}px) rotateY(${rotY}deg)`,
                  opacity,
                }}
              >
                {/* Genuine 2x Retina Screen Card */}
                <div
                  style={{
                    width: cardW,
                    height: cardH,
                    borderRadius: 22,
                    overflow: 'hidden',
                    boxShadow: `0 42px 88px -18px rgba(0,0,0,0.72), 0 0 0 1px rgba(255,255,255,0.14), 0 0 60px -20px ${screen.accent}55`,
                    backgroundColor: screen.mode === 'night' ? '#0c1018' : PALETTE.dayPage,
                  }}
                >
                  <Img
                    src={staticFile(screen.file)}
                    style={{
                      width: '100%',
                      height: '100%',
                      objectFit: 'cover',
                      display: 'block',
                    }}
                  />
                </div>

                {/* Minimal Preset Tag Under Each Card */}
                <div
                  style={{
                    marginTop: 18,
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    padding: '0 8px',
                    fontFamily: FONT_FAMILY,
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                    <span
                      style={{
                        width: 8,
                        height: 8,
                        borderRadius: '50%',
                        backgroundColor: screen.accent,
                        boxShadow: `0 0 10px ${screen.accent}`,
                      }}
                    />
                    <span
                      style={{
                        fontSize: 18,
                        fontWeight: 700,
                        color: PALETTE.nightInk,
                        letterSpacing: '-0.02em',
                      }}
                    >
                      {screen.title}
                    </span>
                  </div>
                  <span
                    style={{
                      fontSize: 14,
                      fontWeight: 500,
                      color: PALETTE.nightMuted,
                    }}
                  >
                    {screen.preset}
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </AbsoluteFill>
  );
};

/**
 * ACT IV — Drop B: Range & Precision (Bars 17–24, 800 frames)
 * - Frames 0..220:   Monolith Forge (Mono · Night · Satin · Crisp) — stark precision snap
 * - Frames 220..440: Canopy Telemetry (Green · Night · Clay · Soft) — rich emerald Clay depth
 * - Frames 440..800: 3D Architectural Gallery of all 6 diverse screens
 */
export const Act4Spectrum: React.FC = () => {
  const frame = useCurrentFrame();
  const total = ACTS.act4.duration; // 800 frames
  const s1 = 220;
  const s2 = 220;
  const s3 = total - s1 - s2; // 360 frames

  const accent =
    frame < s1
      ? PALETTE.mono
      : frame < s1 + s2
      ? PALETTE.green
      : PALETTE.sky;
  const secondary =
    frame < s1
      ? PALETTE.blue
      : frame < s1 + s2
      ? PALETTE.mint
      : PALETTE.purple;

  return (
    <AbsoluteFill>
      <Atmosphere
        mode="night"
        accent={accent}
        secondary={secondary}
        pulseStrength={0.18}
        showGrid={frame < s1}
      />

      {/* Shot 4A — Monolith Forge (Mono · Crisp) */}
      <Sequence from={0} durationInFrames={s1}>
        <ScreenStage
          screen={SCREENS.monolith}
          durationInFrames={s1}
          headline="Crisp to Round"
          eyebrow="Monolith Forge · Mono · Night · Crisp"
          captionAlign="bottom-left"
          camera={{
            rotateX: [8, 1],
            rotateY: [-11, 3],
            scale: [1.08, 0.99],
            translateX: [40, -14],
            translateY: [-18, -16],
            innerScale: [1.14, 1.0],
            innerOrigin: '52% 45%',
          }}
        />
      </Sequence>

      {/* Shot 4B — Canopy Telemetry (Green · Clay) */}
      <Sequence from={s1} durationInFrames={s2}>
        <ScreenStage
          screen={SCREENS.canopy}
          durationInFrames={s2}
          headline="Four real finishes"
          eyebrow="Canopy Telemetry · Green · Night · Clay"
          captionAlign="bottom-right"
          camera={{
            rotateX: [7, -1],
            rotateY: [11, -4],
            scale: [1.08, 0.99],
            translateX: [-38, 12],
            translateY: [-16, -16],
            innerScale: [1.14, 1.0],
            innerOrigin: '42% 58%',
          }}
        />
      </Sequence>

      {/* Shot 4C — 3D Architectural Gallery of all 6 screens */}
      <Sequence from={s1 + s2} durationInFrames={s3}>
        <DiversityGallery durationInFrames={s3} />
      </Sequence>
    </AbsoluteFill>
  );
};
