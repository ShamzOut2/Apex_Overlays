// Control panel state: a local copy of the config that is pushed to the
// core (debounced) whenever the user edits something.

import { Client } from '../lib/client';
import { reportErrors } from '../lib/errors';
import type { Bookmark, ControllerDevice, ControllerPress, Config, Garage61, RivalData, Monitor, Player, ScreenMonitor, Session, Standings, Status, TopicName, TrackMap, UpdateState, VrState, StintPlanLive } from '../lib/types';

export const state = {
  config: null as Config | null,
  status: null as Status | null,
  session: null as Session | null,
  standings: null as Standings | null,
  garage61: null as Garage61 | null,
  trackmap: null as TrackMap | null,
  player: null as Player | null,
  update: null as UpdateState | null,
  monitor: null as Monitor | null,
  monitors: null as ScreenMonitor[] | null,
  vr: null as VrState | null,
  /** Bookmarked moments and the rival data (Race control). */
  bookmarks: null as { list: Bookmark[] } | null,
  rival: null as RivalData | null,
  /** The race plan in use and this session's figures (Stint planner). */
  stintplan: null as StintPlanLive | null,
  /** The last track you were at (kept once the session ends), for settings saved per track. */
  lastTrack: null as { trackId: number; trackName: string; connected: boolean } | null,
  /** Wheel and button box buttons (desktop app): the last press, the devices found. */
  controller: null as ControllerPress | null,
  controllers: null as ControllerDevice[] | null,
};

type Listener = (topic: TopicName) => void;
const listeners: Listener[] = [];
export const listen = (fn: Listener) => listeners.push(fn);

let timer = 0;
let lastSent = '';

/** Key-order independent JSON (the core stores free-form settings with sorted keys). */
export function canon(v: unknown): string {
  if (Array.isArray(v)) return `[${v.map(canon).join(',')}]`;
  if (v && typeof v === 'object') {
    return `{${Object.keys(v)
      .sort()
      .map((k) => `${JSON.stringify(k)}:${canon((v as Record<string, unknown>)[k])}`)
      .join(',')}}`;
  }
  return JSON.stringify(v) ?? 'null';
}

export const client = new Client((t, d) => {
  if (t === 'config') {
    const json = canon(d);
    // Ignore the echo of our own save and anything arriving while an edit is pending.
    if (json === lastSent || timer) return;
    lastSent = json;
    state.config = d as Config;
  } else {
    (state as Record<string, unknown>)[t] = d;
  }
  listeners.forEach((l) => l(t));
});
reportErrors(client, () => 'settings');
client.subscribe('config', 'status', 'session', 'update', 'vr', 'monitors');

/** Live data only some pages show: received only while one of them is open. */
const PAGE_TOPICS: Record<string, TopicName[]> = { leagues: ['standings'], racecontrol: ['standings', 'bookmarks', 'rival'], general: ['trackmap', 'monitor', 'controller', 'controllers', 'simhub'], garage61: ['garage61'], planner: ['stintplan'] };

/** The newest data of a topic this page does not otherwise watch, fetched once (the app sends
 *  the latest on subscribing): e.g. your car's position for a button, without receiving it 60
 *  times a second all the time. Null if nothing comes within `ms`. */
export function fetchOnce<T>(topic: TopicName, ms = 1500): Promise<T | null> {
  const watched = new Set(Object.values(PAGE_TOPICS).flat());
  return new Promise((resolve) => {
    let done = false;
    const on: Listener = (t) => {
      if (t === topic) finish((state as Record<string, unknown>)[t] as T);
    };
    const finish = (v: T | null) => {
      if (done) return;
      done = true;
      listeners.splice(listeners.indexOf(on), 1);
      if (!watched.has(topic)) client.unsubscribe(topic);
      resolve(v);
    };
    listen(on);
    client.subscribe(topic);
    setTimeout(() => finish(null), ms);
  });
}

export function pageTopics(page: string) {
  const want = new Set(PAGE_TOPICS[page] ?? []);
  const all = new Set(Object.values(PAGE_TOPICS).flat());
  client.unsubscribe(...[...all].filter((t) => !want.has(t)));
  client.subscribe(...want);
}

/** Called after settings are sent to be saved (e.g. the "saved" pit board). */
const savedListeners: (() => void)[] = [];
export const onSaved = (fn: () => void) => savedListeners.push(fn);

/** `quiet`: saved without the "saved" sign (the app noting something for itself, not a change
 *  you made). */
export function save(immediate = false, quiet = false) {
  clearTimeout(timer);
  const send = () => {
    timer = 0;
    if (!state.config) return;
    const json = canon(state.config);
    // Nothing changed (a redraw saving what is already saved): no "saved".
    const changed = json !== lastSent;
    lastSent = json;
    client.send({ op: 'setConfig', config: state.config });
    if (changed && !quiet) savedListeners.forEach((f) => f());
  };
  if (immediate) send();
  else timer = window.setTimeout(send, 250);
}

export function uid(prefix: string): string {
  return `${prefix}-${Math.random().toString(36).slice(2, 7)}`;
}

export function download(name: string, data: unknown) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' }));
  a.download = name;
  a.click();
  URL.revokeObjectURL(a.href);
}

export function upload(): Promise<unknown> {
  return new Promise((resolve, reject) => {
    const i = document.createElement('input');
    i.type = 'file';
    i.accept = '.json,application/json';
    i.onchange = async () => {
      try {
        resolve(JSON.parse(await i.files![0].text()));
      } catch (e) {
        reject(e);
      }
    };
    i.click();
  });
}
