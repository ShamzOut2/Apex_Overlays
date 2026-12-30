// Shift lights and the RPM readout, shared by the Driver inputs overlay and the Shift lights
// overlay: the lights run from iRacing's own shift-light points for the car (first light,
// shift, last light, blink), or flash at the best change-up point for the gear the app has
// learned from your driving (the car's pattern moved to it).

import { h, show, text, toggle } from '../lib/dom';
import type { SettingDef, Values } from '../lib/settings';
import type { CarInfo, Player } from '../lib/types';

/** The lights' settings, under `group`; `when` limits them (e.g. to the lights being on). */
export function shiftLightSettings(group: string, when: (v: Values) => boolean = () => true): SettingDef[] {
  return [
    {
      key: 'shiftPoint', when,
      label: 'Shift point',
      type: 'select',
      default: 'learned',
      options: [
        ['learned', 'Best for each gear, learned from your driving'],
        ['car', 'The car’s own (the game’s)'],
      ],
      group,
      help: 'Learned: at full throttle on the straights the app measures how hard the car pulls at each rpm in each gear, and flashes where the next gear would pull harder. Until a gear is learned (a few laps), the car’s own point',
    },
    {
      key: 'shiftLayout', when,
      label: 'Light pattern',
      type: 'select',
      default: 'car',
      options: [
        ['car', 'As the car has it'],
        ['ltr', 'Left to right'],
        ['rtl', 'Right to left'],
        ['outIn', 'Outside in (both ends to the middle)'],
        ['inOut', 'Inside out (middle to both ends)'],
      ],
      group,
      help: 'The order the lights come on. The shift points and colours stay those of the car',
    },
    { key: 'shiftLightCount', when, label: 'Number of lights', type: 'number', default: 10, min: 3, max: 20, group, help: 'For cars without their own light pattern' },
    { key: 'shiftLightSize', when, label: 'Light size', type: 'number', default: 0.9, min: 0.4, max: 3, step: 0.1, unit: 'em', group },
    { key: 'shiftFlashMs', when, label: 'Flash speed at the shift point', type: 'number', default: 120, min: 40, max: 1000, step: 10, unit: 'ms', group },
    { key: 'shiftLowColor', when, label: 'First lights', type: 'color', default: '#2fd36b', group },
    { key: 'shiftMidColor', when, label: 'Middle lights', type: 'color', default: '#ffd400', group },
    { key: 'shiftHighColor', when, label: 'Last lights', type: 'color', default: '#ff3b3b', group },
    { key: 'shiftFlashColor', when, label: 'Shift now (flash)', type: 'color', default: '#4da3ff', group },
  ];
}

/** Lights for the current car: [rpm on, colour] per light plus the shift-now rpm. */
type Plan = { on: number[]; colors: string[]; flashAt: number; flashColor: string };

/**
 * The lights (`lights`) and the RPM readout (`rpm`, turning the shift-now colour at the shift
 * point). `showLights` / `showRpm` say which are in use.
 */
export function shiftLights(s: Values, showLights: () => boolean, showRpm: () => boolean) {
  const lights = h('div', 'shift-lights');
  lights.style.setProperty('--led', `${s.shiftLightSize}em`);
  const rpm = h('div', 'rpm');
  rpm.style.setProperty('--rpm-shift', s.shiftFlashColor as string);
  let leds: HTMLElement[] = [];
  let car: CarInfo | null = null;
  let plans = new Map<string, Plan | null>();
  let shown: Plan | null = null;

  /**
   * Re-orders the lights for the chosen pattern. The car's lights in the order they come on
   * (lowest rpm first) are the stages; left/right patterns use one light per stage, outside-in
   * and inside-out light pairs, so they use every other stage.
   */
  const arrange = (p: Plan): Plan => {
    const layout = s.shiftLayout as string;
    if (layout === 'car' || p.on.length < 2) return p;
    // Blank positions of the car's light bar are left out of the other patterns.
    const stages = p.on
      .map((r, i) => ({ rpm: r, color: p.colors[i] }))
      .filter((x) => Number.isFinite(x.rpm))
      .sort((a, b) => a.rpm - b.rpm);
    if (stages.length < 2) return p;
    const n = stages.length;
    if (layout === 'ltr' || layout === 'rtl') {
      const order = layout === 'ltr' ? stages : [...stages].reverse();
      return { ...p, on: order.map((x) => x.rpm), colors: order.map((x) => x.color) };
    }
    // Pairs from the ends (outside in) or from the middle (inside out).
    const m = Math.ceil(n / 2);
    const pick = (k: number) => stages[Math.round((k * (n - 1)) / Math.max(1, m - 1))];
    const ls = Array.from({ length: n }, (_, i) => {
      const fromEnd = Math.min(i, n - 1 - i);
      return pick(layout === 'outIn' ? fromEnd : m - 1 - fromEnd);
    });
    return { ...p, on: ls.map((x) => x.rpm), colors: ls.map((x) => x.color) };
  };
  const ramp = (i: number, n: number) => (i < n * 0.4 ? (s.shiftLowColor as string) : i < n * 0.7 ? (s.shiftMidColor as string) : (s.shiftHighColor as string));
  const plan = (gear: number): Plan | null => {
    const key = gear === -1 ? 'R' : gear === 0 ? 'N' : String(gear);
    if (plans.has(key)) return plans.get(key)!;
    let p: Plan | null = null;
    if (car && car.slShift > 0) {
      const n = s.shiftLightCount as number;
      const first = car.slFirst > 0 ? car.slFirst : car.slShift * 0.85;
      const last = car.slLast > first ? car.slLast : car.slShift;
      const on = Array.from({ length: n }, (_, i) => first + ((last - first) * i) / Math.max(1, n - 1));
      p = { on, colors: on.map((_, i) => ramp(i, n)), flashAt: car.slBlink > 0 ? car.slBlink : car.slShift, flashColor: s.shiftFlashColor as string };
    }
    if (p) p = arrange(p);
    plans.set(key, p);
    return p;
  };

  /** The plan for the gear, its flash moved to the learned best change-up point (when on and
   *  known for the gear), the car's lights spread the same way below it. */
  const learnedPlans = new Map<string, Plan>();
  const planFor = (p: Player): Plan | null => {
    const base = plan(p.gear);
    const at = s.shiftPoint !== 'car' ? (p.shiftLearned ?? 0) : 0;
    if (!(at > 0) || p.gear < 1) return base;
    const key = `${p.gear}@${Math.round(at / 10)}`;
    let pl = learnedPlans.get(key);
    if (!pl) {
      if (base && base.flashAt > 0) {
        const k = at / base.flashAt;
        pl = { ...base, on: base.on.map((r) => r * k), flashAt: at };
      } else {
        const n = s.shiftLightCount as number;
        const on = Array.from({ length: n }, (_, i) => at * 0.85 + ((at - at * 0.85) * i) / Math.max(1, n - 1));
        pl = arrange({ on, colors: on.map((_, i) => ramp(i, n)), flashAt: at, flashColor: s.shiftFlashColor as string });
      }
      if (learnedPlans.size > 64) learnedPlans.clear();
      learnedPlans.set(key, pl);
    }
    return pl;
  };

  return {
    lights,
    rpm,
    /** The car changed: its light pattern is worked out again. */
    setCar(c: CarInfo) {
      car = c;
      plans = new Map();
      learnedPlans.clear();
      shown = null;
    },
    /** Whether there is a light pattern for this car (none until the car is known). */
    hasPlan: (gear: number) => !!plan(gear),
    /** Draws the lights; true when any is lit. */
    draw(p: Player): boolean {
      let any = false;
      const pl = showLights() ? planFor(p) : null;
      show(lights, !!pl);
      if (pl) {
        if (pl !== shown) {
          shown = pl;
          leds = pl.on.map((r) => h('span', Number.isFinite(r) ? 'led' : 'led blank'));
          lights.replaceChildren(...leds);
        }
        const flash = p.rpm >= pl.flashAt && pl.flashAt > 0;
        const blinkOn = !flash || Math.floor(performance.now() / (s.shiftFlashMs as number)) % 2 === 0;
        leds.forEach((el, i) => {
          const blank = !Number.isFinite(pl.on[i]);
          const lit = !blank && (flash ? blinkOn : p.rpm >= pl.on[i]);
          const color = lit ? (flash ? pl.flashColor : pl.colors[i]) : '';
          if (el.style.getPropertyValue('--c') !== color) el.style.setProperty('--c', color);
          toggle(el, 'on', lit);
          any ||= lit;
        });
      }
      if (showRpm()) {
        text(rpm, String(Math.max(0, Math.round(p.rpm))));
        // At the shift point: the shift lights' "shift now" point when known, else iRacing's.
        const at = planFor(p)?.flashAt || p.shiftRpm;
        toggle(rpm, 'shift', at > 0 && p.rpm >= at);
      }
      return any;
    },
  };
}
