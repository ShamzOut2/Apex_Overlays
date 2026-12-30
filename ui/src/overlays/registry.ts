// Every overlay kind. To add an overlay: create a file exporting an
// OverlayDef and list it here — the control panel picks it up automatically.

import type { OverlayDef } from '../lib/overlay';
import { battle } from './battle';
import { databox } from './databox';
import { delta } from './delta';
import { flags } from './flags';
import { fuel } from './fuel';
import { garage61 } from './garage61';
import { brakeMarkers } from './brakeMarkers';
import { speedTrace } from './speedTrace';
import { diveAlert } from './diveAlert';
import { calls } from './calls';
import { engineer } from './engineer';
import { goals } from './goals';
import { chat } from './chat';
import { traffic } from './traffic';
import { preRace } from './preRace';
import { starts } from './starts';
import { garageCover } from './garageCover';
import { incidents } from './incidents';
import { inputGraph } from './inputGraph';
import { inputs } from './inputs';
import { monitor } from './monitor';
import { pit } from './pit';
import { relative } from './relative';
import { safety } from './safety';
import { session } from './session';
import { spotter } from './spotter';
import { standings } from './standings';
import { startLights } from './startLights';
import { forecast } from './forecast';
import { trackmap } from './trackmap';
import { tyres } from './tyres';
import { weather } from './weather';
import { laptimes } from './laptimes';
import { energy } from './energy';
import { radar } from './radar';
import { carsettings } from './carsettings';
import { tyredata } from './tyredata';
import { shiftlights } from './shiftlightsOverlay';
import { pitRejoin } from './pitRejoin';
import { cornerTimes } from './cornerTimes';
import { pitStrategy } from './pitStrategy';
import { rival } from './rival';
import { sectorCompare } from './sectorCompare';
import { stint } from './stint';

const ALL: OverlayDef[] = [relative, standings, trackmap, inputs, shiftlights, inputGraph, laptimes, cornerTimes, sectorCompare, fuel, pitRejoin, pitStrategy, stint, energy, rival, battle, traffic, goals, engineer, calls, session, flags, startLights, weather, forecast, tyres, tyredata, carsettings, databox, chat, spotter, radar, safety, delta, pit, incidents, garage61, brakeMarkers, speedTrace, diveAlert, preRace, starts, garageCover, monitor];

/** Overlays held back for now: Garage 61 comes back once the integration is ready. They are
 *  not offered, listed or opened; their code stays. */
export const HIDDEN_KINDS: string[] = [];
export const hiddenKind = (kind: string) => HIDDEN_KINDS.includes(kind);

/** The overlays offered in the settings. */
export const OVERLAYS: OverlayDef[] = ALL.filter((o) => !hiddenKind(o.kind));

export const byKind = (kind: string) => ALL.find((o) => o.kind === kind);

/** The groups overlays are listed in (the overlay list and Add overlay), in this order. */
export interface Category {
  id: string;
  name: string;
  /** A line icon: the inside of a 24 × 24 SVG drawn with the text colour. */
  icon: string;
  /** Its colour in the lists. */
  color: string;
}

export const CATEGORIES: Category[] = [
  { id: 'timing', name: 'Timing', color: '#4da3ff', icon: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M10 2h4"/>' },
  { id: 'driving', name: 'Driving', color: '#3ddc84', icon: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2.5"/><path d="M12 14.5V21M9.6 11.2 3.4 9.5M14.4 11.2l6.2-1.7"/>' },
  { id: 'track', name: 'Track & session', color: '#ffb020', icon: '<path d="M5 18.5h11a3.5 3.5 0 0 0 1-6.9l-4.6-1.3a2 2 0 0 1 .6-3.9H18a2 2 0 0 0 0-4H8a4 4 0 0 0-4 4v9.6a2.5 2.5 0 0 0 1 2z"/>' },
  { id: 'car', name: 'Car & strategy', color: '#ff6b6b', icon: '<path d="M3 13l2-5a2 2 0 0 1 1.9-1.4h10.2A2 2 0 0 1 19 8l2 5v4a1 1 0 0 1-1 1h-1.5M3 13v4a1 1 0 0 0 1 1h1.5M3 13h18"/><circle cx="7.5" cy="17.5" r="1.8"/><circle cx="16.5" cy="17.5" r="1.8"/>' },
  { id: 'garage61', name: 'Garage 61', color: '#b84dff', icon: '<path d="M3 21V9l9-6 9 6v12"/><path d="M7 21v-8h10v8M7 17h10"/>' },
  { id: 'other', name: 'Stream & tools', color: '#9aa3b5', icon: '<rect x="3" y="4" width="18" height="13" rx="2"/><path d="M8 21h8M12 17v4"/>' },
];

const CATEGORY_OF: Record<string, string> = {
  relative: 'timing', standings: 'timing', laptimes: 'timing', delta: 'timing', sectorCompare: 'timing', cornerTimes: 'timing', battle: 'timing', rival: 'timing', traffic: 'timing', goals: 'timing', engineer: 'timing', calls: 'car',
  inputs: 'driving', inputGraph: 'driving', shiftlights: 'driving', radar: 'driving', spotter: 'driving', diveAlert: 'driving', starts: 'driving',
  trackmap: 'track', session: 'track', flags: 'track', startLights: 'track', weather: 'track', forecast: 'track', safety: 'track', incidents: 'track',
  fuel: 'car', preRace: 'car', energy: 'car', tyres: 'car', tyredata: 'car', carsettings: 'car', pit: 'car', pitRejoin: 'car', pitStrategy: 'car', stint: 'car',
  garage61: 'garage61', brakeMarkers: 'garage61', speedTrace: 'garage61',
  databox: 'other', chat: 'other', garageCover: 'other', monitor: 'other',
};

/** An overlay kind's group. */
export const categoryOf = (kind: string): Category => CATEGORIES.find((c) => c.id === (CATEGORY_OF[kind] ?? 'other')) ?? CATEGORIES[CATEGORIES.length - 1];

/** A group's icon as an element. */
export function categoryIcon(c: Category): HTMLElement {
  const s = document.createElement('span');
  s.className = 'cat-icon';
  s.style.setProperty('--cat', c.color);
  s.innerHTML = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${c.icon}</svg>`;
  return s;
}
