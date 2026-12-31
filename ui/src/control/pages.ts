import { otherGameOnly, overlayBadges, withLmuBadge } from '../lib/badges';
import { h, text } from '../lib/dom';
import * as f from '../lib/format';
import { commonFor, merge, type SettingDef, SHOW_WHEN, type Values, showWhenOf, type TrackValues, trackValue } from '../lib/settings';
import { essentials, isFolded, masterOf, type SettingNode, sectionOf, setFolded, type Tab, TABS, tabOf, tree } from './sections';
import { applyUiTheme, PRESETS, THEME, themeValues } from '../lib/theme';
import type { Garage61, OverlayInstance, Player, SavedLayout, ScreenMonitor, SimhubState } from '../lib/types';
import { byKind, CATEGORIES, categoryIcon, categoryOf, hiddenKind, OVERLAYS } from '../overlays/registry';
import { CHOICES, field, form } from './form';
import { buttonInput, hotkeyInput } from './hotkey';
import { releaseHistory } from './releaseNotes';
import { newBadge, showWhatsNew, startTour } from './whatsNew';
import { STATS } from '../lib/monitorStats';
import { client, download, fetchOnce, listen, save, state, uid, upload } from './state';
import { pageActions } from './chrome';

export type Page = { id: string; title: string; render(el: HTMLElement): void };

export const card = (title: string, ...children: (Node | string)[]) => {
  const c = h('section', 'card');
  c.append(h('h2', '', title), ...children);
  return c;
};

export const button = (label: string, onClick: () => void, cls = '') => {
  const b = h('button', cls, label);
  b.onclick = (e) => {
    e.preventDefault();
    onClick();
  };
  return b;
};

export const overlayUrl = (id: string) => `${location.origin}/o/${encodeURIComponent(id)}`;

let selected = '';
/** Overlays listed in the settings: not internal ones, nor ones only the other game has. */
const listed = (o: OverlayInstance) => !hiddenKind(o.kind) && !otherGameOnly(byKind(o.kind), state.config?.layoutGame);

/** Shared files: one overlay, or a whole layout (overlays + theme). No personal data. */
export type SharedOverlay = Pick<OverlayInstance, 'kind' | 'name' | 'enabled' | 'x' | 'y' | 'width' | 'height' | 'settings'>;
interface ShareFile {
  apexOverlays: 'overlay' | 'layout';
  version: string;
  /** A saved layout's name and the session types it is used for. */
  name?: string;
  sessions?: string[];
  /** The car classes and cars it is for. */
  classes?: string[];
  cars?: string[];
  overlays: SharedOverlay[];
  theme?: Record<string, unknown>;
}

/** Session types a layout can be switched to automatically (id, button, name). */
const SESSION_TYPES: [string, string, string][] = [
  ['practice', 'P', 'Practice'],
  ['qualifying', 'Q', 'Qualifying'],
  ['warmup', 'W', 'Warmup'],
  ['race', 'R', 'Race'],
];

/** Questions for the race engineer (the same as actions::QUESTIONS in crates/core). */
const ENGINEER_QUESTIONS: [string, string][] = [
  ['position', 'my position'],
  ['gaps', 'the gaps ahead and behind'],
  ['ahead', 'who is ahead'],
  ['behind', 'who is behind'],
  ['fuel', 'fuel'],
  ['laps', 'laps or time left'],
  ['lastLap', 'my last lap'],
  ['best', 'my best lap'],
  ['pit', 'when to pit'],
  ['rejoin', 'where I would rejoin'],
  ['weather', 'the weather'],
  ['incidents', 'my incidents'],
  ['traffic', 'traffic'],
  ['undercut', 'the undercut'],
  ['coach', 'where I am losing time'],
  ['goals', 'my goals'],
  ['briefing', 'for the race briefing'],
  ['repeat', 'to say that again'],
];

/** Car classes a layout can be for (the same list as CAR_CLASSES in crates/core/src/config.rs). */
const CAR_CLASSES: [string, string][] = [
  ['gt3', 'GT3'],
  ['gt4', 'GT4'],
  ['tcr', 'TCR'],
  ['gtp', 'GTP / Hypercar'],
  ['lmp2', 'LMP2'],
  ['lmp3', 'LMP3'],
  ['gte', 'GTE'],
  ['cup', 'Porsche Cup'],
  ['mx5', 'MX-5'],
  ['formula', 'Formula / open wheel'],
  ['stock', 'Stock cars / oval'],
];
const className = (c: string) => CAR_CLASSES.find(([id]) => id === c)?.[1] ?? c;

/** What a layout is for, in short ("GT3, GT4 · BMW M4 GT3"), or '' for any car. */
function carsSummary(l: SavedLayout) {
  return [...(l.classes ?? []).map(className), ...(l.cars ?? [])].join(', ');
}

/** Same cars and classes (in any order, any case): layouts that share them share session types too. */
const sameCars = (a: SavedLayout, b: SavedLayout) => {
  const key = (l: SavedLayout) => [...(l.classes ?? []), ...(l.cars ?? []).map((c) => `car:${c.toLowerCase()}`)].sort().join('|');
  return key(a) === key(b);
};

/** Pick the car classes and cars a layout is used for. */
function layoutCarsDialog(l: SavedLayout, done: () => void) {
  const back = h('div', 'modal-back');
  const dlg = h('div', 'modal cars-dialog');
  const close = () => {
    back.remove();
    done();
  };
  back.onclick = (e) => {
    if (e.target === back) close();
  };
  l.classes ??= [];
  l.cars ??= [];
  const head = h('div', 'modal-head');
  head.append(h('h2', '', `Cars for “${l.name}”`), button('✕', close, 'subtle'));
  const body = h('div', 'cars-body');
  const draw = () => {
    body.replaceChildren();
    // The app's car classes: tick as many as the layout is for.
    const chips = h('div', 'cars-chips');
    for (const [id, name] of CAR_CLASSES) {
      const on = l.classes!.includes(id);
      chips.append(
        button(
          name,
          () => {
            l.classes = on ? l.classes!.filter((c) => c !== id) : [...l.classes!, id];
            save(true);
            draw();
          },
          `chip-pick${on ? ' on' : ''}`,
        ),
      );
    }
    body.append(h('h3', '', 'Car classes'), chips);
    // The car you are in now: one click for it, or for the game's own name for its class.
    const sess = state.session;
    const car = sess?.connected ? (sess.playerCar ?? '') : '';
    const cls = sess?.connected ? (sess.playerClass ?? '') : '';
    const known = sess?.playerCarClass ?? null;
    body.append(h('h3', '', 'Particular cars and classes'));
    if (car) {
      const now = h('div', 'cars-now');
      now.append(h('span', 'dim', `You are in the ${car}${cls ? ` (${cls})` : ''}${known && className(known).toLowerCase() !== cls.toLowerCase() ? `, a ${className(known)} car` : ''}.`));
      const acts = h('div', 'toolbar');
      if (!l.cars!.some((c) => c.toLowerCase() === car.toLowerCase()))
        acts.append(
          button(`Add this car`, () => {
            l.cars!.push(car);
            save(true);
            draw();
          }),
        );
      // The game's own class name, unless it is just the app's class by another name ("GT3").
      if (cls && !l.classes!.some((c) => c.toLowerCase() === cls.toLowerCase()) && !(known && className(known).toLowerCase() === cls.toLowerCase()))
        acts.append(
          button(`Add its class “${cls}”`, () => {
            l.classes!.push(cls);
            save(true);
            draw();
          }),
        );
      if (known && !l.classes!.includes(known))
        acts.append(
          button(`Add ${className(known)}`, () => {
            l.classes!.push(known);
            save(true);
            draw();
          }),
        );
      now.append(acts);
      body.append(now);
    } else body.append(h('p', 'dim small', 'Get into a car in the game and you can add it, or its class, with one click. Or type a name below.'));
    // Typed by hand: a car or a class, as the game names it.
    const own = [...l.classes!.filter((c) => !CAR_CLASSES.some(([id]) => id === c)).map((c) => ['class', c] as const), ...l.cars!.map((c) => ['car', c] as const)];
    if (own.length) {
      const list = h('div', 'cars-list');
      for (const [kind, name] of own) {
        const row = h('div', 'cars-item');
        row.append(
          h('span', 'cars-kind', kind === 'car' ? 'Car' : 'Class'),
          h('span', '', name),
          button(
            '✕',
            () => {
              if (kind === 'car') l.cars = l.cars!.filter((c) => c !== name);
              else l.classes = l.classes!.filter((c) => c !== name);
              save(true);
              draw();
            },
            'mini subtle',
          ),
        );
        list.append(row);
      }
      body.append(list);
    }
    const add = h('div', 'cars-add');
    const input = h('input') as HTMLInputElement;
    input.placeholder = 'A car or class, as the game names it (e.g. Ferrari 296 GT3)';
    const addAs = (kind: 'car' | 'class') => () => {
      const v = input.value.trim();
      if (!v) return;
      if (kind === 'car' && !l.cars!.some((c) => c.toLowerCase() === v.toLowerCase())) l.cars!.push(v);
      if (kind === 'class' && !l.classes!.some((c) => c.toLowerCase() === v.toLowerCase())) l.classes!.push(v);
      save(true);
      draw();
    };
    add.append(input, button('Add as a car', addAs('car')), button('Add as a class', addAs('class')));
    body.append(add);
    body.append(
      h(
        'p',
        'dim small',
        'Getting into one of these cars switches to this layout. With session types ticked too (P Q W R), it is used only in those sessions. When more than one layout fits, the most particular wins: a layout for that very car, then for its class, each with the session type ahead of without. Nothing ticked here: any car.',
      ),
    );
  };
  draw();
  dlg.append(head, body);
  back.append(dlg);
  document.body.append(back);
}

/** Keeps the overlay preview fitted to the editor (one at a time). */
let previewObserver: ResizeObserver | null = null;

/** A menu to show open again after the page redraws. */
let openMenu = '';

/** Settings that hold something private (a key in a URL): never in a shared or exported file. */
const PRIVATE_SETTINGS = ['streamlabsUrl'];

/** An overlay's settings without the private ones. */
const publicSettings = (settings: OverlayInstance['settings']) => {
  const out = structuredClone(settings);
  for (const k of PRIVATE_SETTINGS) delete (out as Record<string, unknown>)[k];
  return out;
};

export const shareable = (o: OverlayInstance): SharedOverlay => ({ kind: o.kind, name: o.name, enabled: o.enabled, x: o.x, y: o.y, width: o.width, height: o.height, settings: publicSettings(o.settings) });
const fileName = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'overlay';

function exportOverlay(o: OverlayInstance) {
  const file: ShareFile = { apexOverlays: 'overlay', version: state.status?.version ?? '', overlays: [shareable(o)] };
  download(`apex-overlay-${fileName(o.name || byKind(o.kind)?.name || o.kind)}.json`, file);
}

function exportLayout() {
  const cfg = state.config!;
  const file: ShareFile = { apexOverlays: 'layout', version: state.status?.version ?? '', overlays: cfg.overlays.map(shareable), theme: structuredClone(cfg.theme) };
  download('apex-overlays-layout.json', file);
}

/** Reads a shared file; also accepts a full settings backup (its overlays and theme). */
async function readShare(): Promise<ShareFile | null> {
  let data: unknown;
  try {
    data = await upload();
  } catch {
    alert('That file could not be read.');
    return null;
  }
  const d = data as Partial<ShareFile> & { overlays?: unknown };
  if (!d || !Array.isArray(d.overlays)) {
    alert('That file is not an Apex Overlays overlay or layout.');
    return null;
  }
  const overlays = (d.overlays as SharedOverlay[]).filter((o) => o && typeof o.kind === 'string' && byKind(o.kind) && !hiddenKind(o.kind));
  if (!overlays.length) {
    alert('That file has no overlays this version of Apex Overlays knows.');
    return null;
  }
  return {
    apexOverlays: d.apexOverlays === 'overlay' ? 'overlay' : 'layout',
    version: String(d.version ?? ''),
    name: typeof d.name === 'string' ? d.name : undefined,
    sessions: Array.isArray(d.sessions) ? d.sessions.filter((x): x is string => typeof x === 'string') : undefined,
    classes: Array.isArray(d.classes) ? (d.classes as unknown[]).filter((x): x is string => typeof x === 'string').slice(0, 40) : undefined,
    cars: Array.isArray(d.cars) ? (d.cars as unknown[]).filter((x): x is string => typeof x === 'string').slice(0, 40) : undefined,
    overlays,
    theme: d.theme as Record<string, unknown> | undefined,
  };
}

export const instanceFrom = (o: SharedOverlay): OverlayInstance => {
  const d = byKind(o.kind)!;
  return {
    id: uid(o.kind),
    kind: o.kind,
    name: o.name ?? '',
    enabled: o.enabled !== false,
    x: Number.isFinite(o.x) ? o.x : 200,
    y: Number.isFinite(o.y) ? o.y : 200,
    width: o.width > 0 ? o.width : d.size[0],
    height: o.height > 0 ? o.height : d.size[1],
    settings: o.settings && typeof o.settings === 'object' ? o.settings : {},
  };
};

function copy(text: string, btn: HTMLButtonElement) {
  navigator.clipboard?.writeText(text).then(() => {
    const old = btn.textContent;
    btn.textContent = 'Copied';
    setTimeout(() => (btn.textContent = old), 1200);
  });
}

/** A small drop-down menu of actions. */
function menu(label: string, items: [string, () => void, string?][], cls = ''): HTMLElement {
  const d = h('details', `menu ${cls}`);
  const sum = h('summary', '', label);
  const pop = h('div', 'menu-pop');
  for (const [text, fn, c] of items) {
    pop.append(
      button(
        text,
        () => {
          d.open = false;
          fn();
        },
        c ?? '',
      ),
    );
  }
  d.append(sum, pop);
  return d;
}

// Close open menus when clicking elsewhere.
document.addEventListener('click', (e) => {
  // A click that redrew the page landed on an element that is gone: keep menus as they are.
  if (!(e.target as Node).isConnected) return;
  for (const d of document.querySelectorAll<HTMLDetailsElement>('details.menu[open]')) if (!d.contains(e.target as Node)) d.open = false;
});

/** Editor state that survives the page being redrawn. */
const ui = { tab: new Map<string, string>(), query: '', changedOnly: false, focus: '', listQuery: '' };
/** The General page's tab, search and filters, kept while it is drawn again. */
const gen = { tab: 'Essentials', query: '', changedOnly: false, setOnly: false };
/** Equal values; numbers within a hair (the app stores some as 32-bit floats: 6.9 comes back as
 *  6.900000095), so a setting left alone never reads as changed. */
const same = (a: unknown, b: unknown) =>
  typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-6 * Math.max(1, Math.abs(b)) : JSON.stringify(a) === JSON.stringify(b);
/** Parts of every overlay that open their settings from the preview (see OverlayDef.regions). */
const GENERIC_REGIONS: [string, string][] = [['.header', 'showHeader'], ['.class-head', 'showClassHeader'], ['.row.head', 'showColumnTitles'], ['.table .row', 'columns']];

function overlayEditor(o: OverlayInstance, rerender: () => void): HTMLElement {
  const def = byKind(o.kind)!;
  const wrap = h('div', 'editor');
  const head = h('div', 'editor-head');
  const title = h('input', 'title-input');
  title.value = o.name;
  title.placeholder = def.name;
  title.title = 'Name this overlay (handy when you have several of the same kind)';
  title.oninput = () => {
    o.name = title.value;
    save();
  };
  const enabled = h('label', 'inline');
  const cb = h('input');
  cb.type = 'checkbox';
  cb.className = 'switch';
  cb.checked = o.enabled;
  cb.onchange = () => {
    o.enabled = cb.checked;
    save();
    rerender();
  };
  enabled.append(cb, o.enabled ? ' On' : ' Off');
  const url = overlayUrl(o.id);
  const copyBtn = button('Copy OBS link', () => copy(url, copyBtn));
  copyBtn.title = `Browser source URL for OBS / streaming: ${url}`;
  const more = menu('More ▾', [
    [
      'Duplicate',
      () => {
        const c = structuredClone(o);
        c.id = uid(o.kind);
        c.name = `${o.name || def.name} copy`;
        c.x += 30;
        c.y += 30;
        state.config!.overlays.push(c);
        selected = c.id;
        save();
        rerender();
      },
    ],
    ['Export settings to a file…', () => exportOverlay(o)],
    [
      'Load settings from a file…',
      async () => {
        const f = await readShare();
        if (!f) return;
        const src = f.overlays.find((x) => x.kind === o.kind);
        if (!src) return alert(`That file has no ${def.name} overlay.`);
        o.settings = structuredClone(src.settings ?? {});
        save();
        rerender();
      },
    ],
    [
      'Reset all settings',
      () => {
        if (!confirm(`Reset every setting of ${o.name || def.name} to the default?`)) return;
        o.settings = {};
        save();
        rerender();
      },
    ],
    [
      'Delete overlay',
      () => {
        if (!confirm(`Delete ${o.name || def.name}?`)) return;
        state.config!.overlays = state.config!.overlays.filter((x) => x !== o);
        selected = '';
        save();
        rerender();
      },
      'danger',
    ],
  ]);
  // The name (editable) with what the overlay does under it; switch and actions on the right.
  const titleCol = h('div', 'editor-title');
  const titleRow = h('div', 'editor-title-row');
  titleRow.append(title, ...overlayBadges(def));
  titleCol.append(titleRow, h('p', 'dim desc', def.description));
  const headActions = h('div', 'editor-actions');
  headActions.append(enabled, copyBtn, more);
  head.append(titleCol, headActions);

  // Live preview of this overlay with its current settings.
  const preview = h('div', 'preview');
  const frame = h('iframe');
  frame.src = `${url}?preview`;
  frame.style.width = `${o.width}px`;
  frame.style.height = `${o.height}px`;
  // Scaled to fit the editor, however wide the window is.
  const fitPreview = () => {
    // The overlay as wide and tall as its content (the real window fits itself to it).
    const panel = frame.contentDocument?.querySelector<HTMLElement>('.panel');
    const w = Math.max(o.width, panel?.scrollWidth ?? 0);
    const hgt = o.height;
    frame.style.width = `${w}px`;
    const room = (preview.clientWidth || 700) - 16;
    const scale = Math.min(1, room / w, 220 / hgt);
    frame.style.transform = `scale(${scale})`;
    preview.style.height = `${Math.ceil(hgt * scale) + 16}px`;
  };
  // Content grows as data comes in: check now and then while the editor is open.
  const fitTimer = window.setInterval(() => (preview.isConnected ? fitPreview() : clearInterval(fitTimer)), 1000);
  frame.addEventListener('load', () => setTimeout(fitPreview, 300));
  fitPreview();
  previewObserver?.disconnect();
  previewObserver = new ResizeObserver(fitPreview);
  previewObserver.observe(preview);
  preview.append(frame);

  const common = commonFor(def.commonDefaults, def.fitsWidth, def.fill);
  const values = merge([...common, ...def.settings], o.settings);
  values.visibleWhen = showWhenOf(values);
  // App-wide settings shown in this overlay's settings: their value lives in the config.
  const sharedPath = (k: string) => def.settings.find((s) => s.key === k)?.shared;
  const sharedAt = (path: string): [Record<string, unknown>, string] => {
    const keys = path.split('.');
    let obj = state.config as unknown as Record<string, unknown>;
    for (const k of keys.slice(0, -1)) obj = obj[k] as Record<string, unknown>;
    return [obj, keys[keys.length - 1]];
  };
  for (const s of def.settings) {
    if (!s.shared) continue;
    const [obj, k] = sharedAt(s.shared);
    if (obj?.[k] !== undefined) values[s.key] = obj[k];
  }
  // Settings saved per track (track map orientation): these show and edit the track you are at
  // (or were last at: the map still shows it), and only before any session the overlay's own,
  // used on tracks with none. The editor is drawn again when the track changes.
  const track = state.session?.trackId ? { trackId: state.session.trackId, trackName: state.session.trackName, connected: !!state.session.connected } : state.lastTrack;
  const isPerTrack = (k: string) => !!track && !!def.settings.find((s) => s.key === k)?.perTrack;
  const trackOwn = () => ((o.settings.tracks as TrackValues | undefined) ?? {})[String(track?.trackId)] ?? {};
  for (const s of def.settings) if (isPerTrack(s.key)) values[s.key] = trackValue(values, track?.trackId, s.key);
  const shown = def.settings.map((s): SettingDef => {
    if (!s.perTrack) return s;
    const name = track?.trackName || 'this track';
    const note = track
      ? `Saved for ${name} only${track.connected ? '' : ' (the last track you were at)'}`
      : 'Saved per track: join a session to set it for that track. This is used on tracks without their own';
    return { ...s, help: s.help ? `${s.help}. ${note}` : note };
  });
  // Every setting with its tab and section; Essentials repeats the hand-picked ones.
  type Entry = { s: SettingDef; tab: Tab; section: string };
  const all: Entry[] = [...shown, ...common].map((s) => ({ s, tab: tabOf(s), section: sectionOf(s) }));
  const ess = essentials(def.kind)
    .map((k) => all.find((e) => e.s.key === k))
    .filter((e): e is Entry => !!e)
    .map((e) => ({ ...e, tab: 'Essentials' as Tab, section: 'The essentials' }));
  const entries: Entry[] = [...ess, ...all];
  const tabs = TABS.filter((t) => entries.some((e) => e.tab === t));
  let tab = (ui.tab.get(o.id) as Tab | undefined) ?? tabs[0];
  if (!tabs.includes(tab)) tab = tabs[0];
  const defOf = (k: string) => all.find((e) => e.s.key === k)?.s;
  const applies = (s: SettingDef) => !s.when || s.when(values);
  /** Differs from its default, and applies with the other choices. */
  const isChanged = (s: SettingDef) => applies(s) && !same(values[s.key], s.default);
  const changedIn = (list: Entry[]) => new Set(list.filter((e) => isChanged(e.s)).map((e) => e.s.key)).size;

  // After a change the markers and counts update; a switch or a choice can add or remove
  // other settings, so the panel is drawn again for those.
  let refresh = () => {};
  /** Stores a value where it lives (this overlay, the app's config, or this track). */
  const store = (k: string, v: unknown) => {
    values[k] = v;
    const path = sharedPath(k);
    if (path) {
      const [obj, key] = sharedAt(path);
      obj[key] = v;
    } else if (k === 'visibleWhen') {
      // One choice, stored as the three switches the overlays read.
      const sw = SHOW_WHEN.find(([id]) => id === v)?.[2];
      if (sw) {
        Object.assign(values, sw);
        o.settings = { ...o.settings, ...sw };
      }
    } else if (isPerTrack(k)) {
      const tracks = { ...((o.settings.tracks as TrackValues | undefined) ?? {}) };
      tracks[String(track!.trackId)] = { ...trackOwn(), [k]: v };
      o.settings = { ...o.settings, tracks };
    } else o.settings = { ...o.settings, [k]: v };
  };
  const onChange = (k: string, v: unknown) => {
    store(k, v);
    save();
    // The overlay list's tags (Hidden in pits…) follow "Show".
    if (k === 'visibleWhen') return rerender();
    drawTabs();
    const t = defOf(k)?.type;
    if (t === 'bool' || t === 'select') drawPanel();
    else refresh();
  };
  /** Puts settings back to their defaults, saved once. */
  const resetAll = (list: SettingDef[]) => {
    for (const s of list) if (isChanged(s)) store(s.key, structuredClone(s.default));
    save();
    if (list.some((s) => s.key === 'visibleWhen')) return rerender();
    drawTabs();
    drawPanel();
  };

  const search = h('input', 'search');
  search.type = 'search';
  search.placeholder = `Search ${def.name} settings…`;
  search.value = ui.query;
  const tabBar = h('div', 'tabs');
  const panel = h('div', 'tab-panel');

  /** Position and size, plus copying the transparency to every overlay. */
  const sizeExtras = () => {
    const geo = h('div', 'geo');
    // While the overlays show in VR, these are the VR position and size (the screen ones stay).
    const inVr = state.vr?.status === 'on';
    const screenRect = () => ({ x: o.x, y: o.y, width: o.width, height: o.height });
    for (const k of ['x', 'y', 'width', 'height'] as const) {
      const l = h('label', 'inline', { x: 'Left', y: 'Top', width: 'Width', height: 'Height' }[k]);
      const i = h('input');
      i.type = 'number';
      i.value = String(inVr ? (o.vrRect ?? o)[k] : o[k]);
      i.oninput = () => {
        const v = parseInt(i.value, 10);
        if (Number.isFinite(v)) {
          if (inVr) o.vrRect = { ...(o.vrRect ?? screenRect()), [k]: v };
          else o[k] = v;
          save();
        }
      };
      l.append(i);
      geo.append(l);
    }
    const box = h('div', 'size-extras');
    box.append(
      h('div', 'field-name', inVr ? 'Position and size in VR (pixels)' : 'Position and size (pixels)'),
      geo,
      h('p', 'dim small', 'Easier: press Edit mode at the top and drag the overlay on screen.'),
    );
    if (inVr) box.append(h('p', 'dim small', 'You are in VR: moving or resizing the overlay only changes where it is in VR. Its screen position is kept for when you leave VR.'));
    else if (o.vrRect)
      box.append(
        h('p', 'dim small', 'This overlay has its own position in VR (it was moved while in VR).'),
        button('Use the screen position in VR too', () => {
          o.vrRect = null;
          save();
        }),
      );
    box.append(
      button('Use this overlay’s transparency for every overlay', () => {
        for (const other of state.config!.overlays) other.settings = { ...other.settings, opacity: values.opacity, bgOpacity: values.bgOpacity };
        save();
      }),
    );
    return box;
  };

  // The accent line under the open tab, which glides to the tab you pick.
  const tabInd = h('span', 'tab-ind');
  let tabIndPlaced = false;
  const placeTabInd = () => {
    const sel = tabBar.querySelector<HTMLElement>('.tab.sel');
    tabInd.hidden = !sel;
    if (!sel) return;
    // The first time it is just put there; after that it slides.
    if (!tabIndPlaced) tabInd.style.transition = 'none';
    tabInd.style.left = `${sel.offsetLeft}px`;
    tabInd.style.top = `${sel.offsetTop + sel.offsetHeight - 2}px`;
    tabInd.style.width = `${sel.offsetWidth}px`;
    if (!tabIndPlaced) {
      void tabInd.offsetWidth;
      tabInd.style.transition = '';
      tabIndPlaced = true;
    }
  };
  const drawTabs = () => {
    requestAnimationFrame(placeTabInd);
    tabBar.replaceChildren(
      ...tabs.map((t) => {
        const b = button(
          t,
          () => {
            tab = t;
            ui.tab.set(o.id, t);
            ui.query = '';
            ui.changedOnly = false;
            ui.focus = '';
            search.value = '';
            drawTabs();
            drawPanel();
          },
          `tab${t === tab && !ui.query && !ui.changedOnly ? ' sel' : ''}`,
        );
        // How many settings here differ from the default.
        const n = changedIn(entries.filter((e) => e.tab === t));
        if (n) {
          const c = h('span', 'tab-count', String(n));
          c.title = n === 1 ? 'One setting here differs from the default' : `${n} settings here differ from the default`;
          b.append(c);
        }
        return b;
      }),
    );
    onlyChanged.classList.toggle('on', ui.changedOnly);
    onlyChanged.setAttribute('aria-pressed', String(ui.changedOnly));
  };

  /** A setting's row: its marker dot, indented by how deep it is nested. */
  const rowFor = (s: SettingDef, depth: number) => {
    const el = field(s, values, onChange);
    el.classList.add('sec-row');
    if (depth) {
      el.classList.add('nested');
      el.style.setProperty('--depth', String(depth));
    }
    const dot = h('span', 'chg-dot');
    dot.title = 'Changed from the default';
    el.prepend(dot);
    return el;
  };

  interface Sec {
    el: HTMLElement;
    title: string;
    list: SettingDef[];
    rows: [SettingDef, HTMLElement][];
    master: SettingDef | null;
    count: HTMLElement;
    reset: HTMLElement;
    chevron: HTMLButtonElement | null;
    hiddenNote: HTMLElement;
  }

  /**
   * A section: its title, how many of its settings are changed, Reset section, the switch that
   * turns it on and off (when it has one), a chevron folding its options away, and its
   * settings with options nested under the switch they depend on.
   */
  const sectionEl = (title: string, list: SettingDef[], opts: { nest: boolean; fold: boolean }): Sec => {
    const el = h('section', 'sec');
    const head = h('div', 'sec-head');
    const titles = h('div', 'sec-titles');
    const name = h('div', 'sec-title-row');
    name.append(h('span', 'sec-title', title));
    if (opts.fold && ui.focus === title) {
      el.classList.add('focus');
      name.append(h('span', 'sec-from', 'Opened from the preview'));
    }
    titles.append(name);
    const count = h('span', 'sec-count');
    const hiddenNote = h('span', 'sec-hidden dim');
    const reset = button('Reset section', () => resetAll(list), 'subtle sec-reset');
    head.append(h('span', 'chg-dot'), titles, count, hiddenNote, reset);
    const body = h('div', 'sec-body');
    const rows: [SettingDef, HTMLElement][] = [];
    let master: SettingDef | null = null;
    const add = (nodes: SettingNode[], depth: number) => {
      for (const n of nodes) {
        rows.push([n.s, rowFor(n.s, depth)]);
        add(n.kids, depth + 1);
      }
    };
    if (opts.nest) {
      const roots = tree(list, values);
      master = masterOf(roots, list.length);
      if (master) {
        // The section's own switch, in its header.
        const ctl = field(master, values, onChange).querySelector('.field-end > :first-child');
        if (master.help) titles.append(h('small', 'help', master.help));
        if (ctl) head.append(ctl);
        el.classList.add('has-master');
        add(roots[0].kids, 0);
      } else add(roots, 0);
    } else for (const s of list) rows.push([s, rowFor(s, 0)]);
    body.append(...rows.map((r) => r[1]));
    let chevron: HTMLButtonElement | null = null;
    if (opts.fold) {
      chevron = button(
        '',
        () => {
          const folded = !el.classList.contains('folded');
          setFolded(def.kind, title, folded);
          el.classList.toggle('folded', folded);
          refresh();
        },
        'sec-fold',
      );
      chevron.innerHTML = '<svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 4.5 6 8l3.5-3.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>';
      head.append(chevron);
      // Opened from the preview: shown even if folded.
      if (isFolded(def.kind, title) && ui.focus !== title) el.classList.add('folded');
    }
    el.append(head, body);
    return { el, title, list, rows, master, count, reset, chevron, hiddenNote };
  };

  /** Brings each section's rows, markers, counts and fold up to date with the values. */
  const refreshSections = (secs: Sec[], filter: boolean) => {
    for (const sec of secs) {
      if (filter) for (const [s, el] of sec.rows) el.hidden = !applies(s);
      for (const [s, el] of sec.rows) el.classList.toggle('changed', isChanged(s));
      const masterOn = !sec.master || (values[sec.master.key] as boolean);
      const masterShown = !!sec.master && applies(sec.master);
      const visible = sec.rows.filter(([, el]) => !el.hidden).length;
      sec.el.hidden = filter && !masterShown && visible === 0;
      sec.el.classList.toggle('off', !!sec.master && !masterOn);
      sec.el.classList.toggle('changed', !!sec.master && isChanged(sec.master));
      sec.el.classList.toggle('empty', visible === 0);
      const n = new Set(sec.list.filter(isChanged).map((s) => s.key)).size;
      text(sec.count, n ? `${n} changed` : '');
      sec.count.hidden = !n;
      sec.reset.hidden = !n;
      const folded = sec.el.classList.contains('folded');
      if (sec.chevron) {
        sec.chevron.hidden = visible === 0 || !masterOn;
        sec.chevron.title = folded ? `Show the ${sec.title} settings` : `Hide the ${sec.title} settings (they stay on)`;
        sec.chevron.setAttribute('aria-expanded', String(!folded));
      }
      text(sec.hiddenNote, folded && masterOn && visible ? (visible === 1 ? '1 setting hidden' : `${visible} settings hidden`) : '');
    }
  };

  const drawPanel = () => {
    const q = ui.query.trim().toLowerCase();
    // Search and "Changed only" list settings from every tab, under "Tab › Section".
    if (q || ui.changedOnly) {
      const hits = all.filter((e) => (q ? `${e.s.label} ${e.s.help ?? ''} ${e.section} ${e.tab}`.toLowerCase().includes(q) : isChanged(e.s)));
      const groups = new Map<string, SettingDef[]>();
      for (const e of hits) {
        const k = `${e.tab} › ${e.section}`;
        groups.set(k, [...(groups.get(k) ?? []), e.s]);
      }
      const secs = [...groups].map(([title, list]) => sectionEl(title, list, { nest: false, fold: false }));
      // Searching finds every setting, including ones that only apply with other choices.
      refresh = () => refreshSections(secs, !q);
      refresh();
      const empty = q ? `No setting matches “${ui.query}”.` : 'Nothing changed: every setting here is at its default.';
      const note = q ? 'Results from every tab.' : 'Everything you have changed on this overlay, from every tab. ↺ puts one back.';
      panel.replaceChildren(...(secs.length ? [h('p', 'dim small sec-note', note), ...secs.map((x) => x.el)] : [h('p', 'dim', empty)]));
      return;
    }
    const groups = new Map<string, SettingDef[]>();
    for (const e of entries.filter((x) => x.tab === tab)) groups.set(e.section, [...(groups.get(e.section) ?? []), e.s]);
    const essentialsTab = tab === 'Essentials';
    const secs = [...groups].map(([title, list]) => sectionEl(title, list, { nest: !essentialsTab, fold: !essentialsTab }));
    const none = h('p', 'dim', 'Nothing here applies with your current choices (for example the columns shown, or a feature switched off).');
    refresh = () => {
      refreshSections(secs, true);
      none.hidden = secs.some((x) => !x.el.hidden);
    };
    refresh();
    const lead = essentialsTab ? [h('p', 'dim small sec-note', 'The settings most people change. Everything else is in the other tabs, the same on every overlay.')] : [];
    panel.replaceChildren(...lead, ...secs.map((x) => x.el), none, ...(tab === 'Window' ? [sizeExtras()] : []));
    // Opened from the preview: brought into view.
    const focused = panel.querySelector<HTMLElement>('.sec.focus');
    if (focused) requestAnimationFrame(() => focused.scrollIntoView({ block: 'nearest', behavior: 'smooth' }));
  };

  /** Opens the settings of a part of the overlay clicked in the preview. */
  const jumpTo = (key: string) => {
    const e = all.find((x) => x.s.key === key);
    if (!e) return;
    tab = e.tab;
    ui.tab.set(o.id, tab);
    ui.focus = e.section;
    ui.query = '';
    ui.changedOnly = false;
    search.value = '';
    drawTabs();
    drawPanel();
  };

  // The preview: hovering a part outlines it, clicking it opens its settings.
  const regions = [...(def.regions ?? []), ...GENERIC_REGIONS].filter(([, k]) => all.some((e) => e.s.key === k));
  // No game running: most overlays have no cars or laps to show yet, so say why it looks empty.
  const idleHint = state.status?.connected
    ? 'Click a part of the preview to open its settings.'
    : 'No game running, so the preview has no cars or laps yet: it fills in once you are in a session. Click a part of it to open its settings.';
  const hint = h('p', 'dim small preview-hint', regions.length ? idleHint : '');
  hint.hidden = !regions.length;
  const wirePreview = () => {
    const doc = frame.contentDocument;
    if (!doc || !regions.length || doc.documentElement.dataset.apexEdit) return;
    doc.documentElement.dataset.apexEdit = '1';
    const css = doc.createElement('style');
    css.textContent = '.apex-hot { outline: 1px dashed var(--accent, #ff3d57) !important; outline-offset: 2px; cursor: pointer; }';
    doc.head.append(css);
    const find = (t: EventTarget | null): [Element, string] | null => {
      const el = t as Element | null;
      if (!el || typeof el.closest !== 'function') return null;
      for (const [sel, k] of regions) {
        const m = el.closest(sel);
        if (m) return [m, k];
      }
      return null;
    };
    let hot: Element | null = null;
    const mark = (r: [Element, string] | null) => {
      const m = r?.[0] ?? null;
      if (m !== hot) {
        hot?.classList.remove('apex-hot');
        m?.classList.add('apex-hot');
        hot = m;
      }
      const e = r && all.find((x) => x.s.key === r[1]);
      text(hint, e ? `Click to open: ${e.section} (${e.tab})` : idleHint);
    };
    doc.addEventListener('mouseover', (ev) => mark(find(ev.target)));
    doc.documentElement.addEventListener('mouseleave', () => mark(null));
    doc.addEventListener('click', (ev) => {
      const r = find(ev.target);
      if (!r) return;
      ev.preventDefault();
      jumpTo(r[1]);
    });
  };
  frame.addEventListener('load', () => setTimeout(wirePreview, 200));

  const onlyChanged = button(
    'Changed only',
    () => {
      ui.changedOnly = !ui.changedOnly;
      ui.query = '';
      ui.focus = '';
      search.value = '';
      drawTabs();
      drawPanel();
    },
    'subtle chg-only',
  );
  onlyChanged.title = 'Every setting you have changed on this overlay, from every tab';

  search.oninput = () => {
    ui.query = search.value;
    ui.focus = '';
    if (ui.query) ui.changedOnly = false;
    drawTabs();
    drawPanel();
  };
  drawTabs();
  drawPanel();
  const tabRow = h('div', 'tab-row');
  tabRow.append(tabBar, tabInd);
  // The search and "Changed only" on a row of their own under the tabs.
  const tools = h('div', 'tab-tools');
  tools.append(search, onlyChanged);
  wrap.append(head, preview, hint, tabRow, tools, panel);
  return wrap;
}

/** Where each kind of overlay goes by default on a 1920×1080 screen (as the app's catalogue). */
const PLACES: Record<string, [number, number]> = {
  relative: [40, 380], standings: [40, 40], trackmap: [1500, 40], inputs: [760, 860], shiftlights: [760, 790], inputGraph: [760, 740], fuel: [1540, 420],
  battle: [1200, 860], session: [510, 10], tyres: [1540, 680], flags: [860, 70], startLights: [760, 190], forecast: [1240, 520],
  laptimes: [40, 700], energy: [1540, 420], radar: [1220, 420], carsettings: [760, 770], tyredata: [1200, 600], spotter: [850, 520],
  pit: [845, 300], safety: [760, 160], delta: [760, 400], incidents: [40, 700], weather: [1240, 680], databox: [1240, 300], monitor: [1680, 40],
};

/** A new overlay's place: its usual spot (fitted to this screen), moved along a little if another overlay is already there. */
/** The essentials: the overlays most drivers start with (Overlays → Start with the essentials). */
const STARTER = ['relative', 'standings', 'fuel', 'delta', 'inputs'];

/** Where the essentials go on a screen of this size, none over another: standings top left,
 *  the delta bar top centre, the relative bottom left, driver inputs bottom centre and fuel bottom
 *  right, a margin from each edge. */
function starterPlace(kind: string, w: number, h: number): [number, number] {
  const m = 20;
  const size = (k: string) => byKind(k)?.size ?? [300, 200];
  const [sw] = size('standings');
  const centre = (k: string) => Math.max(m + sw + m, Math.round((w - size(k)[0]) / 2));
  const bottom = (k: string) => Math.max(m, h - size(k)[1] - m);
  const fuelX = Math.max(m, w - size('fuel')[0] - m);
  // Driver inputs between the relative and fuel along the bottom when there is room (about
  // 1440 px), else above the fuel on the right.
  const roomBelow = m + size('relative')[0] + m + size('inputs')[0] + m <= fuelX;
  const inputs: [number, number] = roomBelow
    ? [Math.min(centre('inputs'), fuelX - m - size('inputs')[0]), bottom('inputs')]
    : [Math.max(m, w - size('inputs')[0] - m), Math.max(m, bottom('fuel') - size('inputs')[1] - m)];
  const at: Record<string, [number, number]> = {
    standings: [m, m],
    delta: [centre('delta'), m],
    relative: [m, bottom('relative')],
    inputs,
    fuel: [fuelX, bottom('fuel')],
  };
  return at[kind] ?? [m, m];
}

function placeFor(kind: string, existing: OverlayInstance[]): [number, number] {
  const [px, py] = PLACES[kind] ?? [200, 200];
  const sx = window.screen.width / 1920;
  const sy = window.screen.height / 1080;
  let x = Math.round(px * sx);
  let y = Math.round(py * sy);
  for (let i = 0; i < 10 && existing.some((o) => Math.abs(o.x - x) < 24 && Math.abs(o.y - y) < 24); i++) {
    x += 32;
    y += 32;
  }
  return [x, y];
}

/** Pick an overlay to add, with what each one does: by group, with a search. */
function addOverlayDialog(onAdd: (kind: string) => void) {
  const back = h('div', 'modal-back');
  const dlg = h('div', 'modal add-dialog');
  const close = () => back.remove();
  back.onclick = (e) => {
    if (e.target === back) close();
  };
  const head = h('div', 'modal-head');
  head.append(h('h2', '', 'Add an overlay'), button('✕', close, 'subtle'));
  const search = h('input') as HTMLInputElement;
  search.type = 'search';
  search.placeholder = 'Search overlays…';
  search.className = 'add-search';
  const chips = h('div', 'add-chips');
  const body = h('div', 'add-body');
  const count = (kind: string) => state.config!.overlays.filter((o) => o.kind === kind).length;
  const offered = OVERLAYS.filter((x) => !otherGameOnly(x, state.config!.layoutGame));
  let group = 'all';
  const draw = () => {
    const q = search.value.trim().toLowerCase();
    body.replaceChildren();
    for (const c of CATEGORIES) {
      if (group !== 'all' && group !== c.id) continue;
      const items = offered.filter((d) => categoryOf(d.kind).id === c.id && (!q || `${d.name} ${d.description}`.toLowerCase().includes(q)));
      if (!items.length) continue;
      const sec = h('div', 'add-group');
      const title = h('div', 'add-group-head');
      title.append(categoryIcon(c), h('span', '', c.name), h('span', 'dim small', String(items.length)));
      const grid = h('div', 'gallery');
      for (const d of items) {
        const card = h('button', 'gallery-item');
        card.style.setProperty('--cat', c.color);
        const n = count(d.kind);
        const gname = h('span', 'g-name', d.name);
        gname.append(...newBadge(d.since, 'This overlay'), ...overlayBadges(d));
        card.append(gname, h('span', 'g-desc', d.description));
        if (n) card.append(h('span', 'g-count', n === 1 ? '✓ In your layout' : `✓ ${n} in your layout`));
        card.onclick = (e) => {
          e.preventDefault();
          close();
          onAdd(d.kind);
        };
        grid.append(card);
      }
      sec.append(title, grid);
      body.append(sec);
    }
    if (!body.children.length) body.append(h('p', 'dim', 'No overlay matches that.'));
  };
  const chip = (id: string, name: string, cat?: (typeof CATEGORIES)[number]) => {
    const b = h('button', `add-chip${group === id ? ' on' : ''}`);
    if (cat) b.append(categoryIcon(cat));
    b.append(name);
    b.onclick = (e) => {
      e.preventDefault();
      group = id;
      chips.querySelectorAll('.add-chip').forEach((x) => x.classList.toggle('on', x === b));
      draw();
    };
    return b;
  };
  chips.append(chip('all', 'All'), ...CATEGORIES.filter((c) => offered.some((d) => categoryOf(d.kind).id === c.id)).map((c) => chip(c.id, c.name, c)));
  search.oninput = draw;
  draw();
  dlg.append(head, h('p', 'dim', 'You can add any overlay more than once — each copy has its own settings, size and position.'), search, chips, body);
  back.append(dlg);
  document.body.append(back);
  search.focus();
}

const overlaysPage: Page = {
  id: 'overlays',
  title: 'Overlays',
  render(el) {
    const cfg = state.config!;
    const rerender = () => this.render(el);
    if (!cfg.overlays.some((o) => o.id === selected && listed(o))) selected = cfg.overlays.find(listed)?.id ?? '';
    const editing = state.status?.editMode ?? false;

    cfg.layouts ??= [];
    const version = state.status?.version ?? '';
    // Keep a menu open when an action inside it redraws the page.
    const reopen = (menu: string) => {
      openMenu = menu;
      rerender();
    };
    const remember = (d: HTMLDetailsElement, name: string) => {
      d.open = openMenu === name;
      d.addEventListener('toggle', () => {
        if (d.open) openMenu = name;
        else if (openMenu === name) openMenu = '';
      });
    };

    // Saved layouts: switch, share, and pick the session types each one is used for.
    const layoutsMenu = h('details', 'menu layout-menu');
    const active = cfg.layouts.find((l) => l.id === cfg.activeLayout);
    layoutsMenu.append(h('summary', '', active ? `Layout: ${active.name} ▾` : 'Layouts ▾'));
    const lpop = h('div', 'menu-pop wide');
    const layoutList = h('div', 'layout-list');
    const exportSaved = (l: SavedLayout) => {
      const overlays = l.id === cfg.activeLayout ? cfg.overlays : l.overlays;
      const file: ShareFile = { apexOverlays: 'layout', version, name: l.name, sessions: l.sessions ?? [], classes: l.classes ?? [], cars: l.cars ?? [], overlays: overlays.map(shareable), theme: structuredClone(cfg.theme) };
      download(`apex-layout-${fileName(l.name)}.json`, file);
    };
    for (const l of cfg.layouts) {
      l.sessions ??= [];
      const isActive = l.id === cfg.activeLayout;
      const item = h('div', `layout-item${isActive ? ' active' : ''}`);
      const chips = h('span', 'session-chips');
      for (const [id, short, long] of SESSION_TYPES) {
        const on = l.sessions.includes(id);
        const b = button(
          short,
          () => {
            // A session type belongs to one layout at most among layouts for the same cars (a
            // GT3 race layout and a TCR race layout can both have Race).
            for (const other of cfg.layouts) if (sameCars(other, l)) other.sessions = (other.sessions ?? []).filter((s) => s !== id);
            if (!on) l.sessions.push(id);
            save(true);
            reopen('layouts');
          },
          `chip-toggle${on ? ' on' : ''}`,
        );
        b.title = on ? `Used automatically for ${long} sessions — click to stop` : `Use this layout automatically when a ${long} session starts`;
        chips.append(b);
      }
      const summary = carsSummary(l);
      const carsBtn = button(summary ? `🏎 ${summary}` : '🏎 Any car', () => layoutCarsDialog(l, () => reopen('layouts')), `mini cars-btn${summary ? ' on' : ''}`);
      carsBtn.title = summary ? `Used for: ${summary}. Click to change` : 'Pick car classes or cars this layout is used for';
      const nameCell = h('span', 'layout-name');
      nameCell.append(`${isActive ? '● ' : ''}${l.name}`, carsBtn);
      item.append(
        nameCell,
        chips,
        button(
          isActive ? 'In use' : 'Use',
          () => {
            applyLayout(l.id);
            layoutsMenu.open = false;
            openMenu = '';
            rerender();
          },
          'mini',
        ),
        button('⇩', () => exportSaved(l), 'mini subtle'),
        button(
          '✎',
          () => {
            const name = prompt('Layout name', l.name)?.trim();
            if (!name) return;
            l.name = name;
            save(true);
            reopen('layouts');
          },
          'mini subtle',
        ),
        button(
          '✕',
          () => {
            if (!confirm(`Delete the layout “${l.name}”? Your overlays on screen stay as they are.`)) return;
            cfg.layouts = cfg.layouts.filter((x) => x !== l);
            if (cfg.activeLayout === l.id) cfg.activeLayout = '';
            delete cfg.hotkeys.layouts?.[l.id];
            save(true);
            reopen('layouts');
          },
          'mini subtle',
        ),
      );
      const [, , , exp, ren, del] = [...item.children] as HTMLElement[];
      exp.title = 'Export this layout to a file to share';
      ren.title = 'Rename';
      del.title = 'Delete';
      layoutList.append(item);
    }
    const layoutActions = h('div', 'toolbar');
    layoutActions.append(
      button('Save current overlays as a layout…', () => {
        const name = prompt('Name this layout (e.g. Race, Qualifying, Streaming)')?.trim();
        if (!name) return;
        const l: SavedLayout = { id: uid('layout'), name, overlays: structuredClone(cfg.overlays), sessions: [] };
        cfg.layouts.push(l);
        cfg.activeLayout = l.id;
        save(true);
        reopen('layouts');
      }),
      button('Import a layout file…', async () => {
        const f = await readShare();
        if (!f) return;
        const name = (prompt('Name for the imported layout', f.name || 'Imported layout') ?? '').trim();
        if (!name) return;
        const l: SavedLayout = { id: uid('layout'), name, overlays: f.overlays.map(instanceFrom), sessions: [], classes: f.classes ?? [], cars: f.cars ?? [] };
        // Session types from the file, where no layout of yours already has them.
        for (const s of f.sessions ?? []) if (SESSION_TYPES.some((t) => t[0] === s) && !cfg.layouts.some((o) => sameCars(o, l) && o.sessions?.includes(s))) l.sessions.push(s);
        cfg.layouts.push(l);
        if (f.theme && confirm('Also use the colour theme from this layout?')) cfg.theme = f.theme;
        if (confirm(`Use “${name}” now?`)) applyLayout(l.id);
        else save(true);
        reopen('layouts');
      }),
    );
    lpop.append(
      ...(cfg.layouts.length
        ? [layoutList, h('p', 'dim small', 'P Q W R: use this layout automatically in Practice, Qualifying, Warmup or Race. 🏎: the car classes or cars it is for (GT3, GT4, one car…). ⇩ exports it.')]
        : [h('p', 'dim small', 'Save the overlays you have now as a layout, set up another, and switch between them here, with a hotkey, or automatically by session type and car class.')]),
      layoutActions,
    );
    layoutsMenu.append(lpop);
    remember(layoutsMenu, 'layouts');

    // Moving every overlay at once, and sharing single overlays.
    const moveMenu = h('details', 'menu layout-menu');
    moveMenu.append(h('summary', '', 'Move & share ▾'));
    const pop = h('div', 'menu-pop wide');
    const together = h('label', 'inline');
    const tcb = h('input');
    tcb.type = 'checkbox';
    tcb.className = 'switch';
    tcb.checked = !!cfg.moveAllTogether;
    tcb.onchange = () => {
      cfg.moveAllTogether = tcb.checked;
      save(true);
    };
    together.append(tcb, ' Drag all overlays together in edit mode');
    const step = h('select');
    for (const v of [1, 10, 50]) {
      const opt = h('option', '', `${v} px`);
      opt.value = String(v);
      step.append(opt);
    }
    step.value = '10';
    const nudge = (dx: number, dy: number) => () => {
      const n = parseInt(step.value, 10);
      for (const o of cfg.overlays) {
        o.x += dx * n;
        o.y += dy * n;
      }
      save(true);
    };
    const arrows = h('div', 'toolbar');
    arrows.append(h('span', 'dim small', 'Shift everything'), button('←', nudge(-1, 0), 'mini'), button('↑', nudge(0, -1), 'mini'), button('↓', nudge(0, 1), 'mini'), button('→', nudge(1, 0), 'mini'), step);
    const sharing = h('div', 'toolbar');
    sharing.append(
      button('Import an overlay…', async () => {
        const f = await readShare();
        if (!f) return;
        const added = f.overlays.map(instanceFrom);
        cfg.overlays.push(...added);
        selected = added[0].id;
        moveMenu.open = false;
        openMenu = '';
        save(true);
        rerender();
      }),
      button('Export all current overlays…', exportLayout),
    );
    pop.append(
      h('h3', '', 'Move'),
      together,
      arrows,
      h('h3', '', 'Share'),
      sharing,
      h('p', 'dim small', 'Shared files contain overlays, their settings and the theme — never tokens, logins or leagues.'),
    );
    moveMenu.append(pop);
    remember(moveMenu, 'move');

    // In the page header: layouts, moving and sharing, and Move & resize. (Showing and hiding
    // every overlay is the switch at the foot of the sidebar.)
    pageActions(layoutsMenu, moveMenu, editButton(editing));

    const addOverlay = (kind: string) => {
      const d = byKind(kind)!;
      const [x, y] = placeFor(kind, cfg.overlays);
      const o: OverlayInstance = { id: uid(d.kind), kind: d.kind, name: '', enabled: true, x, y, width: d.size[0], height: d.size[1], settings: {} };
      cfg.overlays.push(o);
      selected = o.id;
      ui.tab.delete(o.id);
      save();
      rerender();
    };
    const list = h('div', 'ov-list');
    list.append(
      screenMap(
        cfg.overlays.filter(listed),
        selected,
        (id) => {
          selected = id;
          ui.query = '';
          rerender();
        },
        rerender,
      ),
    );
    // Grouped by what they are for, with how many are on and (with several) a search.
    const shownList = cfg.overlays.filter(listed);
    const on = shownList.filter((o) => o.enabled).length;
    const listHead = h('div', 'ov-list-head');
    listHead.append(h('span', 'ov-list-title', 'Your overlays'), h('span', 'ov-list-count', `${on} of ${shownList.length} on`));
    list.append(listHead);
    if (shownList.length > 6) {
      const q = h('input') as HTMLInputElement;
      q.type = 'search';
      q.className = 'ov-search';
      q.placeholder = 'Find an overlay…';
      q.value = ui.listQuery ?? '';
      q.oninput = () => {
        ui.listQuery = q.value;
        const t = q.value.trim().toLowerCase();
        list.querySelectorAll<HTMLElement>('.ov-item').forEach((el) => (el.hidden = !!t && !(el.dataset.search ?? '').includes(t)));
        list.querySelectorAll<HTMLElement>('.ov-group').forEach((g) => (g.hidden = !g.querySelector('.ov-item:not([hidden])')));
      };
      list.append(q);
      queueMicrotask(() => q.oninput?.(new Event('input')));
    }
    for (const cat of CATEGORIES) {
      const items = shownList.filter((o) => categoryOf(o.kind).id === cat.id);
      if (!items.length) continue;
      const group = h('div', 'ov-group');
      group.style.setProperty('--cat', cat.color);
      const gh = h('div', 'ov-group-head');
      gh.append(categoryIcon(cat), h('span', '', cat.name), h('span', 'ov-group-count', `${items.filter((o) => o.enabled).length}/${items.length}`));
      group.append(gh);
      for (const o of items) {
        const d = byKind(o.kind);
        const item = h('div', `ov-item${o.id === selected ? ' sel' : ''}${o.enabled ? '' : ' off'}`);
        item.tabIndex = 0;
        item.dataset.id = o.id;
        // Hovering an overlay lights it on the screen map (and the other way round).
        item.onmouseenter = () => hot(o.id, true);
        item.onmouseleave = () => hot(o.id, false);
        const names = h('span', 'ov-names');
        const oname = h('span', 'ov-name', o.name || d?.name || o.kind);
        oname.append(...newBadge(d?.since, 'This overlay'), ...overlayBadges(d));
        names.append(oname);
        // What it is (when renamed) and its size: "Relative · 600 × 320".
        names.append(h('span', 'ov-kind', o.name && o.name !== d?.name ? `${d?.name ?? o.kind} · ${o.width} × ${o.height}` : `${o.width} × ${o.height}`));
        // Why it may not be on screen: its own visibility settings, in the list.
        const st = o.settings as Record<string, unknown>;
        const tags = [st.hideInPits === true && 'Hidden in pits', st.hideWhenNotDriving === true && 'In the car only', st.raceOnly === true && 'Races only'].filter(Boolean) as string[];
        if (tags.length) {
          const t = h('span', 'ov-tags');
          t.append(...tags.map((x) => h('span', 'ov-tag', x)));
          names.append(t);
        }
        const sw = h('input');
        sw.type = 'checkbox';
        sw.className = 'switch small';
        sw.checked = o.enabled;
        sw.title = o.enabled ? 'Shown — click to switch off' : 'Off — click to show';
        sw.onclick = (e) => e.stopPropagation();
        sw.onchange = () => {
          o.enabled = sw.checked;
          save();
          rerender();
        };
        item.append(names, sw);
        const pick = () => {
          selected = o.id;
          ui.query = '';
          rerender();
        };
        item.onclick = pick;
        item.onkeydown = (e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            pick();
          }
        };
        item.dataset.search = `${o.name} ${d?.name ?? o.kind}`.toLowerCase();
        group.append(item);
      }
      list.append(group);
    }
    list.append(button('＋ Add overlay', () => addOverlayDialog(addOverlay), 'add-btn'));
    const sel = cfg.overlays.find((o) => o.id === selected);
    const main = h('div', 'ov-main');
    if (sel) main.append(overlayEditor(sel, rerender));
    else {
      // A fresh start: one click to a working set, or pick your own, or someone's whole layout.
      const empty = h('section', 'card ov-empty');
      const actions = h('div', 'toolbar');
      const starter = () => {
        for (const kind of STARTER) {
          if (!byKind(kind)) continue;
          const d = byKind(kind)!;
          // On the main monitor (the desktop app says where it is), else this screen.
          const mon = state.monitors?.find((m) => m.primary) ?? state.monitors?.[0];
          const [w, hh] = mon ? [mon.width, mon.height] : [window.screen.width, window.screen.height];
          const [x, y] = starterPlace(kind, w, hh);
          cfg.overlays.push({ id: uid(d.kind), kind: d.kind, name: '', enabled: true, x: x + (mon?.x ?? 0), y: y + (mon?.y ?? 0), width: d.size[0], height: d.size[1], settings: {} });
        }
        selected = cfg.overlays[0]?.id ?? '';
        save();
        rerender();
      };
      actions.append(
        button('Start with the essentials', starter, 'primary'),
        button('＋ Pick overlays myself', () => addOverlayDialog(addOverlay)),
        button('Use a shared layout', () => (location.hash = '#market'), 'subtle'),
      );
      empty.append(
        h('h2', '', cfg.overlays.length ? 'Pick an overlay' : 'Your first overlays'),
        h(
          'p',
          'dim',
          cfg.overlays.length
            ? 'Choose one on the left to change its settings, or add another.'
            : `Overlays sit on top of the game. The essentials are the five most drivers race with: ${STARTER.map((k) => byKind(k)?.name ?? k).join(', ')}. You can add, remove and move any of them later.`,
        ),
        actions,
      );
      main.append(empty);
    }
    const wrap = h('div', 'ov-layout');
    wrap.append(list, main);
    // Moving overlays: what to do, where (on the screen, not in this window), and how to stop.
    const moving = editing
      ? [
          h(
            'div',
            'notice edit-notice',
            `Moving overlays: drag one on your screen to move it, drag its corner to resize. ${state.config?.moveAllTogether ? 'They all move together (Move & share). ' : ''}Press Done moving${(state.config?.hotkeys?.toggleEdit ?? '') ? ` or ${(state.config?.hotkeys?.toggleEdit ?? '').replace('CmdOrCtrl', 'Ctrl')}` : ''} when you are finished.`,
          ),
        ]
      : [];
    el.replaceChildren(...moving, ...gameStrip(rerender), wrap);
  },
};

function swatch(name: string, theme: Record<string, unknown>, onApply: () => void, onDelete?: () => void, logo?: string) {
  const t = merge(THEME, theme);
  const el = h('button', `swatch${logo ? ' has-logo' : ''}`);
  el.style.background = t.background as string;
  el.style.color = t.textColor as string;
  el.title = name;
  if (logo) {
    // A sponsored team's card: its logo in place of the name and colour bars.
    const img = h('img', 'swatch-logo') as HTMLImageElement;
    img.src = logo;
    img.alt = name;
    el.append(img);
  } else {
    const bars = h('div', 'swatch-bars');
    for (const k of ['accent', 'playerColor', 'goodColor', 'badColor', 'lapBehindColor']) {
      const b = h('span');
      b.style.background = t[k] as string;
      bars.append(b);
    }
    el.append(h('span', 'swatch-name', name), bars);
  }
  el.onclick = (e) => {
    e.preventDefault();
    onApply();
  };
  if (onDelete) {
    const x = h('span', 'swatch-x', '✕');
    x.title = 'Delete';
    x.onclick = (e) => {
      e.stopPropagation();
      onDelete();
    };
    el.append(x);
  }
  return el;
}

// Colours a preset replaces: not the ones you gave a colour of their own (app accent, your car on the map).
const COLOUR_KEYS = THEME.filter((x) => x.type === 'color' && x.key !== 'appAccent' && x.key !== 'mapPlayerColor').map((x) => x.key);

const themePage: Page = {
  id: 'theme',
  title: 'Theme',
  render(el) {
    const cfg = state.config!;
    const rerender = () => this.render(el);
    applyUiTheme(cfg.theme, document.documentElement);
    const values = themeValues(cfg.theme);
    cfg.savedThemes ??= [];
    const apply = (theme: Record<string, unknown>, coloursOnly: boolean) => {
      // Presets only carry colours, so fonts and sizes the user picked survive.
      const base = coloursOnly ? Object.fromEntries(Object.entries(cfg.theme).filter(([k]) => !COLOUR_KEYS.includes(k) && k !== 'backgroundOpacity' && k !== 'shadow')) : {};
      cfg.theme = { ...base, ...theme };
      save();
      rerender();
    };
    const presets = h('div', 'swatches');
    const sponsored = h('div', 'swatches');
    for (const p of PRESETS) (p.sponsored ? sponsored : presets).append(swatch(p.name, p.values, () => apply(p.values, true), undefined, p.logo));
    const saved = h('div', 'swatches');
    cfg.savedThemes.forEach((t, i) =>
      saved.append(
        swatch(
          t.name,
          t.theme,
          () => apply(t.theme, false),
          () => {
            cfg.savedThemes.splice(i, 1);
            save();
            rerender();
          },
        ),
      ),
    );
    if (!cfg.savedThemes.length) saved.append(h('p', 'dim small', 'No saved themes yet.'));
    const nameInput = h('input');
    nameInput.placeholder = 'Theme name';
    const saveRow = h('div', 'toolbar');
    saveRow.append(
      nameInput,
      button(
        'Save current theme',
        () => {
          const name = nameInput.value.trim() || `Theme ${cfg.savedThemes.length + 1}`;
          cfg.savedThemes = cfg.savedThemes.filter((t) => t.name !== name);
          cfg.savedThemes.push({ name, theme: { ...cfg.theme } });
          save();
          rerender();
        },
        'primary',
      ),
      button('Export theme', () => download('apex-overlays-theme.json', { name: nameInput.value.trim() || 'My theme', theme: cfg.theme })),
      button('Import theme', async () => {
        const t = (await upload()) as { name?: string; theme?: Record<string, unknown> };
        if (!t?.theme) return alert('That file is not an Apex Overlays theme.');
        cfg.savedThemes.push({ name: t.name || 'Imported theme', theme: t.theme });
        save();
        rerender();
      }),
    );
    el.replaceChildren(
      card(
        'Colour themes',
        h('p', 'dim', 'A theme colours every overlay and this settings window. Pick a preset, tweak it below, then save it as your own.'),
        h('h3', '', 'Presets'),
        presets,
        h('h3', '', 'Sponsored by Us'),
        h('p', 'dim small', 'The colours of the teams and leagues Apex Overlays sponsors.'),
        sponsored,
        h('h3', '', 'My themes'),
        saved,
        saveRow,
      ),
      card(
        'Customise',
        form(THEME, values, (k, v) => {
          cfg.theme = { ...cfg.theme, [k]: v };
          // A new design is for all the data overlays: Standings and Relative set to a look of
          // their own (those from before 2.0.9 were kept on Modern) follow it too. Layout →
          // Look sets one apart again afterwards.
          if (k === 'design') {
            const follow = (list: { kind: string; settings: Record<string, unknown> }[] | undefined) => {
              for (const o of list ?? []) if ((o.kind === 'standings' || o.kind === 'relative') && o.settings?.look && o.settings.look !== 'theme') o.settings.look = 'theme';
            };
            follow(cfg.overlays);
            for (const l of cfg.layouts ?? []) follow(l.overlays);
          }
          save();
          applyUiTheme(cfg.theme, document.documentElement);
        }),
        button('Reset to default', () => apply({}, false)),
      ),
    );
  },
};

const WETNESS: [string, string][] = [
  ['1', '1 – Dry'],
  ['2', '2 – Mostly dry'],
  ['3', '3 – Very lightly wet'],
  ['4', '4 – Lightly wet'],
  ['5', '5 – Moderately wet'],
  ['6', '6 – Very wet'],
  ['7', '7 – Extremely wet'],
];

const strategyPage: Page = {
  id: 'strategy',
  title: 'Strategy',
  render(el) {
    const cfg = state.config!;
    const section = <T extends object>(title: string, obj: T, schema: SettingDef[], intro: string, map?: (k: string, v: unknown) => unknown) =>
      card(
        title,
        h('p', 'dim', intro),
        form(schema, obj as Record<string, unknown>, (k, v) => {
          (obj as Record<string, unknown>)[k] = map ? map(k, v) : v;
          save();
        }),
      );
    el.replaceChildren(
      section(
        'Fuel calculator',
        cfg.fuel,
        [
          { key: 'avgLaps', label: 'Laps averaged', type: 'number', default: 5, min: 1, max: 20 },
          { key: 'marginLaps', label: 'Safety margin', type: 'number', default: 1, min: 0, max: 5, step: 0.1, unit: 'laps' },
          { key: 'raceMinutes', label: 'Race length (minutes)', type: 'number', default: 0, min: 0, max: 1440, unit: 'min', help: 'For the race estimate before the start, when the game does not say (Le Mans Ultimate before the race session). 0: none' },
          { key: 'raceLaps', label: 'Race length (laps)', type: 'number', default: 0, min: 0, max: 2000, unit: 'laps', help: 'For a race set by laps. 0: none' },
          { key: 'includePitLaps', label: 'Include in/out laps', type: 'bool', default: false },
          { key: 'includeCautionLaps', label: 'Include caution laps', type: 'bool', default: false, help: 'Best left off: laps behind the safety car use far less fuel, so counting them makes the calculator ask for too little once it goes green. Either way, they never set your lap time or the race length' },
          { key: 'anyLaps', label: 'Average every lap, clean or not', type: 'bool', default: false, help: 'Off: clean laps only. On: pit-lane and caution laps count too; a lap you refuelled on never does. Your lap time and the race length always come from racing laps' },
        ],
        'Consumption is measured per lap. Laps with refuelling, off-track resets or (optionally) pit/caution laps are ignored.',
      ),
      section(
        'Tyre advisor',
        { ...cfg.tyres, wetThreshold: String(cfg.tyres.wetThreshold), dryThreshold: String(cfg.tyres.dryThreshold) },
        [
          { key: 'wetThreshold', label: 'Advise wets from', type: 'select', default: '4', options: WETNESS },
          { key: 'dryThreshold', label: 'Advise slicks at or below', type: 'select', default: '2', options: WETNESS },
          { key: 'useField', label: 'Use what my class is running', type: 'bool', default: true },
          { key: 'useCrossover', label: 'Compare wet vs dry lap times', type: 'bool', default: true },
          { key: 'crossoverMargin', label: 'Crossover margin', type: 'number', default: 0.5, min: 0, max: 5, step: 0.1, unit: 's/lap' },
        ],
        'The advisor scores track wetness, the rain trend, the field and lap-time crossover. Lower thresholds = earlier calls.',
        (k, v) => {
          const n = k.endsWith('Threshold') ? parseInt(v as string, 10) : v;
          (cfg.tyres as Record<string, unknown>)[k] = n;
          return v;
        },
      ),
      section(
        'Battle box',
        cfg.battle,
        [
          { key: 'maxGap', label: 'Battle range', type: 'number', default: 3, min: 0.2, max: 20, step: 0.1, unit: 's' },
        ],
        'Cars within the battle range are highlighted and their gap trend is tracked. Which cars the box shows (class, overall or on track) is set per Battle box overlay.',
      ),
    );
  },
};

const garage61Page: Page = {
  id: 'garage61',
  title: 'Garage 61',
  render(el) {
    const g = state.config!.garage61;
    const status = state.garage61;
    const STATUS: Record<string, string> = {
      ok: 'Working',
      loading: 'Loading your laps…',
      waiting: 'Waiting for a car and track',
      unmapped: 'Not on Garage 61',
      error: 'Problem',
      noToken: 'Not connected',
      disabled: 'Off',
    };
    const word = STATUS[status?.status ?? 'disabled'] ?? status?.status ?? 'Off';
    const statusLine = h(
      'p',
      `status-line s-${status?.status ?? 'disabled'}`,
      `${word}${status?.status === 'ok' && status.car ? ` — ${status.car} at ${status.track}` : status?.message && status.status !== 'disabled' ? ` — ${status.message}` : ''}${status?.user ? ` · signed in as ${status.user}` : ''}`,
    );
    const token = h('input');
    token.type = 'password';
    token.placeholder = g.token === '__keep__' ? 'Token saved — paste a new one to replace' : 'Paste your personal access token';
    token.value = '';
    token.onchange = () => {
      g.token = token.value.trim();
      save(true);
    };
    const tokRow = h('label', 'field');
    tokRow.append(h('span', 'field-label', 'Token'), token);
    // Connect with a Garage 61 sign-in (the browser opens Garage 61; the app is told when done).
    const connected = !!g.oauthRefresh || !!g.oauthAccess;
    const connRow = h('div', 'field g61-connect');
    const connNote = h('span', 'dim small');
    if (connected) {
      const off = h('button', 'subtle', 'Disconnect');
      off.type = 'button';
      off.onclick = async () => {
        await fetch('/api/garage61/disconnect', { method: 'POST' });
      };
      connRow.append(h('span', 'field-label', g.oauthName ? `Connected to Garage 61 as ${g.oauthName}` : 'Connected to Garage 61'), off);
    } else {
      const on = h('button', 'primary', 'Connect Garage 61');
      on.type = 'button';
      on.onclick = async () => {
        connNote.textContent = 'Opening Garage 61 in your browser…';
        try {
          const r = await fetch('/api/garage61/connect', { method: 'POST' });
          const d = (await r.json()) as { url?: string; error?: string };
          if (!r.ok || !d.url) throw new Error(d.error || 'Garage 61 could not be opened');
          // The app opens it in your browser; should it not, the link does.
          const link = h('a', '', 'open the sign-in page');
          link.href = d.url;
          link.target = '_blank';
          link.rel = 'noopener';
          connNote.replaceChildren('Sign in to Garage 61 and allow Apex Overlays; this page updates once you are back. No browser opened? ', link, '.');
        } catch (e) {
          connNote.textContent = (e as Error).message;
        }
      };
      connRow.append(h('span', 'field-label', 'Your Garage 61 account'), on);
    }
    connRow.append(connNote);
    const ok = status?.status === 'ok';
    const live = ok
      ? [
          h('p', 'dim small', `Laps searched: ${status.filters || 'all'}`),
          h(
            'p',
            'dim small',
            status.reference
              ? `Live delta: ${status.reference.source === 'team' ? `${status.reference.driver}’s team best` : status.reference.source === 'analysis' ? `${status.reference.driver}’s lap in your latest analysis` : 'your best'} (${f.lapTime(status.reference.lapTime)})${status.referenceNote ? ` — ${status.referenceNote}` : ''}`
              : `Live delta: ${status.referenceNote || 'off'}`,
          ),
          ...g61Summary(status),
          ...(g.ghostToIracing && status.ghostNote ? [h('p', 'dim small', `iRacing: ${status.ghostNote}`)] : []),
        ]
      : [];
    el.replaceChildren(
      card(
        'Garage 61 account',
        h(
          'p',
          'dim',
          'Your Garage 61 laps in the overlays: a live delta and ghost car against your best (or your team’s), braking points, targets, fuel per lap, stats and your analyses. Connect your account: you sign in on garage61.net and allow Apex Overlays; your password never reaches the app.',
        ),
        connRow,
        statusLine,
        ...live,
      ),
      card(
        'Laps and reference lap',
        form(
          [
            { key: 'enabled', label: 'Enable integration', type: 'bool', default: false },
            {
              key: 'reference',
              label: 'Live delta compares with',
              type: 'select',
              default: 'personal',
              options: [
                ['personal', 'My best lap'],
                ['team', 'The fastest lap in my teams'],
                ['analysis', 'The fastest lap in my latest Garage 61 analysis (this car and track)'],
                ['off', 'Nothing (no live delta)'],
              ],
              help: 'Uses your own best if a teammate’s telemetry isn’t shared. The same lap is the ghost car, braking points and reference pedals on the track map and input graph, and the Garage 61 choice in corner times and sector colours',
            },
            { key: 'includeTeam', label: 'Include team leaderboard', type: 'bool', default: true },
            {
              key: 'period',
              label: 'Laps from',
              type: 'select',
              default: 'all',
              options: [
                ['all', 'All time'],
                ['season', 'The current iRacing season'],
                ['seasons2', 'This and last season'],
                ['90', 'The last 90 days'],
                ['30', 'The last 30 days'],
                ['7', 'The last 7 days'],
              ],
            },
            {
              key: 'matchConditions',
              label: 'Only laps in similar conditions',
              type: 'bool',
              default: false,
              help: 'Track temperature close to now, and the same dry or wet track',
            },
            { key: 'tempRange', label: 'Track temperature within ±', type: 'number', default: 6, min: 1, max: 30, unit: '°C', help: 'For similar conditions here, and for the delta bar’s “conditions like now” lap' },
            { key: 'refreshMinutes', label: 'Refresh every', type: 'number', default: 5, min: 1, max: 60, unit: 'min' },
            {
              key: 'ghostToIracing',
              label: 'Put the reference lap into iRacing too',
              type: 'bool',
              default: false,
              help: 'Its ghost lap file goes into iRacing’s lap files (Documents\\iRacing\\lapfiles, named G61-<driver>), so iRacing’s own delta can compare with it: in iRacing, Options → Split time delta → pick the G61 lap, then the delta page that says “vs. Comparison Lap”. Your own best lap file is left alone',
            },
          ],
          g as unknown as Record<string, unknown>,
          (k, v) => {
            (g as unknown as Record<string, unknown>)[k] = v;
            save();
          },
        ),
      ),
      ...(ok ? [g61AnalysesCard(status)] : []),
      g61WhereCard(),
      card('Personal access token', h('p', 'dim small', 'Instead of connecting: a token made on garage61.net (Developer → My applications) with the driving data permission.'), tokRow),
    );
  },
};

/** Where Garage 61 shows in the overlays, and where each is switched on. */
function g61WhereCard(): HTMLElement {
  const c = card('Where it shows');
  const rows: [string, string][] = [
    ['Garage 61 overlay', 'Live delta, sectors, your best, optimal, team best, fuel and stats (Overlays → Add overlay → Garage 61)'],
    ['Braking points', 'A countdown to the reference lap’s next braking point, with its gear and speed in the corner (Overlays → Add overlay → Braking points)'],
    ['Speed trace', 'Your speed round the lap against the reference lap’s (Overlays → Add overlay → Speed trace)'],
    ['iRacing’s own delta', 'Put the reference lap into iRacing too (above), then in iRacing: Options → Split time delta → the G61 lap'],
    ['Delta bar', 'Compare with → My fastest lap in conditions like now (Garage 61)'],
    ['Track map', 'Garage 61 → Ghost car and braking / throttle points; Sectors → measured against the Garage 61 reference lap'],
    ['Input graph, driver inputs', 'Trace → Garage 61 reference lap’s pedals'],
    ['Corner times', 'Against → The Garage 61 reference lap; gear and lowest speed per corner'],
    ['Lap times', 'Garage 61: my optimal lap and my teams’ best (in the footer)'],
    ['Session info, headers', 'Fields → Garage 61 best, optimal, team best'],
    ['Standings, relative', 'Columns → Garage 61 best (G61), your teammates’ bests'],
    ['Fuel', 'Fuel per lap from your Garage 61 laps until you have driven here with the app (automatic)'],
    ['SimHub dashboard', 'Chips → Garage 61 delta, optimal, team best, laps; the timing view shows your Garage 61 optimal'],
  ];
  const list = h('div', 'g61-where');
  for (const [what, how] of rows) {
    const r = h('div', 'g61-where-row');
    r.append(h('b', '', what), h('span', 'dim small', how));
    list.append(r);
  }
  c.append(list);
  return c;
}

/** Optimal lap, fuel per lap and driving statistics from Garage 61, for the car and track now. */
function g61Summary(g: Garage61): HTMLElement[] {
  const out: HTMLElement[] = [];
  if (g.optimal != null) out.push(h('p', 'dim small', `Your optimal lap here (best sectors of your laps): ${f.lapTime(g.optimal)}`));
  if (g.fuelPerLap != null) out.push(h('p', 'dim small', `Fuel per lap on your clean laps here: ${g.fuelPerLap.toFixed(2)} L (${g.fuelLaps} laps) — used by the fuel calculator until you have driven here with the app`));
  const st = g.stats;
  if (st)
    out.push(
      h(
        'p',
        'dim small',
        `Last 12 months: ${st.laps} laps (${st.cleanLaps} clean), ${st.hours} h on track, ${st.events} events, ${st.days} days. In this car here: ${st.hereLaps} laps, ${st.hereHours} h.`,
      ),
    );
  return out;
}

/** Your Garage 61 analyses with laps in this car here: pick the lap to drive against. */
function g61AnalysesCard(g: Garage61): HTMLElement {
  const c = card('Analyses (Garage 61)');
  const list = g.analyses ?? [];
  if (!list.length) {
    c.append(h('p', 'dim small', g.analysesNote || 'None of your Garage 61 analyses has a lap in this car here.'));
    return c;
  }
  const cfg = state.config!.garage61;
  const using = cfg.reference === 'analysis';
  const picked = cfg.analysisLap ?? '';
  const pickedHere = !!picked && list.some((a) => a.laps.some((l) => l.id === picked));
  c.append(
    h(
      'p',
      'dim small',
      'Pick the lap to drive against: it becomes the live delta, the ghost car, the braking points, the reference pedals and the Garage 61 corner times and sector colours. Laps without shared telemetry cannot be compared with.',
    ),
  );
  const choose = (id: string) => {
    cfg.analysisLap = id;
    cfg.reference = 'analysis';
    save(true);
  };
  const row = (title: string, sub: string, on: boolean, id: string | null, disabled = false) => {
    const r = h('div', `g61-pick${on ? ' on' : ''}`);
    const what = h('div', '');
    what.append(h('b', '', title));
    if (sub) what.append(h('span', 'dim small', ` · ${sub}`));
    const b = button(on ? 'Driving against ✓' : disabled ? 'No telemetry' : 'Drive against', () => {
      if (id != null) choose(id);
    });
    b.disabled = on || disabled;
    r.append(what, b);
    return r;
  };
  const picker = h('div', 'g61-picks');
  // Automatic: the fastest lap of the latest analysis (also what a pick here falls back to).
  const fastest = list[0].laps.find((l) => l.telemetry !== false);
  picker.append(row('Automatic', fastest ? `the fastest in your latest analysis (${fastest.driver} ${f.lapTime(fastest.lapTime)})` : 'the fastest in your latest analysis', using && !pickedHere, ''));
  list.forEach((a, i) => {
    picker.append(h('div', 'g61-pick-head small dim', i === 0 ? 'Latest analysis' : `Analysis ${i + 1}`));
    for (const l of a.laps) {
      const id = l.id ?? '';
      picker.append(row(`${l.driver}${l.isMe ? ' (you)' : ''}`, `${f.lapTime(l.lapTime)}${l.date ? ` · ${l.date}` : ''}`, using && pickedHere && id === picked, id, !id || l.telemetry === false));
    }
  });
  c.append(picker);
  if (!using) c.append(h('p', 'dim small', 'Live delta compares with something else now: picking a lap here switches it to the analysis lap.'));
  else if (picked && !pickedHere) c.append(h('p', 'dim small', 'The lap you picked is for another car or track: the fastest in your latest analysis is used here.'));
  return c;
}

/** In-app updates (desktop app only). */
interface LicenceStatus {
  hasKey: boolean;
  key: string;
  valid: boolean;
  user: string;
  tierName: string;
  error: string;
  manageUrl: string;
  getKeyUrl: string;
}

/** The optional Apex Labs key: free during early access, the same key as Apex Commentator. */
/** What the app sends from this PC, in short, and the full notice on GitHub. */
function privacyCard(): HTMLElement {
  const c = h('div', 'form');
  const list = h('ul', 'small');
  for (const line of [
    'No accounts, no analytics, no tracking, no ads. Your settings, laps, logs and layouts stay on this PC.',
    'Update check: a download request to GitHub when the app starts (off under Updates).',
    'Licence key, if you enter one: the key, a random PC id and the app version, to the Apex Labs key service.',
    'Shift points and pit stop times, if shared (Racing data): the game, the car and the numbers only; no name, ID or IP address is kept.',
    'Garage 61 and iRacing league import, only if you connect them, through their own sign-in.',
  ])
    list.append(h('li', '', line));
  c.append(list, button('Read the privacy notice', () => client.send({ op: 'openUrl', url: 'https://github.com/ShamzOut2/Overlay-Releases/blob/main/PRIVACY.md' }), 'subtle'));
  return c;
}

function licenceCard(): HTMLElement {
  const c = card('Licence');
  const status = h('div', 'notice', 'Checking…');
  const error = h('p', 'small');
  error.style.color = 'var(--bad)';
  const input = h('input');
  input.placeholder = 'APEX-XXXX-XXXX-XXXX-XXXX';
  input.autocomplete = 'off';
  input.spellcheck = false;
  input.setAttribute('aria-label', 'Apex Labs key');
  input.style.flex = '1 1 260px';
  const bar = h('div', 'toolbar');
  const call = async (method: string, path: string, body?: unknown) => {
    bar.querySelectorAll('button').forEach((b) => (b.disabled = true));
    try {
      const r = await fetch(path, { method, headers: body ? { 'content-type': 'application/json' } : {}, body: body ? JSON.stringify(body) : undefined });
      const data = await r.json().catch(() => ({}));
      if (!r.ok) throw new Error(data.error || `Request failed (${r.status})`);
      render(data as LicenceStatus);
      return true;
    } catch (e) {
      text(error, (e as Error).message);
      bar.querySelectorAll('button').forEach((b) => (b.disabled = false));
      return false;
    }
  };
  // Once added, the key is hidden (APEX-••••-••••-••••-••••) until Show is pressed, so it isn't on
  // screen while streaming. A new key starts hidden again.
  let shownKey = '';
  let keyShown = false;
  const mask = (key: string) => key.split('-').map((part, i) => (i === 0 && part === 'APEX' ? part : '•'.repeat(part.length))).join('-');
  const render = (st: LicenceStatus) => {
    if (st.key !== shownKey) keyShown = false;
    shownKey = st.key;
    text(status, st.valid ? `${st.tierName} · registered to ${st.user || 'you'}` : st.hasKey ? 'Key added, not confirmed yet.' : 'No key added.');
    status.classList.toggle('good', st.valid);
    text(error, st.error);
    const open = (url: string) => () => client.send({ op: 'openUrl', url });
    if (st.hasKey) {
      const code = h('code', 'licence-key');
      code.setAttribute('aria-label', 'Your key');
      const show = button('Show', () => {
        keyShown = !keyShown;
        paint();
      });
      const paint = () => {
        text(code, keyShown ? st.key : mask(st.key));
        code.style.userSelect = keyShown ? 'all' : 'none';
        code.style.opacity = keyShown ? '' : '0.7';
        text(show, keyShown ? 'Hide' : 'Show');
        show.title = keyShown ? 'Hide the key' : 'Show the full key';
        show.setAttribute('aria-pressed', String(keyShown));
      };
      paint();
      bar.replaceChildren(
        code,
        show,
        button('Check now', () => void call('POST', '/api/licence/check')),
        button('Manage key', open(st.manageUrl)),
        button('Remove from this PC', () => void call('DELETE', '/api/licence'), 'danger'),
      );
    } else {
      input.value = '';
      const add = () => {
        if (!input.value.trim()) return text(error, 'Paste your key first.');
        void call('POST', '/api/licence', { key: input.value });
      };
      input.onkeydown = (e) => {
        if (e.key === 'Enter') add();
      };
      bar.replaceChildren(input, button('Add key', add, 'primary'), button('Get your key', open(st.getKeyUrl)));
    }
  };
  c.append(
    h('p', 'dim', 'Apex Overlays is free during early access and works without a key. A free Apex Labs key registers you, works in Apex Commentator too, and is how paid plans and team or league perks will reach you later.'),
    status,
    bar,
    error,
  );
  fetch('/api/licence')
    .then((r) => r.json())
    .then(render)
    .catch(() => text(status, 'Licence status unavailable.'));
  return c;
}

function updatesCard(): HTMLElement {
  const cfg = state.config!;
  const u = state.update;
  const c = card('Updates');
  const current = u?.current ? `You have version ${u.current}.` : '';
  const line: Record<string, string> = {
    unsupported: u?.message ?? 'Updates are installed by the Apex Overlays desktop app.',
    idle: 'Not checked yet.',
    checking: 'Checking for updates…',
    none: 'You are on the latest version.',
    available: `Version ${u?.version} is available.`,
    downloading: `Downloading version ${u?.version}… ${u?.progress ?? 0}%`,
    installing: 'Installing — Apex Overlays will restart.',
    error: `Update check failed: ${u?.message ?? 'unknown error'}`,
  };
  const status = h('div', `notice${u?.status === 'available' ? ' good' : ''}`, `${current} ${line[u?.status ?? 'idle'] ?? ''}`);
  const bar = h('div', 'toolbar');
  if (u?.status !== 'unsupported') {
    bar.append(button('Check for updates', () => client.send({ op: 'checkUpdate' })));
    if (u?.status === 'available') bar.append(button(`Install ${u.version} and restart`, () => client.send({ op: 'installUpdate' }), 'primary'));
  }
  const auto = h('label', 'inline');
  const cb = h('input');
  cb.type = 'checkbox';
  cb.className = 'switch';
  cb.checked = cfg.autoCheckUpdates ?? true;
  cb.onchange = () => {
    cfg.autoCheckUpdates = cb.checked;
    save();
  };
  auto.append(cb, ' Check for updates when the app starts (and offer them in a pop-up)');
  // This version's changes, and the tour that points them out.
  const wn = h('div', 'toolbar');
  wn.append(button(`What’s new in ${state.status?.version ?? 'this version'}`, () => void showWhatsNew()), button('Show me the changes', () => void startTour()));
  c.append(status, bar, auto, wn);
  const pp = cfg.updatePostpone;
  if (pp?.version) {
    const until = pp.until == null ? `Version ${pp.version} is skipped — the pop-up won't offer it again.` : `The pop-up for version ${pp.version} is postponed until ${new Date(pp.until * 1000).toLocaleString()}.`;
    if (pp.until == null || pp.until * 1000 > Date.now()) {
      c.append(
        h('p', 'dim small', until),
        button('Remind me again on start-up', () => {
          cfg.updatePostpone = null;
          save(true);
        }),
      );
    }
  }
  if (u?.status === 'available') {
    const releases = u.releases?.length ? u.releases : u.notes ? [{ version: u.version ?? '', notes: u.notes }] : [];
    if (releases.length > 1) c.append(h('h3', '', `What’s new in the ${releases.length} versions since yours`), releaseHistory(releases));
    else if (releases.length) c.append(h('h3', '', `What’s new in ${u.version}`), releaseHistory(releases));
  }
  return c;
}

/** Track outline + corner list editor for the current track. */
function cornersCard(rerender: () => void): HTMLElement {
  const cfg = state.config!;
  const tm = state.trackmap;
  const c = card('Track map & corners');
  const outline = h('select');
  for (const [v, t] of [
    ['iracing', 'iRacing’s official track map (recorded from my driving if a track has none)'],
    ['recorded', 'Recorded from my own driving'],
  ]) {
    const o = h('option', '', t);
    o.value = v;
    outline.append(o);
  }
  outline.value = cfg.trackOutline ?? 'iracing';
  outline.onchange = () => {
    cfg.trackOutline = outline.value as 'iracing' | 'recorded';
    save(true);
  };
  const outlineRow = h('label', 'field');
  outlineRow.append(h('span', 'field-label', 'Track outline'), outline);
  c.append(outlineRow);
  if (!tm?.trackId) {
    c.append(h('p', 'dim', 'Join a session to manage the track outline and corner names for that track.'));
    return c;
  }
  const key = String(tm.trackId);
  const custom = cfg.trackCorners?.[key];
  const sourceText: Record<string, string> = { custom: 'your custom list', iracing: 'iRacing’s map turns (names from the app’s own list, where it has them)', mock: 'the built-in simulator', none: 'none yet (iRacing’s map has no turns for this track: add your own)' };
  c.append(
    h(
      'p',
      'dim',
      `${tm.trackName}: outline ${({ iracing: 'from iRacing’s official track map', recorded: 'recorded from your driving', library: 'from the shared map library', mock: 'from the simulator' } as Record<string, string>)[tm.source ?? ''] ?? (tm.recording ? 'recording…' : 'not recorded yet')}. Corners from ${sourceText[tm.cornersSource] ?? tm.cornersSource}.`,
    ),
    button('Re-record track outline', () => client.send({ op: 'resetTrackMap' })),
  );
  const list = custom ?? tm.corners;
  const table = h('table', 'corners');
  const head = h('tr');
  for (const t of ['Turn', 'Name', 'Start %', 'End %', '']) head.append(h('th', '', t));
  table.append(head);
  list.forEach((corner, i) => {
    const tr = h('tr');
    const cell = (node: Node) => {
      const td = h('td');
      td.append(node);
      tr.append(td);
    };
    if (!custom) {
      tr.append(h('td', '', corner.number > 0 ? String(corner.number) : '–'), h('td', '', corner.name || '–'), h('td', '', (corner.start * 100).toFixed(1)), h('td', '', (corner.end * 100).toFixed(1)), h('td'));
      table.append(tr);
      return;
    }
    const num = h('input');
    num.type = 'number';
    num.value = String(corner.number);
    num.oninput = () => {
      corner.number = parseInt(num.value, 10) || 0;
      save();
    };
    const name = h('input', 'cname');
    name.value = corner.name;
    name.placeholder = 'e.g. Eau Rouge';
    name.oninput = () => {
      corner.name = name.value;
      save();
    };
    const pct = (field: 'start' | 'end') => {
      const inp = h('input');
      inp.type = 'number';
      inp.step = '0.1';
      inp.value = (corner[field] * 100).toFixed(1);
      inp.oninput = () => {
        const v = parseFloat(inp.value);
        if (Number.isFinite(v)) {
          corner[field] = Math.min(1, Math.max(0, v / 100));
          save();
        }
      };
      return inp;
    };
    cell(num);
    cell(name);
    cell(pct('start'));
    cell(pct('end'));
    cell(
      button(
        '✕',
        () => {
          custom.splice(i, 1);
          save();
          rerender();
        },
        'mini',
      ),
    );
    table.append(tr);
  });
  const bar = h('div', 'toolbar');
  if (!custom) {
    bar.append(
      button(
        list.length ? 'Edit these corners' : 'Create a corner list',
        () => {
          cfg.trackCorners = { ...(cfg.trackCorners ?? {}), [key]: list.map((x) => ({ ...x })) };
          save();
          rerender();
        },
        'primary',
      ),
    );
  } else {
    bar.append(
      button(
        'Add corner at my car’s position',
        async () => {
          // Your car's position, fetched now (the page does not stream it, to save CPU).
          const p = (await fetchOnce<Player>('player'))?.lapPct ?? state.player?.lapPct ?? 0;
          custom.push({ name: '', number: (custom.reduce((m, x) => Math.max(m, x.number), 0) || 0) + 1, start: Math.max(0, p - 0.005), end: Math.min(1, p + 0.005) });
          custom.sort((a, b) => a.start - b.start);
          save();
          rerender();
        },
        'primary',
      ),
      button('Revert to downloaded corners', () => {
        const next = { ...cfg.trackCorners };
        delete next[key];
        cfg.trackCorners = next;
        save();
        rerender();
      }),
    );
  }
  c.append(table, bar, h('p', 'dim small', 'Tip: drive to a corner, then click “Add corner at my car’s position”. Corner labels are switched on in the Track map overlay settings.'));
  return c;
}

/** Switch to a saved layout, keeping the arrangement in use in the layout it came from. */
// Your Garage 61 teams, for the delta bar's team choice.
CHOICES.g61Teams = () => (state.garage61?.teams ?? []).map((t) => [t.slug, t.name]);

export function applyLayout(id: string) {
  const cfg = state.config!;
  const next = cfg.layouts?.find((l) => l.id === id);
  if (!next) return;
  const active = cfg.layouts.find((l) => l.id === cfg.activeLayout);
  if (active) active.overlays = structuredClone(cfg.overlays);
  // Overlays the layout does not have come along switched off (same id), so their hotkeys
  // work in every layout. Matches Config::apply_layout in the app.
  const missing = cfg.overlays.filter((o) => !next.overlays.some((n) => n.id === o.id)).map((o) => ({ ...structuredClone(o), enabled: false }));
  cfg.overlays = [...structuredClone(next.overlays), ...missing];
  cfg.activeLayout = id;
  save(true);
}

/** Live readings of what Apex Overlays uses, updated in place once a second. */
const monitorView = {
  tiles: new Map<string, HTMLElement>(),
  /** The headline readings' graphs (last minute), and their history. */
  sparks: new Map<string, SVGPolylineElement>(),
  hist: new Map<string, number[]>(),
  /** The table of each overlay's drawing cost, and the last drive's summary. */
  costs: null as HTMLElement | null,
  drive: null as HTMLElement | null,
  driveKey: '',
};

/** The last drive: what the app used while you drove (recorded with this page closed). */
function drawDrive() {
  const box = monitorView.drive;
  const m = state.monitor;
  if (!box || !m) return;
  const r = m.lastDrive;
  const key = `${m.driving ? 1 : 0}|${r ? `${r.seconds}|${r.peakAt}|${r.cpu}` : ''}`;
  if (key === monitorView.driveKey) return;
  monitorView.driveKey = key;
  const pct = (v: number) => `${v.toFixed(1)}%`;
  const clock = (sec: number) => `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
  if (!r) {
    box.replaceChildren(h('p', 'dim small', m.driving ? 'Recording this drive: the summary shows here once you are back in the pits.' : 'Nothing recorded yet. Each time you drive (in the car, off pit road), the app records what it uses, even with this window closed, and sums it up here.'));
    return;
  }
  const tile = (label: string, value: string, sub: string, help: string, warn = false) => {
    const t = h('div', 'mon-tile');
    t.title = help;
    const v = h('div', `mon-tile-val${warn ? ' warn' : ''}`, value);
    t.append(h('div', 'mon-tile-label', label), v, h('div', 'mon-tile-sub', sub));
    return t;
  };
  const grid = h('div', 'mon-tiles');
  grid.append(
    tile('Average', pct(r.cpu), `engine ${pct(r.cpuApp)} · windows ${pct(r.cpuWindows)}`, 'The app and its overlay windows over the drive, % of your PC', r.cpu >= 5),
    tile('Peak', pct(r.peakCpu), `${clock(r.peakAt)} in · PC ${pct(r.peakSystemCpu)}`, 'The busiest second of the drive, and how busy your whole PC was then', r.peakCpu >= 8),
    tile('Windows at the peak', pct(r.peakCpuWindows), `drawing ${pct(r.peakCpuGpu)} · pages ${pct(r.peakCpuPages)}`, 'Drawing: WebView2 putting the windows on screen. Pages: the overlays themselves'),
    tile('Drawing (average)', pct(r.cpuGpu), `pages ${pct(r.cpuPages)}`, 'Of the windows’ CPU: putting them on screen (GPU process) against the pages themselves'),
    tile('Time above 8%', clock(r.secondsHigh), `of ${clock(r.seconds)} driven`, 'How long the app used more than 8% of your PC', r.secondsHigh > 0),
  );
  const busiest = (list: { name: string; ms: number }[]) => list.slice(0, 5).map((o) => `${o.name} ${o.ms.toFixed(1)} ms/s`).join(' · ') || '–';
  box.replaceChildren(
    h('p', 'dim small', `${m.driving ? 'Recording now. ' : ''}Last drive: ${clock(r.seconds)} in the car, off pit road.`),
    grid,
    h('p', 'small', `Busiest overlays over the drive: ${busiest(r.overlays)}`),
    h('p', 'small', `At the peak: ${busiest(r.peakOverlays)}`),
  );
}

/** Each overlay window's drawing cost: which overlays the "Windows CPU" goes on. */
function drawCosts() {
  const box = monitorView.costs;
  const m = state.monitor;
  if (!box || !m) return;
  const list = m.overlays ?? [];
  if (!list.length) {
    box.replaceChildren(h('p', 'dim small', 'No overlay windows open.'));
    return;
  }
  const cfg = state.config;
  const top = Math.max(5, ...list.map((c) => c.ms));
  const rows = list.map((c) => {
    const o = cfg?.overlays.find((x) => x.id === c.id);
    const name = o?.name || c.name || byKind(c.kind)?.name || c.kind;
    const bar = h('span', 'cost-bar');
    bar.style.setProperty('--w', `${Math.min(100, (c.ms / top) * 100).toFixed(1)}%`);
    // 10 ms of work a second is 1% of one core.
    const row = h('div', `cost-row${c.ms >= 15 ? ' bad' : c.ms >= 5 ? ' warn' : ''}${c.hidden ? ' hidden' : ''}`);
    row.append(
      h('span', 'cost-name', name),
      bar,
      h('span', 'cost-ms', `${c.ms.toFixed(1)} ms/s`),
      h('span', 'cost-hz', c.hidden ? 'hidden' : `${Math.round(c.updates)}/s`),
    );
    row.title = `${name}: ${c.ms.toFixed(1)} ms of script each second (${(c.ms / 10).toFixed(1)}% of one CPU core), ${Math.round(c.updates)} updates a second${c.hidden ? '; hidden, so drawing nothing' : ''}`;
    return row;
  });
  box.replaceChildren(...rows);
}

/** The readings at the top of General, each with its last minute as a small graph. */
const HEADLINE: [string, (m: NonNullable<typeof state.monitor>) => number, number][] = [
  ['cpu', (m) => m.cpu, 5],
  ['memory', (m) => m.memoryMb, 50],
  ['sent', (m) => m.sentKbps, 10],
  ['tick', (m) => m.tickUs, 100],
];

function headlineTiles(): HTMLElement {
  const row = h('section', 'gen-tiles');
  row.setAttribute('aria-label', 'Live readings');
  for (const [id] of HEADLINE) {
    const s = STATS.find((x) => x.id === id)!;
    const tile = h('div', 'gen-tile');
    tile.title = s.help;
    const v = h('div', 'gen-tile-val', '–');
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 100 24');
    svg.setAttribute('preserveAspectRatio', 'none');
    svg.setAttribute('aria-hidden', 'true');
    svg.classList.add('gen-spark');
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
    svg.append(line);
    tile.append(h('div', 'gen-tile-label', s.label), v, svg);
    monitorView.tiles.set(id, v);
    monitorView.sparks.set(id, line);
    row.append(tile);
  }
  return row;
}

/** Shows the latest readings; `record`: a new reading arrived (added to the graphs). */
function drawMonitor(record = false) {
  const m = state.monitor;
  if (!m) return;
  for (const [id, get] of HEADLINE) {
    if (!record) break;
    const hst = monitorView.hist.get(id) ?? [];
    hst.push(get(m));
    if (hst.length > 60) hst.shift();
    monitorView.hist.set(id, hst);
  }
  for (const s of STATS) {
    const el = monitorView.tiles.get(s.id);
    if (!el) continue;
    // The headline readings roll to their new value; the rest change in place.
    if (monitorView.sparks.has(s.id)) roll(el, s.value(m));
    else el.textContent = s.value(m);
    const lvl = s.level?.(m, 5) ?? '';
    el.classList.toggle('warn', lvl === 'warn');
    el.classList.toggle('bad', lvl === 'bad');
  }
  drawCosts();
  drawDrive();
  // Each headline reading over the last minute, scaled to its own peak (with a floor).
  for (const [id, , floor] of HEADLINE) {
    const pts = monitorView.hist.get(id) ?? [];
    const top = Math.max(floor, ...pts);
    monitorView.sparks.get(id)?.setAttribute('points', pts.map((v, i) => `${(i / 59) * 100},${23 - (v / top) * 21}`).join(' '));
  }
}

listen((t) => {
  if (t === 'monitor' && monitorView.tiles.size && document.contains([...monitorView.tiles.values()][0])) drawMonitor(true);
});

/** Overlays page: whose overlays these are, and copying the other game's. */
function gameStrip(rerender: () => void): HTMLElement[] {
  const cfg = state.config!;
  const game = cfg.layoutGame ?? '';
  if (!game) return [];
  const others = Object.entries(cfg.gameSets ?? {}).filter(([g, set]) => g !== game && set.overlays.length);
  const strip = h('div', 'notice game-strip');
  strip.append(
    h('span', '', `Overlays for ${gameName(game)}. Each game keeps its own overlays and layouts: pick the other game under General → Game to set it up.`),
  );
  for (const [g, set] of others) {
    strip.append(
      button(`Copy ${gameName(g)}’s overlays here`, () => {
        if (!confirm(`Replace ${gameName(game)}’s overlays and layouts with a copy of ${gameName(g)}’s?`)) return;
        cfg.overlays = structuredClone(set.overlays);
        cfg.layouts = structuredClone(set.layouts);
        cfg.activeLayout = set.activeLayout;
        save(true);
        rerender();
      }),
    );
  }
  return [strip];
}

/** A game's name for people ('iracing' → iRacing). */
export function gameName(id: string): string {
  return id === 'mock' ? 'Mock sim' : id === 'lmu' ? 'Le Mans Ultimate' : 'iRacing';
}

/** Which game to read: automatic, or one chosen by hand. */
function gameCard(): HTMLElement {
  const cfg = state.config!;
  const c = card('Game');
  c.append(
    h('p', 'dim', 'Apex Overlays reads iRacing and Le Mans Ultimate. Automatic switches to whichever game you start; pick one to stay with it.'),
    form(
      [
        {
          key: 'game',
          label: 'Game',
          type: 'select',
          default: 'auto',
          options: [
            ['auto', 'Automatic'],
            ['iracing', 'iRacing'],
            ['lmu', 'Le Mans Ultimate'],
          ],
          help: 'Automatic: whichever game is running',
        },
      ],
      { game: cfg.game ?? 'auto' },
      (_k, v) => {
        cfg.game = v as 'auto' | 'iracing' | 'lmu';
        save();
      },
    ),
  );
  const s = state.status;
  const auto = (cfg.game ?? 'auto') === 'auto';
  const line = !s
    ? 'Not connected to the app.'
    : s.connected
      ? `Reading ${gameName(s.source)}${auto ? ' (found automatically)' : ''}.`
      : s.source
        ? `Waiting for ${gameName(s.source)} — start a session in the game.`
        : 'Looking for iRacing or Le Mans Ultimate — start a session in either game.';
  c.append(h('div', `notice${s?.connected ? ' good' : ''}`, line));
  c.append(
    h(
      'p',
      'dim small',
      'Le Mans Ultimate: its built-in shared memory must be on. Turn on “Enable Plugins” in the game’s settings, then restart the game. No plugin needs installing.',
    ),
    h(
      'p',
      'dim small',
      'LMU has no iRating, licences or incident points, so those columns stay empty. Track maps draw themselves within about a lap.',
    ),
    withLmuBadge(button('Export my LMU track maps', async () => {
      // For the shared map library, so other drivers get these tracks without mapping them.
      try {
        const r = await fetch('/api/lmu-track-maps');
        const d = (await r.json()) as { maps: unknown[] };
        if (!d.maps?.length) {
          alert('No Le Mans Ultimate track maps yet: they are made as you go on track in LMU.');
          return;
        }
        download('apex-lmu-track-maps.json', d);
      } catch {
        alert('Could not read the track maps.');
      }
    })),
  );
  return c;
}

/** VR (SteamVR overlays or the OpenXR layer, desktop app on Windows). */
function vrCard(): HTMLElement {
  const cfg = state.config!;
  cfg.vr ??= { enabled: false, mode: 'auto', distance: 0.9, width: 1.2, height: -0.05, offset: 0 };
  cfg.vr.mode ??= 'auto';
  const c = card('VR');
  c.append(
    h(
      'p',
      'dim',
      'Shows your overlays in the headset, as on your screen. Each overlay’s VR tab sets where it goes.',
    ),
    form(
      [
        { key: 'enabled', label: 'Show overlays in VR', type: 'bool', default: false },
        {
          key: 'mode',
          label: 'How',
          type: 'select',
          default: 'auto',
          options: [
            ['auto', 'Automatic (recommended)'],
            ['openxr', 'OpenXR only (no SteamVR needed)'],
            ['steamvr', 'SteamVR overlays only'],
          ],
          help: 'Automatic: drawn inside the game with OpenXR (Virtual Desktop, Quest Link, Pimax…), otherwise SteamVR overlays',
        },
        { key: 'distance', label: 'Screen layout: distance in front', type: 'number', default: 0.9, min: 0.2, max: 5, step: 0.05, unit: 'm', help: 'Overlays placed “as on my screen” sit on an imaginary screen this far away' },
        { key: 'width', label: 'Screen layout: width', type: 'number', default: 1.2, min: 0.2, max: 6, step: 0.05, unit: 'm' },
        { key: 'height', label: 'Screen layout: raise / lower', type: 'number', default: -0.05, min: -2, max: 2, step: 0.01, unit: 'm' },
        { key: 'offset', label: 'Screen layout: move left / right', type: 'number', default: 0, min: -2, max: 2, step: 0.01, unit: 'm', help: '+ moves every overlay placed “as on my screen” to the right' },
      ],
      cfg.vr as unknown as Record<string, unknown>,
      (k, v) => {
        (cfg.vr as unknown as Record<string, unknown>)[k] = v;
        save();
      },
    ),
  );
  const v = state.vr;
  const line: Record<string, string> = {
    off: 'Off.',
    waiting: v?.message ? (cfg.vr.mode === 'steamvr' ? `Waiting for SteamVR — ${v.message}.` : `${v.message}.`) : 'Waiting for SteamVR.',
    on: `In VR: ${v?.overlays ?? 0} overlay${v?.overlays === 1 ? '' : 's'} showing.${v?.message ? ` ${v.message}.` : ''}`,
    error: `VR is not working: ${v?.message ?? ''}`,
  };
  c.append(h('div', `notice${v?.status === 'on' ? ' good' : ''}`, v ? (line[v.status] ?? v.status) : 'VR works in the Apex Overlays desktop app on Windows, with SteamVR or any OpenXR runtime.'));
  // Separate VR positions: moving overlays in VR leaves the screen layout alone.
  const ownVr = cfg.overlays.filter((o) => o.vrRect).length;
  c.append(
    h(
      'p',
      'dim small',
      'In VR, moving overlays only changes their VR positions; your screen layout is kept.',
    ),
  );
  if (ownVr)
    c.append(
      button(`Reset VR positions to the screen layout (${ownVr} overlay${ownVr === 1 ? '' : 's'})`, () => {
        for (const o of cfg.overlays) o.vrRect = null;
        save();
      }),
    );
  c.append(
    h(
      'p',
      'dim small',
      'Set a “Recentre VR” hotkey under Hotkeys to re-centre the overlays on where your head is.',
    ),
    h(
      'p',
      'dim small',
      'Virtual Desktop: set the OpenXR runtime to VDXR in the Streamer, then pick OpenXR in iRacing. No SteamVR needed.',
    ),
    h(
      'p',
      'dim small',
      'Le Mans Ultimate works the same way, and keeps its own overlays and VR positions.',
    ),
    h(
      'p',
      'dim small',
      'The first time, Windows asks to register the OpenXR layer. Restart the game after turning VR on. Works with NextLevelXR and OpenXR Toolkit.',
    ),
    h(
      'p',
      'dim small',
      'Overlays missing or cropped with other OpenXR layers? Use the free “OpenXR API Layers GUI” to move “XR_APILAYER_APEX_overlays” to the other end of the list.',
    ),
  );
  return c;
}

function monitoringCard(): HTMLElement {
  const cfg = state.config!;
  const c = card('Monitoring');
  c.append(h('p', 'dim', 'What Apex Overlays uses right now: the app and all its overlay windows. Hover a reading for what it means.'));
  const grid = h('div', 'mon-tiles');
  // The headline readings are at the top of the page; the rest here.
  for (const s of STATS.filter((x) => !HEADLINE.some(([id]) => id === x.id))) {
    const tile = h('div', 'mon-tile');
    tile.title = s.help;
    const v = h('div', 'mon-tile-val', '–');
    tile.append(h('div', 'mon-tile-label', s.label), v);
    monitorView.tiles.set(s.id, v);
    grid.append(tile);
  }
  // The on-screen widget: one Performance monitor overlay.
  const widget = cfg.overlays.find((o) => o.kind === 'monitor');
  const row = h('div', 'toolbar mon-widget');
  const sw = h('label', 'inline');
  const cb = h('input');
  cb.type = 'checkbox';
  cb.className = 'switch';
  cb.checked = !!widget?.enabled;
  cb.onchange = () => {
    let o = cfg.overlays.find((x) => x.kind === 'monitor');
    if (!o && cb.checked) {
      const d = byKind('monitor')!;
      o = { id: uid('monitor'), kind: 'monitor', name: '', enabled: true, x: 1680, y: 40, width: d.size[0], height: d.size[1], settings: {} };
      cfg.overlays.push(o);
    } else if (o) o.enabled = cb.checked;
    save(true);
  };
  sw.append(cb, ' Show a performance widget on screen');
  row.append(
    sw,
    button('Choose what it shows…', () => {
      let o = cfg.overlays.find((x) => x.kind === 'monitor');
      if (!o) {
        const d = byKind('monitor')!;
        o = { id: uid('monitor'), kind: 'monitor', name: '', enabled: false, x: 1680, y: 40, width: d.size[0], height: d.size[1], settings: {} };
        cfg.overlays.push(o);
        save(true);
      }
      selected = o.id;
      ui.tab.set(o.id, 'What to show');
      location.hash = '#overlays';
    }),
  );
  // Which overlays the windows' CPU goes on.
  const costs = h('div', 'cost-list');
  monitorView.costs = costs;
  const drive = h('div', 'mon-drive');
  monitorView.drive = drive;
  monitorView.driveKey = '';
  c.append(
    grid,
    h('h4', 'mon-sub', 'While you drive'),
    drive,
    h('h4', 'mon-sub', 'Each overlay'),
    h('p', 'dim small', 'The time each overlay window’s script spends a second working out what to show (10 ms/s is 1% of one CPU core), and how many updates it draws a second, busiest first. Drawing it on screen comes on top (part of Windows CPU above) and grows with it. Turning off overlays you don’t use, or setting Overlay update rate to Light, brings it down.'),
    costs,
    row,
  );
  drawMonitor();
  return c;
}

/** The kind of a log line: a problem (error, warning, crash), a heading, or the rest. */
export function logLineKind(line: string): 'error' | 'warn' | 'head' | 'info' {
  if (/^(====|----)/.test(line)) return 'head';
  if (/^\s+\d+x\s+ERROR\b/.test(line)) return 'error';
  if (/^\s+\d+x\s+WARN\b/.test(line)) return 'warn';
  if (!/^\d/.test(line)) return 'info';
  const words = line.split(/\s+/).slice(0, 5);
  if (words.includes('ERROR')) return 'error';
  if (words.includes('WARN')) return 'warn';
  return 'info';
}

/** The log in the app: problems in colour, a filter to show only them (with the session
 *  headings, to see where they happened) and buttons to step through them. */
function logViewer(): { el: HTMLElement; toggle: () => void } {
  const el = h('div', 'log-viewer');
  el.hidden = true;
  const counts = h('span', 'dim small');
  const only = h('input');
  only.type = 'checkbox';
  const onlyLabel = h('label', 'small', ' Problems only');
  onlyLabel.prepend(only);
  const list = h('div', 'log-lines');
  let lines: HTMLElement[] = [];
  let at = -1;
  const problems = () => lines.filter((l) => l.dataset.kind === 'error' || l.dataset.kind === 'warn');
  const step = (dir: number) => {
    const ps = problems().filter((l) => /^\d/.test(l.textContent ?? ''));
    if (!ps.length) return;
    at = (at + dir + ps.length) % ps.length;
    lines.forEach((l) => l.classList.remove('at'));
    ps[at].classList.add('at');
    ps[at].scrollIntoView({ block: 'center' });
  };
  const filter = () => {
    for (const l of lines) l.hidden = only.checked && l.dataset.kind === 'info';
  };
  only.addEventListener('change', filter);
  const load = async () => {
    const r = await fetch('/api/log')
      .then((x) => x.json())
      .catch(() => null);
    lines = [];
    at = -1;
    for (const t of String(r?.text ?? '').split('\n')) {
      if (!t) continue;
      // Lines under a problem (a crash's backtrace) go with it.
      const prev = lines[lines.length - 1]?.dataset.kind as ReturnType<typeof logLineKind> | undefined;
      const kind = /^\s+\|/.test(t) && prev ? prev : logLineKind(t);
      const l = h('div', `log-line ${kind}`, t);
      l.dataset.kind = kind;
      lines.push(l);
    }
    list.replaceChildren(...lines);
    const n = (k: string) => lines.filter((l) => l.dataset.kind === k && /^\d/.test(l.textContent ?? '')).length;
    text(counts, `${n('error')} errors, ${n('warn')} warnings`);
    filter();
    list.scrollTop = list.scrollHeight;
  };
  const bar = h('div', 'row');
  bar.append(
    counts,
    onlyLabel,
    button('Previous problem', () => step(-1)),
    button('Next problem', () => step(1)),
    button('Refresh', () => void load()),
  );
  el.append(bar, list);
  return {
    el,
    toggle: () => {
      el.hidden = !el.hidden;
      if (!el.hidden) void load();
    },
  };
}

/** The pit stop actions: id, name, group, what it does. */
const PIT_ACTIONS: [string, string, 'fuel' | 'tyres', string][] = [
  ['fuelPlan', 'Fuel: the calculator’s amount', 'fuel', 'Sets the fuel to add to what the Fuel calculator says gets you to the finish'],
  ['planStop', 'Next stop as planned', 'fuel', 'Sets the next stop to your race plan’s (Stint planner): the fuel it adds, worked out again from the race, and new tyres or none'],
  ['fuelAdd', 'Fuel: add more', 'fuel', ''],
  ['fuelRemove', 'Fuel: add less', 'fuel', 'Down to none: fuel unticked'],
  ['fuelFull', 'Fuel: fill up', 'fuel', ''],
  ['fuelToggle', 'Fuel: on / off', 'fuel', 'Ticks or unticks refuelling, keeping the amount'],
  ['autoFuelToggle', 'Auto fuel: on / off', 'fuel', 'iRacing’s own auto fuel. Sent through iRacing’s chat, so iRacing must be the active window'],
  ['tearoffToggle', 'Windscreen tear-off: on / off', 'fuel', ''],
  ['fastRepairToggle', 'Fast repair: on / off', 'fuel', ''],
  ['pitClear', 'Clear everything', 'fuel', 'Unticks fuel, tyres, tear-off and fast repair'],
  ['tyresAll', 'Tyres: all four on / off', 'tyres', ''],
  ['tyresFront', 'Tyres: fronts on / off', 'tyres', ''],
  ['tyresRear', 'Tyres: rears on / off', 'tyres', ''],
  ['tyresLeft', 'Tyres: lefts on / off', 'tyres', 'For ovals: the left side'],
  ['tyresRight', 'Tyres: rights on / off', 'tyres', 'For ovals: the right side'],
  ['tyreLF', 'Tyre: left front on / off', 'tyres', ''],
  ['tyreRF', 'Tyre: right front on / off', 'tyres', ''],
  ['tyreLR', 'Tyre: left rear on / off', 'tyres', ''],
  ['tyreRR', 'Tyre: right rear on / off', 'tyres', ''],
  ['pressureUp', 'Tyre pressures up', 'tyres', ''],
  ['pressureDown', 'Tyre pressures down', 'tyres', ''],
  ['compoundNext', 'Tyre compound: next', 'tyres', 'Dry, wet… for cars with more than one'],
];

/** Which wheels and button boxes the app reads (their buttons can be hotkeys). */
function controllersNote(): HTMLElement {
  const p = h('p', 'dim small');
  const draw = () => {
    const list = state.controllers ?? [];
    text(
      p,
      list.length
        ? `Wheel buttons: click 🎮 next to a hotkey, then press the button. Found: ${list.map((d) => d.name).join(', ')}.`
        : 'Wheel buttons: click 🎮 next to a hotkey, then press a button on your wheel or button box (plug it in first; the desktop app on Windows reads them).',
    );
  };
  listen((t) => {
    if (t === 'controllers' && p.isConnected) draw();
  });
  draw();
  return p;
}

/** SimHub: the Apex Overlays plugin, made and installed on this PC. */
function simhubCard(): HTMLElement {
  const st = h('p', '');
  const msg = h('p', 'small');
  const btn = button('Install the SimHub plugin', () => {
    client.send({ op: 'simhubInstall' });
    text(msg, 'Making the plugin…');
  });
  const draw = () => {
    const s = (state as Record<string, unknown>).simhub as SimhubState | undefined;
    if (!s) return text(st, 'Looking for SimHub…');
    text(st, !s.found ? 'SimHub not found on this PC.' : s.installed ? `Plugin installed in ${s.folder}.` : `SimHub found in ${s.folder}. The plugin is not installed yet.`);
    btn.disabled = !s.found || !!s.busy;
    text(btn, s.installed ? 'Update the SimHub plugin' : 'Install the SimHub plugin');
    msg.className = `small ${s.error ? 'bad' : s.message ? 'good' : 'dim'}`;
    text(msg, s.busy ? 'Making the plugin…' : (s.error ?? s.message ?? ''));
  };
  listen((t) => {
    if (t === 'simhub' && st.isConnected) draw();
  });
  client.send({ op: 'simhubStatus' });
  draw();
  return card(
    'SimHub',
    h(
      'p',
      'dim',
      'The Apex Overlays plugin for SimHub: every Apex Overlays action (show / hide, layouts, the pit stop controls) under SimHub’s Controls and events for any button SimHub knows, and the fuel calculator and pit stop numbers as SimHub properties (ApexOverlays.Fuel.ToAdd, ApexOverlays.Pit.FuelAdd…) for dashboards on your wheel or phone.',
    ),
    h(
      'p',
      'dim small',
      'With it come two dashboards for Dash Studio, 1280 × 400 for a wheel or dash screen: “Apex Overlays Pit Stop 1280x400” (set up your stop with a button for each change, see what is set and what the last press did) and “Apex Overlays Race 1280x400” (shift lights and a rev bar in each car’s own range, the gear in a box that shows the ignition and the pit limiter, two boxes you choose what to show in: standings, relative, fuel, track map, incidents, pit strategy, timing, tyres or gaps; the car’s settings and the conditions along the bottom; a background that lights up for flags; and full pages). The race dashboard also comes for 800 × 480 and 854 × 480 screens, as “Apex Overlays Race 800x480” and “… 854x480”: pick the one for your screen in Dash Studio. For Assetto Corsa EVO there is “Apex Evo” (one per size: “Apex Evo 1280x400”…), a road-car cluster (1280 × 400, 800 × 480 and 854 × 480; a timing view and a car view: tap its chips or use its hotkey), reading the game’s own numbers. “Apex Overlays All” (one per size) has the pit stop, race and Evo dashboards in one (in each size): set it on a screen once and switch between them with a hotkey or wheel button (Settings → Hotkeys → SimHub race dashboard). Restart SimHub after installing so it loads the dashboard’s type. In SimHub, the plugin has its own tab (Apex Overlays, in the left menu) with every setting of the dashboards and the idle page every dashboard shows while no game is running.',
    ),
    h('p', 'dim small', 'It is made on this PC for the SimHub you have. Windows asks once for permission to put it in SimHub’s folder; then start SimHub and say yes to the new plugin. Install it again after adding layouts or overlays, to give them actions too.'),
    st,
    btn,
    msg,
  );
}

/** The SimHub dashboards' settings: they are set in SimHub, in the plugin's own tab. */
function simhubDashCard(): HTMLElement {
  return card(
    'SimHub dashboards',
    h(
      'p',
      'dim',
      'The Apex Overlays dashboards are set up in SimHub: open SimHub and pick Apex Overlays in its left menu. Everything is there: the race dashboard’s accent, its boxes and what a tap goes through, the chips along the bottom, the shift lights and rev bar, the standings, relative and timing views, the gear box’s ignition key and the background that lights up for flags, as well as which dashboard the all-in-one shows and the idle page. Changes show on the dashboards as you make them. Apex Overlays needs to be running for them to save.',
    ),
    h('p', 'dim small', 'The dashboards’ hotkeys (next view, next dashboard…) stay under Hotkeys here, with the app’s others.'),
  );
}

/** Where the log file is, to open its folder or copy it for a bug report. */
function logsCard(): HTMLElement {
  const where = h('code', '', '…');
  const note = h('p', 'dim small');
  const copyBtn = button('Copy log', async () => {
    const r = await fetch('/api/log').then((x) => x.json()).catch(() => null);
    if (!r?.text) return alert('The log is empty or could not be read.');
    copy(r.text, copyBtn);
  });
  const viewer = logViewer();
  const c = card(
    'Logs',
    h('p', 'dim', 'Everything the app does, and every error, goes in apex.log. If something goes wrong, send that file with your report.'),
    (() => {
      const p = h('p', '', 'Log folder: ');
      p.append(where);
      return p;
    })(),
    button('Open log folder', () => client.send({ op: 'openLogs' })),
    copyBtn,
    button('View log', () => viewer.toggle()),
    note,
    viewer.el,
  );
  fetch('/api/log')
    .then((x) => x.json())
    .then((r) => {
      text(where, r.folder);
      text(note, r.previous ? 'Copy log copies the end of this run’s log; the previous run’s is in the folder.' : '');
    })
    .catch(() => text(where, 'unknown'));
  return c;
}

const generalPage: Page = {
  id: 'general',
  title: 'General',
  render(el) {
    const cfg = state.config!;
    // A backup keeps everything but what is private: the Garage 61 token and the overlays'
    // private settings (a Streamlabs URL), set again after restoring.
    const backup = () => download('apex-overlays.json', { ...cfg, garage61: { ...cfg.garage61, token: '' }, overlays: cfg.overlays.map((o) => ({ ...o, settings: publicSettings(o.settings) })) });
    pageActions(button('Open logs', () => client.send({ op: 'openLogs' })), button('Back up settings', backup));
    const opts = {
      units: cfg.units,
      port: cfg.server.port,
      lanAccess: cfg.server.lanAccess,
      ratingsOfficialOnly: cfg.ratingsOfficialOnly,
      shortClassNames: cfg.shortClassNames,
      updateRate: cfg.updateRate ?? 'balanced',
      closeAction: cfg.closeAction ?? 'ask',
      trayOnPitExit: cfg.trayOnPitExit ?? true,
      overlayWindows: cfg.overlayWindows ?? 'single',
      lmuPrivateQualifying: cfg.lmuPrivateQualifying ?? true,
      uiAnimations: cfg.uiAnimations ?? true,
      startupSplash: cfg.startupSplash ?? true,
      pitShare: cfg.pitRejoin?.share ?? false,
      pitUseShared: cfg.pitRejoin?.useShared ?? true,
      shiftShare: cfg.shiftPoints?.share ?? true,
      shiftUseShared: cfg.shiftPoints?.useShared ?? true,
    };
    const SCHEMA: SettingDef[] = [
            { key: 'pitShare', label: 'Share your stop times', type: 'bool', default: false, group: 'Display', help: 'Opt-in. Each stop you make (iRacing) is sent as six numbers: the car, tyres changed, litres added, how long the fuel took, when it started, and how long you stood. Nothing about you, your session or your track: no name, iRacing ID, key or install ID. It lets others time a stop in a car before they have stopped in it' },
            { key: 'shiftShare', label: 'Share your car’s engine curve', type: 'bool', default: true, group: 'Display', help: 'What the app measures at full throttle of how hard your car pulls at each rpm is sent with the game and the car, nothing else: no name, iRacing ID, key, install ID, session or track. Everyone’s readings for a car make one curve, so the shift lights know where to change up in a car before you have driven every gear flat out. iRacing’s and Le Mans Ultimate’s cars are kept apart' },
            { key: 'shiftUseShared', label: 'Use shared engine curves', type: 'bool', default: true, group: 'Display', help: 'Until your own laps say where to change up in each gear, the shift lights use everyone’s curve for the car with your gearing. Only the game and the car are sent to get it' },
            { key: 'pitUseShared', label: 'Use shared stop times', type: 'bool', default: true, group: 'Display', help: 'Stop times from other drivers’ shared stops, for a car you have not stopped in yet (your own stops always come first). Only the car’s ID is sent to get them' },
            { key: 'units', label: 'Units', type: 'select', default: 'auto', options: [['auto', 'Same as the game'], ['metric', 'Metric'], ['imperial', 'Imperial']], group: 'Display' },
            {
              key: 'overlayWindows',
              label: 'Overlay windows',
              type: 'select',
              default: 'single',
              options: [
                ['single', 'One window for all overlays'],
                ['separate', 'A window for each overlay'],
              ],
              group: 'Display',
              help: 'One window over each monitor holds all its overlays, each where you put it: one surface for Windows to draw, which takes less of your processor and memory than a window for each. In VR each overlay has its own window either way',
            },
            {
              key: 'ratingsOfficialOnly',
              label: 'iRating / SR only in official races',
              type: 'bool',
              default: true,
              help: 'Leagues and hosted sessions do not change iRating or SR',
              group: 'Display',
            },
            {
              key: 'shortClassNames',
              label: 'Short class names (GT3, TCR, LMP2…)',
              type: 'bool',
              default: true,
              help: 'GT3 rather than “GT3 Class”, TCR rather than “Touring Car”; one-make cups keep their names. Leagues use their own class names',
              group: 'Display',
            },
            {
              key: 'lmuPrivateQualifying',
              label: 'Private qualifying: hide other cars',
              type: 'bool',
              default: true,
              help: 'Private qualifying (each driver alone on track): other cars are left off the relative, track map, radar, spotter, battle box and safety alert. Open qualifying (everyone out together) shows them as usual. The app tells which it is: iRacing by the session (Lone Qualify is private), Le Mans Ultimate by the cars passing through each other',
              group: 'Display',
            },
            {
              key: 'updateRate',
              label: 'Overlay update rate',
              type: 'select',
              default: 'balanced',
              options: [
                ['fast', 'Light (least CPU and FPS impact)'],
                ['balanced', 'Balanced (recommended)'],
                ['full', 'Every tick (most CPU)'],
              ],
              help: 'Light: the least CPU and FPS impact: the car’s data (inputs, shift lights) 30 times a second, spotter and radar 20, the map 15, relative 5, standings 2, fuel, tyres and laps once a second. Balanced: the car’s data 60 a second (shift lights, inputs), spotter and radar 30, the map 20, relative 10, standings 5, fuel and tyres 4. Every tick: the car, spotter, radar and map 60 a second, relative 30, standings 20, slow figures 10. Each overlay also redraws only as often as it needs (Smoothness on the busiest ones).',
              group: 'Performance',
            },
            {
              key: 'closeAction',
              label: 'When I close this window',
              type: 'select',
              default: 'ask',
              options: [
                ['ask', 'Ask me'],
                ['quit', 'Close the overlays too'],
                ['keep', 'Keep the overlays running (tray icon)'],
              ],
              group: 'Display',
            },
            {
              key: 'uiAnimations',
              label: 'Animations in this window',
              type: 'bool',
              default: true,
              help: 'The lights as the game connects, pages settling in, the “saved” board. Each plays once and stops; Windows’ “Animation effects: off” turns them off too',
              group: 'Display',
            },
            { key: 'startupSplash', label: 'Start-up screen', type: 'bool', default: true, help: 'The Apex Overlays logo for a moment when the app starts from closed (not when you open this window again from the tray)', group: 'Display' },
            {
              key: 'trayOnPitExit',
              label: 'Minimise to the tray when I leave the pits',
              type: 'bool',
              default: true,
              help: 'This window closes to the tray as you drive out, freeing its CPU and memory for the game. Opened again from the tray while on track, it stays open',
              group: 'Performance',
            },
            { key: 'port', label: 'Port', type: 'number', default: 8182, min: 1024, max: 65535, group: 'Server (restart to apply)' },
            { key: 'lanAccess', label: 'Allow other PCs on my network', type: 'bool', default: false, group: 'Server (restart to apply)' },
          ];
    const rerender = () => this.render(el);
    let refresh = () => {};
    /** Settings shown in Essentials and in their own tab: the page is drawn again so both agree. */
    const TWICE = new Set(['units', 'updateRate']);
    const onChange = (k: string, v: unknown) => {
      if (k === 'units') cfg.units = v as typeof cfg.units;
      if (k === 'port') cfg.server.port = v as number;
      if (k === 'lanAccess') cfg.server.lanAccess = v as boolean;
      if (k === 'ratingsOfficialOnly') cfg.ratingsOfficialOnly = v as boolean;
      if (k === 'shortClassNames') cfg.shortClassNames = v as boolean;
      if (k === 'updateRate') cfg.updateRate = v as 'fast' | 'balanced' | 'full';
      if (k === 'closeAction') cfg.closeAction = v as 'ask' | 'quit' | 'keep';
      if (k === 'trayOnPitExit') cfg.trayOnPitExit = v as boolean;
      if (k === 'overlayWindows') cfg.overlayWindows = v as string;
      if (k === 'startupSplash') cfg.startupSplash = v as boolean;
      if (k === 'uiAnimations') {
        cfg.uiAnimations = v as boolean;
        document.body.classList.toggle('no-motion', v === false);
      }
      if (k === 'lmuPrivateQualifying') cfg.lmuPrivateQualifying = v as boolean;
      if (k === 'shiftShare' || k === 'shiftUseShared') {
        cfg.shiftPoints ??= { share: true, useShared: true };
        if (k === 'shiftShare') cfg.shiftPoints.share = v as boolean;
        else cfg.shiftPoints.useShared = v as boolean;
      }
      if (k === 'pitShare' || k === 'pitUseShared') {
        cfg.pitRejoin ??= { stopSeconds: 0, laneSeconds: 25, share: false, useShared: true };
        if (k === 'pitShare') cfg.pitRejoin.share = v as boolean;
        else cfg.pitRejoin.useShared = v as boolean;
      }
      save();
      if (TWICE.has(k)) rerender();
      else refresh();
    };

    /** A row the page can mark as changed and put back to its default. */
    interface Item {
      el: HTMLElement;
      changed: () => boolean;
      reset: () => void;
      hot?: { get: () => string };
    }
    const dotted = (row: HTMLElement) => {
      row.classList.add('sec-row');
      const d = h('span', 'chg-dot');
      d.title = 'Changed from the default';
      row.prepend(d);
      return row;
    };
    const values = opts as unknown as Values;
    const settingRow = (key: string): Item => {
      const s = SCHEMA.find((x) => x.key === key)!;
      return {
        el: dotted(field(s, values, onChange)),
        changed: () => !same(values[key], s.default),
        reset: () => {
          values[key] = structuredClone(s.default);
          onChange(key, values[key]);
        },
      };
    };
    const GAME: SettingDef = {
      key: 'game',
      label: 'Game',
      type: 'select',
      default: 'auto',
      options: [
        ['auto', 'Automatic'],
        ['iracing', 'iRacing'],
        ['lmu', 'Le Mans Ultimate'],
      ],
      help: 'Automatic: whichever game is running',
    };
    const gameRow = (): Item => ({
      el: dotted(
        field(GAME, { game: cfg.game ?? 'auto' }, (_k, v) => {
          cfg.game = v as 'auto' | 'iracing' | 'lmu';
          save();
          rerender();
        }),
      ),
      changed: () => (cfg.game ?? 'auto') !== 'auto',
      reset: () => {
        cfg.game = 'auto';
        save();
        rerender();
      },
    });
    // The update rate as three cards to pick from.
    const rateDef = SCHEMA.find((x) => x.key === 'updateRate')!;
    const RATE_TEXT: Record<string, [string, string]> = { fast: ['Light', 'Least CPU and FPS impact'], balanced: ['Balanced', 'Recommended'], full: ['Every tick', '60 times a second'] };
    const rateRow = (): Item => {
      const rates = h('div', 'rate-cards');
      rates.setAttribute('role', 'radiogroup');
      rates.setAttribute('aria-label', 'Overlay update rate');
      for (const [id] of rateDef.type === 'select' ? rateDef.options : []) {
        const b = h('button', `rate-card${opts.updateRate === id ? ' sel' : ''}`);
        b.setAttribute('role', 'radio');
        b.setAttribute('aria-checked', String(opts.updateRate === id));
        b.append(h('span', 'rate-name', RATE_TEXT[id]?.[0] ?? id), h('span', 'rate-help', RATE_TEXT[id]?.[1] ?? ''));
        b.onclick = () => {
          opts.updateRate = id as typeof opts.updateRate;
          onChange('updateRate', id);
        };
        rates.append(b);
      }
      const row = h('div', 'field wide rate-row');
      row.dataset.key = 'updateRate';
      const lab = h('span', 'field-label');
      lab.append(h('span', 'field-name', 'Overlay update rate'), h('small', 'help', 'How often overlays redraw. Lower uses less CPU and leaves more frames for the game.'));
      row.append(lab, rates);
      return {
        el: dotted(row),
        changed: () => opts.updateRate !== 'balanced',
        reset: () => {
          opts.updateRate = 'balanced';
          onChange('updateRate', 'balanced');
        },
      };
    };

    // Hotkeys: each row with its clash warning; all of them checked for clashes.
    const hk = cfg.hotkeys;
    const keyName = (k: string) => k.replace('CmdOrCtrl', 'Ctrl').replace('Shift', '⇧').split('+').join(' ');
    // One entry per hotkey setting (Show / hide all appears on two tabs but is one hotkey).
    const hots = new Map<string, { label: string; get: () => string }>();
    const warns: [HTMLElement, () => string][] = [];
    // The action each row runs (the same for its wheel button).
    const actionOf = (id: string) =>
      ({ edit: 'toggleEdit', visibility: 'toggleVisibility', next: 'nextLayout', recentre: 'vrRecenter', bookmark: 'bookmark', rival: 'rival' })[id] ??
      id.replace(/^layout-/, 'layout:').replace(/^overlay-/, 'overlay:').replace(/^pit-/, '');
    hk.buttons ??= {};
    hk.pit ??= {};
    const hotRow = (id: string, label: string, get: () => string, set: (v: string) => void, def = '', sub = '', twice = false): Item => {
      hots.set(id, { label, get });
      const row = h('div', 'field hotkey-row');
      const lab = h('span', 'field-label');
      lab.append(h('span', 'field-name', label));
      if (sub) lab.append(h('small', 'help', sub));
      const warn = h('small', 'help bad', 'Also used by another hotkey');
      warn.hidden = true;
      lab.append(warn);
      warns.push([warn, get]);
      const action = actionOf(id);
      const keys = h('span', 'hotkey-pair');
      keys.append(
        hotkeyInput(get() ?? '', (v) => {
          set(v);
          save(true);
          if (twice) rerender();
          else refresh();
        }),
        buttonInput(hk.buttons![action] ?? '', (v) => {
          if (v) hk.buttons![action] = v;
          else delete hk.buttons![action];
          save(true);
          refresh();
        }),
      );
      row.append(lab, keys);
      return {
        el: dotted(row),
        hot: { get },
        changed: () => (get() ?? '') !== def || !!hk.buttons![action],
        reset: () => {
          set(def);
          delete hk.buttons![action];
          save(true);
          rerender();
        },
      };
    };
    const editHot = () => hotRow('edit', 'Edit mode (move & resize)', () => hk.toggleEdit, (v) => (hk.toggleEdit = v), 'CmdOrCtrl+Shift+E');
    const visHot = () => hotRow('visibility', 'Show / hide all overlays', () => hk.toggleVisibility, (v) => (hk.toggleVisibility = v), 'CmdOrCtrl+Shift+H', '', true);
    const clashBanner = h('div', 'notice bad gen-clash');
    const clashCheck = () => {
      const list = [...hots.values()];
      const used = list.map((x) => (x.get() ?? '').trim().toLowerCase()).filter(Boolean);
      const dup = new Set(used.filter((k, i) => used.indexOf(k) !== i));
      for (const [w, get] of warns) w.hidden = !dup.has((get() ?? '').trim().toLowerCase());
      const first = [...dup][0];
      const who = list.filter((x) => (x.get() ?? '').trim().toLowerCase() === first).map((x) => `“${x.label}”`);
      const combo = first ? keyName(list.find((x) => (x.get() ?? '').trim().toLowerCase() === first)!.get()) : '';
      text(clashBanner, first ? `${combo} is used by ${who.join(' and ')}. Change one of them, or clear one with its ×.` : '');
      return !!first;
    };

    // Sections: the same look as an overlay's settings.
    interface Sec {
      tab: string;
      id: string;
      title: string;
      el: HTMLElement;
      body: HTMLElement;
      items: Item[];
      master?: { item: Item; on: () => boolean };
      count: HTMLElement;
      reset: HTMLElement;
      chevron: HTMLButtonElement | null;
      hiddenNote: HTMLElement;
      tabName: HTMLElement;
    }
    const secs: Sec[] = [];
    const masterSwitch = (get: () => boolean, set: (v: boolean) => void, def: boolean, help: string) => {
      const input = h('input');
      input.type = 'checkbox';
      input.className = 'switch';
      input.checked = get();
      input.onchange = () => {
        set(input.checked);
        save();
        refresh();
      };
      const item: Item = {
        el: input,
        changed: () => get() !== def,
        reset: () => {
          set(def);
          save();
          rerender();
        },
      };
      return { input, item, on: get, help };
    };
    const section = (tab: string, id: string, title: string, items: Item[], extra: Node[] = [], o: { master?: ReturnType<typeof masterSwitch>; fold?: boolean } = {}) => {
      const sec = h('section', 'sec gen-sec');
      const head = h('div', 'sec-head');
      const titles = h('div', 'sec-titles');
      const name = h('div', 'sec-title-row');
      const tabName = h('span', 'sec-tab dim', `${tab} ›`);
      name.append(tabName, h('span', 'sec-title', title));
      titles.append(name);
      if (o.master?.help) titles.append(h('small', 'help', o.master.help));
      const count = h('span', 'sec-count');
      const hiddenNote = h('span', 'sec-hidden dim');
      const all = [...(o.master ? [o.master.item] : []), ...items];
      const reset = button(
        'Reset section',
        () => {
          for (const it of all) if (it.changed()) it.reset();
          rerender();
        },
        'subtle sec-reset',
      );
      head.append(h('span', 'chg-dot'), titles, count, hiddenNote, reset);
      if (o.master) {
        head.append(o.master.input);
        sec.classList.add('has-master');
      }
      const body = h('div', 'sec-body gen-body');
      body.append(...items.map((i) => i.el), ...extra);
      let chevron: HTMLButtonElement | null = null;
      if (o.fold !== false) {
        chevron = button(
          '',
          () => {
            const f = !sec.classList.contains('folded');
            setFolded('general', id, f);
            sec.classList.toggle('folded', f);
            refresh();
          },
          'sec-fold',
        );
        chevron.innerHTML = '<svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 4.5 6 8l3.5-3.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>';
        head.append(chevron);
        if (isFolded('general', id)) sec.classList.add('folded');
      }
      sec.append(head, body);
      secs.push({ tab, id, title, el: sec, body, items, master: o.master, count, reset, chevron, hiddenNote, tabName });
    };
    /** A card's content without its title, to sit in a section. */
    const cardBody = (c: HTMLElement, drop: (x: Element) => boolean = () => false) => [...c.children].filter((x) => x.tagName !== 'H2' && !drop(x));
    const info = (label: string, value: HTMLElement, help = '') => {
      const row = h('div', 'field sec-row info-row');
      const lab = h('span', 'field-label');
      lab.append(h('span', 'field-name', label));
      if (help) lab.append(h('small', 'help', help));
      row.append(lab, value);
      return row;
    };

    // Essentials: what most people set once, plus how the app stands.
    const u = state.update;
    const updPill = h('span', `gen-pill${u?.status === 'none' ? ' good' : ''}`, u?.status === 'available' ? `Version ${u.version} available` : u?.status === 'none' ? `Up to date · ${u.current}` : u?.current ? `Version ${u.current}` : 'In the desktop app');
    const licPill = h('span', 'gen-pill', '…');
    fetch('/api/licence')
      .then((r) => r.json())
      .then((l: LicenceStatus) => {
        text(licPill, l.valid ? l.tierName : l.hasKey ? 'Key not confirmed yet' : 'Free early access');
        licPill.classList.toggle('good', l.valid);
      })
      .catch(() => text(licPill, 'Unavailable'));
    section('Essentials', 'ess', 'The essentials', [gameRow(), settingRow('units'), rateRow(), visHot()], [info('Updates', updPill, 'More under App'), info('Licence', licPill, 'More under App')], { fold: false });

    // Racing data: what changes what the overlays show.
    section('Racing data', 'names', 'Units, names & ratings', [settingRow('units'), settingRow('shortClassNames'), settingRow('ratingsOfficialOnly')]);
    const pqDef = SCHEMA.find((x) => x.key === 'lmuPrivateQualifying')!;
    section('Racing data', 'pq', 'Private qualifying: hide other cars', [], [], {
      master: masterSwitch(() => opts.lmuPrivateQualifying, (v) => (opts.lmuPrivateQualifying = cfg.lmuPrivateQualifying = v), true, pqDef.help ?? ''),
      fold: false,
    });
    section('Racing data', 'pitdata', 'Pit stop times', [settingRow('pitShare'), settingRow('pitUseShared')]);
    section('Racing data', 'shiftdata', 'Shift points', [settingRow('shiftShare'), settingRow('shiftUseShared')]);
    section('Racing data', 'game', 'Game', [gameRow()], cardBody(gameCard(), (x) => x.classList.contains('form')));
    section('Racing data', 'corners', 'Track map & corners', [], cardBody(cornersCard(rerender)));

    // Performance: the live readings, then everything that sets how much the app uses.
    monitorView.tiles.clear();
    monitorView.sparks.clear();
    const tiles = headlineTiles();
    section('Performance', 'rate', 'Overlay update rate', [rateRow()]);
    section('Performance', 'windows', 'Overlay windows (desktop app)', [settingRow('overlayWindows')]);
    section('Performance', 'window', 'This window', [settingRow('trayOnPitExit'), settingRow('closeAction'), settingRow('uiAnimations'), settingRow('startupSplash')]);
    section('Performance', 'monitoring', 'Monitoring', [], cardBody(monitoringCard()));

    // Hotkeys.
    const layouts = cfg.layouts ?? [];
    section('Hotkeys', 'hk-overlays', 'Overlays', [editHot(), visHot()], [controllersNote()]);
    // Pit stop controls: the black box from hotkeys and wheel buttons (iRacing).
    cfg.pitControls ??= { fuelStep: 1, pressureStep: 6.9, planExtraLaps: 0, method: 'direct' };
    cfg.pitControls.method ??= 'direct';
    const pitVals = cfg.pitControls as unknown as Values;
    const pitField = (d: SettingDef): Item => ({
      el: dotted(field(d, pitVals, () => save())),
      changed: () => !same(pitVals[d.key], d.default),
      reset: () => {
        pitVals[d.key] = d.default;
        save(true);
        rerender();
      },
    });
    const pitRows = (group: string) =>
      PIT_ACTIONS.filter((a) => a[2] === group).map(([id, name, , sub]) =>
        hotRow(
          `pit-${id}`,
          name,
          () => hk.pit![id] ?? '',
          (v) => {
            if (v) hk.pit![id] = v;
            else delete hk.pit![id];
          },
          '',
          sub,
        ),
      );
    const pitIntro = (what: string) =>
      h('p', 'dim small', `Set up your next stop without the black box: ${what}. iRacing, in the car. What each press did shows on the Pit strategy overlay (and the Fuel calculator for fuel).`);
    section(
      'Hotkeys',
      'hk-fuel',
      'Pit stop: fuel',
      [
        pitField({
          key: 'method',
          label: 'How changes reach iRacing',
          type: 'select',
          default: 'direct',
          options: [
            ['direct', 'Directly (recommended)'],
            ['chat', 'Through iRacing’s chat (pit macros)'],
          ],
          help: 'Directly: iRacing’s own pit commands, whatever window is active. Chat: typed into iRacing’s chat as pit macros (#fuel 42l), the way a driver would; iRacing must be the active window. Try chat if a change does not show in the black box',
        }),
        ...pitRows('fuel'),
        pitField({ key: 'fuelStep', label: 'Fuel per press (add more / less)', type: 'number', default: 1, min: 0.1, max: 50, step: 0.1, unit: 'L', help: '1 US gallon = 3.79 L' }),
        pitField({ key: 'planExtraLaps', label: 'Extra on top of the calculator’s amount', type: 'number', default: 0, min: 0, max: 10, step: 0.1, unit: 'laps', help: 'Laps of fuel added to “the calculator’s amount” (its safety margin is already in it)' }),
      ],
      [pitIntro('fuel, tear-off and fast repair')],
    );
    // The race engineer: push to talk, and a button for each question.
    const askRow = (id: string, name: string, sub = '') =>
      hotRow(
        `pit-${id}`,
        name,
        () => hk.pit![id] ?? '',
        (v) => {
          if (v) hk.pit![id] = v;
          else delete hk.pit![id];
        },
        '',
        sub,
      );
    section(
      'Hotkeys',
      'hk-engineer',
      'Race engineer',
      [
        askRow('engineerTalk', 'Ask by voice (push to talk)', 'Press, then ask out loud: “how’s the fuel”, “gap ahead”, “where would I rejoin”, “say again”… Desktop app on Windows; nothing is sent anywhere'),
        ...ENGINEER_QUESTIONS.map(([id, name]) => askRow(`ask:${id}`, `Ask ${name}`)),
      ],
      [h('p', 'dim small', 'The Race engineer overlay answers out loud. Add it under Overlays if you have not; its settings choose the voice and how it says names.')],
    );
    section(
      'Hotkeys',
      'hk-simhub',
      'SimHub race dashboard',
      (
        [
          ['dashLeftNext', 'Left box: next view'],
          ['dashLeftPrevious', 'Left box: view before'],
          ['dashRightNext', 'Right box: next view'],
          ['dashRightPrevious', 'Right box: view before'],
          ['dashEvoToggle', 'Apex Evo (Assetto Corsa EVO): timing / car'],
          ['dashSwitch', 'All-in-one dashboard: pit stop / race / Evo'],
        ] as const
      ).map(([id, name]) =>
        hotRow(
          `pit-${id}`,
          name,
          () => hk.pit![id] ?? '',
          (v) => {
            if (v) hk.pit![id] = v;
            else delete hk.pit![id];
          },
        ),
      ),
      [
        h(
          'p',
          'dim small',
          'The boxes either side of the main page of the “Apex Overlays Race” SimHub dashboard: standings, relative, fuel, track map, incidents, pit strategy, timing, tyres or gaps. A tap on a box changes it too.',
        ),
      ],
    );
    section(
      'Hotkeys',
      'hk-standings',
      'Standings',
      (
        [
          ['standingsMode', 'Overall / by class', 'Swaps every standings overlay between one overall list and the classes'],
          ['standingsClassHeaders', 'Class headers: across / down the side', 'Swaps the class headers between a row above each class and a bar down its side'],
        ] as const
      ).map(([id, name, help]) =>
        hotRow(
          `pit-${id}`,
          name,
          () => hk.pit![id] ?? '',
          (v) => {
            if (v) hk.pit![id] = v;
            else delete hk.pit![id];
          },
          '',
          help,
        ),
      ),
    );
    section(
      'Hotkeys',
      'hk-tyres',
      'Pit stop: tyres',
      [...pitRows('tyres'), pitField({ key: 'pressureStep', label: 'Pressure per press', type: 'number', default: 6.9, min: 0.5, max: 30, step: 0.1, unit: 'kPa', help: '6.9 kPa = 1 psi. Up / down changes the tyres ticked, or all four when none are' })],
      [pitIntro('which tyres to change, their pressures and the compound')],
    );
    section(
      'Hotkeys',
      'hk-layouts',
      'Layouts',
      [
        hotRow('next', 'Next layout', () => hk.nextLayout ?? '', (v) => (hk.nextLayout = v), '', 'Cycles through your saved layouts'),
        hotRow('recentre', 'Recentre VR', () => hk.vrRecenter ?? '', (v) => (hk.vrRecenter = v), '', 'Resets SteamVR’s seated position, which the overlays fixed in the car are placed from'),
        hotRow('bookmark', 'Bookmark this moment', () => hk.bookmark ?? '', (v) => (hk.bookmark = v), '', 'Marks the moment to watch again later: the list is under Race control → Bookmarks, a click replays it'),
        hotRow('rival', 'Rival: the car ahead', () => hk.rival ?? '', (v) => (hk.rival = v), '', 'The car ahead of you in your class becomes your rival (Rival overlay). Pressed again on the same car: no rival'),
        ...layouts.map((l) =>
          hotRow(
            `layout-${l.id}`,
            `Switch to “${l.name}”`,
            () => hk.layouts[l.id] ?? '',
            (v) => {
              if (v) hk.layouts[l.id] = v;
              else delete hk.layouts[l.id];
            },
          ),
        ),
      ],
      layouts.length ? [] : [h('p', 'dim small', 'Save layouts under Overlays → Layouts, then give each one a hotkey here.')],
    );
    section(
      'Hotkeys',
      'hk-each',
      'Show / hide one overlay',
      cfg.overlays.filter(listed).map((o) =>
        hotRow(
          `overlay-${o.id}`,
          o.name || byKind(o.kind)?.name || o.kind,
          () => hk.overlays[o.id] ?? '',
          (v) => {
            if (v) hk.overlays[o.id] = v;
            else delete hk.overlays[o.id];
          },
          '',
          o.name ? (byKind(o.kind)?.name ?? '') : '',
        ),
      ),
    );

    // VR: everything under its switch.
    cfg.vr ??= { enabled: false, mode: 'auto', distance: 0.9, width: 1.2, height: -0.05, offset: 0 };
    cfg.vr.mode ??= 'auto';
    const VR_DEFS: SettingDef[] = [
      {
        key: 'mode',
        label: 'How',
        type: 'select',
        default: 'auto',
        options: [
          ['auto', 'Automatic (recommended)'],
          ['openxr', 'OpenXR only (no SteamVR needed)'],
          ['steamvr', 'SteamVR overlays only'],
        ],
        help: 'Automatic: drawn inside the game with OpenXR (Virtual Desktop, Quest Link, Pimax…), otherwise SteamVR overlays',
      },
      { key: 'distance', label: 'Screen layout: distance in front', type: 'number', default: 0.9, min: 0.2, max: 5, step: 0.05, unit: 'm', help: 'Overlays placed “as on my screen” sit on an imaginary screen this far away' },
      { key: 'width', label: 'Screen layout: width', type: 'number', default: 1.2, min: 0.2, max: 6, step: 0.05, unit: 'm' },
      { key: 'height', label: 'Screen layout: raise / lower', type: 'number', default: -0.05, min: -2, max: 2, step: 0.01, unit: 'm' },
      { key: 'offset', label: 'Screen layout: move left / right', type: 'number', default: 0, min: -2, max: 2, step: 0.01, unit: 'm', help: '+ moves every overlay placed “as on my screen” to the right' },
    ];
    const vrVals = cfg.vr as unknown as Values;
    const vrRows = VR_DEFS.map(
      (s): Item => ({
        el: dotted(
          field(s, vrVals, () => {
            save();
            refresh();
          }),
        ),
        changed: () => !same(vrVals[s.key], s.default),
        reset: () => {
          vrVals[s.key] = s.default;
          save();
          rerender();
        },
      }),
    );
    section('VR', 'vr', 'Show overlays in VR', vrRows, cardBody(vrCard(), (x) => x.classList.contains('form')), {
      master: masterSwitch(() => !!cfg.vr.enabled, (v) => (cfg.vr.enabled = v), false, 'Shows your overlays in the headset, as on your screen. Each overlay’s Window tab sets where it goes'),
      fold: false,
    });

    // App: the app itself.
    section('App', 'licence', 'Licence', [], cardBody(licenceCard()));
    section('App', 'updates', 'Updates', [], cardBody(updatesCard()));
    section('App', 'server', 'Server', [settingRow('port'), settingRow('lanAccess')], [h('p', 'dim small', 'Restart Apex Overlays after changing these.')]);
    const danger = h('div', 'danger-zone');
    danger.append(
      h('p', 'dim small', 'Start again: every setting, overlay and layout back to how a new install has them.'),
      button(
        'Reset everything',
        () => {
          if (!confirm('Reset all settings to defaults?')) return;
          fetch('/api/config', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: '{}' }).then(() => location.reload());
        },
        'danger',
      ),
    );
    section('App', 'backup', 'Backup', [], [
      h('p', 'dim', 'Export everything (overlays, theme, leagues, hotkeys) to a file, or import a file shared by someone else.'),
      button('Export settings', backup),
      button('Import settings', async () => {
        const data = (await upload()) as typeof cfg;
        if (!data || !Array.isArray(data.overlays)) return alert('That file is not an Apex Overlays export.');
        state.config = { ...data, garage61: { ...data.garage61, token: cfg.garage61.token } };
        save(true);
        rerender();
      }),
      danger,
    ]);
    section('App', 'simhub', 'SimHub', [], cardBody(simhubCard()));
    section('App', 'simhub-dash', 'SimHub dashboards', [], cardBody(simhubDashCard()));
    section('App', 'logs', 'Logs', [], cardBody(logsCard()));
    section('App', 'privacy', 'Privacy', [], cardBody(privacyCard()));

    // Tabs, search, "Set only" (hotkeys) and "Changed only".
    const TABS_GEN = ['Essentials', 'Racing data', 'Performance', 'Hotkeys', 'VR', 'App'];
    if (!TABS_GEN.includes(gen.tab)) gen.tab = 'Essentials';
    const tabBar = h('div', 'tabs gen-tabs');
    tabBar.setAttribute('role', 'tablist');
    const search = h('input', 'search');
    search.type = 'search';
    search.placeholder = 'Search General settings and hotkeys…';
    search.value = gen.query;
    const setOnly = button('Set only', () => {
      gen.setOnly = !gen.setOnly;
      applyView();
    }, 'subtle chg-only');
    setOnly.title = 'Only the hotkeys you have set';
    const onlyChanged = button('Changed only', () => {
      gen.changedOnly = !gen.changedOnly;
      gen.query = '';
      search.value = '';
      applyView();
    }, 'subtle chg-only');
    onlyChanged.title = 'Everything you have changed on this page, from every tab';
    search.oninput = () => {
      gen.query = search.value;
      if (gen.query) gen.changedOnly = false;
      applyView();
    };
    const tools = h('div', 'tab-tools');
    tools.append(search, setOnly, onlyChanged);
    const note = h('p', 'dim small sec-note');
    const empty = h('p', 'dim');
    const changedCount = (tab: string) => secs.filter((s) => s.tab === tab).flatMap((s) => [...(s.master ? [s.master.item] : []), ...s.items]).filter((i) => i.changed()).length;
    const drawTabs = () => {
      const filtering = !!gen.query.trim() || gen.changedOnly;
      tabBar.replaceChildren(
        ...TABS_GEN.map((t) => {
          const b = button(
            t,
            () => {
              gen.tab = t;
              gen.query = '';
              gen.changedOnly = false;
              search.value = '';
              applyView();
            },
            `tab${t === gen.tab && !filtering ? ' sel' : ''}`,
          );
          b.setAttribute('role', 'tab');
          b.setAttribute('aria-selected', String(t === gen.tab && !filtering));
          const n = changedCount(t);
          if (n) b.append(Object.assign(h('span', 'tab-count', String(n)), { title: `${n} setting${n === 1 ? '' : 's'} changed from the defaults` }));
          return b;
        }),
      );
    };
    const page = h('div', 'gen-page');
    const applyView = () => {
      const q = gen.query.trim().toLowerCase();
      const filtering = !!q || gen.changedOnly;
      page.classList.toggle('gen-filtering', filtering);
      tiles.hidden = filtering || gen.tab !== 'Performance';
      clashBanner.hidden = filtering || !['Hotkeys', 'Essentials'].includes(gen.tab) || !clashBanner.textContent;
      const hotkeys = !filtering && gen.tab === 'Hotkeys';
      setOnly.hidden = !hotkeys;
      setOnly.classList.toggle('on', gen.setOnly);
      setOnly.setAttribute('aria-pressed', String(gen.setOnly));
      onlyChanged.classList.toggle('on', gen.changedOnly);
      onlyChanged.setAttribute('aria-pressed', String(gen.changedOnly));
      let any = false;
      for (const s of secs) {
        const rows = [...s.body.children] as HTMLElement[];
        for (const r of rows) r.classList.remove('gen-filtered');
        let show: boolean;
        if (q) {
          const titleHit = `${s.tab} ${s.title}`.toLowerCase().includes(q);
          const hits = rows.filter((r) => (r.textContent ?? '').toLowerCase().includes(q));
          show = s.tab !== 'Essentials' && (titleHit || hits.length > 0);
          if (!titleHit) for (const r of rows) r.classList.toggle('gen-filtered', !hits.includes(r));
        } else if (gen.changedOnly) {
          const ch = s.items.filter((i) => i.changed());
          show = s.tab !== 'Essentials' && (ch.length > 0 || !!s.master?.item.changed());
          for (const r of rows) r.classList.toggle('gen-filtered', !ch.some((i) => i.el === r));
        } else {
          show = s.tab === gen.tab;
          if (hotkeys && gen.setOnly) {
            for (const i of s.items) if (i.hot && !i.hot.get()) i.el.classList.add('gen-filtered');
            for (const r of rows) if (!r.classList.contains('field')) r.classList.add('gen-filtered');
            show = show && rows.some((r) => !r.classList.contains('gen-filtered'));
          }
        }
        s.el.hidden = !show;
        s.tabName.hidden = !filtering;
        if (show) any = true;
      }
      text(
        note,
        q
          ? 'Results from every tab, buttons included.'
          : gen.changedOnly
            ? 'Everything you have changed on this page, from every tab. ↺ puts one back.'
            : gen.tab === 'Essentials'
              ? 'What most people set once. Everything else is in the other tabs.'
              : hotkeys
                ? gen.setOnly
                  ? 'Only the hotkeys you have set. Turn off Set only to add more.'
                  : 'Click a box and press the keys (Ctrl, Alt or Shift plus a key, or an F-key). Backspace clears it.'
                : '',
      );
      note.hidden = !note.textContent;
      text(empty, q ? `No setting matches “${gen.query}”.` : gen.changedOnly ? 'Nothing changed: every setting here is at its default.' : hotkeys && gen.setOnly ? 'No hotkeys set yet. Turn off Set only to add some.' : '');
      empty.hidden = any || !empty.textContent;
      drawTabs();
    };
    refresh = () => {
      for (const s of secs) {
        for (const i of s.items) i.el.classList.toggle('changed', i.changed());
        const n = [...(s.master ? [s.master.item] : []), ...s.items].filter((i) => i.changed()).length;
        text(s.count, n ? `${n} changed` : '');
        s.count.hidden = !n;
        s.reset.hidden = !n;
        const off = !!s.master && !s.master.on();
        s.el.classList.toggle('off', off);
        s.el.classList.toggle('changed', !!s.master?.item.changed());
        const kids = s.body.children.length;
        s.el.classList.toggle('empty', kids === 0);
        const folded = s.el.classList.contains('folded');
        if (s.chevron) {
          s.chevron.hidden = off || kids === 0;
          s.chevron.title = folded ? `Show ${s.title}` : `Hide ${s.title} (it stays on)`;
          s.chevron.setAttribute('aria-expanded', String(!folded));
        }
        text(s.hiddenNote, folded && !off && kids ? (s.items.length > 1 ? `${s.items.length} settings hidden` : 'Hidden') : '');
      }
      clashCheck();
      applyView();
    };
    page.append(tabBar, tools, note, clashBanner, tiles, ...secs.map((s) => s.el), empty);
    el.replaceChildren(page);
    refresh();
    drawMonitor();
  },
};

const streamingPage: Page = {
  id: 'streaming',
  title: 'Streaming / OBS',
  render(el) {
    const rows = state.config!.overlays.filter(listed).map((o) => {
      const tr = h('tr');
      const url = overlayUrl(o.id);
      const b = button('Copy', () => copy(url, b));
      const code = h('code', '', url);
      tr.append(h('td', '', o.name || byKind(o.kind)?.name || o.kind), h('td', '', `${o.width}×${o.height}`), h('td'), h('td'));
      tr.children[2].append(code);
      tr.children[3].append(b);
      return tr;
    });
    const table = h('table', 'urls');
    table.append(...rows);
    el.replaceChildren(
      card(
        'Overlays as browser sources',
        h('p', 'dim', 'Every overlay is a web page. In OBS add a Browser Source with the URL and size below — the same settings and data as in-game, transparent background included.'),
        table,
        h('p', 'dim small', 'Streaming from a second PC: enable “Allow other PCs on my network” under General, restart, and replace 127.0.0.1 with this PC’s IP address.'),
      ),
      card('Coming next', h('p', 'dim', 'Stream chat overlay (Twitch / YouTube), VR overlay support and more are on the roadmap — see docs/ROADMAP.md.')),
    );
  },
};

export const PAGES: Page[] = [overlaysPage, themePage, strategyPage, generalPage, streamingPage, garage61Page];


/** The edit-mode button with its hotkey ("Move & resize", or "Done moving" while moving). */
function editButton(editing: boolean) {
  const key = (state.config?.hotkeys?.toggleEdit ?? '').replace('CmdOrCtrl', 'Ctrl').replace('Shift', '⇧').split('+').join(' ');
  const none = !editing && !(state.config?.overlays ?? []).some((o) => o.enabled);
  const b = button(editing ? 'Done moving' : 'Move & resize', () => client.send({ op: 'setEditMode', value: !editing }), editing ? 'primary active' : none ? '' : 'primary');
  if (key) b.append(' ', h('kbd', '', key));
  b.disabled = none;
  b.title = none ? 'Add an overlay first: there is nothing on screen to move yet' : 'Drag overlays on your screen to move them, their corner to resize';
  return b;
}

/** The monitor an overlay is on: the one holding its centre, else the nearest. */
function monitorOf(o: { x: number; y: number; width: number; height: number }, mons: ScreenMonitor[]): ScreenMonitor | undefined {
  const cx = o.x + o.width / 2, cy = o.y + o.height / 2;
  const inside = mons.find((m) => cx >= m.x && cx < m.x + m.width && cy >= m.y && cy < m.y + m.height);
  if (inside) return inside;
  const dist = (m: ScreenMonitor) => Math.hypot(Math.max(m.x - cx, 0, cx - (m.x + m.width)), Math.max(m.y - cy, 0, cy - (m.y + m.height)));
  return [...mons].sort((a, b) => dist(a) - dist(b))[0];
}

/** How a monitor reads in the picker (under "Monitor"): "2 · 2560 × 1440 · 125% · main". */
const monitorLabel = (m: ScreenMonitor) => `${m.index} · ${m.resolution[0]} × ${m.resolution[1]}${Math.abs(m.scale - 1) > 0.01 ? ` · ${Math.round(m.scale * 100)}%` : ''}${m.primary ? ' · main' : ''}`;

/**
 * Where each overlay sits on the screen, small; click one to open its settings. Off ones are
 * dashed, the selected one in the accent. In the desktop app, the monitor the overlays are on
 * (with its resolution) can be changed here: every overlay moves to it, keeping its place.
 */
function screenMap(overlays: OverlayInstance[], selected: string, pick: (id: string) => void, rerender: () => void) {
  const mons = state.monitors ?? [];
  // The monitor most of the overlays are on (the main one when there are none).
  const counts = new Map<number, number>();
  for (const o of overlays.filter((x) => x.enabled)) {
    const m = monitorOf(o, mons);
    if (m) counts.set(m.index, (counts.get(m.index) ?? 0) + 1);
  }
  const best = [...counts].sort((a, b) => b[1] - a[1])[0]?.[0];
  const current = mons.find((m) => m.index === best) ?? mons.find((m) => m.primary) ?? mons[0];
  const bounds = current ?? { x: 0, y: 0, width: Math.max(window.screen?.width || 1920, ...overlays.map((o) => o.x + o.width)), height: Math.max(window.screen?.height || 1080, ...overlays.map((o) => o.y + o.height)) };
  const wrap = h('div', 'screen-map');
  const head = h('div', 'screen-map-head');
  if (current) {
    const label = h('label', 'screen-map-pick');
    label.append(h('span', '', 'Monitor'));
    const sel = h('select') as HTMLSelectElement;
    sel.setAttribute('aria-label', 'Monitor the overlays are on');
    for (const m of mons) {
      const opt = h('option', '', monitorLabel(m)) as HTMLOptionElement;
      opt.value = String(m.index);
      opt.title = m.name;
      opt.selected = m.index === current.index;
      sel.append(opt);
    }
    sel.onchange = () => {
      const target = mons.find((m) => String(m.index) === sel.value);
      if (target) moveToMonitor(target, mons, current);
      rerender();
    };
    label.append(sel);
    head.append(label);
  } else head.append(h('span', '', 'Your screen'), h('span', '', `${bounds.width} × ${bounds.height}`));
  const box = h('div', 'screen-map-box');
  box.style.aspectRatio = `${bounds.width} / ${bounds.height}`;
  let elsewhere = 0;
  for (const o of overlays) {
    if (current && monitorOf(o, mons)?.index !== current.index) {
      elsewhere++;
      continue;
    }
    const name = o.name || byKind(o.kind)?.name || o.kind;
    const b = button('', () => pick(o.id), `${o.enabled ? '' : 'off '}${o.id === selected ? 'sel' : ''}`.trim());
    b.title = `${name}${o.enabled ? '' : ' (off)'}`;
    b.setAttribute('aria-label', b.title);
    b.dataset.id = o.id;
    b.onmouseenter = () => hot(o.id, true);
    b.onmouseleave = () => hot(o.id, false);
    const pct = (v: number, of: number) => `${Math.max(0, Math.min(100, (v / of) * 100)).toFixed(2)}%`;
    Object.assign(b.style, { left: pct(o.x - bounds.x, bounds.width), top: pct(o.y - bounds.y, bounds.height), width: pct(Math.max(o.width, 8), bounds.width), height: pct(Math.max(o.height, 8), bounds.height) });
    box.append(b);
  }
  wrap.append(head, box);
  if (elsewhere) wrap.append(h('p', 'dim small screen-map-note', `${elsewhere} more on ${elsewhere === 1 ? 'another monitor' : 'other monitors'}: pick a monitor to bring them all here`));
  return wrap;
}

/** Every overlay to `target`, each at the same place relative to its monitor's corner, kept
 *  inside the new monitor (a smaller one pulls overlays in from its edges). */
function moveToMonitor(target: ScreenMonitor, mons: ScreenMonitor[], fallback: ScreenMonitor) {
  const cfg = state.config!;
  for (const o of cfg.overlays) {
    const from = monitorOf(o, mons) ?? fallback;
    const rx = Math.max(0, Math.min(o.x - from.x, target.width - o.width));
    const ry = Math.max(0, Math.min(o.y - from.y, target.height - o.height));
    o.x = Math.round(target.x + rx);
    o.y = Math.round(target.y + ry);
  }
  save(true);
}

/** Lights an overlay in both the list and the screen map (hover), or puts it out. */
function hot(id: string, on: boolean) {
  for (const el of document.querySelectorAll(`.ov-item[data-id="${CSS.escape(id)}"], .screen-map-box button[data-id="${CSS.escape(id)}"]`)) el.classList.toggle('hot', on);
}

/** One digit as a column of 0-9, shown at `ch` (it rolls when moved to another digit). */
function digitColumn(ch: string): HTMLElement {
  const box = h('span', 'roll-d');
  const col = h('span', 'roll-col');
  col.append(...'0123456789'.split('').map((d) => h('span', '', d)));
  col.style.transform = `translateY(${-Number(ch) * 1.1}em)`;
  box.append(col);
  return box;
}

/** A reading that rolls to its new value digit by digit, like a timing board. When the shape
 *  changes (99 to 100, say) it is drawn again instead. */
function roll(el: HTMLElement, value: string) {
  const prev = el.dataset.v;
  if (prev === value) return;
  el.dataset.v = value;
  el.setAttribute('aria-label', value);
  const shape = (t: string) => t.replace(/\d/g, '0');
  if (prev === undefined || shape(prev) !== shape(value) || el.children.length !== value.length) {
    el.replaceChildren(...[...value].map((ch) => (/\d/.test(ch) ? digitColumn(ch) : h('span', 'roll-ch', ch))));
    for (const c of el.children) c.setAttribute('aria-hidden', 'true');
    return;
  }
  [...value].forEach((ch, i) => {
    if (/\d/.test(ch)) (el.children[i].firstElementChild as HTMLElement).style.transform = `translateY(${-Number(ch) * 1.1}em)`;
  });
}
