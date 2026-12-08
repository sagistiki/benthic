import React from 'react';
import { AbsoluteFill, Img, interpolate, staticFile, useCurrentFrame } from 'remotion';
import { beatEnvelope, easeOut, springAt } from '../beats';
import { FONT_FAMILY, PALETTE, ScreenSpec } from '../tokens';

export interface CameraMove {
  rotateX: [number, number];
  rotateY: [number, number];
  rotateZ?: [number, number];
  scale: [number, number];
  translateX: [number, number];
  translateY: [number, number];
  /** Image pan/zoom inside the screen frame for macro detail inspection */
  innerScale?: [number, number];
  innerOrigin?: string;
}

interface ScreenStageProps {
  screen: ScreenSpec;
  durationInFrames: number;
  camera: CameraMove;
  eyebrow?: string;
  headline: string;
  accentDot?: boolean;
  /** Beat-reactive subtle kinetic nudge on 808/snare hits */
  beatReact?: number;
  /** Offset in frames before the caption reveals */
  captionDelay?: number;
  /** Place caption bottom-left or top-left */
  captionAlign?: 'bottom-left' | 'top-left' | 'bottom-right';
  /** Frames of the fade at the end (18 by default; a hard cut on the beat wants fewer). */
  exitFrames?: number;
  /** The headline's size (56 by default). */
  headlineSize?: number;
}

export const ScreenStage: React.FC<ScreenStageProps> = ({
  screen,
  durationInFrames,
  camera,
  eyebrow,
  headline,
  accentDot = true,
  beatReact = 0.012,
  captionDelay = 10,
  captionAlign = 'bottom-left',
  exitFrames = 18,
  headlineSize = 56,
}) => {
  const frame = useCurrentFrame();
  const isNight = screen.mode === 'night';

  // Entry spring & clean exit fade
  const enter = springAt(frame, 0, 'cinematic');
  const exit = interpolate(
    frame,
    [durationInFrames - exitFrames, durationInFrames],
    [1, 0],
    { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' }
  );

  // Continuous camera trajectory across the shot duration
  const t = easeOut(frame, 0, durationInFrames);
  const pulse = beatEnvelope(frame, 2, 0, 5.2) * beatReact;

  const rx = interpolate(t, [0, 1], camera.rotateX) + (1 - enter) * 10;
  const ry = interpolate(t, [0, 1], camera.rotateY) + (1 - enter) * -14;
  const rz = camera.rotateZ ? interpolate(t, [0, 1], camera.rotateZ) : 0;
  const sc = interpolate(t, [0, 1], camera.scale) * (0.93 + enter * 0.07) + pulse;
  const tx = interpolate(t, [0, 1], camera.translateX) + (1 - enter) * 45;
  const ty = interpolate(t, [0, 1], camera.translateY) + (1 - enter) * 36;

  const innerSc = camera.innerScale ? interpolate(t, [0, 1], camera.innerScale) : 1;

  // Specular glass sheen sweeping diagonally across the window
  const sheenPos = interpolate(frame, [12, durationInFrames * 0.72], [-45, 145], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  // Caption spring reveal
  const capEnter = springAt(frame, captionDelay, 'snappy');
  const capOpacity = capEnter * exit;
  const capShiftY = (1 - capEnter) * 26;

  const ink = isNight ? PALETTE.nightInk : PALETTE.dayInk;
  const muted = isNight ? PALETTE.nightMuted : PALETTE.dayMuted;

  const captionStyle: React.CSSProperties =
    captionAlign === 'top-left'
      ? { top: 64, left: 78 }
      : captionAlign === 'bottom-right'
      ? { bottom: 64, right: 78, textAlign: 'right', alignItems: 'flex-end' }
      : { bottom: 64, left: 78 };

  return (
    <AbsoluteFill
      style={{
        perspective: 2200,
        perspectiveOrigin: '50% 48%',
        opacity: exit,
      }}
    >
      {/* 3D Floating Genuine Benthic Window */}
      <div
        style={{
          position: 'absolute',
          left: '50%',
          top: '48%',
          width: 1320,
          height: 836,
          marginLeft: -660,
          marginTop: -418,
          transformStyle: 'preserve-3d',
          transform: `translate3d(${tx}px, ${ty}px, 0px) rotateX(${rx}deg) rotateY(${ry}deg) rotateZ(${rz}deg) scale(${sc})`,
          borderRadius: 28,
          overflow: 'hidden',
          boxShadow: isNight
            ? `0 55px 120px -20px rgba(0,0,0,0.78), 0 0 0 1px rgba(255,255,255,0.12), 0 0 90px -24px ${screen.accent}55`
            : `0 44px 96px -22px rgba(20,28,48,0.20), 0 12px 28px -8px rgba(20,28,48,0.09), 0 0 0 1px rgba(20,28,48,0.08)`,
          backgroundColor: isNight ? '#0c1018' : PALETTE.dayPage,
        }}
      >
        {/* 2x Retina Real Benthic Screen */}
        <Img
          src={staticFile(screen.file)}
          style={{
            width: '100%',
            height: '100%',
            objectFit: 'cover',
            display: 'block',
            transform: `scale(${innerSc})`,
            transformOrigin: camera.innerOrigin ?? '50% 50%',
          }}
        />

        {/* Diagonal Specular Light Sweep */}
        <div
          style={{
            position: 'absolute',
            inset: 0,
            pointerEvents: 'none',
            background: `linear-gradient(115deg, transparent ${sheenPos - 18}%, rgba(255,255,255,${
              isNight ? 0.11 : 0.22
            }) ${sheenPos}%, transparent ${sheenPos + 16}%)`,
          }}
        />

        {/* Subtle Top Chamfer Rim */}
        <div
          style={{
            position: 'absolute',
            inset: 0,
            borderRadius: 28,
            pointerEvents: 'none',
            boxShadow: isNight
              ? 'inset 0 1px 0 rgba(255,255,255,0.22), inset 0 -1px 0 rgba(0,0,0,0.4)'
              : 'inset 0 1px 0 rgba(255,255,255,0.9)',
          }}
        />
      </div>

      {/* Restrained Editorial Caption Overlay (Glass Pill + Manrope 800) */}
      <div
        style={{
          position: 'absolute',
          display: 'flex',
          flexDirection: 'column',
          gap: 10,
          opacity: capOpacity,
          transform: `translateY(${capShiftY}px)`,
          fontFamily: FONT_FAMILY,
          ...captionStyle,
        }}
      >
        <div
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 10,
            padding: '8px 16px',
            borderRadius: 999,
            backgroundColor: isNight ? 'rgba(10, 15, 26, 0.72)' : 'rgba(255, 255, 255, 0.78)',
            border: isNight
              ? `1px solid ${screen.accent}44`
              : '1px solid rgba(20, 23, 32, 0.08)',
            backdropFilter: 'blur(18px)',
            boxShadow: isNight
              ? '0 10px 28px rgba(0,0,0,0.45)'
              : '0 8px 24px rgba(20,28,48,0.08)',
            width: 'fit-content',
          }}
        >
          <span
            style={{
              width: 9,
              height: 9,
              borderRadius: '50%',
              backgroundColor: screen.accent,
              boxShadow: `0 0 12px ${screen.accent}`,
            }}
          />
          <span
            style={{
              fontSize: 15,
              fontWeight: 600,
              letterSpacing: '0.02em',
              color: muted,
            }}
          >
            {eyebrow ?? screen.preset}
          </span>
        </div>

        <div
          style={{
            fontSize: headlineSize,
            fontWeight: 800,
            letterSpacing: '-0.035em',
            lineHeight: 1.02,
            color: ink,
            textShadow: isNight ? '0 12px 40px rgba(0,0,0,0.65)' : '0 4px 20px rgba(243,243,247,0.9)',
          }}
        >
          {headline}
          {accentDot && <span style={{ color: screen.accent }}>.</span>}
        </div>
      </div>
    </AbsoluteFill>
  );
};
