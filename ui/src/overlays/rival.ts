// Rival: one car you are racing, picked by you (Race control → Rival, or the hotkey), else the
// car ahead in your class. The gap now and how it moves lap by lap (a graph), and your sector
// times against theirs.

import { h, show, style, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { RivalCar, RivalData, Status } from '../lib/types';
import { nameWithTeam, teamNameSettings } from './common';

const car = (i: number, number: string, name: string, gap: number, sl: (number | null)[], history: [number, number][]): RivalCar => ({
  idx: i, number, name, classColor: '#ff5888', pos: 4, classPos: 3, gap, trend: -0.21, lastLap: 89.412, bestLap: 88.95, sectorsLast: sl, sectorsNow: [29.7, null, null], history,
});
/** Shown while placing the overlay. */
const SAMPLE: RivalData = {
  sectors: 3,
  me: car(0, '7', 'You', 0, [29.81, 30.02, 29.55], []),
  ahead: null,
  behind: null,
  rival: car(1, '12', 'Hartmann, L', 2.4, [29.66, 30.31, 29.62], [[3, 4.1], [4, 3.8], [5, 3.6], [6, 3.1], [7, 2.9], [8, 2.6], [9, 2.4]]),
};

export const rival: OverlayDef = {
  kind: 'rival',
  designs: true,
  cpu: 'low',
  name: 'Rival',
  description:
    'One car you are racing: the gap now, a graph of it lap by lap, and your sectors against theirs. Pick your rival under Race control (or with the hotkey); with none, the car ahead in your class.',
  topics: ['rival', 'status'],
  size: [340, 230],
  commonDefaults: { autoHeight: true },
  settings: [
    ...teamNameSettings('Look'),
    {
      key: 'target',
      label: 'Car',
      type: 'select',
      default: 'rival',
      options: [
        ['rival', 'My rival (else the car ahead in my class)'],
        ['ahead', 'The car ahead in my class'],
        ['behind', 'The car behind in my class'],
      ],
      group: 'What to show',
      help: 'Pick a rival under Race control → Rival, or set the “Rival: the car ahead” hotkey (General → Hotkeys)',
    },
    { key: 'showGraph', label: 'Gap lap by lap (graph)', type: 'bool', default: true, group: 'What to show' },
    { key: 'graphLaps', when: (v) => v.showGraph !== false, label: 'Laps in the graph', type: 'number', default: 15, min: 5, max: 40, group: 'What to show' },
    { key: 'showSectors', label: 'Sectors against yours', type: 'bool', default: true, group: 'What to show' },
    { key: 'showLaps', label: 'Last and best laps', type: 'bool', default: true, group: 'What to show' },
    { key: 'tolerance', label: 'Counts as even within', type: 'number', default: 0.05, min: 0, max: 0.5, step: 0.01, unit: 's', group: 'Colours' },
    { key: 'gainColor', label: 'You are quicker', type: 'color', default: '#3ddc84', group: 'Colours' },
    { key: 'lossColor', label: 'They are quicker', type: 'color', default: '#ff4d4d', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('rival');
    style(root, '--rv-gain', s.gainColor as string);
    style(root, '--rv-loss', s.lossColor as string);
    const tol = s.tolerance as number;

    const head = h('div', 'rv-head');
    const title = h('span', 'rv-title');
    const num = h('span', 'rv-num');
    const name = h('span', 'rv-name');
    const pos = h('span', 'rv-pos');
    head.append(title, num, name, pos);
    const gapRow = h('div', 'rv-gaprow');
    const gap = h('span', 'rv-gap');
    const trend = h('span', 'rv-trend');
    gapRow.append(gap, trend);
    const canvas = h('canvas', 'rv-graph') as HTMLCanvasElement;
    const sectors = h('div', 'rv-sectors');
    const laps = h('div', 'rv-laps');
    const empty = h('div', 'rv-empty dim', 'No car to show yet');
    root.append(head, gapRow, canvas, sectors, laps, empty);
    show(canvas, s.showGraph !== false);
    show(sectors, s.showSectors !== false);
    show(laps, s.showLaps !== false);

    const signed = (v: number, d = 2) => `${v > 0 ? '+' : v < 0 ? '−' : '±'}${Math.abs(v).toFixed(d)}`;
    const graph = (hist: [number, number][]) => {
      const dpr = window.devicePixelRatio || 1;
      const w = canvas.clientWidth * dpr;
      const hh = canvas.clientHeight * dpr;
      if (!w || !hh) return;
      if (canvas.width !== w) canvas.width = w;
      if (canvas.height !== hh) canvas.height = hh;
      const g = canvas.getContext('2d')!;
      g.clearRect(0, 0, w, hh);
      const pts = hist.slice(-(s.graphLaps as number));
      const max = Math.max(1, ...pts.map((p) => Math.abs(p[1]))) * 1.15;
      const y = (v: number) => hh / 2 - (v / max) * (hh / 2 - 4 * dpr);
      // You: the middle line; above it, ahead of you.
      g.strokeStyle = 'rgba(255,255,255,0.25)';
      g.lineWidth = dpr;
      g.beginPath();
      g.moveTo(0, hh / 2);
      g.lineTo(w, hh / 2);
      g.stroke();
      if (pts.length < 2) return;
      const x = (i: number) => 4 * dpr + (i / (pts.length - 1)) * (w - 8 * dpr);
      g.lineWidth = 2 * dpr;
      g.strokeStyle = getComputedStyle(root).getPropertyValue('--accent') || '#fff';
      g.beginPath();
      pts.forEach((p, i) => (i ? g.lineTo(x(i), y(p[1])) : g.moveTo(x(i), y(p[1]))));
      g.stroke();
      g.fillStyle = g.strokeStyle;
      pts.forEach((p, i) => {
        g.beginPath();
        g.arc(x(i), y(p[1]), 2.2 * dpr, 0, Math.PI * 2);
        g.fill();
      });
    };

    let editing = false;
    let live: RivalData | null = null;
    const preview = new URLSearchParams(location.search).has('preview');

    const draw = () => {
      const d = (editing || preview) && !live?.me ? SAMPLE : live;
      const target = s.target === 'ahead' ? d?.ahead : s.target === 'behind' ? d?.behind : (d?.rival ?? d?.ahead);
      const pinned = s.target === 'rival' && !!d?.rival;
      const t = target ?? null;
      show(empty, !t);
      for (const el of [head, gapRow]) show(el, !!t);
      show(canvas, !!t && s.showGraph !== false);
      show(sectors, !!t && s.showSectors !== false);
      show(laps, !!t && s.showLaps !== false);
      if (!t || !d) return;
      text(title, pinned ? 'RIVAL' : s.target === 'behind' ? 'BEHIND' : 'AHEAD');
      text(num, `#${t.number}`);
      style(num, '--cc', t.classColor);
      text(name, nameWithTeam(t.name, t.team, t.teamShort, s, 'full', d.teamRacing));
      text(pos, t.classPos ? `P${t.classPos}` : '');
      text(gap, signed(t.gap, 1));
      toggle(gap, 'ahead', t.gap > 0);
      // Closing on them (ahead, gap shrinking) or them on you (behind, gap growing to 0).
      if (t.trend == null) text(trend, '');
      else {
        const closing = (t.gap > 0 && t.trend < 0) || (t.gap < 0 && t.trend > 0);
        const r = Math.abs(t.trend);
        const word = t.gap > 0 ? (closing ? 'catching' : 'pulling away') : closing ? 'catching you' : 'dropping back';
        const laps = closing && r > 0.01 ? ` · ${Math.ceil(Math.abs(t.gap) / r)} laps` : '';
        text(trend, `${word} ${r.toFixed(2)} s/lap${laps}`);
        toggle(trend, 'good', (t.gap > 0 && closing) || (t.gap < 0 && !closing));
        toggle(trend, 'bad', (t.gap > 0 && !closing) || (t.gap < 0 && closing));
      }
      if (s.showGraph !== false) graph(t.history);
      // Sectors: their last lap against yours, then this lap as both complete them.
      if (s.showSectors !== false) {
        const me = d.me;
        sectors.replaceChildren(
          ...Array.from({ length: d.sectors }, (_, k) => {
            const now = t.sectorsNow[k] != null && me?.sectorsNow[k] != null;
            const a = now ? me!.sectorsNow[k] : me?.sectorsLast[k];
            const b = now ? t.sectorsNow[k] : t.sectorsLast[k];
            const cell = h('div', 'rv-sec');
            const diff = a != null && b != null ? a - b : null;
            cell.classList.add(diff == null ? 'none' : diff < -tol ? 'gain' : diff > tol ? 'loss' : 'even');
            cell.append(h('span', 'rv-sec-k', `S${k + 1}${now ? '·' : ''}`), h('span', 'rv-sec-v', diff == null ? '–' : signed(diff)), h('span', 'rv-sec-t', b == null ? '' : b.toFixed(2)));
            return cell;
          }),
        );
      }
      if (s.showLaps !== false) text(laps, `Last ${t.lastLap ? f.lapTime(t.lastLap) : '–'} · Best ${t.bestLap ? f.lapTime(t.bestLap) : '–'}`);
    };
    new ResizeObserver(() => draw()).observe(canvas);
    draw();

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          draw();
          return;
        }
        if (topic !== 'rival') return;
        live = data as RivalData;
        draw();
      },
    };
  },
};
