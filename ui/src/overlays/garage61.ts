// Garage 61: your laps for the car and track. The live delta to the reference lap leads (with
// the lap it predicts, a bar and the sectors), then the targets as tiles (your best, your
// optimal lap, your teams' best, fuel per lap), your teams' leaderboard and your stats.

import { h, show, style, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { G61Reference, Garage61, Player, TrackMap } from '../lib/types';

/** Reference lap time at a lap distance (0–1), interpolated. */
function refAt(ref: G61Reference, pct: number): number {
  const n = ref.times.length - 1;
  const x = Math.max(0, Math.min(1, pct)) * n;
  const i = Math.min(n - 1, Math.floor(x));
  return ref.times[i] + (ref.times[i + 1] - ref.times[i]) * (x - i);
}

/** What the reference lap is, in a few words. */
function refName(ref: G61Reference): string {
  if (ref.source === 'team') return `Team best · ${ref.driver}`;
  if (ref.source === 'analysis') return `Analysis · ${ref.driver}`;
  return 'My best';
}

export const garage61: OverlayDef = {
  kind: 'garage61',
  game: 'iracing',
  cpu: 'moderate',
  name: 'Garage 61',
  description:
    'Your Garage 61 laps for the car and track: a live delta to your best (or your team’s, or an analysis lap) with the lap it predicts and sector by sector, your best, optimal lap and team best as targets, your teams’ leaderboard, fuel per lap and stats. Connect Garage 61 in Settings → Garage 61.',
  topics: ['garage61', 'player', 'trackmap'],
  rates: { player: 20 },
  size: [320, 300],
  settings: [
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
      help: 'As the standings and relative: Modern has condensed figures, slanted tiles and sector chips and an accent under the title',
    },
    {
      key: 'figuresFont',
      when: (v) => (v.look ?? 'modern') === 'modern',
      label: 'Figures font',
      type: 'select',
      default: 'display',
      options: [
        ['display', 'Barlow Condensed'],
        ['overlay', 'The overlay font (Theme)'],
      ],
      group: 'Layout',
    },
    { key: 'showDelta', label: 'Live delta to the reference lap', type: 'bool', default: true, group: 'Delta', help: 'The reference lap is chosen on the Garage 61 settings page: your best, your teams’ best or an analysis lap' },
    { key: 'showPredicted', when: (v) => v.showDelta !== false, label: 'The lap it predicts', type: 'bool', default: true, group: 'Delta', since: '2.0.1' },
    { key: 'deltaRange', when: (v) => v.showDelta !== false, label: 'Delta bar range', type: 'number', default: 1, min: 0.2, max: 5, step: 0.1, unit: 's', group: 'Delta' },
    { key: 'showSectors', when: (v) => v.showDelta !== false, label: 'Sector deltas', type: 'bool', default: true, group: 'Delta' },
    { key: 'showSessionDelta', label: 'My session best', type: 'bool', default: true, group: 'Targets', help: 'Your best lap this session, against your Garage 61 best' },
    { key: 'showOptimal', label: 'My optimal lap (best sectors of my Garage 61 laps)', type: 'bool', default: true, group: 'Targets' },
    { key: 'showTarget', label: 'Target: the team’s best and the gap to it', type: 'bool', default: true, group: 'Targets' },
    { key: 'showFuel', label: 'Fuel per lap (my clean laps here)', type: 'bool', default: false, group: 'Targets' },
    { key: 'rows', label: 'Team leaderboard rows', type: 'number', default: 5, min: 0, max: 10, group: 'Layout' },
    { key: 'showDates', label: 'Show lap dates', type: 'bool', default: false, group: 'Layout' },
    { key: 'showFilters', label: 'Which laps were searched', type: 'bool', default: false, group: 'Layout', help: 'e.g. “Current season · 25–35 °C · dry”' },
    { key: 'showStats', label: 'My driving stats (last 12 months, and in this car here)', type: 'bool', default: false, group: 'Layout' },
  ],
  commonDefaults: { autoHeight: true },
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('g61');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    root.classList.toggle('figures-overlay', s.figuresFont === 'overlay');
    const header = h('div', 'header');
    const title = h('span', 'title', 'Garage 61');
    const info = h('span', 'info');
    header.append(title, info);
    const status = h('div', 'g61-status dim');

    // The live delta: the value big on the left, what it is against and the lap it predicts on
    // the right, the bar under both, then the sectors.
    const delta = h('div', 'g61-delta');
    const dVal = h('div', 'g61-dval', '–');
    const side = h('div', 'g61-side');
    const refLine = h('div', 'g61-ref');
    const predLine = h('div', 'g61-pred');
    side.append(refLine, predLine);
    const bar = h('div', 'g61-bar');
    const fill = h('div', 'g61-fill');
    bar.append(fill);
    const sectors = h('div', 'g61-sectors');
    delta.append(dVal, side, bar, sectors);

    // The targets: a tile each.
    const tiles = h('div', 'g61-tiles');
    const tile = (label: string) => {
      const t = h('div', 'g61-tile');
      const k = h('div', 'g61-tk', label);
      const v = h('div', 'g61-tv');
      const sub = h('div', 'g61-ts');
      t.append(k, v, sub);
      tiles.append(t);
      return { t, k, v, sub };
    };
    const tBest = tile('My best');
    const tSession = tile('Session');
    const tOpt = tile('Optimal');
    const tTeam = tile('Team best');
    const tFuel = tile('Fuel / lap');

    const board = h('div', 'g61-board');
    const boardHead = h('div', 'g61-board-head', 'Team leaderboard');
    const list = h('div', 'g61-list');
    board.append(boardHead, list);
    const foot = h('div', 'g61-foot');
    root.append(header, status, delta, tiles, board, foot);

    let g: Garage61 | null = null;
    let best: number | null = null;
    let starts: number[] = [0, 1 / 3, 2 / 3];

    // Live delta state for the lap in progress.
    let lap = -1;
    let invalid = true;
    let sector = -1;
    let sectorStartDelta = 0;
    let sectorDeltas: (number | null)[] = [];
    let live: number | null = null;

    const sectorChips = () => {
      while (sectors.children.length < starts.length) sectors.append(h('span', 'g61-sec'));
      while (sectors.children.length > starts.length) sectors.lastElementChild!.remove();
      [...sectors.children].forEach((el, i) => {
        const c = el as HTMLElement;
        const cur = i === sector && live != null && !invalid;
        const v = cur ? live! - sectorStartDelta : sectorDeltas[i];
        text(c, `S${i + 1} ${v == null ? '–' : f.signed(v, 2)}`);
        c.classList.toggle('cur', cur);
        c.classList.toggle('gain', v != null && v < 0);
        c.classList.toggle('loss', v != null && v > 0);
      });
    };

    const renderDelta = () => {
      const ref = g?.status === 'ok' ? g.reference : null;
      show(delta, !!s.showDelta && g?.status === 'ok');
      if (!s.showDelta || g?.status !== 'ok') return;
      if (!ref) {
        text(dVal, '–');
        text(refLine, g.referenceNote || 'No reference lap yet');
        text(predLine, '');
        show(bar, false);
        show(sectors, false);
        return;
      }
      text(refLine, `vs ${refName(ref)} ${f.lapTime(ref.lapTime)}${g.referenceNote ? ' *' : ''}`);
      refLine.title = g.referenceNote;
      text(dVal, live == null ? '–' : f.signed(live, 2));
      toggle(dVal, 'gain', live != null && live < 0);
      toggle(dVal, 'loss', live != null && live > 0);
      show(predLine, s.showPredicted !== false);
      text(predLine, live == null ? '' : `Lap ${f.lapTime(ref.lapTime + live)}`);
      show(bar, true);
      const range = s.deltaRange as number;
      const w = live == null ? 0 : Math.min(range, Math.abs(live)) / range;
      // The right half of the bar scaled from the middle (mirrored for the left): a transform.
      style(fill, 'transform', `scaleX(${live != null && live < 0 ? '-' : ''}${w.toFixed(4)})`);
      toggle(fill, 'gain', live != null && live < 0);
      show(sectors, !!s.showSectors);
      if (s.showSectors) sectorChips();
    };

    const onPlayer = (p: Player) => {
      const ref = g?.status === 'ok' ? g.reference : null;
      const [prevLive, prevInvalid] = [live, invalid];
      if (p.lap !== lap) {
        // A new lap counts only if it starts on track, out of the pits.
        lap = p.lap;
        invalid = p.onPitRoad || !p.onTrack;
      }
      if (p.onPitRoad || !p.onTrack) invalid = true;
      live = ref && !invalid && p.lapTime > 0 ? p.lapTime - refAt(ref, p.lapPct) : null;
      const k = Math.max(0, starts.filter((st) => st <= p.lapPct).length - 1);
      if (k !== sector) {
        if (sector >= 0 && k === (sector + 1) % starts.length) {
          // The sector just finished is final; across the line the lap timer has already
          // restarted, so the last sector ends with the delta just before the line.
          const [end, bad] = k === 0 ? [prevLive, prevInvalid] : [live, invalid];
          sectorDeltas[sector] = end != null && !bad ? end - sectorStartDelta : null;
        }
        sectorStartDelta = k === 0 ? 0 : (live ?? 0);
        sector = k;
      }
      renderDelta();
    };

    /** A tile: shown when on and it has a time; the gap under it (against your best). */
    const fillTile = (x: ReturnType<typeof tile>, on: boolean, value: string, sub = '', cls = '') => {
      show(x.t, on && !!value);
      text(x.v, value);
      text(x.sub, sub);
      x.t.className = `g61-tile ${cls}`;
    };

    const render = () => {
      if (!g) return;
      const ok = g.status === 'ok';
      show(status, !ok);
      show(tiles, ok);
      show(board, ok);
      text(info, ok ? `${g.car}${g.track ? ` · ${g.track}` : ''}` : '');
      text(status, g.status === 'loading' ? 'Loading your Garage 61 laps…' : g.message || g.status);
      renderDelta();
      if (!ok) {
        show(foot, false);
        return;
      }
      const pb = g.personalBest?.lapTime ?? null;
      const gap = (t: number | null | undefined, cls = true) => (t != null && pb != null ? { text: f.signed(t - pb, 3), cls: cls ? (t - pb < 0 ? 'good' : t - pb > 0 ? 'bad' : '') : '' } : { text: '', cls: '' });
      fillTile(tBest, true, pb != null ? f.lapTime(pb) : 'No lap yet', g.personalBest?.date ?? '', 'mine');
      const sg = gap(best);
      fillTile(tSession, !!s.showSessionDelta && best != null, best ? f.lapTime(best) : '', sg.text, sg.cls);
      const og = gap(g.optimal);
      fillTile(tOpt, !!s.showOptimal && g.optimal != null, g.optimal != null ? f.lapTime(g.optimal) : '', og.text, 'opt');
      const tb = g.teamBest && !g.teamBest.isMe ? g.teamBest : null;
      fillTile(tTeam, !!s.showTarget && !!tb, tb ? f.lapTime(tb.lapTime) : '', tb ? `${tb.driver.split(' ').slice(-1)[0]}${pb != null ? ` · ${f.signed(pb - tb.lapTime, 3)}` : ''}` : '', 'team');
      fillTile(tFuel, !!s.showFuel && g.fuelPerLap != null, g.fuelPerLap != null ? `${f.fuel(g.fuelPerLap, ctx.units).toFixed(2)} ${f.fuelUnit(ctx.units)}` : '', g.fuelLaps ? `${g.fuelLaps} laps` : '');

      const rows = g.leaderboard.slice(0, s.rows as number);
      show(board, rows.length > 0);
      const top = rows[0]?.lapTime;
      while (list.children.length < rows.length) {
        const r = h('div', 'g61-row');
        r.append(h('span', 'p'), h('span', 'n'), h('span', 't'), h('span', 'gap'));
        list.append(r);
      }
      [...list.children].forEach((el, i) => {
        const r = el as HTMLElement;
        show(r, i < rows.length);
        if (i >= rows.length) return;
        const l = rows[i];
        const [p, n, t, gp] = [...r.children] as HTMLElement[];
        text(p, String(i + 1));
        text(n, l.driver + (s.showDates && l.date ? `  ${l.date}` : ''));
        text(t, f.lapTime(l.lapTime));
        text(gp, i > 0 && top ? f.signed(l.lapTime - top, 3) : '');
        toggle(r, 'me', l.isMe);
        toggle(r, 'p1', i === 0);
      });

      const parts: string[] = [];
      if (s.showFilters && g.filters) parts.push(g.filters);
      const st = g.stats;
      if (s.showStats && st) parts.push(`12 months: ${st.laps} laps · ${st.hours} h · ${st.events} events — here ${st.hereLaps} laps · ${st.hereHours} h`);
      show(foot, parts.length > 0);
      foot.replaceChildren(...parts.map((x) => h('div', '', x)));
    };

    return {
      update(topic, data) {
        if (topic === 'garage61') {
          const key = (x: Garage61 | null) => (x?.reference ? `${x.reference.driver}|${x.reference.lapTime}` : '');
          const prev = key(g);
          g = data as Garage61;
          // A different reference lap: the sector deltas no longer apply.
          if (key(g) !== prev) sectorDeltas = [];
          render();
        }
        if (topic === 'trackmap') {
          const st = [...((data as TrackMap).sectors ?? [])].filter((x) => x >= 0 && x < 1).sort((a, b) => a - b);
          if (st.length && st[0] > 0) st.unshift(0);
          const next = st.length >= 2 ? st : [0, 1 / 3, 2 / 3];
          if (next.join() !== starts.join()) {
            starts = next;
            sectorDeltas = [];
            sector = -1;
          }
        }
        if (topic === 'player') {
          const p = data as Player;
          onPlayer(p);
          if (p.bestLap !== best) {
            best = p.bestLap;
            render();
          }
        }
      },
    };
  },
};
