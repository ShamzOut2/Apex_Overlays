// Sector compare: your sector times against the car ahead and the car behind in your class.
// Their last full lap against yours, or this lap's sectors as both of you complete them.

import { h, show, style } from '../lib/dom';
import { type OverlayDef, popupSetting } from '../lib/overlay';
import type { RivalCar, RivalData, Status } from '../lib/types';

const c = (i: number, number: string, name: string, gap: number, sl: (number | null)[]): RivalCar => ({
  idx: i, number, name, classColor: '#ff5888', pos: 0, classPos: 0, gap, trend: null, lastLap: null, bestLap: null, sectorsLast: sl, sectorsNow: [null, null, null], history: [],
});
/** Shown while placing the overlay. */
const SAMPLE: RivalData = {
  sectors: 3,
  me: c(0, '7', 'You', 0, [29.81, 30.02, 29.55]),
  ahead: c(1, '12', 'Hartmann, L', 1.4, [29.66, 30.31, 29.62]),
  behind: c(2, '3', 'Moreau, J', -0.8, [29.92, 29.88, 29.7]),
  rival: null,
};

export const sectorCompare: OverlayDef = {
  kind: 'sectorCompare',
  designs: true,
  cpu: 'low',
  name: 'Sector compare',
  description: 'Your sectors against the car ahead and the car behind in your class: where you are catching them, and where they are catching you.',
  topics: ['rival', 'status'],
  size: [360, 150],
  commonDefaults: { autoHeight: true },
  popup: { topic: 'rival', key: (d) => String((d as RivalData).me?.lastLap ?? '') },
  settings: [
    popupSetting('each lap'),
    { key: 'showAhead', label: 'The car ahead', type: 'bool', default: true, group: 'What to show' },
    { key: 'showBehind', label: 'The car behind', type: 'bool', default: true, group: 'What to show' },
    { key: 'showTimes', label: 'Your sector times', type: 'bool', default: true, group: 'What to show' },
    { key: 'showLap', label: 'A row for the whole lap', type: 'bool', default: true, group: 'What to show' },
    { key: 'tolerance', label: 'Counts as even within', type: 'number', default: 0.05, min: 0, max: 0.5, step: 0.01, unit: 's', group: 'Colours' },
    { key: 'gainColor', label: 'You are quicker', type: 'color', default: '#3ddc84', group: 'Colours' },
    { key: 'lossColor', label: 'They are quicker', type: 'color', default: '#ff4d4d', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('sector-compare');
    style(root, '--rv-gain', s.gainColor as string);
    style(root, '--rv-loss', s.lossColor as string);
    const tol = s.tolerance as number;
    const table = h('div', 'sc-table');
    const empty = h('div', 'rv-empty dim', 'Your sectors show once you have a lap');
    root.append(table, empty);
    const signed = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : '±'}${Math.abs(v).toFixed(2)}`;

    let editing = false;
    let live: RivalData | null = null;
    let key = '';
    const preview = new URLSearchParams(location.search).has('preview');

    /** Your time minus theirs in a sector (this lap when both have it, else the last lap). */
    const diff = (me: RivalCar, them: RivalCar, k: number) => {
      const now = me.sectorsNow[k] != null && them.sectorsNow[k] != null;
      const a = now ? me.sectorsNow[k] : me.sectorsLast[k];
      const b = now ? them.sectorsNow[k] : them.sectorsLast[k];
      return a != null && b != null ? a - b : null;
    };
    const cell = (v: number | null) => {
      const el = h('span', `sc-d ${v == null ? 'none' : v < -tol ? 'gain' : v > tol ? 'loss' : 'even'}`, v == null ? '–' : signed(v));
      return el;
    };

    const draw = () => {
      const d = (editing || preview) && !live?.me?.sectorsLast.some((v) => v != null) ? SAMPLE : live;
      const me = d?.me;
      const others = [s.showAhead !== false ? d?.ahead : null, s.showBehind !== false ? d?.behind : null];
      const ok = !!me && others.some(Boolean);
      show(empty, !ok);
      show(table, ok);
      if (!ok || !d || !me) return;
      const k = JSON.stringify([me.sectorsLast, me.sectorsNow, others.map((o) => o && [o.idx, o.sectorsLast, o.sectorsNow])]);
      if (k === key) return;
      key = k;
      const cols = others.filter((o): o is RivalCar => !!o);
      const head = h('div', 'sc-row sc-headrow');
      head.append(h('span', 'sc-k', ''));
      for (const o of cols) {
        const n = h('span', 'sc-car');
        const num = h('span', 'rv-num', `#${o.number}`);
        style(num, '--cc', o.classColor);
        n.append(num, h('span', 'sc-carname', o === d.ahead ? 'AHEAD' : 'BEHIND'));
        head.append(n);
      }
      if (s.showTimes !== false) head.append(h('span', 'sc-me', 'YOU'));
      const rows = [head];
      for (let i = 0; i < d.sectors; i++) {
        const r = h('div', 'sc-row');
        r.append(h('span', 'sc-k', `S${i + 1}`), ...cols.map((o) => cell(diff(me, o, i))));
        const mt = me.sectorsNow[i] ?? me.sectorsLast[i];
        if (s.showTimes !== false) r.append(h('span', 'sc-me', mt != null ? mt.toFixed(2) : '–'));
        rows.push(r);
      }
      if (s.showLap !== false) {
        const r = h('div', 'sc-row sc-lap');
        const lapDiff = (o: RivalCar) => {
          const a = me.sectorsLast;
          const b = o.sectorsLast;
          if (a.some((v) => v == null) || b.some((v) => v == null) || a.length !== b.length) return null;
          const sum = (v: (number | null)[]) => v.reduce<number>((x, t) => x + (t ?? 0), 0);
          return sum(a) - sum(b);
        };
        r.append(h('span', 'sc-k', 'LAP'), ...cols.map((o) => cell(lapDiff(o))));
        if (s.showTimes !== false) r.append(h('span', 'sc-me', ''));
        rows.push(r);
      }
      table.style.setProperty('--sc-cols', String(cols.length + (s.showTimes !== false ? 1 : 0)));
      table.replaceChildren(...rows);
    };
    draw();

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          key = '';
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
