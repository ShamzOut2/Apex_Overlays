// Speed trace: your speed round the lap against the Garage 61 reference lap's, so it shows
// why you lose time in a corner (braking earlier, less speed through it, on the power later),
// not only how much. Your last lap and the lap under way, with where you are.

import { fitCanvas, h, show, style, text } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { G61Reference, Garage61, Player, Session, Status } from '../lib/types';

/** Points recorded round a lap (as the reference lap's). */
const N = 501;

export const speedTrace: OverlayDef = {
  kind: 'speedTrace',
  game: 'iracing',
  since: '2.0.1',
  cpu: 'moderate',
  fill: true,
  name: 'Speed trace',
  description:
    'Your speed round the lap against the Garage 61 reference lap’s: where you brake earlier, carry less speed through a corner or get on the power later. Your last lap and the lap under way, shaded where you are slower or faster.',
  topics: ['garage61', 'player', 'session', 'status'],
  rates: { player: 20, session: 1 },
  size: [520, 170],
  commonDefaults: { hideWhenNotDriving: false },
  settings: [
    {
      key: 'view',
      label: 'Shows',
      type: 'select',
      default: 'lap',
      options: [
        ['lap', 'The whole lap'],
        ['around', 'Around you (the stretch you are on)'],
      ],
      group: 'What to show',
    },
    { key: 'window', when: (v) => v.view === 'around', label: 'Stretch shown', type: 'number', default: 1200, min: 300, max: 4000, step: 100, unit: 'm', group: 'What to show', help: 'Most of it behind you, a little ahead' },
    { key: 'showLast', label: 'Your last lap', type: 'bool', default: true, group: 'What to show' },
    { key: 'showLive', label: 'The lap under way', type: 'bool', default: true, group: 'What to show' },
    { key: 'shade', label: 'Shade where you are slower / faster', type: 'bool', default: true, group: 'What to show' },
    { key: 'showScale', label: 'Speed scale', type: 'bool', default: true, group: 'What to show' },
    { key: 'showHeader', label: 'Title and reference lap', type: 'bool', default: true, group: 'Layout' },
    {
      key: 'look',
      label: 'Look',
      type: 'select',
      default: 'modern',
      options: [
        ['modern', 'Modern (pit wall)'],
        ['classic', 'Classic'],
      ],
      group: 'Layout',
      help: 'As the standings and relative: Modern has condensed figures and an accent under the title',
    },
    { key: 'lineWidth', label: 'Line width', type: 'number', default: 2, min: 1, max: 5, step: 0.5, unit: 'px', group: 'Style' },
    { key: 'refColor', label: 'Reference lap', type: 'color', default: '#b84dff', group: 'Colours' },
    { key: 'lastColor', label: 'Your last lap', type: 'color', default: '#ffffff', group: 'Colours' },
    { key: 'liveColor', label: 'The lap under way', type: 'color', default: '#ffd84d', group: 'Colours' },
    { key: 'slowColor', when: (v) => v.shade !== false, label: 'Slower', type: 'color', default: '#ff4d4d', group: 'Colours' },
    { key: 'fastColor', when: (v) => v.shade !== false, label: 'Faster', type: 'color', default: '#2fd36b', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('speed-trace');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    const header = h('div', 'header');
    const title = h('span', 'title', 'Speed trace');
    const info = h('span', 'info');
    header.append(title, info);
    show(header, s.showHeader !== false);
    const canvas = h('canvas', 'st-canvas');
    const note = h('div', 'st-note dim');
    root.append(header, canvas, note);
    style(root, '--st-ref', s.refColor as string);
    const g = canvas.getContext('2d')!;

    let ref: G61Reference | null = null;
    let editing = false;
    // Your speed at each point of the lap: the lap under way and the last full one (NaN: none).
    let live = new Float32Array(N).fill(NaN);
    let last: Float32Array | null = null;
    let lap = -1;
    let pct = -1;
    let covered = 0;
    let lastBin = -1;
    let dirty = true;
    let lengthKm = 0;

    const refSpeed = () => (ref?.trace?.speed.length === N ? ref.trace.speed : null);

    /** A sample lap for placing the overlay. */
    const sample = (k: number, shift = 0) => {
      const p = k / (N - 1);
      const c = (x: number, w: number, d: number) => d * Math.exp(-(((p - x) / w) ** 2));
      return 75 - c(0.18 + shift, 0.03, 50) - c(0.45 + shift, 0.04, 35) - c(0.7, 0.025, 55) - c(0.88, 0.03, 30);
    };

    const draw = () => {
      fitCanvas(canvas);
      const w = canvas.width;
      const hh = canvas.height;
      g.clearRect(0, 0, w, hh);
      const dpr = window.devicePixelRatio || 1;
      const demo = editing && !refSpeed();
      const rs = demo ? Array.from({ length: N }, (_, k) => sample(k)) : refSpeed();
      const lastS = demo ? Float32Array.from({ length: N }, (_, k) => sample(k, 0.006) - 1.5) : s.showLast !== false ? last : null;
      const liveS = demo ? null : s.showLive !== false ? live : null;
      show(note, !rs);
      if (!rs) {
        text(note, ctxNote());
        return;
      }
      // What part of the lap: the whole of it, or the stretch around you.
      const lenM = Math.max(1, lengthKm * 1000);
      let from = 0;
      let to = N - 1;
      if (s.view === 'around' && pct >= 0 && lenM > 1) {
        const span = Math.min(N - 1, Math.round(((s.window as number) / lenM) * (N - 1)));
        const at = Math.round(pct * (N - 1));
        from = at - Math.round(span * 0.8);
        to = from + span;
      }
      const idx = (k: number) => ((k % N) + N) % N;
      let top = 0;
      for (let k = from; k <= to; k++) {
        top = Math.max(top, rs[idx(k)], lastS?.[idx(k)] || 0, liveS?.[idx(k)] || 0);
      }
      top = Math.max(20, Math.ceil((top * 1.08) / 10) * 10);
      const padL = s.showScale !== false ? 30 * dpr : 4 * dpr;
      const pad = 4 * dpr;
      const x = (k: number) => padL + ((k - from) / Math.max(1, to - from)) * (w - padL - pad);
      const y = (v: number) => hh - pad - (v / top) * (hh - pad * 2);
      // The speed scale: a few lines with their speeds.
      if (s.showScale !== false) {
        g.font = `${10 * dpr}px ${getComputedStyle(root).getPropertyValue('--font') || 'sans-serif'}`;
        g.fillStyle = 'rgba(255,255,255,0.45)';
        g.strokeStyle = 'rgba(255,255,255,0.08)';
        g.lineWidth = 1;
        g.textAlign = 'right';
        g.textBaseline = 'middle';
        const stepU = ctx.units === 'imperial' ? 25 : 50;
        const toMs = (v: number) => (ctx.units === 'imperial' ? v / 2.23694 : v / 3.6);
        for (let u = stepU; toMs(u) < top; u += stepU) {
          const yy = y(toMs(u));
          g.beginPath();
          g.moveTo(padL, yy);
          g.lineTo(w - pad, yy);
          g.stroke();
          g.fillText(String(u), padL - 4 * dpr, yy);
        }
      }
      // Slower / faster than the reference on your last lap, shaded between the two lines.
      if (s.shade !== false && lastS) {
        for (let k = from; k < to; k++) {
          const a = lastS[idx(k)];
          const r = rs[idx(k)];
          if (!(a > 0)) continue;
          const d = a - r;
          if (Math.abs(d) < 0.5) continue;
          g.fillStyle = (d < 0 ? s.slowColor : s.fastColor) as string;
          g.globalAlpha = 0.28;
          const y0 = Math.min(y(a), y(r));
          g.fillRect(x(k), y0, Math.max(1, x(k + 1) - x(k)), Math.abs(y(a) - y(r)));
        }
        g.globalAlpha = 1;
      }
      const line = (arr: ArrayLike<number>, color: string, width: number, alpha = 1) => {
        g.beginPath();
        let pen = false;
        for (let k = from; k <= to; k++) {
          const v = arr[idx(k)];
          if (!(v > 0)) {
            pen = false;
            continue;
          }
          if (pen) g.lineTo(x(k), y(v));
          else g.moveTo(x(k), y(v));
          pen = true;
        }
        g.strokeStyle = color;
        g.lineWidth = width * dpr;
        g.globalAlpha = alpha;
        g.lineJoin = 'round';
        g.stroke();
        g.globalAlpha = 1;
      };
      const lw = s.lineWidth as number;
      line(rs, s.refColor as string, lw);
      if (lastS) line(lastS, s.lastColor as string, lw, liveS ? 0.55 : 1);
      if (liveS) line(liveS, s.liveColor as string, lw);
      // Where you are.
      if (pct >= 0 && !demo) {
        const k = Math.round(pct * (N - 1));
        g.strokeStyle = 'rgba(255,255,255,0.5)';
        g.lineWidth = 1 * dpr;
        g.beginPath();
        g.moveTo(x(k), pad);
        g.lineTo(x(k), hh - pad);
        g.stroke();
      }
    };

    const ctxNote = () => 'No Garage 61 reference lap with its speed yet (Settings → Garage 61)';

    const onPlayer = (p: Player) => {
      const at = p.lapPct;
      if (!p.onTrack || !(at >= 0 && at <= 1)) {
        pct = -1;
        return;
      }
      // A new lap: the one just driven becomes the last lap when it went all the way round.
      if (p.lap !== lap) {
        if (lap >= 0 && covered > N * 0.9) last = live;
        live = new Float32Array(N).fill(NaN);
        covered = 0;
        lastBin = -1;
        lap = p.lap;
      }
      const bin = Math.min(N - 1, Math.round(at * (N - 1)));
      // Every point passed since the last update (filled in at this speed).
      if (lastBin >= 0 && bin > lastBin && bin - lastBin < 40) {
        for (let k = lastBin + 1; k <= bin; k++) if (Number.isNaN(live[k])) {
          live[k] = p.speed;
          covered++;
        }
      } else if (Number.isNaN(live[bin])) {
        live[bin] = p.speed;
        covered++;
      }
      lastBin = bin;
      pct = at;
      dirty = true;
    };

    let frame = 0;
    const loop = () => {
      frame = 0;
      if (dirty) {
        dirty = false;
        draw();
      }
    };
    const request = () => {
      if (!frame) frame = requestAnimationFrame(loop);
    };
    new ResizeObserver(() => {
      dirty = true;
      request();
    }).observe(canvas);

    return {
      update(topic, data) {
        if (topic === 'garage61') {
          const g6 = data as Garage61;
          ref = g6.status === 'ok' ? g6.reference : null;
          text(info, ref ? `vs ${ref.driver} ${f.lapTime(ref.lapTime)}` : '');
          dirty = true;
        } else if (topic === 'session') {
          lengthKm = (data as Session).trackLengthKm || 0;
          return;
        } else if (topic === 'status') {
          editing = !!(data as Status).editMode;
          dirty = true;
        } else if (topic === 'player') {
          onPlayer(data as Player);
        }
        request();
      },
    };
  },
};
