import React from 'react';
import { Composition } from 'remotion';
import { BenthicPromo } from './BenthicPromo';
import { DURATION_IN_FRAMES, TIMING } from './beats';
import { FINAL_FRAMES, FinalCut } from './FinalCut';

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="BenthicPromo"
        component={BenthicPromo}
        durationInFrames={DURATION_IN_FRAMES}
        fps={TIMING.fps}
        width={1920}
        height={1080}
      />
      {/* The final cut (8.12): Sagi's film and the kit film met in the middle, with sound. */}
      <Composition
        id="BenthicFinal"
        component={FinalCut}
        durationInFrames={FINAL_FRAMES}
        fps={TIMING.fps}
        width={1920}
        height={1080}
        defaultProps={{ withSound: true }}
      />
    </>
  );
};
