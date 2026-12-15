// Pre-race check: on the grid, before the start, your fuel against the race and the car's
// settings (brake bias, traction control, ABS, maps) against your last race start in this
// car. Anything unusual stands out, so a rushed grid does not cost you the race.

import { h, show, text } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Prep, Status } from '../lib/types';

const SAMPLE: Prep['checks'] = [
  { id: 'fuel', label: 'Fuel', value: '38.0 L', note: 'enough for about 12 laps: the race needs 47.5 L (15 laps)', level: 'warn' },
  { id: 'brakeBias', label: 'Brake bias', value: '58.0%', note: '54.5% at your last race in this car (Spa)', level: 'warn' },
  { id: 'tc', label: 'Traction control', value: '4', note: 'as at your last race in this car', level: 'ok' },
  { id: 'abs', label: 'ABS', value: '3', note: 'as at your last race in this car', level: 'ok' },
];

export const preRace: OverlayDef = {
  kind: 'preRace',
  since: '2.0.2',
  cpu: 'low',
  name: 'Pre-race check',
  description:
    'Before a race starts: is your fuel enough for the race, and are your brake bias, traction control, ABS and maps as at your last race start in this car? Anything different stands out.',
  topics: ['prep', 'status'],
  rates: { prep: 4 },
  size: [380, 170],
  commonDefaults: { autoHeight: true },
  settings: [
    {
      key: 'when',
      label: 'Shows',
      type: 'select',
      default: 'beforeRace',
      options: [
        ['beforeRace', 'Before a race starts (the grid, warm-up, pace laps)'],
        ['always', 'Whenever you are in the car'],
      ],
      group: 'Behaviour',
    },
    { key: 'onlyWarnings', label: 'Only what needs a look', type: 'bool', default: false, group: 'What to show', help: 'Leave out what is as at your last race' },
    { key: 'showNotes', label: 'What it is compared with', type: 'bool', default: true, group: 'What to show' },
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
    { key: 'okColor', label: 'All right', type: 'color', default: '#2fd36b', group: 'Colours' },
    { key: 'warnColor', label: 'Take a look', type: 'color', default: '#ffb020', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('pre-race');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    root.style.setProperty('--pr-ok', s.okColor as string);
    root.style.setProperty('--pr-warn', s.warnColor as string);
    const header = h('div', 'header');
    const title = h('span', 'title', 'Pre-race check');
    const info = h('span', 'info');
    header.append(title, info);
    const list = h('div', 'pr-list');
    const empty = h('div', 'pr-empty dim');
    root.append(header, list, empty);
    let editing = false;
    let last: Prep | null = null;

    const draw = () => {
      const p = last;
      const checks = editing && !p?.checks.length ? SAMPLE : (p?.checks ?? []);
      const visible = editing || s.when === 'always' || !!p?.beforeRace;
      root.classList.toggle('pr-hidden', !visible);
      const shown = s.onlyWarnings ? checks.filter((c) => c.level === 'warn') : checks;
      const warns = checks.filter((c) => c.level === 'warn').length;
      text(info, checks.length ? (warns ? `${warns} to look at` : 'All set') : '');
      info.className = `info ${warns ? 'pr-w' : 'pr-ok'}`;
      show(empty, !shown.length);
      text(empty, checks.length ? 'Everything as at your last race' : 'Shows on the grid before a race');
      list.replaceChildren(
        ...shown.map((c) => {
          const row = h('div', `pr-row pr-${c.level}`);
          const mark = h('span', 'pr-mark', c.level === 'warn' ? '!' : c.level === 'ok' ? '✓' : 'i');
          const what = h('div', 'pr-what');
          const line = h('div', 'pr-line');
          line.append(h('span', 'pr-label', c.label), h('span', 'pr-value', c.value));
          what.append(line);
          if (s.showNotes !== false && c.note) what.append(h('div', 'pr-note', c.note));
          row.append(mark, what);
          return row;
        }),
      );
    };

    return {
      update(topic, data) {
        if (topic === 'status') editing = !!(data as Status).editMode;
        else if (topic === 'prep') last = data as Prep;
        draw();
      },
    };
  },
};
