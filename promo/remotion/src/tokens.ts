/** Exact Benthic design system tokens (mirrored from crates/benthic/src/palette/scheme.rs). */
export const PALETTE = {
  abyss: '#070b13',
  abyssSurface: '#0f1624',
  dayPage: '#f3f3f7',
  dayInk: '#141720',
  dayMuted: '#5b6274',
  nightInk: '#f4f7fb',
  nightMuted: '#929eb4',

  blue: '#3e7da0',
  purple: '#8e7dbe',
  lilac: '#e4c1f9',
  pink: '#f7d6e0',
  rose: '#d88c9a',
  red: '#ee6055',
  yellow: '#ffd97d',
  green: '#60d394',
  mint: '#d3f8e2',
  sky: '#a9def9',
  mono: '#c8cdd6',
} as const;

export const FONT_FAMILY = "'Manrope', -apple-system, BlinkMacSystemFont, sans-serif";
export const MONO_FAMILY = "'SF Mono', 'JetBrains Mono', ui-monospace, Menlo, monospace";

export interface ScreenSpec {
  id: string;
  file: string;
  title: string;
  preset: string;
  accent: string;
  mode: 'night' | 'day';
  tagline: string;
}

export const SCREENS: Record<string, ScreenSpec> = {
  aether: {
    id: 'aether',
    file: 'screens/01_aether_modular.png',
    title: 'Aether Modular',
    preset: 'Purple · Night · Satin · Soft',
    accent: PALETTE.purple,
    mode: 'night',
    tagline: 'Node graphs & vertical faders',
  },
  meridian: {
    id: 'meridian',
    file: 'screens/02_meridian_day.png',
    title: 'Meridian Studio',
    preset: 'Blue · Day · Soft · Softer',
    accent: PALETTE.blue,
    mode: 'day',
    tagline: 'Calm Swiss daylight analytics',
  },
  tide: {
    id: 'tide',
    file: 'screens/03_tide_glass.png',
    title: 'Tide Spatial',
    preset: 'Sky · Night · Round · GPU Glass',
    accent: PALETTE.sky,
    mode: 'night',
    tagline: 'Real backdrop refraction & optical lens',
  },
  kanso: {
    id: 'kanso',
    file: 'screens/04_kanso_clay.png',
    title: 'Kanso Workspace',
    preset: 'Rose · Day · Clay · Softer',
    accent: PALETTE.rose,
    mode: 'day',
    tagline: 'Sculpted Clay finish & Blob avatars',
  },
  monolith: {
    id: 'monolith',
    file: 'screens/05_monolith_forge.png',
    title: 'Monolith Forge',
    preset: 'Mono · Night · Satin · Crisp',
    accent: PALETTE.mono,
    mode: 'night',
    tagline: 'Zero-chroma architectural precision',
  },
  canopy: {
    id: 'canopy',
    file: 'screens/06_canopy_ops.png',
    title: 'Canopy Telemetry',
    preset: 'Green · Night · Clay · Soft',
    accent: PALETTE.green,
    mode: 'night',
    tagline: 'Tactile dark telemetry at 60 fps',
  },
};

export const ALL_SCREENS: ScreenSpec[] = [
  SCREENS.aether,
  SCREENS.tide,
  SCREENS.meridian,
  SCREENS.kanso,
  SCREENS.monolith,
  SCREENS.canopy,
];
