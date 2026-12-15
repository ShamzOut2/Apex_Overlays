// Braking points: a countdown to where the Garage 61 reference lap brakes for the next corner,
// as the boards beside a real track (3, 2, 1, BRAKE), with the gear and the lowest speed the
// reference lap takes through the corner.

import { h, show, style, text, toggle } from '../lib/dom';
import * as f from '../lib/format';
import type { OverlayDef } from '../lib/overlay';
import type { G61Reference, Garage61, Player, Session, Status } from '../lib/types';

/** A corner of the reference lap: where it brakes, where it is back on the throttle, and the
 *  gear and speed at its slowest point in between. */
interface RefCorner {
  brake: number;
  exit: number;
  gear: number | null;
  minSpeed: number | null;
}

/** The reference lap's corners, from its braking and throttle points and its trace. */
export function refCorners(ref: G61Reference | null | undefined): RefCorner[] {
  const marks = ref?.markers ?? [];
  const tr = ref?.trace;
  const out: RefCorner[] = [];
  marks.forEach((m, i) => {
    if (m.kind !== 'brake') return;
    const next = marks.slice(i + 1).find((x) => x.kind === 'throttle') ?? marks.find((x) => x.kind === 'throttle');
    const exit = next?.pct ?? m.pct;
    let gear: number | null = null;
    let minSpeed: number | null = null;
    const n = tr?.speed.length ?? 0;
    if (tr && n > 2) {
      const a = Math.round(m.pct * (n - 1));
      const b = Math.round(exit * (n - 1));
      const span = b >= a ? b - a : n - 1 - a + b;
      for (let k = 0; k <= span; k++) {
        const j = (a + k) % n;
        const v = tr.speed[j];
        if (v > 1 && (minSpeed == null || v < minSpeed)) {
          minSpeed = v;
          gear = tr.gear[j] ?? null;
        }
      }
    }
    out.push({ brake: m.pct, exit, gear: gear != null && gear > 0 ? gear : null, minSpeed });
  });
  return out;
}

export const brakeMarkers: OverlayDef = {
  kind: 'brakeMarkers',
  game: 'iracing',
  since: '2.0.1',
  cpu: 'low',
  name: 'Braking points',
  description:
    'Counts down to where the Garage 61 reference lap brakes for the next corner, like the boards beside the track (3, 2, 1, BRAKE), with the gear and lowest speed it takes through the corner. The reference lap is set in Settings → Garage 61.',
  topics: ['garage61', 'player', 'session', 'status'],
  rates: { player: 30 },
  size: [260, 96],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    {
      key: 'style',
      label: 'Countdown',
      type: 'select',
      default: 'boards',
      options: [
        ['boards', 'Boards (3 · 2 · 1, then BRAKE)'],
        ['distance', 'The distance (180 m)'],
        ['both', 'Boards and the distance'],
      ],
      group: 'What to show',
    },
    { key: 'from', label: 'Shows from', type: 'number', default: 300, min: 50, max: 600, step: 25, unit: 'm', group: 'What to show', help: 'How far before the braking point it appears. The boards split this into three' },
    {
      key: 'offset',
      label: 'Brake earlier than the reference by',
      type: 'number',
      default: 0,
      min: -50,
      max: 100,
      step: 5,
      unit: 'm',
      group: 'What to show',
      help: 'Moves the braking point: positive to brake earlier than the reference lap (safer while learning), negative later',
    },
    { key: 'showGear', label: 'The reference lap’s gear in the corner', type: 'bool', default: true, group: 'What to show' },
    { key: 'showSpeed', label: 'Its lowest speed through the corner', type: 'bool', default: true, group: 'What to show' },
    { key: 'holdBrake', label: 'Keep BRAKE showing for', type: 'number', default: 0.8, min: 0.2, max: 3, step: 0.1, unit: 's', group: 'Behaviour' },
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
      help: 'As the standings and relative: Modern has condensed figures and slanted boards',
    },
    { key: 'boardColor', label: 'Boards', type: 'color', default: '#ffffff', group: 'Colours' },
    { key: 'brakeColor', label: 'BRAKE', type: 'color', default: '#ff3b3b', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('brake-markers');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    style(root, '--bm-board', s.boardColor as string);
    style(root, '--bm-brake', s.brakeColor as string);
    const boards = h('div', 'bm-boards');
    const lights = [3, 2, 1].map((n) => {
      const b = h('div', 'bm-board', String(n));
      boards.append(b);
      return b;
    });
    const brake = h('div', 'bm-brake', 'BRAKE');
    const dist = h('div', 'bm-dist');
    const info = h('div', 'bm-info');
    const empty = h('div', 'bm-empty dim');
    root.append(boards, brake, dist, info, empty);
    const useBoards = s.style !== 'distance';
    const useDist = s.style !== 'boards';
    show(boards, useBoards);

    let corners: RefCorner[] = [];
    let lengthM = 0;
    let editing = false;
    let g61: Garage61 | null = null;
    /** Until when BRAKE shows after a braking point is passed (ms), and for which corner. */
    let holdUntil = 0;
    let held: RefCorner | null = null;
    let lastPct = -1;

    const corner = (c: RefCorner | null) => {
      const parts: string[] = [];
      if (c && s.showGear !== false && c.gear != null) parts.push(`G${c.gear}`);
      if (c && s.showSpeed !== false && c.minSpeed != null) parts.push(`${Math.round(f.speed(c.minSpeed, ctx.units))} ${f.speedUnit(ctx.units)}`);
      text(info, parts.join(' · '));
      show(info, parts.length > 0);
    };

    /** Draw: metres to the braking point (null: none near), or BRAKE. */
    const draw = (metres: number | null, braking: boolean, c: RefCorner | null) => {
      const from = s.from as number;
      const on = braking || metres != null;
      toggle(root, 'bm-on', on);
      toggle(root, 'bm-braking', braking);
      show(empty, !on && editing);
      if (!on) return;
      lights.forEach((b, i) => toggle(b, 'lit', braking || (metres != null && metres <= (from * (3 - i)) / 3)));
      show(brake, braking);
      show(dist, useDist && !braking && metres != null);
      if (metres != null && !braking) {
        const m = ctx.units === 'imperial' ? `${Math.round(metres * 3.28084)} ft` : `${Math.round(metres)} m`;
        text(dist, m);
      }
      corner(c);
    };

    const onPlayer = (p: Player) => {
      const pct = p.lapPct;
      if (!corners.length || !lengthM || !p.onTrack || p.onPitRoad || !(pct >= 0 && pct <= 1) || p.speed < 8) {
        lastPct = -1;
        draw(null, false, null);
        return;
      }
      const now = performance.now();
      const offset = (s.offset as number) / lengthM;
      // Passed a braking point since the last update: BRAKE for a moment.
      if (lastPct >= 0) {
        for (const c of corners) {
          const at = (c.brake - offset + 1) % 1;
          const crossed = lastPct <= pct ? at > lastPct && at <= pct : at > lastPct || at <= pct;
          if (crossed && Math.abs(pct - lastPct) < 0.2) {
            holdUntil = now + (s.holdBrake as number) * 1000;
            held = c;
          }
        }
      }
      lastPct = pct;
      if (now < holdUntil) {
        draw(null, true, held);
        return;
      }
      // The next braking point ahead.
      let best: RefCorner | null = null;
      let bestM = Infinity;
      for (const c of corners) {
        const at = (c.brake - offset + 1) % 1;
        const m = ((at - pct + 1) % 1) * lengthM;
        if (m < bestM) {
          bestM = m;
          best = c;
        }
      }
      draw(bestM <= (s.from as number) ? bestM : null, false, best);
    };

    const preview = () => {
      if (!editing || corners.length) return;
      draw((s.from as number) * 0.45, false, { brake: 0, exit: 0, gear: 3, minSpeed: 24 });
    };
    text(empty, 'Shows before each braking point of the Garage 61 reference lap');

    return {
      update(topic, data) {
        if (topic === 'garage61') {
          g61 = data as Garage61;
          corners = g61.status === 'ok' ? refCorners(g61.reference) : [];
          text(empty, g61.status !== 'ok' ? g61.message || 'Connect Garage 61 in Settings → Garage 61' : corners.length ? 'Shows before each braking point of the Garage 61 reference lap' : 'The reference lap has no braking points (no lap, or its telemetry has no pedals)');
        } else if (topic === 'session') {
          lengthM = ((data as Session).trackLengthKm || 0) * 1000;
        } else if (topic === 'status') {
          editing = !!(data as Status).editMode;
          if (editing) preview();
          else draw(null, false, null);
        } else if (topic === 'player' && !editing) {
          onPlayer(data as Player);
        }
      },
    };
  },
};
