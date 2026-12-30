// Global colour theme, applied as CSS variables to the overlays AND the settings
// window. Built-in presets can be applied, tweaked and saved as custom themes.

import { merge, type SettingDef, type Values } from './settings';

const STANDARD_FONT = "'Segoe UI', 'Inter', system-ui, sans-serif";

/** Fonts for the overlays (the settings window keeps its own). `stretch` picks a width of a
 *  variable font, e.g. Bahnschrift's condensed cut. */
export const FONTS: { id: string; label: string; family: string; stretch?: string }[] = [
  { id: 'design', label: 'As the design (Titillium Web, Archivo Narrow or IBM Plex)', family: STANDARD_FONT },
  { id: 'standard', label: 'Standard (Segoe UI)', family: STANDARD_FONT },
  { id: 'bahnschrift', label: 'Bahnschrift Condensed', family: "'Bahnschrift', 'Segoe UI', system-ui, sans-serif", stretch: 'condensed' },
  // Bundled with the app (ui/static/assets/fonts/overlay, SIL Open Font License).
  { id: 'barlow-condensed', label: 'Barlow Condensed (condensed, sporty)', family: "'Barlow Condensed', 'Segoe UI', system-ui, sans-serif" },
  { id: 'rajdhani', label: 'Rajdhani (square, technical)', family: "'Rajdhani', 'Segoe UI', system-ui, sans-serif" },
  { id: 'oswald', label: 'Oswald (tall and bold)', family: "'Oswald', 'Segoe UI', system-ui, sans-serif" },
  { id: 'titillium-web', label: 'Titillium Web (wide and clean)', family: "'Titillium Web', 'Segoe UI', system-ui, sans-serif" },
  { id: 'chakra-petch', label: 'Chakra Petch (angular, futuristic)', family: "'Chakra Petch', 'Segoe UI', system-ui, sans-serif" },
  { id: 'saira-semi-condensed', label: 'Saira Semi Condensed (rounded racing)', family: "'Saira Semi Condensed', 'Segoe UI', system-ui, sans-serif" },
  { id: 'roboto-condensed', label: 'Roboto Condensed (neutral, very readable)', family: "'Roboto Condensed', 'Segoe UI', system-ui, sans-serif" },
  { id: 'exo-2', label: 'Exo 2 (modern geometric)', family: "'Exo 2', 'Segoe UI', system-ui, sans-serif" },
  { id: 'inter', label: 'Inter (crisp, readable when small)', family: "'Inter', 'Segoe UI', system-ui, sans-serif" },
  { id: 'montserrat', label: 'Montserrat (wide and confident)', family: "'Montserrat', 'Segoe UI', system-ui, sans-serif" },
  { id: 'teko', label: 'Teko (very condensed, tall)', family: "'Teko', 'Segoe UI', system-ui, sans-serif" },
  { id: 'kanit', label: 'Kanit (rounded, punchy)', family: "'Kanit', 'Segoe UI', system-ui, sans-serif" },
  { id: 'orbitron', label: 'Orbitron (wide sci-fi display)', family: "'Orbitron', 'Segoe UI', system-ui, sans-serif" },
  { id: 'sora', label: 'Sora (soft geometric)', family: "'Sora', 'Segoe UI', system-ui, sans-serif" },
  { id: 'space-grotesk', label: 'Space Grotesk (grotesk with character)', family: "'Space Grotesk', 'Segoe UI', system-ui, sans-serif" },
  { id: 'archivo-narrow', label: 'Archivo Narrow (narrow, neutral)', family: "'Archivo Narrow', 'Segoe UI', system-ui, sans-serif" },
  { id: 'big-shoulders-display', label: 'Big Shoulders Display', family: "'Big Shoulders Display', 'Segoe UI', system-ui, sans-serif" },
  { id: 'ibm-plex-sans-condensed', label: 'IBM Plex Sans Condensed (engineering feel)', family: "'IBM Plex Sans Condensed', 'Segoe UI', system-ui, sans-serif" },
  { id: 'fira-sans-condensed', label: 'Fira Sans Condensed (humanist, compact)', family: "'Fira Sans Condensed', 'Segoe UI', system-ui, sans-serif" },
  { id: 'antonio', label: 'Antonio (tall scoreboard style)', family: "'Antonio', 'Segoe UI', system-ui, sans-serif" },
];

export const THEME: SettingDef[] = [
  {
    key: 'design',
    label: 'Design',
    type: 'select',
    default: 'classic',
    options: [
      ['classic', 'Classic'],
      ['modern', 'Modern (pit wall)'],
      ['pro', 'Professional (tiles)'],
    ],
    group: 'Design',
    help: 'The look of the data overlays: Standings, Relative, Fuel calculator, Battle box, Lap times, Sector compare, Corner times, Rival, Incident tracker, Session info, Pit strategy, Stint planner, Pit rejoin, Virtual energy, Tyre advisor, Tyre data, Delta bar, In-Car Setup, Weather forecast and Performance monitor. Modern: condensed figures, slanted chips and an accent slash. Professional: each part on its own rounded tile, the header a bar of its own, car numbers on the class colour. Start lights, shift lights, flags, spotter and the other signal overlays look the same in every design. Changing it brings Standings and Relative along too; afterwards either can be set apart under Layout → Look',
  },
  {
    key: 'font',
    label: 'Overlay font',
    type: 'select',
    default: 'design',
    options: [...FONTS.map((f): [string, string] => [f.id, f.label]), ['custom', 'Custom (type a font name)']],
    help: 'Every overlay uses it; the settings window keeps its own font',
    group: 'Text',
  },
  {
    key: 'fontFit',
    label: 'Keep overlay sizes when changing font',
    type: 'bool',
    default: true,
    help: 'Every font takes the same room, so overlays keep their size',
    group: 'Text',
  },
  { key: 'fontFamily', when: (v) => v.font === 'custom', label: 'Custom font', type: 'text', default: STANDARD_FONT, help: 'Any font installed on this PC, e.g. Arial Narrow; list a few, separated by commas', group: 'Text' },
  { key: 'fontSize', label: 'Base font size', type: 'number', default: 13, min: 8, max: 32, step: 0.5, unit: 'px', group: 'Text' },
  { key: 'fontWeight', label: 'Font weight', type: 'select', default: '500', options: [['400', 'Regular'], ['500', 'Medium'], ['600', 'Semi bold'], ['700', 'Bold']], group: 'Text' },
  { key: 'textColor', label: 'Text', type: 'color', default: '#f2f4f8', group: 'Colours' },
  { key: 'dimColor', label: 'Secondary text', type: 'color', default: '#98a2b3', group: 'Colours' },
  { key: 'background', label: 'Background', type: 'color', default: '#0b0e13', group: 'Colours' },
  { key: 'headerBackground', label: 'Header background', type: 'color', default: '#161b24', group: 'Colours' },
  { key: 'accent', label: 'Accent', type: 'color', default: '#ff3d57', group: 'Colours' },
  { key: 'playerColor', label: 'Your car highlight', type: 'color', default: '#ffd84d', group: 'Colours' },
  { key: 'mapPlayerOwn', label: 'Your car on the track map: a colour of its own', type: 'bool', default: false, group: 'Colours', help: 'Off: the highlight colour above. A track map can still pick its own in its settings' },
  { key: 'mapPlayerColor', when: (v) => v.mapPlayerOwn === true, label: 'Your car on the track map', type: 'color', default: '#ffd84d', group: 'Colours' },
  { key: 'lapAheadColor', label: 'Car a lap ahead of you', type: 'color', default: '#ff7a7a', group: 'Colours' },
  { key: 'lapBehindColor', label: 'Car a lap behind you', type: 'color', default: '#6cb4ff', group: 'Colours' },
  { key: 'pitColor', label: 'Car in pits', type: 'color', default: '#7d8593', group: 'Colours' },
  { key: 'bestColor', label: 'Fastest lap', type: 'color', default: '#c27bff', group: 'Colours' },
  { key: 'goodColor', label: 'Gaining / good', type: 'color', default: '#3ddc84', group: 'Colours' },
  {
    key: 'sessionBadge',
    label: 'Session badge in headers (RACE, PRACTICE…)',
    type: 'select',
    default: 'accent',
    options: [
      ['accent', 'Accent colour for every session'],
      ['type', 'By session: race accent, qualifying fastest lap, practice gaining / good'],
    ],
    group: 'Colours',
  },
  { key: 'badColor', label: 'Losing / warning', type: 'color', default: '#ff5c5c', group: 'Colours' },
  { key: 'warnColor', label: 'Caution', type: 'color', default: '#ffb020', group: 'Colours' },
  { key: 'backgroundOpacity', label: 'Background opacity (all overlays)', type: 'number', default: 80, min: 0, max: 100, unit: '%', group: 'Transparency' },
  {
    key: 'frosted',
    label: 'Frosted glass background',
    type: 'bool',
    default: false,
    group: 'Transparency',
    help: 'Every overlay’s background as frosted glass: a milky veil with a fine grain and a light edge. Its see-through-ness is the background opacity above. Low CPU: drawn once, it costs no more than a plain background',
  },
  { key: 'frost', when: (v) => v.frosted === true, label: 'Frost', type: 'number', default: 50, min: 0, max: 100, unit: '%', group: 'Transparency', help: 'How milky the glass is' },
  { key: 'overlayOpacity', label: 'Overlay opacity (all overlays)', type: 'number', default: 100, min: 10, max: 100, unit: '%', group: 'Transparency' },
  { key: 'radius', label: 'Corner radius', type: 'number', default: 6, min: 0, max: 24, unit: 'px', group: 'Shape' },
  { key: 'rowAlt', label: 'Alternate row shading', type: 'number', default: 4, min: 0, max: 30, unit: '%', group: 'Shape' },
  { key: 'rowPadding', label: 'Row padding', type: 'number', default: 0.22, min: 0, max: 1, step: 0.02, unit: 'em', group: 'Shape' },
  { key: 'border', label: 'Outline', type: 'bool', default: true, group: 'Shape' },
  { key: 'appAccentOwn', label: 'Settings window: an accent colour of its own', type: 'bool', default: false, group: 'Settings window', help: 'Off: the overlays’ accent colour. On: buttons, tabs and highlights in this window take their own' },
  { key: 'appAccent', when: (v) => v.appAccentOwn === true, label: 'Settings window accent', type: 'color', default: '#3d8bff', group: 'Settings window' },
  { key: 'shadow', label: 'Text shadow (better on bright scenes)', type: 'bool', default: true, group: 'Shape', help: 'Low CPU: no measurable difference on or off' },
];

/** The theme's values, with the font choice worked out: themes saved before the font list
 *  existed keep a font they typed in (as "custom"). */
/** The design picked under Theme → Design. */
export type Design = 'classic' | 'modern' | 'pro';
export function designOf(theme: Values | undefined): Design {
  const d = theme?.design;
  return d === 'modern' || d === 'pro' ? d : 'classic';
}

/** The class an overlay that follows the design gets for it (none for classic). */
export function designClass(d: Design): string {
  return d === 'modern' ? 'mod' : d === 'pro' ? 'pro' : '';
}

export function themeValues(stored: Values | undefined): Values {
  const t = merge(THEME, stored);
  if (stored?.font == null && typeof stored?.fontFamily === 'string' && stored.fontFamily.trim() && stored.fontFamily !== STANDARD_FONT) t.font = 'custom';
  return t;
}

/** How much bigger or smaller a font's text is drawn so it takes the room the standard
 *  font's does (from Apex Commentator): the width of typical overlay text and how tall its
 *  letters are, the tighter of the two (a wide font is made smaller to fit the columns, a
 *  small one bigger as far as its letters fit the rows), and the standard font's line spacing
 *  as a multiple of this font's size, so rows keep their height. Measured once the font has
 *  loaded; null until then. */
type Fit = { size: number; line: number | null; ex: number | null };
const fits = new Map<string, Fit | null>();
const SAMPLE = 'P12 Hamilton L. VERSTAPPEN Norris 1:23.456 +12.345 GAP INT LAP 14 / 30 Leader';

function measureFit(family: string, stretch: string): Fit {
  const c = document.createElement('canvas').getContext('2d');
  if (!c) return { size: 1, line: null, ex: null };
  const size = (fam: string, st: string) => {
    c.font = `${st === 'condensed' ? 'condensed ' : ''}700 100px ${fam}`;
    const m = c.measureText(SAMPLE);
    // Capitals, digits and descenders: how tall the letters are.
    const g = c.measureText('HQgjpy0189');
    // x-height, as a share of the font size (what font-size-adjust works from).
    const x = c.measureText('x').actualBoundingBoxAscent / 100 || null;
    return {
      x,
      w: m.width,
      h: (g.actualBoundingBoxAscent || 0) + (g.actualBoundingBoxDescent || 0) || null,
      line: ((m.fontBoundingBoxAscent || 0) + (m.fontBoundingBoxDescent || 0)) / 100 || null,
    };
  };
  const std = size(STANDARD_FONT, 'normal');
  const mine = size(family, stretch);
  if (!mine.w || !std.w) return { size: 1, line: null, ex: null };
  let k = std.w / mine.w;
  if (std.h && mine.h) k = Math.min(k, std.h / mine.h);
  k = Math.round(Math.min(1.5, Math.max(0.6, k)) * 1000) / 1000;
  // Only the letters are drawn k times as big (font-size-adjust: the x-height k times this
  // font's own), so everything sized in em (rows, columns, padding) keeps its size; lines
  // are spaced as the standard font's.
  return { size: k, line: std.line ? Math.round(std.line * 1000) / 1000 : null, ex: mine.x ? Math.round(k * mine.x * 1000) / 1000 : null };
}

/** Size the overlay text of `el` to fit (see `fits`), now or once the font has loaded. */
function fitFont(el: HTMLElement, id: string, family: string, stretch: string) {
  const set = (f: Fit) => {
    if (f.ex) el.style.setProperty('--fsa', String(f.ex));
    else el.style.removeProperty('--fsa');
    if (f.line) el.style.setProperty('--lh', String(f.line));
    else el.style.removeProperty('--lh');
  };
  const key = `${id}|${family}|${stretch}`;
  const known = fits.get(key);
  if (known) return set(known);
  set({ size: 1, line: null, ex: null });
  if (known === null) return; // still loading
  fits.set(key, null);
  const first = family.split(',')[0].trim();
  const loading = typeof document !== 'undefined' && document.fonts ? Promise.all([400, 600, 700].map((w) => document.fonts.load(`${w} 40px ${first}`))) : Promise.resolve();
  loading
    .catch(() => undefined)
    .then(() => {
      const f = measureFit(family, stretch);
      fits.set(key, f);
      // Only if this font is still the one in use.
      if (el.dataset.fontKey === key) set(f);
    });
}

/** CSS font family and width for the overlays. */
/** Each design's own typeface, all bundled and all with digits of one width (times and gaps
 *  that change every frame do not shift about): Classic is a broadcast timing screen in Titillium
 *  Web, Modern a pit wall in Archivo Narrow (with Barlow Condensed figures), Professional an
 *  engineer's data sheet in IBM Plex Sans Condensed. */
const DESIGN_FONT: Record<Design, string> = { classic: 'titillium-web', modern: 'archivo-narrow', pro: 'ibm-plex-sans-condensed' };

export function overlayFont(t: Values): { family: string; stretch: string } {
  const id = t.font === 'design' || t.font == null ? DESIGN_FONT[designOf(t)] : t.font;
  const f = FONTS.find((x) => x.id === id);
  if (f) return { family: withCjk(f.family), stretch: f.stretch ?? 'normal' };
  return { family: withCjk((t.fontFamily as string) || STANDARD_FONT), stretch: 'normal' };
}

/** Windows' Japanese, Chinese and Korean fonts, for names the chosen font has no letters for. */
const CJK = "'Yu Gothic UI', 'Meiryo UI', 'Microsoft YaHei UI', 'Microsoft JhengHei UI', 'Malgun Gothic'";

function withCjk(family: string): string {
  // Before the generic families at the end, so they're tried ahead of the browser's own pick.
  const tail = family.match(/(,\s*(system-ui|sans-serif|serif|monospace))+\s*$/);
  if (!tail) return `${family}, ${CJK}, sans-serif`;
  return `${family.slice(0, tail.index)}, ${CJK}${tail[0]}`;
}

/** A built-in theme. `sponsored`: a team or league we sponsor (listed under "Sponsored by Us"), with its
 *  logo (an image in /assets/teams) as the card's picture. */
type Preset = { name: string; values: Values; sponsored?: boolean; logo?: string };

/** Built-in colour themes. Only colours are set; fonts and shapes are left as they are. */
export const PRESETS: Preset[] = [
  { name: 'Apex Overlays (default)', values: {} },
  {
    name: 'Midnight Blue',
    values: { background: '#070b14', headerBackground: '#0f1830', textColor: '#e9f0ff', dimColor: '#8ea0c4', accent: '#3d8bff', playerColor: '#7cf2ff', bestColor: '#c27bff', goodColor: '#40e0a0', badColor: '#ff6b81', lapAheadColor: '#ff8fa3', lapBehindColor: '#7fb2ff' },
  },
  {
    name: 'Racing Green',
    values: { background: '#07110c', headerBackground: '#0f2218', textColor: '#ecf7f0', dimColor: '#8fb09c', accent: '#1fbf62', playerColor: '#f4d35e', bestColor: '#c27bff', goodColor: '#5ee08f', badColor: '#ff6b6b', lapAheadColor: '#ff8a80', lapBehindColor: '#80c8ff' },
  },
  {
    name: 'Papaya',
    values: { background: '#121212', headerBackground: '#1d1d1d', textColor: '#f7f3ee', dimColor: '#a8a29a', accent: '#ff8000', playerColor: '#47c7fc', bestColor: '#c27bff', goodColor: '#3ddc84', badColor: '#ff5c5c', lapAheadColor: '#ff9e80', lapBehindColor: '#47c7fc' },
  },
  {
    name: 'Rosso',
    values: { background: '#140608', headerBackground: '#2a0b10', textColor: '#fff1f1', dimColor: '#c39b9f', accent: '#e10600', playerColor: '#ffd700', bestColor: '#c27bff', goodColor: '#4cd98a', badColor: '#ff7070', lapAheadColor: '#ff9a9a', lapBehindColor: '#8ec5ff' },
  },
  {
    name: 'Monochrome',
    values: { background: '#0c0c0c', headerBackground: '#1a1a1a', textColor: '#f5f5f5', dimColor: '#9a9a9a', accent: '#ffffff', playerColor: '#ffffff', bestColor: '#d0d0d0', goodColor: '#e0e0e0', badColor: '#8a8a8a', lapAheadColor: '#bdbdbd', lapBehindColor: '#bdbdbd', pitColor: '#6a6a6a', warnColor: '#d0d0d0' },
  },
  {
    name: 'High Contrast',
    values: { background: '#000000', headerBackground: '#000000', textColor: '#ffffff', dimColor: '#d0d0d0', accent: '#ffe600', playerColor: '#ffe600', bestColor: '#ff4dff', goodColor: '#00ff6a', badColor: '#ff3b3b', lapAheadColor: '#ff6b6b', lapBehindColor: '#4dc3ff', backgroundOpacity: 92, shadow: false },
  },
  // Sponsored by Us: each team's three colours as background, accent (header line, badges) and
  // your-car highlight, with text and status colours chosen to stay readable on them.
  {
    name: 'Gassed Up Motorsports',
    sponsored: true,
    logo: '/assets/teams/gassed-up-motorsports.png',
    values: { background: '#3e424d', headerBackground: '#30333b', textColor: '#ffffff', dimColor: '#bcc1cc', accent: '#01fddc', playerColor: '#ffb400', bestColor: '#d08cff', goodColor: '#3ddc84', badColor: '#ff5c5c', lapAheadColor: '#ff8a8a', lapBehindColor: '#7cc0ff' },
  },
  {
    name: 'VCR',
    sponsored: true,
    logo: '/assets/teams/vcr.png',
    values: { background: '#000000', headerBackground: '#14110a', textColor: '#ffffff', dimColor: '#a8a8a8', accent: '#e9b949', playerColor: '#e9b949', bestColor: '#c27bff', goodColor: '#3ddc84', badColor: '#ff5c5c', lapAheadColor: '#ff8a8a', lapBehindColor: '#6cb4ff' },
  },
  {
    name: 'JWB',
    sponsored: true,
    logo: '/assets/teams/jwb.png',
    values: { background: '#271831', headerBackground: '#1c1024', textColor: '#ffffff', dimColor: '#c4b6d0', accent: '#ffb400', playerColor: '#ffb400', bestColor: '#e08cff', goodColor: '#3ddc84', badColor: '#ff6b6b', lapAheadColor: '#ff8a8a', lapBehindColor: '#7cc0ff' },
  },
  {
    // Black, lime green and grey.
    name: 'Nimbus Motorsport',
    sponsored: true,
    logo: '/assets/teams/nimbus-motorsport.png',
    values: { background: '#000000', headerBackground: '#121410', textColor: '#ffffff', dimColor: '#a5a5a5', accent: '#85ff00', playerColor: '#85ff00', bestColor: '#c27bff', goodColor: '#85ff00', badColor: '#ff5c5c', lapAheadColor: '#ff8a8a', lapBehindColor: '#7cc0ff' },
  },
  {
    name: 'Light',
    values: { background: '#f5f7fa', headerBackground: '#e4e8ef', textColor: '#11161d', dimColor: '#5b6472', accent: '#e10600', playerColor: '#b07a00', bestColor: '#8a2be2', goodColor: '#0f9d58', badColor: '#d93025', lapAheadColor: '#c62828', lapBehindColor: '#1565c0', pitColor: '#8a8f98', warnColor: '#c77700', backgroundOpacity: 88, shadow: false },
  },
];

export function rgb(hex: string): [number, number, number] | null {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [n >> 16, (n >> 8) & 255, n & 255];
}

export function rgba(hex: string, alpha: number): string {
  const c = rgb(hex);
  return c ? `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${alpha})` : hex;
}

/** Mix two hex colours: t=0 → a, t=1 → b. */
export function mix(a: string, b: string, t: number): string {
  const x = rgb(a);
  const y = rgb(b);
  if (!x || !y) return a;
  return `#${x.map((v, i) => Math.round(v + (y[i] - v) * t).toString(16).padStart(2, '0')).join('')}`;
}

/** WCAG relative luminance (0 = black, 1 = white). */
function luminance(c: [number, number, number]): number {
  const [r, g, b] = c.map((v) => {
    const x = v / 255;
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Readable text colour on a coloured background: white unless it would be hard to read (e.g. on yellow). */
const onColors = new Map<string, string>();

/** Dark or light text, whichever reads better on `hex` (cached: overlays ask every frame). */
export function onColor(hex: string, dark = '#0b0e13', light = '#ffffff'): string {
  // The usual dark / light pair is looked up by the colour alone (no key string to build).
  const plain = dark === '#0b0e13' && light === '#ffffff';
  const key = plain ? hex : `${hex}|${dark}|${light}`;
  let v = onColors.get(key);
  if (v === undefined) {
    const c = rgb(hex);
    v = !c || 1.05 / (luminance(c) + 0.05) >= 3 ? light : dark;
    if (onColors.size > 500) onColors.clear();
    onColors.set(key, v);
  }
  return v;
}

export function isLight(hex: string): boolean {
  const c = rgb(hex);
  return !!c && 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] > 150;
}

export function applyTheme(stored: Values | undefined, el: HTMLElement, overrides: { scale?: number; bgOpacity?: number; opacity?: number; fontSize?: number } = {}) {
  const t = themeValues(stored);
  const s = el.style;
  const bgOpacity = overrides.bgOpacity != null && overrides.bgOpacity >= 0 ? overrides.bgOpacity : (t.backgroundOpacity as number);
  const text = t.textColor as string;
  const font = overlayFont(t);
  s.setProperty('--font', `'Twemoji Country Flags', ${font.family}`);
  s.setProperty('--font-stretch', font.stretch);
  // Text sized so a font takes the standard font's room (the overlay keeps its size).
  if (t.fontFit !== false && t.font !== 'standard') {
    el.dataset.fontKey = `${t.font}|${font.family}|${font.stretch}`;
    fitFont(el, t.font as string, font.family, font.stretch);
  } else {
    delete el.dataset.fontKey;
    s.removeProperty('--fsa');
    s.removeProperty('--lh');
  }
  // This overlay's own text size (0: the theme's), times its scale.
  const size = overrides.fontSize && overrides.fontSize > 0 ? overrides.fontSize : (t.fontSize as number);
  s.setProperty('--font-size', `${(size * (overrides.scale ?? 100)) / 100}px`);
  s.setProperty('--weight', t.fontWeight as string);
  s.setProperty('--text', text);
  s.setProperty('--dim', t.dimColor as string);
  s.setProperty('--bg', rgba(t.background as string, bgOpacity / 100));
  s.setProperty('--bg-solid', t.background as string);
  // A see-through background takes the header strip with it (otherwise it is a touch stronger).
  s.setProperty('--header', rgba(t.headerBackground as string, bgOpacity <= 0 ? 0 : Math.min(1, bgOpacity / 100 + 0.1)));
  s.setProperty('--accent', t.accent as string);
  s.setProperty('--player', t.playerColor as string);
  s.setProperty('--player-bg', rgba(t.playerColor as string, 0.16));
  s.setProperty('--lap-ahead', t.lapAheadColor as string);
  s.setProperty('--lap-behind', t.lapBehindColor as string);
  s.setProperty('--pit', t.pitColor as string);
  s.setProperty('--best', t.bestColor as string);
  s.setProperty('--good', t.goodColor as string);
  s.setProperty('--bad', t.badColor as string);
  s.setProperty('--warn', t.warnColor as string);
  // The session badge in headers: the accent for every session, or a colour per session type.
  const byType = t.sessionBadge === 'type';
  const qual = (byType ? t.bestColor : t.accent) as string;
  const practice = (byType ? t.goodColor : t.accent) as string;
  s.setProperty('--sess-qual', qual);
  s.setProperty('--sess-practice', practice);
  s.setProperty('--on-sess-qual', onColor(qual));
  s.setProperty('--on-sess-practice', onColor(practice));
  // Text drawn on top of theme colours (badges, banners) stays readable with bright accents.
  for (const [v, key] of [['accent', 'accent'], ['best', 'bestColor'], ['good', 'goodColor'], ['bad', 'badColor'], ['warn', 'warnColor'], ['player', 'playerColor']]) {
    s.setProperty(`--on-${v}`, onColor(t[key] as string));
  }
  s.setProperty('--radius', `${t.radius}px`);
  // Shading and outlines derive from the text colour so light themes work too.
  // Frosted glass: the rows all one, the glass showing through evenly.
  s.setProperty('--row-alt', t.frosted === true ? 'transparent' : rgba(text, (t.rowAlt as number) / 100));
  s.setProperty('--subtle', rgba(text, 0.06));
  s.setProperty('--track', rgba(text, 0.1));
  s.setProperty('--row-pad', `${t.rowPadding}em`);
  // The outline fades with the background, and goes with it, so a see-through overlay has no
  // light frame round it.
  const outline = 0.09 * Math.min(1, bgOpacity / 80);
  s.setProperty('--border', t.border && outline > 0.005 ? `1px solid ${rgba(text, outline)}` : 'none');
  s.setProperty('--shadow', t.shadow ? (isLight(t.background as string) ? '0 1px 1px rgba(255,255,255,0.6)' : '0 1px 2px rgba(0,0,0,0.8)') : 'none');
  s.setProperty('--opacity', String(((t.overlayOpacity as number) / 100) * ((overrides.opacity ?? 100) / 100)));
  frostGlass(s, t, bgOpacity);
  return t;
}

/** The fine grain of frosted glass: white noise specks (`g`: how strong, 0-1), as a picture
 *  tiled over the background. */
const grain = (g: number) =>
  `url("data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160"><filter id="n"><feTurbulence type="fractalNoise" baseFrequency="1.3" numOctaves="2" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 ${(1.4 * g).toFixed(3)} ${(-0.6 * g).toFixed(3)}"/></filter><rect width="100%" height="100%" filter="url(#n)"/></svg>`,
  )}")`;

/** Frosted glass (theme): over the background colour (at its opacity) a milky veil lighter at
 *  the top, the grain, a light edge and a sheen along the top. A page cannot blur the game behind
 *  its window (it never sees it), so no CSS blur here, which only cost time blurring nothing. */
function frostGlass(s: CSSStyleDeclaration, t: Values, bgOpacity: number) {
  if (t.frosted !== true || bgOpacity <= 0) {
    for (const v of ['--frost-image', '--frost-edge']) s.removeProperty(v);
    return;
  }
  const f = Math.max(0, Math.min(100, t.frost as number)) / 100;
  // The veil and grain fade with the background, so a clear glass stays clear.
  const k = Math.min(1, bgOpacity / 60);
  const light = isLight(t.background as string);
  const veil = (a: number) => (light ? `rgba(255,255,255,${(a * k * 1.4).toFixed(3)})` : `rgba(255,255,255,${(a * k).toFixed(3)})`);
  s.setProperty(
    '--frost-image',
    `linear-gradient(180deg, ${veil(0.09 + 0.15 * f)}, ${veil(0.06 + 0.11 * f)} 45%, ${veil(0.05 + 0.09 * f)}), ${grain((0.03 + 0.09 * f) * k)}`,
  );
  s.setProperty('--frost-edge', `inset 0 1px 0 rgba(255,255,255,${(0.08 + 0.14 * f) * k}), inset 0 0 0 1px rgba(255,255,255,${(0.04 + 0.08 * f) * k})`);
}

/** Colours for the settings window, derived from the same theme. */
export function applyUiTheme(stored: Values | undefined, el: HTMLElement) {
  const t = merge(THEME, stored);
  const bg = t.background as string;
  const text = t.textColor as string;
  const light = isLight(bg);
  const s = el.style;
  s.setProperty('--bg', light ? mix(bg, '#000000', 0.03) : mix(bg, '#000000', 0.15));
  s.setProperty('--panel', light ? '#ffffff' : mix(bg, text, 0.05));
  s.setProperty('--panel-2', light ? mix(bg, '#000000', 0.05) : mix(bg, text, 0.09));
  s.setProperty('--line', light ? mix(bg, '#000000', 0.12) : mix(bg, text, 0.15));
  s.setProperty('--text', text);
  s.setProperty('--dim', t.dimColor as string);
  const accent = (t.appAccentOwn === true ? t.appAccent : t.accent) as string;
  s.setProperty('--accent', accent);
  s.setProperty('--good', t.goodColor as string);
  s.setProperty('--bad', t.badColor as string);
  s.setProperty('--accent-text', onColor(accent));
  s.setProperty('--shade', light ? 'rgba(20, 30, 45, 0.10)' : 'rgba(0, 0, 0, 0.35)');
  s.setProperty('color-scheme', light ? 'light' : 'dark');
  el.classList.toggle('ui-light', light);
}
