// Contract between the overlay host page and individual overlays.

import type { Units } from './format';
import { commonFor, type SettingDef, type Values } from './settings';
import type { TopicMap, TopicName } from './types';

export interface Ctx {
  /** This overlay instance's id. */
  id: string;
  /** Merged settings (schema defaults + user values). */
  settings: Values;
  /** Merged theme values (for canvas overlays that need colours). */
  theme: Values;
  units: Units;
  latest: Partial<TopicMap>;
  send(msg: object): void;
  /** Change how often a topic is delivered (times a second; 0 = as it comes), e.g. less often while idle. */
  limit(topic: TopicName, hz: number): void;
  /** Writes a line about this overlay to the app's log file (what it did and why). */
  log?(message: string): void;
}

export interface View {
  update(topic: TopicName, data: any): void;
  /** Called every animation frame while visible (optional). */
  frame?(): void;
}

export interface OverlayDef {
  kind: string;
  name: string;
  description: string;
  topics: TopicName[];
  /** Topics wanted only with some settings on (e.g. the track map's pit rejoin marker). */
  extraTopics?: (settings: Values) => TopicName[];
  /** Default window size in CSS pixels. */
  size: [number, number];
  settings: SettingDef[];
  /** Overrides for the defaults of the common options (scale, autoHeight, ...). */
  commonDefaults?: Values;
  /** For Le Mans Ultimate: shown with an LMU badge in the settings. */
  lmu?: boolean;
  /** How much of the PC it takes while it shows (measured: each overlay alone, live race data,
   *  its page's work with drawing included): a note in the settings. */
  cpu?: 'low' | 'moderate' | 'high';
  /** Works in this game only: hidden while the other game runs, and left out of the other
   *  game's overlay list. Shown with that game's badge. */
  game?: 'lmu' | 'iracing';
  /** The app version it came in: marked NEW in the overlay list for a version after it arrives. */
  since?: string;
  /** Topics this overlay needs less often than they are sent: at most this many times a second. */
  rates?: Partial<Record<TopicName, number>>;
  /** Its look follows Theme → Design (Classic, Modern, Professional). */
  designs?: boolean;
  /** The topic its Smoothness setting (`smoothnessSetting`) caps: how often it redraws. */
  smooth?: TopicName;
  /** Has table columns, so "fit the window width to the columns" applies. */
  fitsWidth?: boolean;
  /** Drawn to fill its window (track map, radar, graphs...): the window is not fitted to it. */
  fill?: boolean;
  /** Parts of the overlay that open their settings when clicked in the editor's preview:
   *  [CSS selector, key of a setting in the section to open]. The header, class headers and
   *  table rows are covered for every overlay. */
  regions?: [string, string][];
  /** Shown for a while when something new arrives, hidden in between (its `showFor` setting,
   *  see `popupSetting`): what topic, and a key that changes when there is something new. */
  popup?: { topic: TopicName; key: (data: unknown) => string | null };
  create(root: HTMLElement, ctx: Ctx): View;
}

/** "Only for a while after …": seconds an overlay with a `popup` shows when something new
 *  arrives (0: always shown). Hidden in between, it is not drawn at all. */
export function popupSetting(what: string, group = 'Behaviour'): SettingDef {
  return {
    key: 'showFor',
    label: `Only for a while after ${what}`,
    type: 'number',
    default: 0,
    min: 0,
    max: 120,
    step: 1,
    unit: 's',
    group,
    help: `0: always shown. Otherwise it appears for this many seconds after ${what} and is hidden (and not drawn, which saves work) in between`,
  };
}

/** How often an overlay redraws: fewer times a second for less drawing work (CPU). */
export function smoothnessSetting(group: string, what: string): SettingDef {
  return {
    key: 'smoothness',
    label: 'Smoothness',
    type: 'select',
    default: '0',
    options: [
      ['0', 'As smooth as the update rate allows'],
      ['30', '30 times a second'],
      ['20', '20 times a second'],
      ['15', '15 times a second (least CPU)'],
    ],
    group,
    help: `How many times a second ${what} redraws. Fewer is less drawing work for your PC (see Monitoring → While you drive), and moves a little less smoothly. Never faster than General → Overlay update rate`,
  };
}

/** Full settings schema of an overlay: its own options plus the common ones. */
export function schemaOf(def: OverlayDef): SettingDef[] {
  return [...def.settings, ...commonFor(def.commonDefaults, def.fitsWidth, def.fill)];
}
