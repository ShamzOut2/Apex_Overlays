// The scrolling input trace (throttle, brake, clutch, steering, ABS), shared by the Driver
// inputs overlay and the stand-alone Input graph overlay.

import { fitCanvas } from '../lib/dom';
import type { SettingDef, Values } from '../lib/settings';
import type { G61Reference, Player } from '../lib/types';

/** Trace options, the same in both overlays. */
export const TRACE_SETTINGS: SettingDef[] = [
  { key: 'traceSeconds', when: (v) => v.showTrace !== false, label: 'Trace length', type: 'number', default: 6, min: 1, max: 30, unit: 's', group: 'Trace' },
  { key: 'traceWidth', when: (v) => v.showTrace !== false, label: 'Trace line width', type: 'number', default: 2, min: 0.5, max: 6, step: 0.5, unit: 'px', group: 'Trace' },
  { key: 'traceGrid', when: (v) => v.showTrace !== false, label: 'Lines at 25%, 50% and 75%', type: 'bool', default: true, group: 'Trace' },
  { key: 'traceSteering', when: (v) => v.showTrace !== false, label: 'Show steering in trace', type: 'bool', default: false, group: 'Trace' },
  {
    key: 'traceSteerRange', when: (v) => v.showTrace !== false && v.traceSteering === true,
    label: 'Steering fills the graph at',
    type: 'select',
    default: 'car',
    options: [
      ['car', 'The car’s steering lock (learned as you drive)'],
      ['wheel', 'The full range of your wheel'],
      ['fixed', 'A set angle'],
    ],
    group: 'Trace',
    help: 'The car’s lock: the furthest you have turned in this car, at least 90° each way, so your steering uses the whole height. It grows if you turn further, and starts again in another car',
  },
  { key: 'traceSteerDegrees', when: (v) => v.showTrace !== false && v.traceSteering === true && v.traceSteerRange === 'fixed', label: 'Set angle (lock to lock)', type: 'number', default: 540, min: 90, max: 1440, step: 10, unit: '°', group: 'Trace' },
  { key: 'traceFill', when: (v) => v.showTrace !== false, label: 'Fill under throttle/brake', type: 'bool', default: true, group: 'Trace' },
  { key: 'absHighlight', label: 'Colour the brake while ABS is working', type: 'bool', default: true, group: 'Trace' },
  {
    key: 'g61Trace',
    when: (v) => v.showTrace !== false,
    label: 'Garage 61 reference lap’s pedals, under yours',
    type: 'bool',
    default: false,
    group: 'Trace',
    help: 'The throttle and brake of the Garage 61 reference lap (Settings → Garage 61 → Live delta compares with) at the same point of the lap, drawn fainter: brake later or get on the power sooner where it does',
  },
  {
    key: 'g61TraceOpacity',
    when: (v) => v.showTrace !== false && v.g61Trace === true,
    label: 'Reference pedals strength',
    type: 'number',
    default: 45,
    min: 10,
    max: 100,
    step: 5,
    unit: '%',
    group: 'Trace',
  },
  {
    key: 'g61TraceDashed',
    when: (v) => v.showTrace !== false && v.g61Trace === true,
    label: 'Reference pedals thinner than yours',
    type: 'bool',
    default: true,
    group: 'Trace',
  },
];

/** A reference lap's value at a lap fraction, from its trace (null: not in it). */
export function traceAt(list: number[] | undefined, pct: number): number | null {
  if (!list || list.length < 2 || !(pct >= 0 && pct <= 1)) return null;
  const x = pct * (list.length - 1);
  const k = Math.min(list.length - 2, Math.floor(x));
  return list[k] + (list[k + 1] - list[k]) * (x - k);
}

/** A trace drawn on `canvas`: feed it every player update, it redraws itself. */
export function inputTrace(canvas: HTMLCanvasElement, s: Values, clutch: () => boolean, reference: () => G61Reference | null = () => null) {
  const n = Math.round((s.traceSeconds as number) * 60);
  const thr = new Float32Array(n);
  const brk = new Float32Array(n);
  const clt = new Float32Array(n);
  const ste = new Float32Array(n);
  const abs = new Uint8Array(n);
  // The Garage 61 reference lap's pedals at the same points of the lap.
  const rThr = new Float32Array(n);
  const rBrk = new Float32Array(n);
  let refOn = false;
  let head = 0;
  const g = canvas.getContext('2d')!;
  canvas.classList.toggle('grid', s.traceGrid !== false);

  // Steering is stored as an angle (radians, left positive) and drawn against `steerHalf`,
  // the angle each way that fills the graph: the car's lock learned as you drive (the
  // furthest you have turned, at least 90°, in 10% steps so the picture is not redrawn
  // all the time), your wheel's full range, or a set angle.
  const steerMode = (s.traceSteerRange as string) ?? 'car';
  const FLOOR = Math.PI / 2;
  let steerHalf = steerMode === 'fixed' ? (((s.traceSteerDegrees as number) || 540) * Math.PI) / 360 : FLOOR;
  let wheelMax = 0;
  const steerY = (a: number) => Math.max(0, Math.min(1, 0.5 + a / steerHalf / 2));

  const series = (arr: Float32Array, color: string, fill: boolean, absArr?: Uint8Array, faint = false) => {
    const w = canvas.width;
    const hh = canvas.height;
    const pad = 2 * (window.devicePixelRatio || 1);
    const y = (v: number) => hh - pad - v * (hh - pad * 2);
    const x = (i: number) => (i / (n - 1)) * w;
    g.beginPath();
    for (let i = 0; i < n; i++) {
      const v = arr[(head + i) % n];
      if (i === 0) g.moveTo(x(i), y(v));
      else g.lineTo(x(i), y(v));
    }
    g.strokeStyle = color;
    g.lineWidth = (s.traceWidth as number) * (window.devicePixelRatio || 1) * (faint ? THIN : 1);
    g.globalAlpha = faint ? FAINT : 1;
    g.stroke();
    g.globalAlpha = 1;
    if (fill) {
      g.lineTo(w, hh);
      g.lineTo(0, hh);
      g.closePath();
      g.globalAlpha = 0.15;
      g.fillStyle = color;
      g.fill();
      g.globalAlpha = 1;
    }
    if (absArr && s.absHighlight) {
      // Each stretch with ABS working: the line thicker and the area under it filled in the
      // ABS colour, from where it kicked in to where it stopped.
      const absColor = s.absColor as string;
      const width = (s.traceWidth as number) * (window.devicePixelRatio || 1) * 1.7;
      for (let i = 0; i < n; i++) {
        if (!absArr[(head + i) % n]) continue;
        const start = i;
        while (i + 1 < n && absArr[(head + i + 1) % n]) i++;
        const end = i;
        const from = Math.max(0, start - 1);
        g.beginPath();
        for (let k = from; k <= end; k++) {
          const v = arr[(head + k) % n];
          if (k === from) g.moveTo(x(k), y(v));
          else g.lineTo(x(k), y(v));
        }
        g.strokeStyle = absColor;
        g.lineWidth = width;
        g.lineJoin = 'round';
        g.stroke();
        g.lineTo(x(end), hh);
        g.lineTo(x(from), hh);
        g.closePath();
        g.globalAlpha = 0.4;
        g.fillStyle = absColor;
        g.fill();
        g.globalAlpha = 1;
      }
    }
  };

  /** The steering as heights (0..1) for drawing, worked out from the stored angles. */
  const steH = new Float32Array(n);
  const steerHeights = () => {
    for (let i = 0; i < n; i++) steH[i] = steerY(ste[i]);
    return steH;
  };
  const FAINT = Math.max(0.1, Math.min(1, ((s.g61TraceOpacity as number) ?? 45) / 100));
  const THIN = s.g61TraceDashed === false ? 1 : 0.8;
  const traces = () => {
    const list: [Float32Array, string, boolean, Uint8Array | undefined, boolean][] = [];
    if (refOn) {
      list.push([rThr, s.throttleColor as string, false, undefined, true]);
      list.push([rBrk, s.brakeColor as string, false, undefined, true]);
    }
    if (s.traceSteering) list.push([steH, s.steeringColor as string, false, undefined, false]);
    if (clutch()) list.push([clt, s.clutchColor as string, false, undefined, false]);
    list.push([thr, s.throttleColor as string, s.traceFill as boolean, undefined, false]);
    list.push([brk, s.brakeColor as string, s.traceFill as boolean, abs, false]);
    return list;
  };

  /** Where the newest point was drawn (canvas pixels), for drawing on from it. */
  let lastX = -1;
  /** When the last update came (ms), to tell how many sixtieths it stands for. */
  let lastAt = -1;
  /** Where the shading under the lines has been drawn to: whole pixels, so the slivers meet
   * exactly (soft edges side by side would show as stripes). */
  let fillX = -1;
  let filled = 0;

  /** Everything, from the stored history (first time, and when the canvas is resized). */
  const redraw = () => {
    if (s.traceSteering) steerHeights();
    g.clearRect(0, 0, canvas.width, canvas.height);
    for (const [arr, color, fill, absArr, faint] of traces()) series(arr, color, fill, absArr, faint);
    lastX = canvas.width;
    fillX = canvas.width;
  };

  /**
   * Only the newest stretch: the picture so far moves left by whole pixels (copied, no
   * redrawing) and the new bit of each line is drawn at the right. Points land exactly where a
   * full redraw would put them; drawing a few pixels instead of every line's whole length
   * each tick is several times lighter.
   */
  const step = (k = 1) => {
    const w = canvas.width;
    const hh = canvas.height;
    const dpr = window.devicePixelRatio || 1;
    const pad = 2 * dpr;
    // `k` sixtieths of a second since the last point (fewer updates a second: longer steps).
    const dx = (w / (n - 1)) * k;
    const y = (v: number) => hh - pad - v * (hh - pad * 2);
    let from = lastX;
    let to = lastX + dx;
    const shift = Math.ceil(to - w);
    if (shift > 0) {
      g.globalCompositeOperation = 'copy';
      g.drawImage(canvas, -shift, 0);
      g.globalCompositeOperation = 'source-over';
      g.clearRect(w - shift, 0, shift, hh);
      from -= shift;
      to -= shift;
      fillX -= shift;
    }
    lastX = to;
    // The shading goes on in whole pixel columns, from where it stopped.
    const fx0 = fillX;
    const fx1 = Math.min(w, Math.round(to));
    if (fx1 > fx0) fillX = fx1;
    const at = (x: number, y0: number, y1: number) => (to > from ? y0 + ((y1 - y0) * Math.min(1, Math.max(0, (x - from) / (to - from)))) : y1);
    const cur = (head + n - 1) % n;
    const prev = (head + n - 1 - k) % n;
    const width = (s.traceWidth as number) * dpr;
    g.lineCap = 'round';
    for (const [arr, color, fill, absArr, faint] of traces()) {
      const y0 = y(arr[prev]);
      const y1 = y(arr[cur]);
      const hot = !!absArr && !!s.absHighlight && absArr[cur] === 1;
      // As a full redraw: the line's own shading, then the ABS colour over it.
      for (const [on, alpha, c] of [[fill, 0.15, color], [hot, 0.4, s.absColor as string]] as [boolean, number, string][]) {
        if (!on || fx1 <= fx0) continue;
        g.beginPath();
        g.moveTo(fx0, at(fx0, y0, y1));
        g.lineTo(fx1, at(fx1, y0, y1));
        g.lineTo(fx1, hh);
        g.lineTo(fx0, hh);
        g.closePath();
        g.globalAlpha = alpha;
        g.fillStyle = c;
        g.fill();
        g.globalAlpha = 1;
      }
      g.beginPath();
      g.moveTo(from, y0);
      g.lineTo(to, y1);
      g.strokeStyle = hot ? (s.absColor as string) : color;
      g.lineWidth = hot ? width * 1.7 : faint ? width * THIN : width;
      g.globalAlpha = faint ? FAINT : 1;
      g.stroke();
      g.globalAlpha = 1;
    }
    g.lineCap = 'butt';
  };

  return {
    /** Record one telemetry tick and draw it. */
    push(p: Player) {
      // The trace keeps one point each sixtieth of a second, whatever the update rate: an
      // update after longer than that fills the sixtieths between (in a straight line from
      // the last), so a slower rate keeps the same length of time on screen.
      const now = performance.now();
      const since = lastAt < 0 ? 1000 / 60 : now - lastAt;
      lastAt = now;
      // A long pause (hidden, no data): one point, not a ramp.
      const k = since > 500 ? 1 : Math.max(1, Math.min(8, Math.round((since * 60) / 1000)));
      const last = (head + n - 1) % n;
      for (let j = 1; j < k; j++) {
        const f = j / k;
        const at = (head + j - 1) % n;
        thr[at] = thr[last] + (p.throttle - thr[last]) * f;
        brk[at] = brk[last] + (p.brake - brk[last]) * f;
        clt[at] = clt[last] + (p.clutch - clt[last]) * f;
        ste[at] = ste[last] + (-p.steering - ste[last]) * f;
        abs[at] = p.abs ? 1 : 0;
        rThr[at] = rThr[last];
        rBrk[at] = rBrk[last];
        if (s.traceSteering) steH[at] = steerY(ste[at]);
      }
      head = (head + k - 1) % n;
      thr[head] = p.throttle;
      brk[head] = p.brake;
      clt[head] = p.clutch;
      // Drawn with right up (as the wheel turns): iRacing's angle is positive to the left.
      ste[head] = -p.steering;
      abs[head] = p.abs ? 1 : 0;
      let rescaled = false;
      // The reference lap's pedals here (shown from when it is there; the history then fills in).
      const tr = s.g61Trace ? reference()?.trace : undefined;
      const rt = traceAt(tr?.throttle, p.lapPct);
      const rb = traceAt(tr?.brake, p.lapPct);
      rThr[head] = rt ?? 0;
      rBrk[head] = rb ?? 0;
      if ((rt != null || rb != null) !== refOn) {
        refOn = !refOn;
        rescaled = true;
      }
      if (s.traceSteering) {
        if (steerMode === 'wheel') {
          if (p.steeringMax > 0 && p.steeringMax !== steerHalf) {
            steerHalf = p.steeringMax;
            rescaled = true;
          }
        } else if (steerMode === 'car') {
          // Another car (its wheel range changes): learn its lock afresh.
          if (p.steeringMax !== wheelMax) {
            wheelMax = p.steeringMax;
            steerHalf = FLOOR;
            rescaled = true;
          }
          const a = Math.abs(p.steering);
          if (a > steerHalf) {
            steerHalf = Math.min(a * 1.1, p.steeringMax > 0 ? Math.max(p.steeringMax, a) : a * 1.1);
            rescaled = true;
          }
        }
        steH[head] = steerY(ste[head]);
      }
      head = (head + 1) % n;
      filled = Math.min(n, filled + k);
      if (fitCanvas(canvas) || lastX < 0 || filled < 2 || rescaled) redraw();
      else step(k);
    },
    /** Draws the whole trace again from its history. */
    redraw,
  };
}
