import React from 'react';
import { AbsoluteFill, Audio, Sequence, staticFile } from 'remotion';
import { ACTS, AUDIO, TIMING } from './beats';
import { Act1Opening } from './scenes/Act1Opening';
import { Act2DarkCraft } from './scenes/Act2DarkCraft';
import { Act3DaylightBreath } from './scenes/Act3DaylightBreath';
import { Act4Spectrum } from './scenes/Act4Spectrum';
import { Act5Outro } from './scenes/Act5Outro';
import './styles/fonts.css';

export const BenthicPromo: React.FC = () => {
  return (
    <AbsoluteFill style={{ backgroundColor: '#070b13' }}>
      {/* Optional UK Drill soundtrack — drop into public/audio/ & set AUDIO.file in src/beats.ts */}
      {AUDIO.file && (
        <Audio
          src={staticFile(AUDIO.file)}
          startFrom={Math.round(AUDIO.startOffsetSec * TIMING.fps)}
          volume={AUDIO.volume}
        />
      )}

      {/* Act I — Bars 1–4: The Turn + Bar 4.3–4.4 Silence/Breath */}
      <Sequence from={ACTS.act1.from} durationInFrames={ACTS.act1.duration} name="Act 1: Opening">
        <Act1Opening />
      </Sequence>

      {/* Act II — Bars 5–12: Drop A (Aether Modular Synth + Tide GPU Glass) */}
      <Sequence from={ACTS.act2.from} durationInFrames={ACTS.act2.duration} name="Act 2: Dark Craft">
        <Act2DarkCraft />
      </Sequence>

      {/* Act III — Bars 13–16: Breakdown (Daylight Alabaster — Meridian + Kanso Clay) */}
      <Sequence from={ACTS.act3.from} durationInFrames={ACTS.act3.duration} name="Act 3: Daylight">
        <Act3DaylightBreath />
      </Sequence>

      {/* Act IV — Bars 17–24: Drop B (Monolith Mono + Canopy Emerald + 3D 6-Screen Wall) */}
      <Sequence from={ACTS.act4.from} durationInFrames={ACTS.act4.duration} name="Act 4: Spectrum">
        <Act4Spectrum />
      </Sequence>

      {/* Act V — Bars 25–28: Signature Outro (3 Glass Bubbles + Benthic. + cargo add benthic) */}
      <Sequence from={ACTS.act5.from} durationInFrames={ACTS.act5.duration} name="Act 5: Outro">
        <Act5Outro />
      </Sequence>
    </AbsoluteFill>
  );
};
