// Stint planner: your stint (time, laps, average), a countdown to your longest stint, who has
// driven the car and their share (team races), and the stints and stops left.

import { h, show, style, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { Status, StintData, StintPlanLive } from '../lib/types';

/** Shown while placing the overlay. */
const SAMPLE: StintData = {
  available: true, teamRacing: true, stint: 3, stintSecs: 2412, stintLaps: 26, stintAvg: 92.418, onPit: false,
  drivers: [
    { userId: 1, name: 'You', secs: 5210, laps: 56 },
    { userId: 2, name: 'Lena Hartmann', secs: 3960, laps: 43 },
  ],
  currentDriver: 1, lapsLeft: 61.4, timeLeft: 5640, lapsPerTank: 31.2, stops: 2, stopLoss: 58.3,
};

const SAMPLE_PLAN: StintPlanLive = {
  active: true, id: 'sample', name: 'Spa 6 Hours', live: true, here: null,
  plan: {
    built: { ok: true, totalLaps: 120, raceSecs: 21600, maxLaps: 31, stints: [], drivers: [], pitSecs: 0, fuelTotal: 0, warnings: [] },
    stint: 2, stintsTotal: 6, stintsPlanned: 6, boxLap: 79, boxIn: 4, boxFuel: 84.5, boxTyres: true, nextDriver: 'Lena Hartmann', plannedBoxLap: 80, saveForFewer: null, stopping: false,
  },
};

const hm = (secs: number) => {
  const m = Math.floor(secs / 60);
  return m >= 60 ? `${Math.floor(m / 60)}:${String(m % 60).padStart(2, '0')} h` : `${m}:${String(Math.floor(secs % 60)).padStart(2, '0')}`;
};

export const stint: OverlayDef = {
  kind: 'stint',
  designs: true,
  cpu: 'low',
  name: 'Stint planner',
  description:
    'Your stint: time, laps and average, with a countdown to your longest stint. In team races, who has driven the car and their share. And the stints and stops left to the finish. With a race plan (Settings → Stint planner), the plan worked out again as the race goes: when to box, who takes over, the fuel and tyres, and how it compares with the plan.',
  topics: ['stint', 'status', 'stintplan'],
  size: [320, 210],
  commonDefaults: { autoHeight: true },
  settings: [
    { key: 'maxStint', label: 'Longest stint', type: 'number', default: 0, min: 0, max: 240, step: 5, unit: 'min', group: 'Stint', help: 'A countdown to it, amber in the last minutes and red past it (0: no limit)' },
    { key: 'warnMinutes', when: (v) => (v.maxStint as number) > 0, label: 'Warn this long before', type: 'number', default: 5, min: 1, max: 30, unit: 'min', group: 'Stint' },
    { key: 'showDrivers', label: 'Drivers and their share', type: 'select', default: 'team', options: [['team', 'In team races'], ['always', 'Always'], ['never', 'Never']], group: 'Drivers' },
    { key: 'minShare', when: (v) => v.showDrivers !== 'never', label: 'Each driver at least', type: 'number', default: 0, min: 0, max: 100, unit: '%', group: 'Drivers', help: 'Fair share: drivers under it are marked (0: none)' },
    { key: 'showRace', label: 'Stints and stops left', type: 'bool', default: true, group: 'Race', help: 'From the fuel calculator (laps on a full tank) and the pit rejoin (what a stop costs)' },
    { key: 'showPlan', label: 'Your race plan', type: 'bool', default: true, group: 'Race', help: 'With a plan made under Settings → Stint planner: the next stop as the race now stands (lap, driver, fuel, tyres) and how it compares with the plan' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('stint');
    const head = h('div', 'st-head');
    const title = h('span', 'st-title', 'STINT');
    const num = h('span', 'st-num');
    head.append(title, num);
    const main = h('div', 'st-main');
    const time = h('div', 'st-time');
    const side = h('div', 'st-side');
    const laps = h('div', 'st-stat');
    const avg = h('div', 'st-stat');
    side.append(laps, avg);
    main.append(time, side);
    const left = h('div', 'st-left');
    const drivers = h('div', 'st-drivers');
    const race = h('div', 'st-race');
    const empty = h('div', 'dim', 'Not in the car');
    const planBox = h('div', 'st-plan');
    const planHead = h('div', 'st-plan-head');
    const planLine = h('div', 'st-plan-line');
    const planNote = h('div', 'st-plan-note');
    planBox.append(planHead, planLine, planNote);
    root.append(head, main, left, drivers, race, planBox, empty);
    let plan: StintPlanLive | null = null;

    let editing = false;
    let live: StintData | null = null;
    const preview = new URLSearchParams(location.search).has('preview');

    const drawPlan = () => {
      const p = (editing || preview) && !plan?.active ? SAMPLE_PLAN : plan;
      const on = s.showPlan !== false && !!p?.active && !!p.plan.built.ok;
      show(planBox, on);
      if (!on || !p) return;
      const imp = ctx.units === 'imperial';
      const vol = (l: number) => (imp ? `${(l / 3.785).toFixed(1)} gal` : `${Math.round(l)} L`);
      const lp = p.plan;
      text(planHead, `PLAN · ${p.name || 'race plan'}${p.live ? ` · stint ${lp.stint + 1} of ${lp.stintsTotal}` : ` · ${lp.stintsTotal} stints`}`);
      toggle(planBox, 'more', p.live && lp.stintsTotal > lp.stintsPlanned);
      if (!p.live) {
        // Before the race: the plan as made.
        const first = lp.built.stints[0];
        const second = lp.built.stints[1];
        text(planLine, first ? `${first.driverName} starts on ${vol(first.fuel)}${second ? ` · first stop lap ${second.startLap}` : ' · no stops'}` : '');
        text(planNote, lp.built.warnings[0] ?? '');
        toggle(planNote, 'warn', !!lp.built.warnings.length);
        return;
      }
      if (lp.boxLap == null) {
        text(planLine, 'To the flag on this tank');
      } else {
        const who = lp.nextDriver ? ` · ${lp.nextDriver}` : '';
        if (lp.stopping) {
          // In the pit lane: this stop, with the fuel still to go in.
          text(planLine, `This stop${who} · ${lp.boxFuel ? `+${vol(lp.boxFuel)} to go` : 'fuel in'}${lp.boxTyres ? ' · tyres' : ''}`);
        } else {
          const when = lp.boxIn === 0 ? 'Box this lap' : `Box lap ${lp.boxLap} (in ${lp.boxIn})`;
          const diff = lp.plannedBoxLap != null && lp.plannedBoxLap !== lp.boxLap ? ` · plan ${lp.plannedBoxLap}` : '';
          text(planLine, `${when}${diff}${who} · +${vol(lp.boxFuel ?? 0)}${lp.boxTyres ? ' · tyres' : ''}`);
        }
      }
      toggle(planLine, 'now', lp.boxIn != null && lp.boxIn <= 1);
      const note = lp.built.warnings[0] ?? (lp.saveForFewer === 0 ? 'One stop fewer is possible now' : lp.saveForFewer != null ? `One stop fewer: save ${imp ? `${(lp.saveForFewer / 3.785).toFixed(3)} gal` : `${lp.saveForFewer.toFixed(2)} L`} a lap` : '');
      text(planNote, note);
      toggle(planNote, 'warn', !!lp.built.warnings.length);
      toggle(planNote, 'good', !lp.built.warnings.length && lp.saveForFewer != null);
    };

    const draw = () => {
      drawPlan();
      const d = (editing || preview) && !live?.available ? SAMPLE : live;
      const ok = !!d?.available;
      show(empty, !ok);
      for (const el of [head, main]) show(el, ok);
      if (!ok || !d) {
        show(left, false);
        show(drivers, false);
        show(race, false);
        return;
      }
      text(num, d.stint ? `#${d.stint}` : '');
      text(time, d.onPit ? 'PIT' : d.stintSecs != null ? hm(d.stintSecs) : '–');
      text(laps, `${d.stintLaps} lap${d.stintLaps === 1 ? '' : 's'}`);
      text(avg, d.stintAvg ? `avg ${f.lapTime(d.stintAvg)}` : 'avg –');
      // Countdown to the longest stint.
      const max = (s.maxStint as number) * 60;
      show(left, max > 0 && d.stintSecs != null && !d.onPit);
      if (max > 0 && d.stintSecs != null) {
        const rest = max - d.stintSecs;
        text(left, rest >= 0 ? `${hm(rest)} to your longest stint` : `${hm(-rest)} over your longest stint`);
        toggle(left, 'warn', rest >= 0 && rest < (s.warnMinutes as number) * 60);
        toggle(left, 'over', rest < 0);
      }
      // Drivers and their share.
      const showD = s.showDrivers === 'always' || (s.showDrivers !== 'never' && d.teamRacing);
      show(drivers, showD && d.drivers.length > 0);
      if (showD) {
        const total = d.drivers.reduce((x, v) => x + v.secs, 0) || 1;
        const min = s.minShare as number;
        drivers.replaceChildren(
          ...d.drivers.map((dr) => {
            const share = (dr.secs / total) * 100;
            const r = h('div', `st-driver${dr.userId === d.currentDriver ? ' now' : ''}${min > 0 && share < min ? ' short' : ''}`);
            const bar = h('div', 'st-bar');
            style(bar, '--w', `${Math.min(100, share).toFixed(1)}%`);
            r.append(h('span', 'st-dname', dr.name), h('span', 'st-dval', `${hm(dr.secs)} · ${dr.laps} laps · ${share.toFixed(0)}%`), bar);
            return r;
          }),
        );
      }
      // The race left.
      show(race, s.showRace !== false && (d.lapsLeft != null || d.timeLeft != null));
      if (s.showRace !== false) {
        const parts: string[] = [];
        if (d.lapsLeft != null) parts.push(`${d.lapsLeft.toFixed(1)} laps left`);
        else if (d.timeLeft != null) parts.push(`${hm(d.timeLeft)} left`);
        if (d.lapsPerTank) parts.push(`${d.lapsPerTank.toFixed(1)} laps a tank`);
        if (d.stops != null) parts.push(`${d.stops} stop${d.stops === 1 ? '' : 's'}${d.stopLoss && d.stops > 0 ? ` (~${Math.round(d.stops * d.stopLoss)} s in the pits)` : ''}`);
        text(race, parts.join(' · '));
      }
    };
    draw();

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          draw();
          return;
        }
        if (topic === 'stintplan') {
          plan = data as StintPlanLive;
          drawPlan();
          return;
        }
        if (topic !== 'stint') return;
        live = data as StintData;
        draw();
      },
    };
  },
};
