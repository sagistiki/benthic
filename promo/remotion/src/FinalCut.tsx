import React from 'react';
import { AbsoluteFill, Audio, OffthreadVideo, Sequence, staticFile } from 'remotion';
import { FRAMES_PER_BAR } from './beats';
import { Atmosphere } from './components/Atmosphere';
import { CameraMove, ScreenStage } from './components/ScreenStage';
import cut from './final-cut.json';
import { Act1Opening } from './scenes/Act1Opening';
import { Act5Outro } from './scenes/Act5Outro';
import { PALETTE, SCREENS } from './tokens';
import './styles/fonts.css';

/**
 * The final cut: Sagi's cinematic film (the turn, the six real screens under a moving camera,
 * the bubbles) and the kit film (the live components, the big Editorial words) met in the
 * middle. Every cut is on a bar of 144 BPM; the shots are in final-cut.json.
 */

type Shot = (typeof cut.shots)[number] & {
  clip?: string;
  from?: number;
  rate?: number;
  screen?: string;
  headline?: string;
  align?: string;
};

/** The camera on each of the six screens, as Sagi's acts move it. */
const CAMERAS: Record<string, CameraMove> = {
  aether: { rotateX: [9, 2], rotateY: [-14, 5], rotateZ: [-1.2, 0.3], scale: [1.14, 0.98], translateX: [64, -18], translateY: [-28, -16], innerScale: [1.24, 1.0], innerOrigin: '34% 46%' },
  tide: { rotateX: [7, -1], rotateY: [13, -5], rotateZ: [1.0, -0.3], scale: [1.12, 0.99], translateX: [-54, 12], translateY: [-20, -14], innerScale: [1.18, 1.0], innerOrigin: '62% 28%' },
  meridian: { rotateX: [6, 1], rotateY: [-9, 4], scale: [1.04, 0.97], translateX: [28, -10], translateY: [-14, -18], innerScale: [1.12, 1.0], innerOrigin: '55% 40%' },
  kanso: { rotateX: [5, -1], rotateY: [10, -4], scale: [1.05, 0.98], translateX: [-26, 10], translateY: [-12, -18], innerScale: [1.14, 1.0], innerOrigin: '78% 52%' },
  monolith: { rotateX: [8, 1], rotateY: [-11, 3], scale: [1.08, 0.99], translateX: [40, -14], translateY: [-18, -16], innerScale: [1.14, 1.0], innerOrigin: '52% 45%' },
  canopy: { rotateX: [7, -1], rotateY: [11, -4], scale: [1.08, 0.99], translateX: [-38, 12], translateY: [-16, -16], innerScale: [1.14, 1.0], innerOrigin: '42% 58%' },
};

const SECONDARY: Record<string, string> = {
  aether: PALETTE.lilac,
  tide: PALETTE.blue,
  meridian: PALETTE.sky,
  kanso: PALETTE.yellow,
  monolith: PALETTE.blue,
  canopy: PALETTE.mint,
};

export const FINAL_FRAMES = cut.shots.reduce((n, s) => n + s.bars * FRAMES_PER_BAR, 0);

const ShotView: React.FC<{ shot: Shot; length: number; clips: boolean }> = ({ shot, length, clips }) => {
  switch (shot.kind) {
    case 'opening':
      return <Act1Opening />;
    case 'clip':
      // Without clips the kit's shots are left black: promo/final/build.py puts them in with
      // ffmpeg, frame for frame (Remotion's video seeking is slow on 1080p60).
      if (!clips) return <AbsoluteFill style={{ backgroundColor: '#000' }} />;
      return (
        <OffthreadVideo
          src={staticFile(`clips/${shot.clip}.mp4`)}
          startFrom={shot.from ?? 0}
          playbackRate={shot.rate ?? 1}
          muted
          style={{ width: '100%', height: '100%' }}
        />
      );
    case 'screen': {
      const screen = SCREENS[shot.screen!];
      return (
        <AbsoluteFill>
          <Atmosphere mode={screen.mode} accent={screen.accent} secondary={SECONDARY[screen.id]} pulseStrength={0.16} />
          <ScreenStage
            screen={screen}
            durationInFrames={length}
            camera={CAMERAS[screen.id]}
            headline={shot.headline!}
            eyebrow={`${screen.title} · ${screen.preset}`}
            captionAlign={shot.align as 'bottom-left' | 'bottom-right'}
            captionDelay={8}
            exitFrames={6}
            headlineSize={68}
          />
        </AbsoluteFill>
      );
    }
    default:
      return (
        <Act5Outro
          durationInFrames={length}
          tagline="A design system for Rust."
          command="cargo install benthic-cli"
          then="benthic init"
          link="github.com/sagistiki/benthic"
        />
      );
  }
};

export const FinalCut: React.FC<{ withSound?: boolean; clips?: boolean }> = ({ withSound = true, clips = true }) => {
  let at = 0;
  return (
    <AbsoluteFill style={{ backgroundColor: PALETTE.abyss }}>
      {cut.shots.map((s, i) => {
        const length = s.bars * FRAMES_PER_BAR;
        const from = at;
        at += length;
        return (
          <Sequence key={i} from={from} durationInFrames={length} name={s.name ?? (s as Shot).headline}>
            <ShotView shot={s as Shot} length={length} clips={clips} />
          </Sequence>
        );
      })}
      {withSound && <Audio src={staticFile('audio/sound.wav')} />}
    </AbsoluteFill>
  );
};
