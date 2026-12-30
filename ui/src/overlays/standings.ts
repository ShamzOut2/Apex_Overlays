import { h, show, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import { headerSettings, sessionHeader } from '../lib/header';
import type { OverlayDef } from '../lib/overlay';
import { columnOn, columns, enabledColumns, NAME_STYLES } from '../lib/settings';
import { type Col, columnFitter, contrast, Table } from '../lib/table';
import type { Garage61, Session, StandClass, StandRow, Standings } from '../lib/types';
import { classBadge } from '../lib/classBadges';
import { driverColumns } from '../lib/driverColumns';
import { applyLook, classLogo, COLUMN_STYLE_SETTINGS, lookSettings, driverCols, extraCols, markersCell, markerSettings, STRIPE_COLOR_SETTING, setG61Bests, setTeamEvent, stripeColor, tireCell } from './common';

const COLS = driverColumns(['pos', 'overall', 'number', 'flag', 'name', 'team', 'teamLogo', 'class2', 'make', 'class', 'car', 'license', 'irating', 'srDelta', 'incidents', 'gained', 'gap', 'interval', 'lastLap', 'bestLap', 'laps', 'lap', 'stint', 'pits', 'tire', 'points', 'fuelLeft', 'fuelAdded', 'pitTime', 'pitLap', 'fuelTotal', 'seasonPoints', 'g61Best']);

interface Section {
  id: string;
  el: HTMLElement;
  head: HTMLElement;
  name: HTMLElement;
  meta: HTMLElement;
  logo: HTMLImageElement;
  table: Table<StandRow>;
}

export const standings: OverlayDef = {
  kind: 'standings',
  cpu: 'moderate',
  name: 'Standings',
  description: 'Multi-class leaderboard with gaps, intervals, lap times, pit stops and positions gained. Respects league classes.',
  topics: ['standings', 'session'],
  extraTopics: (v) => (columnOn(v, 'g61Best') ? (['garage61'] as const) : []),
  size: [700, 380],
  commonDefaults: { autoHeight: true, autoWidth: true },
  fitsWidth: true,
  settings: [
    { key: 'mode', label: 'Show', type: 'select', default: 'multiclass', options: [['multiclass', 'All classes'], ['myClass', 'My class only'], ['overall', 'Single overall list']], group: 'Layout' },
    { key: 'maxRows', label: 'Rows in my class', type: 'number', default: 10, min: 1, max: 64, group: 'Layout' },
    { key: 'otherClassRows', when: (v) => (v.mode ?? 'multiclass') === 'multiclass', label: 'Rows in other classes', type: 'number', default: 3, min: 0, max: 64, group: 'Layout' },
    { key: 'topRows', label: 'Always show top', type: 'number', default: 3, min: 0, max: 20, group: 'Layout', help: 'The rest of the rows follow the car you are watching' },
    {
      key: 'behindRows',
      label: 'Always show cars behind you',
      type: 'number',
      default: 0,
      min: 0,
      max: 20,
      group: 'Layout',
      help: 'The list keeps its number of rows: once you are near the bottom of it, the cars just below the top ones make way for this many behind you. 0: the rows follow you only when you are past the last one, with you in the middle',
    },
    ...lookSettings('standings'),
    { key: 'columns', label: 'Columns', type: 'columns', ...columns(COLS, ['pos', 'number', 'flag', 'name', 'irating', 'gap', 'interval', 'lastLap', 'bestLap']), group: 'Columns' },
    { key: 'nameStyle', label: 'Name format', type: 'select', default: 'full', options: NAME_STYLES, group: 'Columns' },
    ...markerSettings(true),
    { key: 'gapDecimals', label: 'Gap decimals', type: 'number', default: 1, min: 0, max: 3, group: 'Columns' },
    ...COLUMN_STYLE_SETTINGS,
    ...headerSettings(['time', 'lap', 'cars']),
    { key: 'showClassHeader', label: 'Show class headers', type: 'bool', default: true, group: 'Header' },
    {
      key: 'classHeaderStyle',
      when: (v) => v.showClassHeader !== false && v.mode !== 'overall',
      label: 'Class headers',
      type: 'select',
      default: 'horizontal',
      options: [
        ['horizontal', 'Across, above each class'],
        ['vertical', 'Down the side of each class'],
      ],
      group: 'Header',
      help: 'Down the side: a bar in the class colour beside the class’s rows, its name reading upwards. A hotkey swaps them (Settings → Hotkeys → Standings)',
    },
    {
      key: 'classLogo', when: (v) => v.showClassHeader !== false,
      label: 'Class badge in class headers',
      type: 'select',
      default: 'only',
      options: [
        ['only', 'Badge (class name only when there is no badge)'],
        ['withName', 'Badge and class name'],
        ['off', 'Class name only'],
      ],
      group: 'Header',
      help: 'Built in for iRacing’s classes. Your own images go in the data folder under logos/ (e.g. class-gt3.png)',
    },
    { key: 'showColumnTitles', label: 'Show column titles', type: 'bool', default: true, group: 'Header' },
    { key: 'columnTitlesEveryClass', when: (v) => v.showColumnTitles !== false && (v.mode ?? 'multiclass') === 'multiclass', label: 'Repeat column titles for every class', type: 'bool', default: false, group: 'Header' },
    { key: 'classStripe', label: 'Colour bar by each driver', type: 'bool', default: true, group: 'Colours' },
    { ...STRIPE_COLOR_SETTING, when: (v) => v.classStripe !== false },
    { key: 'dimPitCars', label: 'Dim cars in the pits', type: 'bool', default: true, group: 'Colours' },
    { key: 'dimDisconnected', label: 'Dim disconnected cars', type: 'bool', default: true, group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    const dec = s.gapDecimals as number;
    const overall = s.mode === 'overall';
    applyLook(root, s, ctx.theme);
    root.classList.toggle('no-stripe', s.classStripe === false);
    root.classList.toggle('mode-overall', overall);
    const modern = root.classList.contains('modern');
    const close = s.closeGap as number;
    const battles = s.battleLine !== false;
    root.classList.toggle('battles', battles);
    // Gold, silver and bronze: in the modern look as set, always in the professional one.
    // Gold, silver and bronze (with a glow) for the top three in class, in every look.
    const podium = s.podium !== false;
    /** Within the "close" gap of the car directly ahead (in the list shown). */
    const closeBehind = (r: StandRow, ahead: StandRow | null | undefined) => {
      const pos = overall ? r.position : r.classPosition;
      const int = overall ? r.intervalOverall : r.interval;
      const laps = overall ? r.intervalOverallLaps : r.intervalLaps;
      return !!ahead && (overall ? ahead.position : ahead.classPosition) === pos - 1 && int != null && int < close && laps === 0;
    };
    const header = sessionHeader(s, 'Standings', () => ctx.units);
    const body = h('div', 'sections');
    // Flags and penalties outside the table: the table on a card of its own, the markers
    // just past its left or right edge, on the overlay's clear background.
    const outside = s.markersAt === 'end';
    if (outside) {
      root.classList.add('mk-outside', s.markersSide === 'right' ? 'mk-right' : 'mk-left');
      const card = h('div', 'st-card');
      card.append(header.el, body);
      root.append(card);
    } else root.append(header.el, body);

    const cols: Col<StandRow>[] = [
      { id: 'pos', label: 'Pos', width: '2.4em', align: 'center', render: (c, r) => text(c, String(r.classPosition)) },
      { id: 'overall', label: 'Ovr', width: '2.4em', align: 'center', render: (c, r) => text(c, String(r.position)) },
      ...driverCols<StandRow>(s),
      {
        id: 'gained',
        label: '+/−',
        width: '2.6em',
        align: 'center',
        render: (c, r) => {
          const g = r.positionsGained ?? 0;
          text(c, g > 0 ? `▲${g}` : g < 0 ? `▼${-g}` : '');
          toggle(c, 'good', g > 0);
          toggle(c, 'bad', g < 0);
        },
      },
      // In one overall list there is a single leader (overall P1) and gaps are overall.
      {
        id: 'gap',
        label: 'Gap',
        width: '3.8em',
        align: 'center',
        render: (c, r) =>
          text(c, overall ? (r.position === 1 ? 'Leader' : f.gap(r.gapOverall, r.gapOverallLaps, dec)) : r.classPosition === 1 ? 'Leader' : f.gap(r.gap, r.gapLaps, dec)),
      },
      {
        id: 'interval',
        label: 'Int',
        width: '3.6em',
        align: 'center',
        render: (c, r) => text(c, overall ? (r.position === 1 ? '' : f.gap(r.intervalOverall, r.intervalOverallLaps, dec)) : r.classPosition === 1 ? '' : f.gap(r.interval, r.intervalLaps, dec)),
      },
      { id: 'laps', label: 'Laps', width: '2.6em', align: 'center', render: (c, r) => text(c, String(r.laps)) },
      { id: 'pits', label: 'Stops', width: '2.8em', align: 'center', render: (c, r) => text(c, r.pitStops ? String(r.pitStops) : '') },
      { id: 'tire', label: 'Tyre', width: '2.4em', align: 'center', render: (c, r) => tireCell(c, r.tireWet) },
      ...extraCols<StandRow>(s, () => ctx.units),
      // Flags and penalties at the end of each row, or outside the table (placed past the
      // row's end, see .mk-outside).
      { id: 'markers', label: '', width: outside ? '0px' : 'auto', render: (c, r) => markersCell(c, r) },
    ];
    // Battle brackets: an empty column at the end of the rows holds the bracket and the gap on it,
    // so every look and the fitted width make room for it.
    cols.push({ id: 'battle', label: '', width: '2.3em', render: () => {} });
    const order = [...enabledColumns(s.columns), ...(s.markersAt === 'end' || s.markersAt === 'row' ? ['markers'] : []), ...(s.battleLine !== false ? ['battle'] : [])];
    let sections: Section[] = [];
    const vertical = s.classHeaderStyle === 'vertical' && s.mode !== 'overall' && s.showClassHeader !== false;
    const fit = columnFitter();
    let key = '';

    /** Down the side: what each class's name was last fitted to (its name and the room). */
    const fitKey = new Map<string, string>();
    /** Down the side: the biggest each class's name could be (null: no name shown, or no room
     *  to read it beside the badge). */
    const fitted = new Map<string, number | null>();
    /** Down the side: the size that fills the bar's width (the same for every class). */
    const full = new Map<string, number>();
    /** Down the side: how big the class name could be, from the bar's width and the length left
     *  beside the class's rows (under the badge); the badge kept no longer than the bar. */
    const measure = (sec: Section) => {
      const head = sec.head;
      const room = head.clientHeight;
      const key = `${sec.name.style.display}|${sec.name.textContent}|${room}|${head.clientWidth}|${sec.logo.hidden ? '' : sec.logo.src}`;
      if (fitKey.get(sec.id) === key || !room) return;
      fitKey.set(sec.id, key);
      const name = sec.name;
      name.style.fontSize = '';
      const base = parseFloat(getComputedStyle(name).fontSize) || 12;
      // The bar's own room taken: its padding, and (modern look) the gap to the fading line
      // and the line's least length.
      const hs = getComputedStyle(head);
      const after = getComputedStyle(head, '::after');
      const line = after.display === 'none' ? 0 : (parseFloat(hs.rowGap) || 0) + (parseFloat(after.minHeight) || 0);
      const pad = (parseFloat(hs.paddingTop) || 0) + (parseFloat(hs.paddingBottom) || 0) + line + 2;
      const box = sec.logo.parentElement as HTMLElement;
      let logoH = 0;
      if (!sec.logo.hidden) {
        box.style.fontSize = '';
        const bh = box.offsetHeight;
        if (bh > room - pad) box.style.fontSize = `${Math.max(0.3, (room - pad) / bh)}em`;
        logoH = box.offsetHeight + (parseFloat(getComputedStyle(box.parentElement as HTMLElement).rowGap) || 0);
      }
      if (name.style.display === 'none') {
        fitted.set(sec.id, null);
        return;
      }
      const length = name.scrollHeight || 1;
      const thick = name.scrollWidth || base;
      const wide = (base * head.clientWidth * 0.62) / thick;
      full.set(sec.id, wide);
      const size = Math.min((base * Math.max(0, room - pad - logoH)) / length, wide);
      // Too little room to read it beside the badge: the badge alone (it names the class).
      fitted.set(sec.id, size < 7 && !sec.logo.hidden ? null : size);
    };
    /** Down the side: every class's name the same size (filling the bar's width), only one too
     *  long for its class's rows made smaller to fit. */
    const fitNames = (shown: Section[]) => {
      shown.forEach(measure);
      const widths = shown.map((x) => full.get(x.id)).filter((v): v is number => v != null);
      const standard = widths.length ? Math.min(...widths) : 0;
      for (const x of shown) {
        const fit = fitted.get(x.id);
        const ok = fit != null;
        const want = ok ? `${Math.max(6, Math.min(standard, fit))}px` : '1px';
        if (x.name.style.fontSize !== want) x.name.style.fontSize = want;
        const vis = ok ? '' : 'hidden';
        if (x.name.style.visibility !== vis) x.name.style.visibility = vis;
        // Solid colour down to the end of the badge and name (modern look: it fades below).
        const left = x.name.parentElement as HTMLElement;
        const solid = `${Math.ceil(left.getBoundingClientRect().bottom - x.head.getBoundingClientRect().top + 6)}px`;
        if (x.head.style.getPropertyValue('--solid') !== solid) x.head.style.setProperty('--solid', solid);
      }
    };

    const section = (id: string, first: boolean): Section => {
      const el = h('div', 'section');
      const head = h('div', 'class-head');
      // Down the side of the class's rows (by class only: one overall list has no classes).
      if (vertical) el.classList.add('vhead');
      const name = h('span', 'class-name');
      const meta = h('span', 'info');
      const logo = h('img', 'class-logo');
      logo.hidden = true;
      const left = h('span', 'class-left');
      // Down the side the badge is turned to read upwards, like the name: it sits in a box the
      // size it takes turned (its proportions, from the picture, set as --ar).
      if (vertical) {
        const box = h('span', 'vlogo');
        box.append(logo);
        logo.addEventListener('load', () => {
          if (logo.naturalWidth && logo.naturalHeight) box.style.setProperty('--ar', String(logo.naturalWidth / logo.naturalHeight));
          fitKey.delete(id);
        });
        left.append(box, name);
      } else left.append(logo, name);
      head.append(left, meta);
      show(head, s.showClassHeader as boolean);
      const table = new Table<StandRow>(cols, order, (s.showColumnTitles as boolean) && (first || (s.columnTitlesEveryClass as boolean)));
      el.append(head, table.el);
      return { id, el, head, name, meta, logo, table };
    };

    /**
     * `max` rows: the top ones, then a window that follows the focused car. With "cars behind
     * you" set, that many cars behind it always show (as many as there are), the window ending
     * on the last of them; otherwise the window is centred on it once it is past the last row.
     */
    const pick = (rows: StandRow[], max: number): (StandRow | null)[] => {
      if (rows.length <= max) return rows;
      const top = Math.min(s.topRows as number, max);
      const focus = rows.findIndex((r) => r.isFocus);
      const behind = focus < 0 ? 0 : Math.min(Math.max(0, Math.round(s.behindRows as number) || 0), rows.length - 1 - focus);
      // Everything fits from the top: the focused car and the cars wanted behind it.
      if (focus < 0 || focus + behind < max) return rows.slice(0, max);
      const rest = max - top;
      if (rest <= 0) return rows.slice(0, max);
      let start = behind > 0 ? focus + behind + 1 - rest : focus - Math.floor((rest - 1) / 2);
      start = Math.min(Math.max(top, start), rows.length - rest);
      return [...rows.slice(0, top), ...rows.slice(start, start + rest)];
    };

    let myClass = '';
    let emptySince = 0;
    const report = (m: string) => ctx.log?.(m);
    return {
      update(topic, data) {
        if (topic === 'session') return header.update(data as Session);
        if (topic === 'garage61') {
          setG61Bests(data as Garage61);
          return;
        }
        if (topic !== 'standings') return;
        const d = data as Standings;
        setTeamEvent(d.teamRacing);
        // Your class, remembered for the moments the data has none (a reset, the camera on
        // another car, between sessions), so "My class only" does not empty.
        if (d.focusClass) myClass = d.focusClass;
        const focusClass = d.focusClass || myClass;
        let classes: StandClass[] = d.classes;
        if (s.mode === 'myClass') classes = classes.filter((c) => c.id === focusClass);
        // Nothing to show for a moment (no cars listed between sessions or while the game
        // reloads): keep the table as it is rather than shrink the window to nothing, which
        // looks as if the overlay was switched off. The game closing hides it as before.
        if (!classes.some((c) => c.rows.length) && sections.length) {
          if (!emptySince) {
            emptySince = Date.now();
            report('standings: no cars to show; keeping the last table (' + (d.classes.length ? `none in class ${focusClass || '?'}` : 'none listed') + ')');
          }
          return;
        }
        if (emptySince) {
          report(`standings: cars to show again after ${((Date.now() - emptySince) / 1000).toFixed(1)}s`);
          emptySince = 0;
        }
        if (s.mode === 'overall') {
          const all = classes.flatMap((c) => c.rows).sort((a, b) => a.position - b.position);
          classes = [{ id: 'overall', name: 'Overall', color: 'transparent', count: all.length, sof: 0, bestLap: null, rows: all }];
        }
        const k = classes.map((c) => c.id).join('|');
        if (k !== key) {
          key = k;
          sections = classes.map((c, i) => section(c.id, i === 0));
          body.replaceChildren(...sections.map((x) => x.el));
        }
        classes.forEach((c, i) => {
          const sec = sections[i];
          text(sec.name, c.name);
          const redo = () => (key = '');
          // The single overall list has no class badge: its header just says Overall.
          const wanted = s.classLogo !== 'off' && c.id !== 'overall';
          const url = wanted ? (classLogo(c.name, redo) ?? classBadge(c.name, c.id, c.color, c.rows.map((r) => r.car), s.classBadgeColor as string, redo)) : null;
          if (url && sec.logo.getAttribute('src') !== url) sec.logo.src = url;
          if (sec.logo.hidden !== !url) sec.logo.hidden = !url;
          show(sec.name, !(url && s.classLogo === 'only'));
          sec.logo.alt = c.name;
          sec.head.style.setProperty('--class', c.color);
          if (modern && /^#[0-9a-f]{6}$/i.test(c.color)) sec.head.style.setProperty('--class-fg', contrast(c.color));
          else sec.head.style.removeProperty('--class-fg');
          text(sec.meta, [c.sof ? `SOF ${f.sof(c.sof)}` : '', `${c.count} cars`, c.bestLap ? f.lapTime(c.bestLap) : ''].filter(Boolean).join('  ·  '));
          const mine = c.id === focusClass || s.mode !== 'multiclass';
          const rows = pick(c.rows, mine ? (s.maxRows as number) : (s.otherClassRows as number));
          show(sec.el, rows.length > 0);
          // Modern look: cars within the close gap of the car ahead, joined by a battle line.
          const near = rows.map((r, j) => !!r && closeBehind(r, rows[j - 1]));
          sec.table.render(
            rows,
            (r) => {
              const j = rows.indexOf(r);
              const pos = overall ? r.position : r.classPosition;
              return {
                player: r.isFocus,
                pit: (s.dimPitCars as boolean) && r.onPitRoad,
                out: (s.dimDisconnected as boolean) && !r.inWorld,
                close: near[j],
                'bt-up': battles && near[j],
                'bt-down': battles && !!near[j + 1],
                p1: podium && pos === 1,
                p2: podium && pos === 2,
                p3: podium && pos === 3,
              };
            },
            (row, r) => {
              row.style.setProperty('--class', stripeColor(r, s));
              // The gap to the car ahead on the battle bracket (at the line between the two rows).
              const j = rows.indexOf(r);
              const on = battles && !!near[j];
              let tag = row.querySelector(':scope > .bt-gap') as HTMLElement | null;
              if (!tag && on) {
                tag = h('span', 'bt-gap');
                row.append(tag);
              }
              if (tag) {
                const int = overall ? r.intervalOverall : r.interval;
                text(tag, on && int != null ? int.toFixed(1) : '');
                if (tag.hidden !== !on) tag.hidden = !on;
              }
            },
          );
        });
        if (vertical) fitNames(sections.filter((x) => x.el.style.display !== 'none'));
        if (s.autoWidth) fit(sections.map((x) => x.table));
      },
    };
  },
};
