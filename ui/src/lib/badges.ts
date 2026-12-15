// Small badges for the settings window.

import { h } from './dom';
import type { OverlayDef } from './overlay';

/** Marks an overlay, setting or button that is for Le Mans Ultimate. */
export function lmuBadge(title = 'Le Mans Ultimate only'): HTMLElement {
  const b = h('span', 'lmu-badge', 'LMU');
  b.title = title;
  return b;
}

/** Marks an overlay that is only for iRacing. */
export function iracingBadge(): HTMLElement {
  const b = h('span', 'lmu-badge iracing-badge', 'iRacing');
  b.title = 'iRacing only';
  return b;
}

/** `el` with an LMU badge after its content. */
export function withLmuBadge<T extends HTMLElement>(el: T): T {
  el.append(lmuBadge());
  return el;
}

/** The badges for an overlay: LMU, or iRacing for one only that game has. */
export function overlayBadges(def: OverlayDef | undefined): HTMLElement[] {
  if (!def) return [];
  const game = def.game === 'iracing' ? [iracingBadge()] : def.lmu || def.game === 'lmu' ? [lmuBadge()] : [];
  return def.cpu ? [...game, cpuBadge(def.cpu)] : game;
}

const CPU_NOTE: Record<string, string> = {
  low: 'Low CPU use: hardly any load on your PC',
  moderate: 'Moderate CPU use: it updates often; fine on most PCs, but it adds up with several like it',
  high: 'High CPU use: it redraws many times a second (inputs, delta, graphs); turn it off first if your PC struggles',
};

/** How much of the PC an overlay (or a setting) takes: low, moderate or high. */
export function cpuBadge(level: 'low' | 'moderate' | 'high'): HTMLElement {
  const b = h('span', `cpu-badge cpu-${level}`, `${level === 'moderate' ? 'Moderate' : level === 'high' ? 'High' : 'Low'} CPU`);
  b.title = CPU_NOTE[level];
  return b;
}

/** The overlay works only in the other game from the one being set up (`game`: 'iracing', 'lmu' or ''). */
export function otherGameOnly(def: OverlayDef | undefined, game: string | undefined): boolean {
  return !!def?.game && (game === 'iracing' || game === 'lmu') && def.game !== game;
}
