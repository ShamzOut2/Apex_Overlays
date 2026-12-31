import { h, show, style, text, toggle, steady } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { DeltaRefs, G61Reference, Garage61, Player, Status } from '../lib/types';

const REF_OPTIONS: [string, string][] = [
  ['session', 'My best lap this session'],
  ['allTime', 'My all-time best for this car and track'],
  ['iracing', 'My fastest lap on iRacing (this car and track)'],
  ['iracingOptimal', 'My optimal lap on iRacing (best sectors)'],
  ['g61Personal', 'My best lap on Garage 61'],
  ['g61Teams', 'The fastest lap in my Garage 61 teams'],
  ['g61Analysis', 'My Garage 61 analysis lap (picked in Settings → Garage 61)'],
  ['g61Conditions', 'My fastest lap in conditions like now (Garage 61)'],
];

/** The Garage 61 choices: the reference lap they ask the app for, and their names. */
const G61: Record<string, { key: string; label: string; short: string }> = {
  g61Personal: { key: 'personal', label: 'My Garage 61 best', short: 'G61 BEST' },
  g61Teams: { key: 'teams', label: 'Team best', short: 'G61 TEAM' },
  g61Analysis: { key: 'analysis', label: 'Analysis lap', short: 'G61 LAP' },
};

/** Short names for the second line. */
const SHORT: Record<string, string> = { session: 'SESSION', allTime: 'BEST', iracing: 'IR BEST', iracingOptimal: 'IR OPT', g61Conditions: 'G61 NOW', g61Personal: 'G61 BEST', g61Teams: 'G61 TEAM', g61Analysis: 'G61 LAP' };

/** Reference lap time at a lap distance (0–1), interpolated. */
function refAt(ref: G61Reference, pct: number): number {
  const n = ref.times.length - 1;
  const x = Math.max(0, Math.min(1, pct)) * n;
  const i = Math.min(n - 1, Math.floor(x));
  return ref.times[i] + (ref.times[i + 1] - ref.times[i]) * (x - i);
}

interface Pick {
  ref: G61Reference | null;
  label: string;
  /** Why the chosen lap is missing, or that a fallback is used. */
  note: string;
}

export const delta: OverlayDef = {
  kind: 'delta',
  designs: true,
  cpu: 'high',
  name: 'Delta bar',
  description:
    'Live delta to your best lap (this session or all time): the gap, a bar, your predicted lap time and whether you are gaining or losing. Your optimal lap from clean laps, and a flash when you beat your best.',
  topics: ['player', 'delta', 'status'],
  extraTopics: (v) => (String(v.reference).startsWith('g61') || String(v.reference2).startsWith('g61') ? (['garage61'] as const) : []),
  // The delta and its bar: 30 a second is smooth (the bar eases between them), half the work.
  rates: { player: 30 },
  size: [420, 112],
  commonDefaults: { hideWhenNotDriving: true, autoHeight: true },
  settings: [
    {
      key: 'reference',
      label: 'Compare with',
      type: 'select',
      default: 'allTime',
      options: REF_OPTIONS,
      group: 'Reference lap',
      help: 'All-time bests are laps you drove with Apex Overlays running, kept per car and track. iRacing: your fastest lap from iRacing’s own lap files (Documents\\iRacing\\lapfiles), read with no setup and timed every 2 m round the lap. With no lap file, the time from iRacing’s records (needs the iRacing login), its shape taken from your own best lap here, or an even pace. Optimal: iRacing’s best sectors joined into one lap. Conditions like now: your fastest lap on Garage 61 (and your teams’, with the team leaderboard on) from the laps your Garage 61 settings cover, with the track temperature within the range set there, the same dry or wet track and about as much rubber; searched wider (without the rubber, then twice the temperature range) when there is none, and again when the conditions change',
    },
    {
      key: 'reference2',
      label: 'And a second line with',
      type: 'select',
      default: 'auto',
      options: [['auto', 'The other iRacing lap (best ⇄ optimal), with an iRacing lap above'], ['off', 'Nothing'], ...REF_OPTIONS],
      group: 'Reference lap',
      help: 'A second, smaller delta under the main one: e.g. your iRacing best above and your iRacing optimal below',
    },
    { key: 'showRef', label: 'Reference lap (who and what time)', type: 'bool', default: true, group: 'What to show' },
    {
      key: 'showOptimal',
      label: 'Optimal lap (clean laps, best sectors)',
      type: 'select',
      default: 'session',
      options: [['off', 'Off'], ['session', 'This session'], ['allTime', 'All time (this car and track)'], ['both', 'Both']],
      group: 'What to show',
      help: 'Your best time in each sector from clean laps, added up: the lap you could do',
    },
    { key: 'flashBest', label: 'Flash when you beat your best', type: 'select', default: 'pb', options: [['pb', 'Personal best (all time)'], ['any', 'Personal or session best'], ['off', 'Off']], group: 'Best lap flash' },
    { key: 'flashColor', when: (v) => v.flashBest !== 'off', label: 'Flash colour', type: 'color', default: '#b84dff', group: 'Best lap flash' },
    { key: 'flashSeconds', when: (v) => v.flashBest !== 'off', label: 'Flash for', type: 'number', default: 5, min: 1, max: 20, unit: 's', group: 'Best lap flash' },
    { key: 'showPredicted', label: 'Predicted lap time', type: 'bool', default: true, group: 'What to show' },
    { key: 'showTrend', label: 'Gaining / losing arrow', type: 'bool', default: true, group: 'What to show' },
    { key: 'showBar', label: 'Delta bar', type: 'bool', default: true, group: 'What to show' },
    { key: 'decimals', label: 'Delta decimals', type: 'number', default: 2, min: 1, max: 3, group: 'What to show' },
    { key: 'range', when: (v) => v.showBar !== false, label: 'Bar range', type: 'number', default: 1, min: 0.2, max: 5, step: 0.1, unit: 's', group: 'Bar', help: 'A delta this big fills half the bar' },
    { key: 'fasterSide', when: (v) => v.showBar !== false, label: 'Bar grows when faster to the', type: 'select', default: 'right', options: [['right', 'Right (slower to the left)'], ['left', 'Left (slower to the right)']], group: 'Bar' },
    { key: 'barHeight', when: (v) => v.showBar !== false, label: 'Bar height', type: 'number', default: 10, min: 3, max: 40, unit: 'px', group: 'Bar' },
    { key: 'fasterColor', label: 'Faster', type: 'color', default: '#2fd36b', group: 'Colours' },
    { key: 'slowerColor', label: 'Slower', type: 'color', default: '#ff4d4d', group: 'Colours' },
    { key: 'trendSeconds', when: (v) => v.showTrend !== false, label: 'Trend over', type: 'number', default: 1, min: 0.3, max: 5, step: 0.1, unit: 's', group: 'Advanced', help: 'How far back the gaining / losing arrow looks' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    const preview = new URLSearchParams(location.search).has('preview');
    root.classList.add('delta');
    style(root, '--faster', s.fasterColor as string);
    style(root, '--slower', s.slowerColor as string);
    style(root, '--bar-h', `${s.barHeight}px`);
    style(root, '--pb', (s.flashColor as string) || '#b84dff');
    toggle(root, 'faster-right', s.fasterSide === 'right');

    const top = h('div', 'dl-top');
    const trend = h('span', 'dl-trend');
    const value = h('span', 'dl-value');
    const pred = h('span', 'dl-pred');
    top.append(trend, value, pred);
    const bar = h('div', 'dl-bar');
    const fill = h('div', 'dl-fill');
    bar.append(fill);
    const ref = h('div', 'dl-ref');
    const opt = h('div', 'dl-opt');
    // The second line: its name, delta, a thin bar and the lap's time.
    const row2 = h('div', 'dl-row2');
    const name2 = h('span', 'dl-name2');
    const value2 = h('span', 'dl-value2');
    const bar2 = h('div', 'dl-bar2');
    const fill2 = h('div', 'dl-fill2');
    bar2.append(fill2);
    const time2 = h('span', 'dl-time2');
    row2.append(name2, value2, bar2, time2);
    root.append(top, bar, ref, row2, opt);
    show(row2, false);
    show(opt, false);
    show(bar, !!s.showBar);
    show(pred, !!s.showPredicted);
    show(trend, !!s.showTrend);
    show(ref, !!s.showRef);

    let mine: DeltaRefs | null = null;
    let g61: Garage61 | null = null;
    /** The best-lap flash: the last improvement seen, and until when it shows. */
    let seenImproved: number | null = null;
    let flashUntil = 0;
    let flashText = '';
    let flashTimer = 0;
    const onRefs = (d: DeltaRefs) => {
      const imp = d.improved;
      // The first message only tells where the count stands.
      if (imp && seenImproved != null && imp.n > seenImproved && (s.flashBest === 'any' || (s.flashBest !== 'off' && imp.kind === 'allTime'))) {
        flashUntil = performance.now() + (s.flashSeconds as number) * 1000;
        flashText = `${imp.kind === 'allTime' ? 'PERSONAL BEST' : 'SESSION BEST'} ${f.lapTime(imp.lapTime)}`;
        toggle(root, 'pb', true);
        clearTimeout(flashTimer);
        flashTimer = window.setTimeout(() => {
          toggle(root, 'pb', false);
          flashText = '';
        }, (s.flashSeconds as number) * 1000);
      }
      seenImproved = imp?.n ?? seenImproved ?? 0;
      mine = d;
      const parts: string[] = [];
      const o = s.showOptimal;
      if ((o === 'session' || o === 'both') && d.optimalSession) parts.push(`${o === 'both' ? 'Optimal (session)' : 'Optimal'} ${f.lapTime(d.optimalSession)}`);
      if ((o === 'allTime' || o === 'both') && d.optimalAllTime) parts.push(`${o === 'both' ? 'Optimal (ever)' : 'Optimal'} ${f.lapTime(d.optimalAllTime)}`);
      text(opt, parts.join(' · '));
      show(opt, parts.length > 0);
    };
    let editing = false;
    let lap = -1;
    let invalid = true;
    const history: [number, number][] = [];

    /** Why there is no Garage 61 lap: what the app's Garage 61 link is doing. */
    const g61Why = () => {
      if (!g61) return 'waiting for Garage 61';
      if (g61.status === 'loading') return 'loading your laps from Garage 61…';
      if (g61.status === 'waiting') return 'Garage 61: waiting for a car and track';
      if (g61.status === 'unmapped') return 'this car or track is not on Garage 61';
      return g61.message || `Garage 61: ${g61.status}`;
    };
    const pick = (which = s.reference as string): Pick => {
      const g = G61[which];
      if (g) {
        const ref = g61?.status === 'ok' ? (g61.references?.[g.key] ?? null) : null;
        const note = ref ? '' : g61?.status === 'ok' ? (g61.referenceNotes?.[g.key] ?? 'searching Garage 61…') : g61Why();
        const who = ref && ref.driver && ref.driver !== g61?.user ? ` · ${ref.driver}` : '';
        return { ref, label: `${g.label}${which === 'g61Personal' ? '' : who}`, note };
      }
      if (which === 'g61Conditions') {
        const ref = g61?.status === 'ok' ? (g61.references?.conditions ?? null) : null;
        const note = ref ? '' : g61?.status === 'ok' ? (g61.referenceNotes?.conditions ?? 'searching Garage 61…') : g61Why();
        const who = ref && ref.driver && g61?.personalBest?.driver !== ref.driver && ref.driver !== g61?.user ? ` ${ref.driver}` : '';
        // The conditions it was found in, short: "25–35 °C · dry" (the rubber left out).
        const cond = (g61?.conditions ?? '').split(' · ').slice(0, 2).join(' ');
        return { ref, label: `G61 like now${who}${cond ? ` (${cond})` : ''}`, note };
      }
      if (which === 'iracingOptimal') {
        const ref = mine?.iracingOptimal ?? null;
        return { ref, label: 'My iRacing optimal', note: ref ? '' : 'no iRacing optimal lap file for this car and track' };
      }
      if (which === 'iracing') {
        const ref = mine?.iracing ?? null;
        const even = ref?.source === 'iracingEven';
        return { ref, label: even ? 'My iRacing best (even pace)' : ref?.source === 'iracingFile' ? 'My iRacing best (lap file)' : 'My iRacing best', note: ref ? '' : 'no iRacing best for this car and track (or the iRacing login is not set up)' };
      }
      if (which === 'session') {
        const ref = mine?.session ?? null;
        return { ref, label: 'My best this session', note: ref ? '' : 'no clean lap yet this session' };
      }
      // All-time: the faster of the saved best and this session's.
      const best = [mine?.allTime, mine?.session].filter((r): r is G61Reference => !!r).sort((x, y) => x.lapTime - y.lapTime)[0] ?? null;
      return { ref: best, label: 'My all-time best', note: best ? '' : 'no clean lap recorded for this car and track yet' };
    };

    const fmt = (v: number) => {
      const d = s.decimals as number;
      return `${v > 0 ? '+' : v < 0 ? '−' : '±'}${Math.abs(v).toFixed(d)}`;
    };

    /** The second line's reference: chosen, or with an iRacing lap above, the other one. */
    const second = (): string | null => {
      const r = s.reference2 as string;
      if (r === 'off') return null;
      if (r === 'auto' || r == null) return s.reference === 'iracing' ? 'iracingOptimal' : s.reference === 'iracingOptimal' ? 'iracing' : null;
      return r === s.reference ? null : r;
    };
    const drawSecond = (live: number | null, which: string | null, p: Pick | null) => {
      const on = !!which && !!p?.ref;
      show(row2, on);
      if (!on || !p?.ref || !which) return;
      text(name2, SHORT[which] ?? '');
      text(value2, live == null ? '–' : fmt(live));
      toggle(row2, 'gain', live != null && live < 0);
      toggle(row2, 'loss', live != null && live > 0);
      const range = s.range as number;
      const w = live == null ? 0 : Math.min(range, Math.abs(live)) / range;
      const toLeft = live != null && (live < 0) !== (s.fasterSide === 'right');
      style(fill2, 'transform', `scaleX(${toLeft ? '-' : ''}${w.toFixed(4)})`);
      text(time2, f.lapTime(p.ref.lapTime));
    };

    const draw = (live: number | null, p: Pick) => {
      text(value, live == null ? '–' : fmt(live));
      toggle(root, 'gain', live != null && live < 0);
      toggle(root, 'loss', live != null && live > 0);
      const range = s.range as number;
      const w = live == null ? 0 : (Math.min(range, Math.abs(live)) / range) * 50;
      // Faster grows to one side (right by default), slower to the other.
      const toLeft = live != null && (live < 0) !== (s.fasterSide === 'right');
      // The fill is the right half of the bar, scaled from the middle (mirrored for the left):
      // a transform, which the compositor animates without laying the page out again.
      style(fill, 'transform', `scaleX(${toLeft ? '-' : ''}${(w / 50).toFixed(4)})`);
      text(pred, live != null && p.ref ? f.lapTime(p.ref.lapTime + live) : '');
      // Trend: how the delta moved over the last second or so.
      const now = performance.now() / 1000;
      if (live != null) history.push([now, live]);
      while (history.length && now - history[0][0] > (s.trendSeconds as number)) history.shift();
      const change = live != null && history.length > 1 ? live - history[0][1] : 0;
      text(trend, Math.abs(change) < 0.01 ? '' : change < 0 ? '▼' : '▲');
      // The arrow and the predicted lap come and go: the line keeps its height (no 1 px jiggle
      // of the bar under it).
      steady(top, 'h');
      toggle(trend, 'gain', change < 0);
      toggle(trend, 'loss', change > 0);
      const flashing = flashText && performance.now() < flashUntil;
      text(ref, flashing ? flashText : p.ref ? `vs ${p.label.replace(/ · $/, '')} ${f.lapTime(p.ref.lapTime)}${p.note ? ' *' : ''}` : `No reference lap: ${p.note}`);
      ref.title = p.note;
    };

    const onPlayer = (pl: Player) => {
      const p = pick();
      if (pl.lap !== lap) {
        // A lap only counts from the line, on track and out of the pits.
        lap = pl.lap;
        invalid = pl.onPitRoad || !pl.onTrack;
        history.length = 0;
      }
      if (pl.onPitRoad || !pl.onTrack) invalid = true;
      // Time into the lap from the moment you crossed the line, counted as the reference laps
      // were recorded, so the delta at the line is the gap between the lap times. (iRacing's
      // own lap timer runs a little apart from where the car is, and shows the previous lap's
      // time for a moment after the line.)
      const clock = pl.lapClock === undefined ? (pl.lapTime > 0 ? pl.lapTime : null) : pl.lapClock;
      const live = p.ref && !invalid && clock != null ? clock - refAt(p.ref, pl.lapPct) : null;
      if (live != null && p.ref && pl.lapPct < 0.1 && live > p.ref.lapTime * 0.5) return;
      draw(live, p);
      const which = second();
      const p2 = which ? pick(which) : null;
      drawSecond(p2?.ref && !invalid && clock != null ? clock - refAt(p2.ref, pl.lapPct) : null, which, p2);
    };

    const sample = () => {
      if (!(editing || preview) || ctx.latest.player?.onTrack) return;
      draw(-0.234, { ref: { driver: '', lapTime: 92.481, source: 'allTime', times: [] }, label: 'My all-time best', note: '' });
      const which = second() ?? (s.reference2 === 'off' ? null : 'iracingOptimal');
      drawSecond(-0.512, which, { ref: { driver: '', lapTime: 92.203, source: 'iracingOptimal', times: [] }, label: '', note: '' });
      if (s.showOptimal !== 'off' && !mine?.optimalSession && !mine?.optimalAllTime) {
        text(opt, 'Optimal 1:31.906');
        show(opt, true);
      }
      text(trend, '▼');
      toggle(trend, 'gain', true);
    };

    return {
      update(topic, data) {
        if (topic === 'delta') onRefs(data as DeltaRefs);
        if (topic === 'garage61') g61 = data as Garage61;
        if (topic === 'status') editing = !!(data as Status).editMode;
        if (topic === 'player') onPlayer(data as Player);
        sample();
      },
    };
  },
};
