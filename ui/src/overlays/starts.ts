// Start practice: each start you make, timed. In a race from the lights: your reaction to the
// green, the launch, 0–100 km/h, the first 200 m and the places gained by the first corner.
// In practice, stop anywhere on track, wait a second and launch: the same, without the lights.
// Your best, your average and whether you are getting quicker, per car.

import { h, show, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Prep, StartRec, Status } from '../lib/types';

const SAMPLE: Prep['starts'] = {
  armed: false,
  live: null,
  count: 9,
  bestTo100: 3.412,
  avgTo100: 3.58,
  bestReaction: 0.284,
  avgReaction: 0.351,
  trendTo100: -0.084,
  placesGained: 4,
  recent: [3.47, 3.62, 3.51, 3.9, 3.55, 3.41].map((v, i) => ({
    kind: i === 0 ? 'race' : 'practice',
    reaction: i === 0 ? 0.31 : null,
    launchRpm: 6200,
    to100: v,
    to200m: 7.1 + (v - 3.4),
    bogged: v > 3.8,
    grid: i === 0 ? 8 : null,
    firstCorner: i === 0 ? 6 : null,
    at: 0,
    track: 'Spa',
  })) as StartRec[],
};

const sec = (v: number | null | undefined, d = 2) => (v == null ? '–' : `${v.toFixed(d)} s`);

export const starts: OverlayDef = {
  kind: 'starts',
  since: '2.0.2',
  game: 'iracing',
  cpu: 'low',
  name: 'Start practice',
  description:
    'Times your starts: reaction to the green, launch revs, 0–100 km/h, the first 200 m and places gained by the first corner in races; in practice, stop on track, wait a second and launch. Your best, average and trend for the car.',
  topics: ['prep', 'status'],
  rates: { prep: 10 },
  size: [340, 200],
  commonDefaults: { autoHeight: true },
  settings: [
    { key: 'showReaction', label: 'Reaction to the green (race starts)', type: 'bool', default: true, group: 'What to show' },
    { key: 'show200', label: 'Time to 200 m', type: 'bool', default: true, group: 'What to show' },
    { key: 'showRpm', label: 'Launch revs', type: 'bool', default: true, group: 'What to show' },
    { key: 'showHistory', label: 'Your last starts as bars', type: 'bool', default: true, group: 'What to show' },
    { key: 'history', when: (v) => v.showHistory !== false, label: 'Starts in the bars', type: 'number', default: 8, min: 3, max: 10, group: 'What to show' },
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
    },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('starts');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    const header = h('div', 'header');
    const title = h('span', 'title', 'Starts');
    const info = h('span', 'info');
    header.append(title, info);
    const state = h('div', 'sp-state');
    const tiles = h('div', 'sp-tiles');
    const tile = (label: string) => {
      const t = h('div', 'sp-tile');
      const v = h('div', 'sp-v');
      const sub = h('div', 'sp-s');
      t.append(h('div', 'sp-k', label), v, sub);
      tiles.append(t);
      return { t, v, sub };
    };
    const t100 = tile('0–100 km/h');
    const tReact = tile('Reaction');
    const t200 = tile('200 m');
    const tRpm = tile('Launch');
    const bars = h('div', 'sp-bars');
    const foot = h('div', 'sp-foot dim');
    root.append(header, state, tiles, bars, foot);
    let editing = false;
    let last: Prep['starts'] | null = null;

    const draw = () => {
      const d = editing && !last?.count ? SAMPLE : last;
      if (!d) return;
      text(info, d.count ? `${d.count} start${d.count === 1 ? '' : 's'}` : '');
      // What is happening now.
      const live = d.live;
      text(state, live === 'race' ? 'Race start — timing…' : live === 'practice' ? 'Launch — timing…' : d.armed ? 'Ready: launch when you like' : d.count ? '' : 'Stop on track, wait a second and launch');
      show(state, !!state.textContent);
      toggle(state, 'sp-ready', d.armed && !live);
      toggle(state, 'sp-live', !!live);
      const r = d.recent[0];
      show(tiles, !!r);
      show(bars, !!r && s.showHistory !== false);
      if (!r) {
        show(foot, false);
        return;
      }
      text(t100.v, sec(r.to100));
      text(t100.sub, d.bestTo100 != null ? `best ${sec(d.bestTo100)}` : '');
      toggle(t100.t, 'best', r.to100 != null && r.to100 === d.bestTo100);
      show(tReact.t, s.showReaction !== false && r.reaction != null);
      text(tReact.v, sec(r.reaction, 3));
      text(tReact.sub, d.avgReaction != null ? `avg ${sec(d.avgReaction, 3)}` : '');
      show(t200.t, s.show200 !== false);
      text(t200.v, sec(r.to200m));
      text(t200.sub, r.grid != null && r.firstCorner != null ? `P${r.grid} → P${r.firstCorner}` : '');
      show(tRpm.t, s.showRpm !== false);
      text(tRpm.v, r.launchRpm ? `${Math.round(r.launchRpm)}` : '–');
      text(tRpm.sub, r.bogged ? 'bogged down' : 'rpm');
      toggle(tRpm.t, 'bad', r.bogged);
      // The last starts' 0–100 as bars, oldest on the left; the best in purple.
      const list = d.recent.slice(0, s.history as number).reverse().filter((x) => x.to100 != null);
      const worst = Math.max(...list.map((x) => x.to100 as number));
      const best = Math.min(...list.map((x) => x.to100 as number));
      bars.replaceChildren(
        ...list.map((x) => {
          const b = h('div', `sp-bar${x.to100 === best ? ' best' : ''}${x.bogged ? ' bad' : ''}`);
          const span = Math.max(0.05, worst - best);
          b.style.setProperty('--h', `${Math.round(35 + 65 * (1 - ((x.to100 as number) - best) / span))}%`);
          b.title = `${sec(x.to100)}${x.kind === 'race' ? ' (race)' : ''}`;
          return b;
        }),
      );
      const parts: string[] = [];
      if (d.avgTo100 != null) parts.push(`avg 0–100 ${sec(d.avgTo100)}`);
      if (d.trendTo100 != null) parts.push(d.trendTo100 < -0.02 ? `getting quicker (${d.trendTo100.toFixed(2)} s)` : d.trendTo100 > 0.02 ? `slower lately (+${d.trendTo100.toFixed(2)} s)` : 'steady');
      if (d.placesGained != null) parts.push(`${d.placesGained >= 0 ? '+' : ''}${d.placesGained} places at race starts`);
      text(foot, parts.join(' · '));
      show(foot, parts.length > 0);
    };

    return {
      update(topic, data) {
        if (topic === 'status') editing = !!(data as Status).editMode;
        else if (topic === 'prep') last = (data as Prep).starts;
        draw();
      },
    };
  },
};
