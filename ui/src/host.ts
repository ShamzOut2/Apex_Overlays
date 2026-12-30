// One window for all the overlays on a monitor (desktop app, Settings → General → Overlay
// windows: one window). Each overlay is its own page (/o/<id>, as in a window of its own or
// OBS) in a frame, at its place and size from the settings, so a layout looks just as it did
// with a window for each overlay; they share one surface to draw and one browser process.
// Moving and resizing them (edit mode), fitting them to their content and the overlays with
// buttons are handled here, in place of the window each had.

import { Client } from './lib/client';
import type { Config, HostInfo, OverlayInstance, Status, TopicName } from './lib/types';

const q = new URLSearchParams(location.search);
/** This window: which monitor's host it is (the app's name for it). */
const key = q.get('host') ?? '';

type Rect = { x: number; y: number; width: number; height: number };

let config: Config | null = null;
let status: Status | null = null;
let me: HostInfo | null = null;

/** Each overlay's frame, and the size its content asked for (0: as set). */
const frames = new Map<string, { el: HTMLIFrameElement; auto: { width: number; height: number } }>();
/** Overlays that take clicks now (buttons: the incident tracker's replays). */
const interactive = new Set<string>();
/** Where overlays were left at the end of a move, until the settings say so too. */
const placed = new Map<string, Rect>();

/** A move or resize under way: what is moved, from where, and by how much so far. */
let drag: { id: string; mode: 'move' | 'resize'; start: Map<string, Rect>; dx: number; dy: number } | null = null;

const client = new Client(onData);
client.subscribe('config', 'status', 'hosts');

/** For trying it in a browser (no desktop app to say what goes where): every overlay switched
 *  on, the page's top-left at ?x=&y= on the desktop. */
const all = q.has('all');

function onData(t: TopicName, d: unknown) {
  if (t === 'config') config = d as Config;
  else if (t === 'status') status = d as Status;
  else if (t === 'hosts' && !all) me = (d as Record<string, HostInfo>)[key] ?? null;
  if (all && config) {
    me = { x: Number(q.get('x')) || 0, y: Number(q.get('y')) || 0, width: innerWidth, height: innerHeight, ids: config.overlays.filter((o) => o.enabled).map((o) => o.id) };
  }
  layout();
}

const overlay = (id: string): OverlayInstance | undefined => config?.overlays.find((o) => o.id === id);

/** An overlay's place and size now: as set, as being moved, or fitted to its content. */
function rectOf(id: string): Rect | null {
  const o = overlay(id);
  if (!o) return null;
  let r: Rect = { x: o.x, y: o.y, width: o.width, height: o.height };
  const left = placed.get(id);
  if (left) {
    if (left.x === r.x && left.y === r.y && left.width === r.width && left.height === r.height) placed.delete(id);
    else r = { ...left };
  }
  const s = drag?.start.get(id);
  if (drag && s) {
    r = drag.mode === 'move' ? { ...s, x: Math.round(s.x + drag.dx), y: Math.round(s.y + drag.dy) } : { ...s, width: Math.max(40, Math.round(s.width + drag.dx)), height: Math.max(20, Math.round(s.height + drag.dy)) };
  }
  const auto = frames.get(id)?.auto;
  if (auto?.width) r.width = Math.max(40, auto.width);
  if (auto?.height) r.height = Math.max(20, auto.height);
  return r;
}

function layout() {
  if (!config || !me) return;
  const ids = me.ids.filter((id) => overlay(id));
  // Frames for the overlays here, in drawing order; gone ones taken away.
  for (const [id, f] of frames) {
    if (!ids.includes(id)) {
      f.el.remove();
      frames.delete(id);
      interactive.delete(id);
    }
  }
  ids.forEach((id, i) => {
    let f = frames.get(id);
    if (!f) {
      const el = document.createElement('iframe');
      el.className = 'ov';
      el.src = `/o/${encodeURIComponent(id)}?host=${encodeURIComponent(key)}`;
      el.title = overlay(id)?.name || overlay(id)?.kind || id;
      el.setAttribute('allowtransparency', 'true');
      f = { el, auto: { width: 0, height: 0 } };
      frames.set(id, f);
      document.body.append(el);
    }
    const r = rectOf(id)!;
    const s = f.el.style;
    const set = (k: 'left' | 'top' | 'width' | 'height', v: number) => {
      const px = `${v}px`;
      if (s[k] !== px) s[k] = px;
    };
    set('left', r.x - me!.x);
    set('top', r.y - me!.y);
    set('width', r.width);
    set('height', r.height);
    if (s.zIndex !== String(i + 1)) s.zIndex = String(i + 1);
  });
  regions();
  bounds();
}

/** Tells the app where this window's overlays are drawn (fitted ones at the size they asked
 *  for), so its window covers them and a margin rather than the whole monitor. */
let lastBounds = '';
function bounds() {
  if (!me) return;
  let u: Rect | null = null;
  for (const id of frames.keys()) {
    const r = rectOf(id);
    if (!r) continue;
    u = u ? { x: Math.min(u.x, r.x), y: Math.min(u.y, r.y), width: Math.max(u.x + u.width, r.x + r.width) - Math.min(u.x, r.x), height: Math.max(u.y + u.height, r.y + r.height) - Math.min(u.y, r.y) } : { ...r };
  }
  if (!u) return;
  const rect = [u.x, u.y, u.width, u.height].map(Math.round);
  const k = rect.join(',');
  if (k === lastBounds && client.connected) return;
  lastBounds = k;
  client.send({ op: 'hostBounds', host: key, rect });
}

/** Tells the app where this window takes clicks: everywhere while something is being moved,
 *  over every overlay in edit mode, over the ones with buttons otherwise. */
let lastRegions = '';
function regions() {
  if (!me) return;
  let rects: number[][];
  if (drag) rects = [[me.x, me.y, me.width, me.height]];
  else {
    const ids = status?.editMode ? [...frames.keys()] : [...interactive];
    rects = ids.map((id) => rectOf(id)).filter((r): r is Rect => !!r).map((r) => [r.x, r.y, r.width, r.height]);
  }
  const k = JSON.stringify(rects);
  if (k === lastRegions && client.connected) return;
  lastRegions = k;
  client.send({ op: 'hostRegions', host: key, rects });
}
// Sent again once the connection is up (and now and then, in case the app restarted).
setInterval(() => {
  lastRegions = '';
  regions();
  lastBounds = '';
  bounds();
}, 5000);

/** Messages from the overlays' pages: fitting to content, buttons, moving and resizing. */
window.addEventListener('message', (e: MessageEvent) => {
  const m = e.data as { apex?: boolean; type?: string; width?: number; height?: number; value?: boolean; phase?: string; mode?: string; dx?: number; dy?: number };
  if (!m?.apex) return;
  const id = [...frames].find(([, f]) => f.el.contentWindow === e.source)?.[0];
  if (!id) return;
  const f = frames.get(id)!;
  if (m.type === 'autoSize') {
    f.auto = { width: Number(m.width) || 0, height: Number(m.height) || 0 };
    layout();
  } else if (m.type === 'interactive') {
    if (m.value) interactive.add(id);
    else interactive.delete(id);
    regions();
  } else if (m.type === 'drag') {
    if (m.phase === 'start') startDrag(id, m.mode === 'resize' ? 'resize' : 'move');
    else if (m.phase === 'move' && drag?.id === id) {
      drag.dx = Number(m.dx) || 0;
      drag.dy = Number(m.dy) || 0;
      layout();
    } else if (m.phase === 'end' && drag?.id === id) endDrag();
  }
});

function startDrag(id: string, mode: 'move' | 'resize') {
  const start = new Map<string, Rect>();
  // Moving all together: every overlay here moves with the one dragged (the ones on other
  // monitors follow when it is put down).
  const together = mode === 'move' && !!config?.moveAllTogether;
  for (const other of frames.keys()) {
    if (other !== id && !together) continue;
    const r = rectOf(other);
    if (r) start.set(other, r);
  }
  drag = { id, mode, start, dx: 0, dy: 0 };
  regions();
}

function endDrag() {
  if (!drag || !config) return;
  const d = drag;
  const moved: [string, Rect][] = [...d.start.keys()].map((id) => [id, rectOf(id)!]);
  drag = null;
  for (const [id, r] of moved) {
    placed.set(id, r);
    const f = frames.get(id);
    // Overlays fitted to their content keep the size they were set to.
    const patch: Record<string, number> = d.mode === 'move' ? { x: r.x, y: r.y } : { width: f?.auto.width ? overlay(id)!.width : r.width, height: f?.auto.height ? overlay(id)!.height : r.height };
    client.send({ op: 'patchOverlay', id, patch });
  }
  // Moving all together: the overlays on other monitors by as much.
  if (d.mode === 'move' && config.moveAllTogether && (d.dx || d.dy)) {
    for (const o of config.overlays) {
      if (frames.has(o.id) || !o.enabled) continue;
      client.send({ op: 'patchOverlay', id: o.id, patch: { x: Math.round(o.x + d.dx), y: Math.round(o.y + d.dy) } });
    }
  }
  layout();
}
