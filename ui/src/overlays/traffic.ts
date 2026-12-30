// Multiclass traffic: the cars of other classes you will meet in the next few minutes, a
// faster one catching you or a slower one you are catching, with when and at which corner.
// Hidden while there is none to show.

import { h, show, style, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Status, Traffic, TrafficCar } from '../lib/types';

const SAMPLE: Traffic = {
  cars: [
    { idx: 1, number: '6', name: 'Laurens Vanthoor', car: 'Porsche 963 GTP', className: 'GTP', classColor: '#ffda59', behind: true, gap: 6.2, meetIn: 34, at: 0.41, corner: 'T7 Fuchsröhre', pace: 9.8 },
    { idx: 2, number: '23', name: 'Ana Ribeiro', car: 'Aston Martin Vantage GT4', className: 'GT4', classColor: '#33ceff', behind: false, gap: 8.4, meetIn: 71, at: 0.66, corner: 'T12 Pflanzgarten', pace: 6.1 },
  ],
};

const mmss = (s: number) => (s >= 60 ? `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, '0')}` : `${Math.round(s)}s`);

export const traffic: OverlayDef = {
  kind: 'traffic',
  since: '2.2.2',
  cpu: 'low',
  name: 'Traffic',
  description:
    'Multiclass traffic ahead of time: which faster car will catch you and at which corner, and which slower car you will catch and where, so you can choose where to let one by or set up a pass. Hidden until there is one coming.',
  topics: ['traffic', 'status'],
  size: [380, 120],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    { key: 'horizon', label: 'Look ahead', type: 'number', default: 90, min: 20, max: 300, step: 10, unit: 's', group: 'Behaviour', help: 'Cars you will meet within this long. Shorter: only the next few, and the overlay is empty (hidden) more of the time' },
    { key: 'showFaster', label: 'Faster cars catching you', type: 'bool', default: true, group: 'What to show' },
    { key: 'showSlower', label: 'Slower cars you are catching', type: 'bool', default: true, group: 'What to show' },
    { key: 'rows', label: 'Cars at most', type: 'number', default: 3, min: 1, max: 6, group: 'What to show' },
    { key: 'showName', label: 'Driver’s name', type: 'bool', default: true, group: 'What to show' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('traffic');
    const list = h('div', 'tf-list');
    root.append(list);
    let editing = false;

    const row = (c: TrafficCar) => {
      const r = h('div', `tf-row ${c.behind ? 'behind' : 'ahead'}`);
      style(r, '--tf-class', c.classColor);
      const arrow = h('span', 'tf-dir', c.behind ? '▲' : '▼');
      arrow.title = c.behind ? 'Behind you, faster' : 'Ahead of you, slower';
      const cls = h('span', 'tf-class', c.className);
      const who = h('span', 'tf-who', `#${c.number}${s.showName !== false ? ` ${c.name}` : ''}`);
      const when = h('span', 'tf-when', c.behind ? `catches you in ${mmss(c.meetIn)}` : `you catch in ${mmss(c.meetIn)}`);
      const where = h('span', 'tf-where', c.corner || `${Math.round(c.at * 100)}% of the lap`);
      const top = h('div', 'tf-top');
      top.append(arrow, cls, who);
      const bottom = h('div', 'tf-bottom');
      bottom.append(when, h('span', 'tf-sep', '·'), where);
      r.append(top, bottom);
      return r;
    };

    const draw = (d: Traffic | null) => {
      const horizon = (s.horizon as number) || 90;
      const cars = (d?.cars ?? []).filter((c) => c.meetIn <= horizon && (c.behind ? s.showFaster !== false : s.showSlower !== false)).slice(0, (s.rows as number) || 3);
      list.replaceChildren(...cars.map(row));
      // Nothing coming: nothing to draw.
      toggle(root, 'auto-hidden', !cars.length);
      show(list, cars.length > 0);
    };

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          if (editing) draw(SAMPLE);
          return;
        }
        if (!editing) draw(data as Traffic);
      },
    };
  },
};
