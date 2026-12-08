import React from 'react';
import { AbsoluteFill, interpolate, Sequence, useCurrentFrame } from 'remotion';
import { ACTS, bar, easeOut } from '../beats';
import { Atmosphere } from '../components/Atmosphere';
import { ScreenStage } from '../components/ScreenStage';
import { PALETTE, SCREENS } from '../tokens';

/**
 * ACT III — Breakdown: Daylight Alabaster (Bars 13–16, 400 frames)
 * Drumless breather! Smooth alabaster iris illuminates the canvas from Abyssal Night to #f3f3f7 Daylight:
 * - Bars 13–14 (0..200):   Meridian Studio (Blue · Day · Soft · Softer)
 * - Bars 15–16 (200..400): Kanso Workspace (Rose · Day · Clay · Softer)
 */
export const Act3DaylightBreath: React.FC = () => {
  const frame = useCurrentFrame();
  const half = bar(15) - bar(13); // 200 frames
  const total = ACTS.act3.duration; // 400 frames

  // Expanding luminous veil opening Act 3 on Beat 1 of Bar 13
  const reveal = easeOut(frame, 0, 28);
  const isKanso = frame >= half;

  return (
    <AbsoluteFill style={{ backgroundColor: PALETTE.abyss }}>
      <AbsoluteFill
        style={{
          clipPath: `circle(${interpolate(reveal, [0, 1], [6, 150])}% at 50% 50%)`,
        }}
      >
        <Atmosphere
          mode="day"
          accent={isKanso ? PALETTE.rose : PALETTE.blue}
          secondary={isKanso ? PALETTE.yellow : PALETTE.sky}
          pulseStrength={0.07}
        />

        {/* Shot 3A — Meridian Studio (Bars 13–14) */}
        <Sequence from={0} durationInFrames={half}>
          <ScreenStage
            screen={SCREENS.meridian}
            durationInFrames={half}
            headline="Daylight clarity"
            eyebrow="Meridian Studio · Blue · Day · Soft"
            captionAlign="bottom-left"
            beatReact={0.005}
            captionDelay={14}
            camera={{
              rotateX: [6, 1],
              rotateY: [-9, 4],
              scale: [1.04, 0.97],
              translateX: [28, -10],
              translateY: [-14, -18],
              innerScale: [1.12, 1.0],
              innerOrigin: '55% 40%',
            }}
          />
        </Sequence>

        {/* Shot 3B — Kanso Clay Workspace (Bars 15–16) */}
        <Sequence from={half} durationInFrames={total - half}>
          <ScreenStage
            screen={SCREENS.kanso}
            durationInFrames={total - half}
            headline="Tactile Clay"
            eyebrow="Kanso Workspace · Rose · Day · Clay"
            captionAlign="bottom-right"
            beatReact={0.005}
            captionDelay={10}
            camera={{
              rotateX: [5, -1],
              rotateY: [10, -4],
              scale: [1.05, 0.98],
              translateX: [-26, 10],
              translateY: [-12, -18],
              innerScale: [1.14, 1.0],
              innerOrigin: '78% 52%',
            }}
          />
        </Sequence>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};
