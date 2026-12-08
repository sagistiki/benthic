import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { beatEnvelope } from '../beats';
import { PALETTE } from '../tokens';

interface AtmosphereProps {
  mode: 'night' | 'day';
  accent: string;
  secondary?: string;
  pulseStrength?: number;
  showGrid?: boolean;
}

/**
 * Ambient cinematic backdrop inspired by Benthic's Material (drifting OKLCH mesh + fine grain).
 */
export const Atmosphere: React.FC<AtmosphereProps> = ({
  mode,
  accent,
  secondary = PALETTE.blue,
  pulseStrength = 0.14,
  showGrid = false,
}) => {
  const frame = useCurrentFrame();
  const pulse = beatEnvelope(frame, 2, 0, 4.5) * pulseStrength;

  // Slow organic drift for the two ambient light wells
  const driftX1 = Math.sin(frame * 0.008) * 6;
  const driftY1 = Math.cos(frame * 0.006) * 5;
  const driftX2 = Math.cos(frame * 0.007) * 7;
  const driftY2 = Math.sin(frame * 0.009) * 6;

  const isNight = mode === 'night';
  const baseBg = isNight ? PALETTE.abyss : PALETTE.dayPage;

  return (
    <AbsoluteFill style={{ backgroundColor: baseBg, overflow: 'hidden' }}>
      {/* Primary OKLCH Ambient Light Well */}
      <div
        style={{
          position: 'absolute',
          inset: '-25%',
          background: `radial-gradient(circle at ${32 + driftX1}% ${30 + driftY1}%, ${accent}${
            isNight ? '36' : '24'
          } 0%, transparent 56%)`,
          transform: `scale(${1 + pulse * 0.25})`,
          filter: 'blur(40px)',
        }}
      />

      {/* Secondary Counter-Light Well */}
      <div
        style={{
          position: 'absolute',
          inset: '-25%',
          background: `radial-gradient(circle at ${74 + driftX2}% ${72 + driftY2}%, ${secondary}${
            isNight ? '2a' : '1c'
          } 0%, transparent 58%)`,
          transform: `scale(${1 + pulse * 0.18})`,
          filter: 'blur(48px)',
        }}
      />

      {/* Subtle Architectural Hairline Grid (for opening / technical shots) */}
      {showGrid && (
        <div
          style={{
            position: 'absolute',
            inset: 0,
            opacity: isNight ? 0.055 : 0.05,
            backgroundImage: isNight
              ? 'linear-gradient(to right, rgba(255,255,255,0.6) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.6) 1px, transparent 1px)'
              : 'linear-gradient(to right, rgba(20,23,32,0.5) 1px, transparent 1px), linear-gradient(to bottom, rgba(20,23,32,0.5) 1px, transparent 1px)',
            backgroundSize: '96px 96px',
            maskImage: 'radial-gradient(ellipse 75% 70% at 50% 50%, black 20%, transparent 85%)',
          }}
        />
      )}

      {/* Subtle Cinematic Vignette */}
      <div
        style={{
          position: 'absolute',
          inset: 0,
          background: isNight
            ? 'radial-gradient(ellipse 85% 80% at 50% 48%, transparent 45%, rgba(2,4,10,0.72) 100%)'
            : 'radial-gradient(ellipse 90% 85% at 50% 50%, transparent 55%, rgba(160,168,185,0.22) 100%)',
        }}
      />

      {/* Fine Tactile Film Grain (matches Benthic's Material::fine grain philosophy) */}
      <svg
        style={{
          position: 'absolute',
          inset: 0,
          width: '100%',
          height: '100%',
          opacity: isNight ? 0.045 : 0.025,
          mixBlendMode: isNight ? 'overlay' : 'multiply',
          pointerEvents: 'none',
        }}
      >
        <filter id="benthic-grain">
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.82"
            numOctaves="2"
            seed={Math.floor(frame / 2)}
          />
        </filter>
        <rect width="100%" height="100%" filter="url(#benthic-grain)" />
      </svg>
    </AbsoluteFill>
  );
};
