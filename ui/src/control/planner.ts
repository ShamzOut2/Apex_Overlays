// Stint planner: a race planned before it starts (drivers, stint lengths, fuel, tyres and
// stops), laid out by the app (crates/core/src/engine/stintplan.rs, the same code the live
// planner uses to work the plan out again as the race goes). The Stint planner overlay, the
// race engineer and the "Next stop as planned" pit button follow the plan in use.

import { h, text } from '../lib/dom';
import * as f from '../lib/format';
import type { BuiltPlan, PlanFigures, RacePlan } from '../lib/types';
import { button, card, type Page } from './pages';
import { save, state, uid } from './state';

let selected = '';

/** "1:58.4" or "118.4": seconds. */
function parseTime(v: string): number | null {
  const m = /^(?:(\d+):)?(\d+(?:\.\d+)?)$/.exec(v.trim());
  return m ? (m[1] ? parseInt(m[1], 10) * 60 : 0) + parseFloat(m[2]) : null;
}

const GAL = 3.785411784;

function newPlan(here: PlanFigures | null | undefined): RacePlan {
  const p: RacePlan = {
    id: uid('plan'),
    name: 'New race plan',
    car: '',
    trackId: 0,
    track: '',
    length: 'time',
    minutes: 60,
    laps: 0,
    start: '',
    leaderLapTime: 0,
    lapAfterTime: true,
    lapTime: 0,
    fuelPerLap: 0,
    tank: 0,
    reserveLaps: 0.5,
    laneLoss: 25,
    fuelRate: 2.5,
    tyreSecs: 20,
    tyresParallel: true,
    stopBase: 2,
    driverChangeSecs: 0,
    tyreEvery: 1,
    maxStintMinutes: 0,
    stintsInARow: 1,
    stintCount: 0,
    drivers: [{ name: '', minMinutes: 0, maxMinutes: 0 }],
    edits: [],
  };
  if (here) fillFrom(p, here, true);
  return p;
}

/** The session's figures into a plan (the car and track too when `all`). */
function fillFrom(p: RacePlan, here: PlanFigures, all: boolean) {
  if (all) {
    p.car = here.car;
    p.trackId = here.trackId;
    p.track = here.track;
    p.name = `${here.track}${here.car ? ` · ${here.car}` : ''}`;
    if (here.drivers.length && !p.drivers.some((d) => d.name.trim())) p.drivers = here.drivers.map((name) => ({ name, minMinutes: 0, maxMinutes: 0 }));
  }
  if (here.raceMinutes) {
    p.length = 'time';
    p.minutes = here.raceMinutes;
  } else if (here.raceLaps) {
    p.length = 'laps';
    p.laps = here.raceLaps;
  }
  if (here.lapTime) p.lapTime = here.lapTime;
  p.lapAfterTime = here.lapAfterTime;
  p.leaderLapTime = here.leaderLapTime ?? 0;
  if (here.fuelPerLap) p.fuelPerLap = here.fuelPerLap;
  if (here.tank) p.tank = here.tank;
  p.laneLoss = here.laneLoss;
  if (here.fuelRate) p.fuelRate = here.fuelRate;
  if (here.tyreSecs) p.tyreSecs = here.tyreSecs;
  if (here.tyresParallel != null) p.tyresParallel = here.tyresParallel;
  if (here.stopBase != null) p.stopBase = here.stopBase;
}

/** "1:05:00" from seconds. */
const clock = (secs: number) => {
  const s = Math.max(0, Math.round(secs));
  return `${Math.floor(s / 3600)}:${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
};

/** The local time `secs` after a "HH:MM" start. */
const local = (start: string, secs: number) => {
  const m = /^(\d{1,2}):(\d{2})$/.exec(start.trim());
  if (!m) return '';
  const t = (parseInt(m[1], 10) * 60 + parseInt(m[2], 10)) * 60 + secs;
  const day = Math.floor(t / 86400);
  const s = ((t % 86400) + 86400) % 86400;
  return `${String(Math.floor(s / 3600)).padStart(2, '0')}:${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}${day > 0 ? ` +${day}d` : ''}`;
};

export const plannerPage: Page = {
  id: 'planner',
  title: 'Stint planner',
  render(el) {
    const cfg = state.config!;
    cfg.stintPlans ??= [];
    const plans = cfg.stintPlans;
    const here = state.stintplan?.here ?? null;
    const imperial = cfg.units === 'imperial' || (cfg.units === 'auto' && state.session?.units === 'imperial');
    const vol = (l: number, d = 1) => (imperial ? `${(l / GAL).toFixed(d)} gal` : `${l.toFixed(d)} L`);
    const rerender = () => this.render(el);
    if (!plans.some((p) => p.id === selected)) selected = plans[0]?.id ?? '';
    const plan = plans.find((p) => p.id === selected);

    // The plans, and which one the race uses.
    const top = card('Race plans');
    top.append(
      h(
        'p',
        'dim',
        'Plan a race before it starts: the drivers, how long each stint is, the fuel and tyres at each stop. In the race the Stint planner overlay works the plan out again from your real laps and fuel, the race engineer calls the stops from it, and the “Next stop as planned” pit button sets them up.',
      ),
    );
    const list = h('div', 'plan-list');
    for (const p of plans) {
      const live = state.stintplan?.active && state.stintplan.id === p.id;
      const b = button(`${p.name || 'Untitled'}${live ? (state.stintplan?.live ? ' · live' : ' · in use') : ''}`, () => {
        selected = p.id;
        rerender();
      }, `plan-chip${p.id === selected ? ' on' : ''}${live ? ' live' : ''}`);
      list.append(b);
    }
    list.append(
      button('+ New plan', () => {
        const p = newPlan(here);
        plans.push(p);
        selected = p.id;
        save(true);
        rerender();
      }, 'plan-chip add'),
    );
    top.append(list);
    if (plans.length) {
      const use = h('label', 'plan-use');
      const sel = h('select') as HTMLSelectElement;
      sel.append(new Option('The plan for the car and track I am in', ''), ...plans.map((p) => new Option(p.name || 'Untitled', p.id)));
      sel.value = cfg.activeStintPlan ?? '';
      sel.onchange = () => {
        cfg.activeStintPlan = sel.value;
        save(true);
      };
      use.append(h('span', '', 'Use in the race'), sel);
      top.append(use);
    }
    if (!plan) {
      top.append(h('p', 'dim small', here ? 'New plan starts from this session’s car, track and figures.' : 'Get into a car in the game first to start a plan from its figures (or fill them in by hand).'));
      el.replaceChildren(top);
      return;
    }

    const changed = (redraw = false) => {
      save();
      if (redraw) rerender();
      else void layout();
    };

    // A field: label, input, how it reads and writes the plan.
    const field = (label: string, value: string, onSet: (v: string) => boolean, opts: { placeholder?: string; help?: string; wide?: boolean } = {}) => {
      const wrap = h('label', `plan-field${opts.wide ? ' wide' : ''}`);
      const i = h('input') as HTMLInputElement;
      i.value = value;
      if (opts.placeholder) i.placeholder = opts.placeholder;
      if (opts.help) wrap.title = opts.help;
      i.onchange = () => {
        const ok = onSet(i.value);
        i.classList.toggle('bad', !ok);
        if (ok) changed();
      };
      wrap.append(h('span', '', label), i);
      return wrap;
    };
    const num = (label: string, get: () => number, set: (v: number) => void, opts: { unit?: string; min?: number; max?: number; digits?: number; help?: string; scale?: number } = {}) => {
      const scale = opts.scale ?? 1;
      const v = get() / scale;
      return field(`${label}${opts.unit ? ` (${opts.unit})` : ''}`, v ? String(Math.round(v * 10 ** (opts.digits ?? 2)) / 10 ** (opts.digits ?? 2)) : '0', (s) => {
        const n = parseFloat(s.replace(',', '.'));
        if (!Number.isFinite(n) || n < (opts.min ?? 0) || (opts.max != null && n > opts.max)) return false;
        set(n * scale);
        return true;
      }, { help: opts.help });
    };
    const check = (label: string, get: () => boolean, set: (v: boolean) => void, help = '') => {
      const wrap = h('label', 'plan-check');
      const i = h('input') as HTMLInputElement;
      i.type = 'checkbox';
      i.checked = get();
      i.onchange = () => {
        set(i.checked);
        changed();
      };
      if (help) wrap.title = help;
      wrap.append(i, h('span', '', label));
      return wrap;
    };
    const select = (label: string, options: [string, string][], get: () => string, set: (v: string) => void, redraw = false) => {
      const wrap = h('label', 'plan-field');
      const s = h('select') as HTMLSelectElement;
      s.append(...options.map(([v, t]) => new Option(t, v)));
      s.value = get();
      s.onchange = () => {
        set(s.value);
        changed(redraw);
      };
      wrap.append(h('span', '', label), s);
      return wrap;
    };

    // The race.
    const race = card('The race');
    const rf = h('div', 'plan-form');
    rf.append(
      field('Plan name', plan.name, (v) => ((plan.name = v.trim()), true), { wide: true }),
      field('Track', plan.track, (v) => {
        plan.track = v.trim();
        // The game's track id goes with the name: this session's when it is this track.
        plan.trackId = !plan.track ? 0 : here && here.track === plan.track ? here.trackId : plan.track === v.trim() && plan.trackId ? plan.trackId : 0;
        return true;
      }, { placeholder: 'any track', help: 'In this car at this track, the plan is used by itself' }),
      field('Car', plan.car, (v) => ((plan.car = v.trim()), true), { placeholder: 'any car' }),
      select(
        'Race length',
        [
          ['time', 'Minutes'],
          ['laps', 'Laps'],
        ],
        () => plan.length,
        (v) => (plan.length = v as 'time' | 'laps'),
        true,
      ),
      plan.length === 'laps' ? num('Laps', () => plan.laps, (v) => (plan.laps = Math.round(v)), { digits: 0, min: 1 }) : num('Minutes', () => plan.minutes, (v) => (plan.minutes = v), { digits: 0, min: 1 }),
      ...(plan.length === 'time'
        ? [
            field('Leader’s lap time', plan.leaderLapTime ? f.lapTime(plan.leaderLapTime) : '', (v) => {
              if (!v.trim()) {
                plan.leaderLapTime = 0;
                return true;
              }
              const t = parseTime(v);
              if (t == null || t <= 0) return false;
              plan.leaderLapTime = t;
              return true;
            }, { placeholder: 'yours', help: 'The overall leader’s race lap: in multiclass a faster class leads and finishes more laps, so the race ends sooner for you. Empty: your lap time' }),
            check('White flag lap after the clock (iRacing)', () => plan.lapAfterTime, (v) => (plan.lapAfterTime = v), 'As the app’s chequered flag: when the clock runs out, the leader’s next crossing brings the white flag and the race runs one more lap (iRacing). Off: that crossing ends the race (Le Mans Ultimate). You finish at your first crossing after the leader’s flag'),
          ]
        : []),
      field('Starts at (local time)', plan.start, (v) => ((plan.start = v.trim()), !v.trim() || /^\d{1,2}:\d{2}$/.test(v.trim())), { placeholder: 'e.g. 19:30', help: 'Each stint’s clock time in the table' }),
    );
    const fromHere = h('div', 'plan-from');
    if (here) {
      fromHere.append(
        button('Use this session’s figures', () => {
          fillFrom(plan, here, !plan.track && !plan.car);
          changed(true);
        }),
        h(
          'span',
          'dim small',
          `${here.track || 'This track'}${here.car ? ` · ${here.car}` : ''}: ${[here.lapTime ? `lap ${f.lapTime(here.lapTime)}` : '', here.leaderLapTime ? `leader ${f.lapTime(here.leaderLapTime)}` : '', here.fuelPerLap ? `${vol(here.fuelPerLap, 2)} a lap` : '', here.tank ? `tank ${vol(here.tank, 0)}` : '', `pit lane ${here.laneLoss.toFixed(1)} s${here.laneMeasured ? ' (measured)' : ''}`, here.stopsMeasured ? `stops measured from ${here.stopsMeasured}` : ''].filter(Boolean).join(' · ')}`,
        ),
      );
      if (plan.trackId === 0 && here.trackId && plan.track === here.track) {
        plan.trackId = here.trackId;
        save();
      }
    } else fromHere.append(h('span', 'dim small', 'In the game, “Use this session’s figures” fills in your lap time, fuel use, the tank, the pit lane and this car’s stop times.'));
    race.append(rf, fromHere);

    // The car and its stops.
    const car = card('Pace, fuel and stops');
    const cf = h('div', 'plan-form');
    const scale = imperial ? GAL : 1;
    const volUnit = imperial ? 'gal' : 'L';
    cf.append(
      field('Lap time', plan.lapTime ? f.lapTime(plan.lapTime) : '', (v) => {
        const t = parseTime(v);
        if (t == null || t <= 0) return false;
        plan.lapTime = t;
        return true;
      }, { placeholder: 'e.g. 2:17.5', help: 'A typical race lap, not your best' }),
      num('Fuel a lap', () => plan.fuelPerLap, (v) => (plan.fuelPerLap = v), { unit: volUnit, digits: 3, scale }),
      num('Tank', () => plan.tank, (v) => (plan.tank = v), { unit: volUnit, digits: 1, scale }),
      num('Fuel kept spare', () => plan.reserveLaps, (v) => (plan.reserveLaps = v), { unit: 'laps', digits: 2, max: 5, help: 'In the tank at the end of each stint and at the flag' }),
      num('Pit lane loss', () => plan.laneLoss, (v) => (plan.laneLoss = v), { unit: 's', digits: 1, help: 'Time lost driving through the pit lane, the stop itself left out' }),
      num('Fuelling', () => plan.fuelRate, (v) => (plan.fuelRate = v), { unit: imperial ? 'gal/s' : 'L/s', digits: 2, scale, min: 0.01 }),
      num('Four tyres', () => plan.tyreSecs, (v) => (plan.tyreSecs = v), { unit: 's', digits: 1 }),
      num('The stop itself', () => plan.stopBase, (v) => (plan.stopBase = v), { unit: 's', digits: 1, help: 'Stopping, the jacks and the release, beyond fuel and tyres' }),
      num('Driver change', () => plan.driverChangeSecs, (v) => (plan.driverChangeSecs = v), { unit: 's', digits: 1, help: 'Extra time when the driver changes' }),
      select(
        'New tyres',
        [
          ['1', 'Every stop'],
          ['2', 'Every 2nd stop'],
          ['3', 'Every 3rd stop'],
          ['4', 'Every 4th stop'],
          ['0', 'Never'],
        ],
        () => String(plan.tyreEvery),
        (v) => (plan.tyreEvery = parseInt(v, 10)),
      ),
      num('Longest stint', () => plan.maxStintMinutes, (v) => (plan.maxStintMinutes = v), { unit: 'min', digits: 0, help: '0: as long as the tank lasts' }),
      num('Stints wanted', () => plan.stintCount, (v) => (plan.stintCount = Math.round(v)), { digits: 0, help: '0: as few as the tank allows' }),
      check('Tyres while fuelling', () => plan.tyresParallel, (v) => (plan.tyresParallel = v), 'The crew changes the tyres while the fuel goes in (else one after the other)'),
    );
    car.append(cf);

    // The drivers.
    const drv = card('Drivers');
    const driverRow = h('div', 'plan-row');
    driverRow.append(
      button('+ Driver', () => {
        plan.drivers.push({ name: '', minMinutes: 0, maxMinutes: 0 });
        changed(true);
      }),
      num('Stints in a row each', () => plan.stintsInARow, (v) => (plan.stintsInARow = Math.max(1, Math.round(v))), { digits: 0, min: 1, max: 10 }),
    );
    const dl = h('div', 'plan-drivers');
    plan.drivers.forEach((d, i) => {
      const row = h('div', 'plan-driver');
      row.append(
        field(`Driver ${i + 1}`, d.name, (v) => ((d.name = v.trim()), true), { placeholder: 'name as in the game' }),
        num('At least', () => d.minMinutes, (v) => (d.minMinutes = v), { unit: 'min', digits: 0 }),
        num('At most', () => d.maxMinutes, (v) => (d.maxMinutes = v), { unit: 'min', digits: 0 }),
        button('✕', () => {
          plan.drivers.splice(i, 1);
          // Stints set to a driver after this one move with it; this one's go back to automatic.
          for (const e of plan.edits) {
            if (e.driver == null) continue;
            if (e.driver === i) e.driver = null;
            else if (e.driver > i) e.driver -= 1;
          }
          changed(true);
        }, 'mini subtle'),
      );
      dl.append(row);
    });
    drv.append(
      h('p', 'dim small', 'Names as the game shows them, so the live planner knows who is driving (first names do). Minutes: the race’s rules for each driver (0: none).'),
      dl,
      driverRow,
    );

    // The stints, laid out by the app.
    const out = card('Stints');
    const summary = h('div', 'plan-summary');
    const warn = h('div', 'plan-warn');
    const table = h('div', 'plan-table');
    const totals = h('div', 'plan-totals');
    const tools = h('div', 'plan-row');
    tools.append(
      button('Reset changes to stints', () => {
        plan.edits = [];
        changed();
      }, 'subtle'),
      button('Duplicate plan', () => {
        const copy: RacePlan = JSON.parse(JSON.stringify(plan));
        copy.id = uid('plan');
        copy.name = `${plan.name} (copy)`;
        plans.push(copy);
        selected = copy.id;
        save(true);
        rerender();
      }, 'subtle'),
      button('Delete plan', () => {
        if (!confirm(`Delete the plan “${plan.name}”?`)) return;
        cfg.stintPlans = plans.filter((p) => p !== plan);
        if (cfg.activeStintPlan === plan.id) cfg.activeStintPlan = '';
        save(true);
        rerender();
      }, 'subtle danger'),
    );
    out.append(h('p', 'dim small', 'Laid out as evenly as the tank allows. Change a stint’s driver, laps or tyres and the rest fit around it; a stint whose laps you set is marked 🔒 (clear the number to free it).'), summary, warn, table, totals, tools);

    const edit = (i: number) => {
      while (plan.edits.length <= i) plan.edits.push({});
      return plan.edits[i];
    };

    const draw = (b: BuiltPlan) => {
      text(summary, b.ok ? `${b.totalLaps} laps · ${b.stints.length} stint${b.stints.length === 1 ? '' : 's'} · ${b.stints.length - 1} stop${b.stints.length === 2 ? '' : 's'} (${Math.round(b.pitSecs)} s in the pits) · ${vol(b.fuelTotal, 0)} in all · a tank lasts ${b.maxLaps} laps · race ${clock(b.raceSecs)}` : '');
      warn.replaceChildren(...b.warnings.map((w) => h('div', '', `⚠ ${w}`)));
      if (!b.ok) {
        table.replaceChildren();
        totals.replaceChildren();
        return;
      }
      const head = h('div', 'plan-tr plan-th');
      head.append(...['#', 'Driver', 'Laps', 'Race laps', 'Race time', plan.start ? 'Clock' : '', 'Fuel', 'Tyres', 'Stop'].map((t) => h('span', '', t)));
      const rows = b.stints.map((s) => {
        const r = h('div', `plan-tr${s.driverChange ? ' change' : ''}`);
        const who = h('select') as HTMLSelectElement;
        who.append(...plan.drivers.map((d, k) => new Option(d.name || `Driver ${k + 1}`, String(k))));
        if (!plan.drivers.length) who.append(new Option('Driver 1', '0'));
        who.value = String(s.driver);
        who.onchange = () => {
          edit(s.index).driver = parseInt(who.value, 10);
          changed();
        };
        const laps = h('input', 'plan-laps') as HTMLInputElement;
        laps.value = String(s.laps);
        laps.title = s.locked ? 'Set by hand: clear it to share the laps again' : 'Shared out by the app: type a number to fix it';
        laps.onchange = () => {
          const v = laps.value.trim();
          const n = parseInt(v, 10);
          if (v && !(n > 0)) return laps.classList.add('bad');
          edit(s.index).laps = v ? n : null;
          changed();
        };
        const tyres = h('input') as HTMLInputElement;
        tyres.type = 'checkbox';
        tyres.checked = s.tyres;
        tyres.disabled = s.index === 0;
        tyres.onchange = () => {
          edit(s.index).tyres = tyres.checked;
          changed();
        };
        const lapCell = h('span', 'plan-lapcell');
        lapCell.append(laps, h('span', 'dim', s.locked ? ' 🔒' : ''));
        r.append(
          h('span', 'plan-n', String(s.index + 1)),
          who,
          lapCell,
          h('span', 'dim', `${s.startLap + 1}–${s.endLap}`),
          h('span', '', `${clock(s.startSecs)} – ${clock(s.endSecs)}`),
          h('span', 'dim', plan.start ? `${local(plan.start, s.startSecs)}` : ''),
          h('span', '', s.index === 0 ? `start ${vol(s.fuel)}` : `+${vol(s.fuel)}`),
          tyres,
          h('span', 'dim', s.index === 0 ? '' : `${s.stopSecs.toFixed(1)} s${s.driverChange ? ' · swap' : ''}`),
        );
        return r;
      });
      table.replaceChildren(head, ...rows);
      totals.replaceChildren(
        ...b.drivers.map((d) => {
          const r = h('div', `plan-dtotal${d.short ? ' short' : ''}${d.over ? ' over' : ''}`);
          const bar = h('div', 'plan-bar');
          bar.style.setProperty('--w', `${(d.share * 100).toFixed(1)}%`);
          r.append(h('span', 'plan-dname', d.name), h('span', 'dim', `${clock(d.secs)} · ${d.laps} laps · ${d.stints} stint${d.stints === 1 ? '' : 's'} · ${Math.round(d.share * 100)}%`), bar);
          return r;
        }),
      );
    };

    let seq = 0;
    const layout = async () => {
      const n = ++seq;
      try {
        const r = await fetch('/api/stintplan/build', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(plan) });
        const b = (await r.json()) as BuiltPlan;
        if (n === seq) draw(b);
      } catch {
        if (n === seq) text(summary, 'Could not reach the app to lay out the plan.');
      }
    };

    el.replaceChildren(top, race, car, drv, out);
    void layout();
  },
};
