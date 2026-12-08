import React from 'react';
import { AbsoluteFill, Sequence, useCurrentFrame } from 'remotion';
import { ACTS, bar } from '../beats';
import { Atmosphere } from '../components/Atmosphere';
import { ScreenStage } from '../components/ScreenStage';
import { PALETTE, SCREENS } from '../tokens';

/**
 * ACT II — Drop A: Dark Craft (Bars 5–12, 800 frames)
 * - Bars 5–8  (0..400):   Aether Modular (Purple · Night · Satin · Soft) — Node graph macro -> full synth studio
 * - Bars 9–12 (400..800): Tide Spatial   (Sky · Night · Round · GPU Glass) — Optical lens & real backdrop refraction
 */
export const Act2DarkCraft: React.FC = () => {
  const frame = useCurrentFrame();
  const half = bar(9) - bar(5); // 400 frames
  const total = ACTS.act2.duration; // 800 frames

  const isSecondHalf = frame >= half;

  return (
    <AbsoluteFill>
      <Atmosphere
        mode="night"
        accent={isSecondHalf ? PALETTE.sky : PALETTE.purple}
        secondary={isSecondHalf ? PALETTE.blue : PALETTE.lilac}
        pulseStrength={0.18}
      />

      {/* Shot 2A — Aether Modular (Bars 5–8) */}
      <Sequence from={0} durationInFrames={half}>
        <ScreenStage
          screen={SCREENS.aether}
          durationInFrames={half}
          headline="Crafted in Rust"
          eyebrow="Aether Modular · Purple · Night · Satin"
          captionAlign="bottom-left"
          camera={{
            rotateX: [9, 2],
            rotateY: [-14, 5],
            rotateZ: [-1.2, 0.3],
            scale: [1.14, 0.98],
            translateX: [64, -18],
            translateY: [-28, -16],
            innerScale: [1.24, 1.0],
            innerOrigin: '34% 46%',
          }}
        />
      </Sequence>

      {/* Shot 2B — Tide Spatial GPU Glass (Bars 9–12) */}
      <Sequence from={half} durationInFrames={total - half}>
        <ScreenStage
          screen={SCREENS.tide}
          durationInFrames={total - half}
          headline="Real GPU glass"
          eyebrow="Tide Spatial · Sky · Night · Round · Glass"
          captionAlign="bottom-right"
          camera={{
            rotateX: [7, -1],
            rotateY: [13, -5],
            rotateZ: [1.0, -0.3],
            scale: [1.12, 0.99],
            translateX: [-54, 12],
            translateY: [-20, -14],
            innerScale: [1.18, 1.0],
            innerOrigin: '62% 28%',
          }}
        />
      </Sequence>
    </AbsoluteFill>
  );
};
