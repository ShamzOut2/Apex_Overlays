// Practice goals: a lap time to beat, how consistent your clean laps are, and clean laps in a
// row, for the car and track you are driving (set under Race history → Practice goals).

import { h, show, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { GoalsLive, Status } from '../lib/types';

const SAMPLE: GoalsLive = {
  set: true, car: 'BMW M4 GT3', track: 'Spa-Francorchamps', trackId: 0,
  lap: 137.5, best: 137.912, consistency: 0.3, spread: 0.214, cleanLaps: 10, streak: 6, bestStreak: 6,
  lapMet: false, consistencyMet: true, cleanMet: false,
};

export const goals: OverlayDef = {
  kind: 'goals',
  since: '2.3.0',
  cpu: 'low',
  name: 'Practice goals',
  description: 'Your goals for this car and track (Race history → Practice goals): a lap time to beat, consistent clean laps, clean laps in a row, each with how far you are and a tick once you get there.',
  topics: ['goals', 'status'],
  size: [300, 130],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [{ key: 'hideMet', label: 'Hide goals once met', type: 'bool', default: false, group: 'What to show' }],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('goals');
    const head = h('div', 'gl-head');
    const title = h('span', 'gl-title', 'GOALS');
    const where = h('span', 'gl-where');
    head.append(title, where);
    const rows = h('div', 'gl-rows');
    const none = h('div', 'gl-none dim', 'No goals for this car and track yet: set them under Race history → Practice goals.');
    root.append(head, rows, none);
    let editing = false;

    const line = (label: string, now: string, target: string, frac: number, met: boolean) => {
      const r = h('div', `gl-row${met ? ' met' : ''}`);
      const top = h('div', 'gl-top');
      top.append(h('span', 'gl-label', label), h('span', 'gl-now', now), h('span', 'gl-target', `/ ${target}`), h('span', 'gl-tick', met ? '✓' : ''));
      const bar = h('div', 'gl-bar');
      const fill = h('div', 'gl-fill');
      fill.style.width = `${Math.round(Math.max(0, Math.min(1, frac)) * 100)}%`;
      bar.append(fill);
      r.append(top, bar);
      return r;
    };

    const draw = (g: GoalsLive | null) => {
      text(where, g?.track ? g.track : '');
      const set = !!g?.set;
      show(none, !set);
      show(rows, set);
      if (!g || !set) return rows.replaceChildren();
      const out: HTMLElement[] = [];
      const hide = (met: boolean) => met && s.hideMet === true;
      if (g.lap != null && !hide(g.lapMet)) {
        // How close the best lap is: full at the target, empty 2% off it.
        const frac = g.best == null ? 0 : 1 - Math.max(0, g.best - g.lap) / (g.lap * 0.02);
        out.push(line('Lap time', g.best == null ? '–' : f.lapTime(g.best), f.lapTime(g.lap), frac, g.lapMet));
      }
      if (g.consistency != null && !hide(g.consistencyMet)) {
        const frac = g.spread == null ? 0 : Math.min(1, g.consistency / Math.max(g.spread, 0.001));
        out.push(line('Consistency', g.spread == null ? '3 clean laps…' : `±${g.spread.toFixed(2)}s`, `±${g.consistency.toFixed(2)}s`, frac, g.consistencyMet));
      }
      if (g.cleanLaps != null && !hide(g.cleanMet)) {
        // Met once a run got there; the run now beside it.
        out.push(line('Clean laps', g.cleanMet && g.streak < g.cleanLaps ? `best ${g.bestStreak} · now ${g.streak}` : `${g.streak} in a row`, String(g.cleanLaps), Math.max(g.streak, g.cleanMet ? g.cleanLaps : 0) / g.cleanLaps, g.cleanMet));
      }
      rows.replaceChildren(...out);
      toggle(root, 'gl-all-met', !out.length);
    };

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          if (editing) draw(SAMPLE);
          return;
        }
        if (!editing) draw(data as GoalsLive);
      },
    };
  },
};
