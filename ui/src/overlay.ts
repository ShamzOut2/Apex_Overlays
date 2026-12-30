// Host page for a single overlay: /o/<id>. Loads the instance's settings from
// the config topic, mounts the overlay and feeds it topic data.

import { Client } from './lib/client';
import { h, show, text } from './lib/dom';
import { reportErrors } from './lib/errors';
import type { Units } from './lib/format';
import { type Ctx, type OverlayDef, schemaOf, type View } from './lib/overlay';
import { merge, type Values } from './lib/settings';
import { applyTheme, designClass, designOf } from './lib/theme';
import type { Config, OverlayInstance, Presence, Session, Status, TopicName } from './lib/types';
import { byKind } from './overlays/registry';

const q = new URLSearchParams(location.search);
const id = decodeURIComponent(location.pathname.split('/o/')[1] ?? '') || q.get('id') || '';
const preview = q.has('preview');
document.body.classList.toggle('preview', preview);

const panel = h('div', 'panel');
const edit = h('div', 'edit-frame');
const editLabel = h('div', 'edit-label');
const grip = h('div', 'edit-grip');
edit.append(editLabel, grip);
const custom = h('style');
document.head.append(custom);
document.body.append(panel, edit);

let config: Config | null = null;
let inst: OverlayInstance | undefined;
let def: OverlayDef | undefined;
let view: View | null = null;
let settings: Values = {};
let key = '';
let status: Status | null = null;
let session: Session | null = null;
let presence: Presence | null = null;
let lastHidden: boolean | null = null;

const units = (): Units => (config?.units === 'metric' || config?.units === 'imperial' ? config.units : (session?.units ?? 'metric'));

const client = new Client(onData, (up) => {
  // The connection to the app: lost and found again (written once it is back).
  if (!up && wasConnected) lostAt = Date.now();
  if (up && lostAt) {
    logLine(`connection to the app lost for ${((Date.now() - lostAt) / 1000).toFixed(1)}s (hidden meanwhile)`);
    lostAt = 0;
  }
  wasConnected = up;
  updateVisibility();
  // The desktop app forgets auto sizes when it restarts, and messages sent while the
  // connection was opening are lost: tell it again.
  if (up) resendAutoSize();
});
client.subscribe('config', 'status', 'session');
const source = () => `overlay ${inst?.kind ?? '?'}${inst && inst.id !== inst.kind ? ` (${inst.id})` : ''}`;
reportErrors(client, source);

/** A line in the app's log about this overlay (not for the settings' preview); at most 40 a
 *  minute, so something that flips back and forth cannot flood it. */
let logBudget = 40;
setInterval(() => (logBudget = 40), 60_000);
function logLine(message: string) {
  if (preview || logBudget <= 0) return;
  logBudget--;
  client.report('info', source(), logBudget === 0 ? `${message} (more lines this minute left out)` : message);
}

let wasConnected = false;
let lostAt = 0;

/** In one window with the other overlays (the desktop app's host page): moving, resizing,
 *  fitting to content and taking clicks go to that page instead of to a window of its own. */
const hosted = q.has('host') && window.parent !== window;
const toHost = (m: object) => window.parent.postMessage({ apex: true, ...m }, location.origin);

edit.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  e.preventDefault();
  const mode = e.target === grip ? 'resize' : 'move';
  if (!hosted) {
    client.send(mode === 'resize' ? { op: 'resize', id, dir: 'SouthEast' } : { op: 'drag', id });
    return;
  }
  // The pointer is kept while the button is down, wherever it goes; the host moves the frame.
  const from = { x: e.screenX, y: e.screenY };
  edit.setPointerCapture(e.pointerId);
  toHost({ type: 'drag', phase: 'start', mode });
  const move = (ev: PointerEvent) => toHost({ type: 'drag', phase: 'move', dx: ev.screenX - from.x, dy: ev.screenY - from.y });
  const up = (ev: PointerEvent) => {
    move(ev);
    toHost({ type: 'drag', phase: 'end' });
    edit.removeEventListener('pointermove', move);
    edit.removeEventListener('pointerup', up);
    edit.removeEventListener('pointercancel', up);
  };
  edit.addEventListener('pointermove', move);
  edit.addEventListener('pointerup', up);
  edit.addEventListener('pointercancel', up);
});

function onData(t: TopicName, d: unknown) {
  if (t === 'config') applyConfig(d as Config);
  else if (t === 'status') status = d as Status;
  else if (t === 'session') session = d as Session;
  else if (t === 'presence') presence = d as Presence;
  if (t === 'status' || t === 'session' || t === 'presence') updateVisibility();
  if (t === 'session' && config?.units === 'auto' && key && !key.endsWith(`|${units()}`)) rebuild();
  if (view && def && (def.topics.includes(t) || def.extraTopics?.(settings).includes(t))) {
    // A hidden overlay skips drawing; it catches up with the newest data once shown.
    if (document.body.classList.contains('hidden')) stale.add(t);
    else deliver(t, d);
  }
}

/** Each topic's rate while shown (0: as it comes). */
const baseRates = new Map<TopicName, number>();
let ratesHidden: boolean | null = null;

/** The rates to ask the app for: while hidden, the overlay draws nothing, so its data comes
 *  only once a second (enough to catch up when shown); what decides showing it stays as is. */
function applyRates() {
  const hidden = document.body.classList.contains('hidden');
  ratesHidden = hidden;
  for (const [t, hz] of baseRates) {
    const keep = t === 'status' || t === 'config' || t === 'session';
    client.limit(t, hidden && !keep ? 1 : hz);
  }
}

/** Topics that arrived while the overlay was hidden. */
const stale = new Set<TopicName>();

/** Overlays shown only for a while after something new (`OverlayDef.popup`, `showFor`). */
let popKey: string | null = null;
let popTimer = 0;
function popup(t: TopicName | null, d: unknown) {
  const secs = Number(settings.showFor) || 0;
  const on = !!def?.popup && secs > 0 && !(status?.editMode || preview);
  if (!on) {
    if (panel.classList.contains('pop-hidden')) panel.classList.remove('pop-hidden');
    return;
  }
  if (t !== def!.popup!.topic) {
    // Switched on (or out of edit mode): hidden until something new.
    if (t === null && popKey === null) panel.classList.add('pop-hidden');
    return;
  }
  const k = def!.popup!.key(d);
  if (k == null) return;
  if (popKey === null || k === popKey) {
    if (popKey === null) panel.classList.add('pop-hidden');
    popKey = k;
    return;
  }
  popKey = k;
  panel.classList.remove('pop-hidden');
  clearTimeout(popTimer);
  popTimer = window.setTimeout(() => panel.classList.add('pop-hidden'), secs * 1000);
}

function deliver(t: TopicName, d: unknown) {
  const t0 = performance.now();
  try {
    view?.update(t, d);
    popup(t, d);
  } catch (err) {
    console.error(err);
  }
  // Only the script's own time: forcing a layout here to count it too would add work.
  cost.ms += performance.now() - t0;
  cost.updates++;
  measureSoon();
}

/** This window's drawing cost, told to the app every few seconds for Monitoring. */
const cost = { ms: 0, updates: 0, since: performance.now() };
setInterval(() => {
  const now = performance.now();
  const secs = (now - cost.since) / 1000;
  if (!preview && inst && secs > 0) {
    client.send({ op: 'cost', id, kind: inst.kind, name: inst.name || def?.name || inst.kind, ms: cost.ms / secs, updates: cost.updates / secs, hidden: document.body.classList.contains('hidden') });
  }
  cost.ms = 0;
  cost.updates = 0;
  cost.since = now;
}, 3000);

function applyConfig(c: Config) {
  config = c;
  inst = c.overlays.find((o) => o.id === id);
  def = inst ? byKind(inst.kind) : undefined;
  if (!inst || !def) {
    panel.replaceChildren(h('div', 'missing', id ? `No overlay with id "${id}"` : 'Missing overlay id'));
    view = null;
    return;
  }
  settings = merge(schemaOf(def), inst.settings);
  const k = `${JSON.stringify([settings, c.theme])}|${units()}`;
  text(editLabel, `${inst.name || def.name} — drag to move, corner to resize`);
  if (k !== key) rebuild();
  updateVisibility();
}

function rebuild() {
  if (!config || !inst || !def) return;
  key = `${JSON.stringify([settings, config.theme])}|${units()}`;
  const theme = applyTheme(config.theme, document.documentElement, { scale: settings.scale as number, bgOpacity: settings.bgOpacity as number, opacity: settings.opacity as number, fontSize: settings.textSize as number });
  custom.textContent = settings.customCss as string;
  panel.className = `panel kind-${def.kind}${settings.autoHeight && !def.fill ? ' auto-height' : ''}${settings.autoWidth && def.fitsWidth && !def.fill && !preview ? ' auto-width' : ''}`;
  // Theme → Design, for the overlays that follow it.
  const dc = def.designs ? designClass(designOf(theme)) : '';
  if (dc) panel.classList.add('designed', dc);
  setupAutoSize();
  panel.replaceChildren();
  const ctx: Ctx = {
    id,
    settings,
    theme,
    get units() {
      return units();
    },
    latest: client.latest,
    send: (m) => {
      // Taking clicks (buttons): the host window decides where it takes them.
      const o = m as { op?: string; value?: boolean };
      if (hosted && o.op === 'setInteractive') toHost({ type: 'interactive', value: !!o.value });
      else client.send(m);
    },
    limit: (t, hz) => client.limit(t, hz),
    log: logLine,
  };
  view = def.create(panel, ctx);
  stale.clear();
  // Hiding unless in the car or on pit road goes by the small presence topic, sent only when
  // it changes (not the 60 Hz player topic, which only the overlays that show it take).
  if (settings.hideWhenNotDriving || settings.hideInPits) client.subscribe('presence');
  else {
    client.unsubscribe('presence');
    presence = null;
  }
  const topics = [...def.topics, ...(def.extraTopics?.(settings) ?? [])];
  if (!topics.includes('player')) client.unsubscribe('player');
  // Light (least CPU): an overlay's own slower rates halved again (at least 10 a second).
  const light = config.updateRate === 'fast';
  // Never faster than the overlay's own rate (a 5-a-second overlay stays at 5).
  const rate = (hz: number | undefined) => (hz && light ? Math.min(hz, Math.max(10, Math.round(hz / 2))) : hz);
  baseRates.clear();
  // Smoothness (where the overlay has it): at most so many redraws a second.
  const smooth = Number(settings.smoothness) || 0;
  for (const t of topics) {
    const hz = rate(def.rates?.[t]) ?? 0;
    baseRates.set(t, smooth > 0 && t === def.smooth ? (hz > 0 ? Math.min(hz, smooth) : smooth) : hz);
  }
  applyRates();
  client.subscribe(...topics);
  for (const t of topics) {
    const d = client.latest[t];
    if (d !== undefined) view.update(t, d);
  }
}

/** Auto-size: the panel hugs its content and asks the desktop app to fit the window to it (0 = off). */
let sizer: ResizeObserver | null = null;
let tinyLogged = false;
let everBig = false;
let lastSize = { width: -1, height: -1 };
let measure: (() => void) | null = null;
function resendAutoSize() {
  lastSize = { width: -1, height: -1 };
  measure?.();
}
function setupAutoSize() {
  sizer?.disconnect();
  sizer = null;
  const autoH = !!settings.autoHeight && !preview && !def?.fill;
  const autoW = !!settings.autoWidth && !preview && !!def?.fitsWidth && !def?.fill;
  // Fitting the content, without fitting the width to columns: widen the window when
  // something would not fit, and back to the width set once it does.
  const growW = autoH && !autoW;
  let grown = false;
  const send = (width: number, height: number) => {
    if (Math.abs(width - lastSize.width) <= 1 && Math.abs(height - lastSize.height) <= 1) return;
    // Only remember a size the app has actually been told.
    if (!client.connected) return;
    lastSize = { width, height };
    if (hosted) toHost({ type: 'autoSize', width, height });
    else client.send({ op: 'autoSize', id, width, height });
    // A window fitted to almost nothing looks as if the overlay was switched off (not worth a
    // line while it starts, before its data has come).
    if (height >= 40) everBig = true;
    if (height > 0 && height < 40 && !tinyLogged && everBig) {
      tinyLogged = true;
      logLine(`window fitted to its content: ${Math.round(width)} x ${Math.round(height)} px (nothing much to show)`);
    } else if (height >= 40) tinyLogged = false;
  };
  if (!autoH && !autoW) {
    measure = null;
    if (lastSize.width > 0 || lastSize.height > 0) send(0, 0);
    return;
  }
  /** The width the content needs, at least `set`: measured at the width set. */
  const neededWidth = (set: number) => {
    const before = panel.style.cssText;
    panel.style.right = 'auto';
    panel.style.width = `${set}px`;
    const need = Math.max(set, Math.ceil(panel.scrollWidth));
    panel.style.cssText = before;
    return need;
  };
  measure = () => {
    const r = panel.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return;
    let width = 0;
    if (autoW) width = Math.ceil(r.width);
    else if (growW && inst) {
      const need = neededWidth(inst.width);
      if (need > inst.width + 1) {
        width = need;
        grown = true;
      } else if (grown) {
        // Fits again: back to the width set (then the width is the user's again).
        width = inst.width;
        grown = false;
      }
    }
    send(width, autoH ? Math.ceil(panel.getBoundingClientRect().height) : 0);
  };
  sizer = new ResizeObserver(() => measure?.());
  sizer.observe(panel);
}

/** Content can get wider without the panel changing size (a longer name, a new column):
 *  check now and then while the window is fitted to the content. */
let measureTimer = 0;
function measureSoon() {
  if (!measure || measureTimer) return;
  measureTimer = window.setTimeout(() => {
    measureTimer = 0;
    measure?.();
  }, 800);
}

function updateVisibility() {
  const editing = !!status?.editMode && !preview;
  document.body.classList.toggle('editing', editing);
  popup(null, null);
  show(edit, editing);
  let visible = true;
  if (!preview && status && !status.visible) visible = false;
  if (settings.hideWhenDisconnected && !(session?.connected ?? false)) visible = false;
  if (settings.hideWhenNotDriving && !presence?.onTrack) visible = false;
  if (settings.hideInPits && presence?.onPitRoad) visible = false;
  if (settings.raceOnly && !session?.isRace) visible = false;
  if (!client.connected) visible = false;
  // Only for the other game: hidden, even while moving overlays.
  const src = status?.source;
  const wrongGame = !preview && !!def?.game && (src === 'iracing' || src === 'lmu') && src !== def.game;
  const hidden = wrongGame || !(visible || editing || preview);
  // Why it is hidden, for the log when that changes.
  if (status && def && hidden !== lastHidden) {
    const why = [
      !status.visible && 'all overlays hidden (show / hide)',
      settings.hideWhenDisconnected && !(session?.connected ?? false) && 'no game connected',
      settings.hideWhenNotDriving && !presence?.onTrack && 'not in the car (Hide unless I am in the car)',
      settings.hideInPits && presence?.onPitRoad && 'on pit road (Hide while on pit road)',
      settings.raceOnly && !session?.isRace && 'not a race (races only)',
      !client.connected && 'no connection to the app',
      wrongGame && `for the other game (${def.game})`,
    ].filter(Boolean);
    // Hidden before anything is known (starting up) is not worth a line.
    if (lastHidden !== null) logLine(hidden ? `hidden: ${why.join(', ') || 'unknown reason'}` : 'shown');
    lastHidden = hidden;
  }
  const wasHidden = document.body.classList.contains('hidden');
  document.body.classList.toggle('hidden', hidden);
  // Appearing (not on every update): the one entrance (overlay.css, body.entering).
  if (wasHidden && !hidden) {
    document.body.classList.remove('entering');
    void document.body.offsetWidth;
    document.body.classList.add('entering');
    window.setTimeout(() => document.body.classList.remove('entering'), 500);
  }
  if (hidden !== ratesHidden && baseRates.size) applyRates();
  if (!document.body.classList.contains('hidden') && stale.size) {
    for (const t of stale) if (client.latest[t] !== undefined) deliver(t, client.latest[t]);
    stale.clear();
  }
}
