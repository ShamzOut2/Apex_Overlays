import { privateQualifyingSetting } from './common';
import { fitCanvas, h, show, text } from '../lib/dom';
import { smoothnessSetting, type OverlayDef } from '../lib/overlay';
import { trackValue } from '../lib/settings';
import { onColor } from '../lib/theme';
import type { CarDot, Cars, Garage61, PitRejoin, SectorTimes, TrackMap } from '../lib/types';

type Pt = [number, number];

export const trackmap: OverlayDef = {
  kind: 'trackmap',
  cpu: 'moderate',
  fill: true,
  name: 'Track map',
  description: 'Every car on track. Three styles: the real circuit outline (recorded automatically from your first clean lap), a flat line and a round map.',
  topics: ['cars', 'trackmap'],
  smooth: 'cars',
  extraTopics: (v) => [...(v.showRejoin ? (['pitrejoin'] as const) : []), ...(v.g61Markers ? (['garage61'] as const) : [])],
  size: [340, 340],
  settings: [
    smoothnessSetting('Cars', 'the cars on the map'),
    privateQualifyingSetting('Cars'),
    { key: 'style', label: 'Style', type: 'select', default: 'full', options: [['full', 'Full circuit'], ['flat', 'Flat (straight line)'], ['round', 'Round']], group: 'Style' },
    { key: 'fallback', when: (v) => v.style === 'full', label: 'Until the outline is recorded', type: 'select', default: 'round', options: [['round', 'Use round map'], ['flat', 'Use flat map']], group: 'Style' },
    { key: 'flatLanes', when: (v) => v.style === 'flat' || (v.style === 'full' && v.fallback === 'flat'), label: 'Flat map: one lane per class', type: 'bool', default: true, group: 'Style' },
    { key: 'rotate', label: 'Rotate', type: 'number', default: 0, min: 0, max: 359, step: 1, unit: '°', group: 'Orientation', perTrack: true },
    { key: 'flipX', label: 'Mirror horizontally', type: 'bool', default: false, group: 'Orientation', perTrack: true },
    { key: 'flipY', label: 'Mirror vertically', type: 'bool', default: false, group: 'Orientation', perTrack: true },
    { key: 'trackWidth', label: 'Track width', type: 'number', default: 6, min: 1, max: 30, unit: 'px', group: 'Track' },
    { key: 'trackColor', label: 'Track colour', type: 'color', default: '#e6e9ef', group: 'Track' },
    { key: 'outlineWidth', label: 'Outline width', type: 'number', default: 3, min: 0, max: 20, unit: 'px', group: 'Track' },
    { key: 'outlineColor', when: (v) => (v.outlineWidth as number) > 0, label: 'Outline colour', type: 'color', default: '#000000', group: 'Track' },
    { key: 'showSectors', label: 'Sector lines', type: 'bool', default: true, group: 'Sectors' },
    { key: 'sectorColor', when: (v) => v.showSectors !== false, label: 'Sector line colour', type: 'color', default: '#ffb020', group: 'Sectors' },
    { key: 'sectorLineWidth', when: (v) => v.showSectors !== false, label: 'Sector line width', type: 'number', default: 2.5, min: 1, max: 10, step: 0.5, unit: 'px', group: 'Sectors' },
    { key: 'sectorLineLength', when: (v) => v.showSectors !== false, label: 'Sector line length', type: 'number', default: 1, min: 0.5, max: 4, step: 0.1, unit: '×', group: 'Sectors', help: 'Relative to the track width' },
    {
      key: 'sectorPerformance',
      label: 'Sector performance colours',
      type: 'bool',
      default: true,
      group: 'Sectors',
      help: 'Purple: faster than the time it is measured against (below). Green: close to it. Yellow: slower',
    },
    {
      key: 'sectorRef',
      when: (v) => v.sectorPerformance !== false,
      label: 'Sectors measured against',
      type: 'select',
      default: 'session',
      options: [
        ['session', 'Your best this session'],
        ['allTime', 'Your best ever (this car and track)'],
        ['fastest', 'The fastest this session, anyone in your class'],
        ['garage61', 'The Garage 61 reference lap (colours from your first lap)'],
      ],
      group: 'Sectors',
      help: 'Each sector’s best time on its own. Purple when you match or beat it: your best, or the fastest anyone has driven it',
    },
    { key: 'sectorMargin', when: (v) => v.sectorPerformance !== false, label: 'Green within', type: 'number', default: 0.25, min: 0, max: 2, step: 0.05, unit: 's', group: 'Sectors', help: 'Slower than your best by up to this much is still green' },
    { key: 'sectorHold', when: (v) => v.sectorPerformance !== false, label: 'Keep colours after the lap', type: 'number', default: 5, min: 0, max: 60, unit: 's', group: 'Sectors' },
    { key: 'sectorBestColor', when: (v) => v.sectorPerformance !== false, label: 'Faster than best', type: 'color', default: '#b84dff', group: 'Sectors' },
    { key: 'sectorGoodColor', when: (v) => v.sectorPerformance !== false, label: 'Matched / close', type: 'color', default: '#2fd36b', group: 'Sectors' },
    { key: 'sectorSlowColor', when: (v) => v.sectorPerformance !== false, label: 'Slower', type: 'color', default: '#ffd400', group: 'Sectors' },
    { key: 'showStartFinish', label: 'Start / finish line', type: 'bool', default: true, group: 'Track' },
    {
      key: 'cornerLabels',
      label: 'Corner labels',
      type: 'select',
      default: 'number',
      options: [['none', 'None'], ['number', 'Turn numbers (T3)'], ['name', 'Corner names (Eau Rouge)'], ['both', 'Both (T3 Eau Rouge)']],
      help: 'Turn numbers are iRacing’s own, from its track map; names come from the corner data downloaded per track (edit or add your own under Settings → General)',
      group: 'Corners',
    },
    { key: 'cornerPrefix', when: (v) => v.cornerLabels === 'number' || v.cornerLabels === 'both', label: 'Turn number prefix', type: 'text', default: 'T', group: 'Corners' },
    { key: 'cornerFontSize', when: (v) => v.cornerLabels !== 'none', label: 'Label size', type: 'number', default: 10, min: 6, max: 24, unit: 'px', group: 'Corners' },
    { key: 'cornerColor', when: (v) => v.cornerLabels !== 'none', label: 'Label colour', type: 'color', default: '#ffffff', group: 'Corners' },
    { key: 'cornerBackground', when: (v) => v.cornerLabels !== 'none', label: 'Label background', type: 'bool', default: true, group: 'Corners' },
    { key: 'cornerOffset', when: (v) => v.cornerLabels !== 'none', label: 'Distance from track', type: 'number', default: 14, min: 0, max: 60, unit: 'px', group: 'Corners' },
    { key: 'straightLabels', label: 'Straight names (Mulsanne, Kemmel…)', type: 'bool', default: false, group: 'Corners', help: 'The app’s own names, where it has them for the track (Mulsanne, Kemmel, Hangar…)' },
    { key: 'showPitRoad', label: 'Pit lane', type: 'bool', default: true, group: 'Track', help: 'Drawn beside the track as on iRacing’s map (official maps)' },
    { key: 'pitRoadColor', when: (v) => v.showPitRoad !== false, label: 'Pit lane colour', type: 'color', default: '#c3cbd9', group: 'Track' },
    {
      key: 'pitRoadWidth',
      when: (v) => v.showPitRoad !== false,
      label: 'Pit lane width',
      type: 'number',
      default: 65,
      min: 25,
      max: 100,
      step: 5,
      unit: '%',
      group: 'Track',
      since: '2.0.3',
      help: 'Of the track’s width',
    },
    { key: 'pitRoadOutline', when: (v) => v.showPitRoad !== false, label: 'Pit lane edge (the track’s outline colour)', type: 'bool', default: true, group: 'Track', since: '2.0.3' },
    { key: 'blueLineColor', when: (v) => v.showPitRoad !== false && v.showPitLane !== false, label: 'Pit exit blue line', type: 'color', default: '#2f8cff', group: 'Track', since: '2.0.3', help: 'Across the lane where the road on from the pit exit ends and you are back on the circuit (where iRacing’s map shows it)' },
    { key: 'showPitLane', label: 'Pit entry and exit', type: 'bool', default: true, group: 'Track', help: 'Marks where the pit lane leaves and rejoins the track: from the ends of iRacing’s pit lane on its map, or learned from the cars driving in and out' },
    { key: 'pitColor', when: (v) => v.showPitLane !== false, label: 'Pit entry/exit colour', type: 'color', default: '#4da3ff', group: 'Track' },
    { key: 'dotSize', label: 'Car size', type: 'number', default: 7, min: 2, max: 30, unit: 'px', group: 'Cars' },
    { key: 'playerScale', label: 'Your car size', type: 'number', default: 1.45, min: 1, max: 3, step: 0.05, unit: '×', group: 'Cars' },
    { key: 'playerThemeColor', label: 'Your car: use the theme’s highlight colour', type: 'bool', default: true, group: 'Cars', help: 'The theme’s colour for your car on the track map (Theme → Colours), else its highlight colour. Turn off to pick a colour for this map only' },
    { key: 'playerColor', when: (v) => v.playerThemeColor === false, label: 'Your car colour', type: 'color', default: '#ffd84d', group: 'Cars' },
    { key: 'showRejoin', label: 'Where you would rejoin after a stop', type: 'bool', default: false, group: 'Cars', help: 'A ring on the track where you would come out if you pitted now (from the time a stop costs here: see the Pit rejoin overlay)' },
    { key: 'rejoinColor', when: (v) => v.showRejoin === true, label: 'Rejoin ring colour', type: 'color', default: '#ffffff', group: 'Cars' },
    { key: 'label', label: 'Label on cars', type: 'select', default: 'classPosition', options: [['none', 'None'], ['number', 'Car number'], ['position', 'Overall position'], ['classPosition', 'Class position']], group: 'Cars' },
    { key: 'colorBy', label: 'Car colour', type: 'select', default: 'class', options: [['class', 'Class colour'], ['single', 'Single colour']], group: 'Cars' },
    { key: 'carColor', when: (v) => v.colorBy === 'single', label: 'Single car colour', type: 'color', default: '#ffffff', group: 'Cars' },
    { key: 'leaderRing', label: 'Ring around class leaders', type: 'bool', default: true, group: 'Cars' },
    { key: 'hidePitCars', label: 'Hide cars in the pits', type: 'bool', default: false, group: 'Cars', help: 'Cars on pit road disappear from the map until they rejoin. Your own car always shows' },
    { key: 'dimPitCars', when: (v) => !v.hidePitCars, label: 'Dim cars in the pits', type: 'bool', default: true, group: 'Cars' },
    {
      key: 'consistencyMap',
      label: 'Colour the track by how consistent you are',
      type: 'bool',
      default: false,
      group: 'Consistency',
      since: '2.0.2',
      help: 'Not how fast: how much each stretch of your lap varies from lap to lap over your last clean laps this session (from 3 laps). Green where you do it the same every lap, red where you don’t: the corners to work on. Replaces the sector colours while on',
    },
    { key: 'consistencyScale', when: (v) => v.consistencyMap === true, label: 'Fully red at', type: 'number', default: 0.12, min: 0.03, max: 0.5, step: 0.01, unit: 's', group: 'Consistency', help: 'How much a stretch varies between laps (its standard deviation) to show fully red' },
    { key: 'steadyColor', when: (v) => v.consistencyMap === true, label: 'Consistent', type: 'color', default: '#2fd36b', group: 'Consistency' },
    { key: 'shakyColor', when: (v) => v.consistencyMap === true, label: 'Inconsistent', type: 'color', default: '#ff4d4d', group: 'Consistency' },
    {
      key: 'g61Ghost',
      label: 'Ghost car: the Garage 61 reference lap',
      type: 'bool',
      default: false,
      group: 'Garage 61',
      help: 'Where the reference lap (Settings → Garage 61 → Lap to compare with live) was at this point of your lap. Ahead of you: it was quicker',
    },
    { key: 'g61GhostColor', when: (v) => v.g61Ghost === true, label: 'Ghost car colour', type: 'color', default: '#c9a3ff', group: 'Garage 61' },
    {
      key: 'g61Markers',
      label: 'Braking and throttle points of the reference lap',
      type: 'bool',
      default: false,
      group: 'Garage 61',
      help: 'Red where the Garage 61 reference lap starts braking for each corner, green where it is back on full throttle',
    },
    { key: 'g61BrakeColor', when: (v) => v.g61Markers === true, label: 'Braking point colour', type: 'color', default: '#ff4d4d', group: 'Garage 61' },
    { key: 'g61ThrottleColor', when: (v) => v.g61Markers === true, label: 'Throttle point colour', type: 'color', default: '#3ddc84', group: 'Garage 61' },
    { key: 'showPanel', label: 'Background panel', type: 'bool', default: false, group: 'Style' },
    { key: 'showYellowFlags', label: 'Yellow flags', type: 'bool', default: true, group: 'Flags', help: 'A yellow flag where a car is causing a yellow (off track, stopped or crawling), pinned where it happened, gone once it clears' },
    { key: 'showMeatballFlags', label: 'Meatball flags', type: 'bool', default: true, group: 'Flags', help: 'Where a car was given the meatball (damage to repair), until the flag is lowered' },
    { key: 'flagSize', when: (v) => v.showYellowFlags !== false || v.showMeatballFlags !== false, label: 'Flag size', type: 'number', default: 14, min: 6, max: 40, unit: 'px', group: 'Flags' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    const t = ctx.theme;
    root.classList.toggle('transparent', !s.showPanel);
    const canvas = h('canvas', 'fill');
    const note = h('div', 'map-note');
    root.append(canvas, note);
    const g = canvas.getContext('2d')!;
    let map: TrackMap | null = null;
    let cars: Cars | null = null;
    let base: HTMLCanvasElement | null = null;
    let pts: Pt[] = [];
    let mode: string = s.style as string;
    let family = '';
    const dpr = () => window.devicePixelRatio || 1;

    const transform = (p: Pt, w: number, hh: number): Pt => {
      let x = p[0] - 0.5;
      let y = p[1] - 0.5;
      // Rotation and mirroring are saved per track.
      const id = map?.trackId;
      if (trackValue(s, id, 'flipX')) x = -x;
      if (trackValue(s, id, 'flipY')) y = -y;
      const a = ((Number(trackValue(s, id, 'rotate')) || 0) * Math.PI) / 180;
      const rx = x * Math.cos(a) - y * Math.sin(a);
      const ry = x * Math.sin(a) + y * Math.cos(a);
      const labels = (s.cornerLabels !== 'none' && map?.corners?.length) || (s.straightLabels && map?.straights?.length) ? (s.cornerOffset as number) + (s.cornerFontSize as number) : 0;
      const pad = ((s.dotSize as number) * (s.playerScale as number) + 4 + labels) * dpr();
      const size = Math.min(w, hh) - pad * 2;
      return [w / 2 + rx * size, hh / 2 + ry * size];
    };

    /** Screen position of a lap fraction in the current mode. */
    const locate = (pct: number, lane: number, lanes: number): Pt => {
      const w = canvas.width;
      const hh = canvas.height;
      const pad = ((s.dotSize as number) * (s.playerScale as number) + 4) * dpr();
      if (mode === 'flat') {
        const y = lanes > 1 ? pad + ((hh - pad * 2) * (lane + 0.5)) / lanes : hh / 2;
        return [pad + (w - pad * 2) * pct, y];
      }
      if (mode === 'round') {
        const r = Math.min(w, hh) / 2 - pad;
        const a = -Math.PI / 2 + pct * Math.PI * 2;
        return [w / 2 + Math.cos(a) * r, hh / 2 + Math.sin(a) * r];
      }
      const n = pts.length;
      const fi = (((pct % 1) + 1) % 1) * n;
      const i = Math.floor(fi) % n;
      const j = (i + 1) % n;
      const k = fi - Math.floor(fi);
      return [pts[i][0] + (pts[j][0] - pts[i][0]) * k, pts[i][1] + (pts[j][1] - pts[i][1]) * k];
    };

    const noLanes: string[] = [];
    const lanes = () => {
      // Only the flat style with lanes uses them: don't build the list every frame otherwise.
      if (!(mode === 'flat' && s.flatLanes)) return noLanes;
      const ids: string[] = [];
      for (const c of cars?.cars ?? []) if (!ids.includes(c.cls)) ids.push(c.cls);
      return ids;
    };

    /** Draws the static track into an offscreen canvas (only on resize / map change). */
    const buildBase = () => {
      const w = canvas.width;
      const hh = canvas.height;
      mode = s.style as string;
      if (mode === 'full' && !map?.points?.length) mode = s.fallback as string;
      pts = mode === 'full' && map?.points ? map.points.map((p) => transform(p, w, hh)) : [];
      base = document.createElement('canvas');
      base.width = w;
      base.height = hh;
      const b = base.getContext('2d')!;
      b.lineCap = 'round';
      b.lineJoin = 'round';
      const path = new Path2D();
      const laneIds = lanes();
      const nl = Math.max(1, laneIds.length);
      if (mode === 'flat') {
        for (let l = 0; l < nl; l++) {
          const a = locate(0, l, nl);
          const z = locate(1, l, nl);
          path.moveTo(a[0], a[1]);
          path.lineTo(z[0], z[1]);
        }
      } else if (mode === 'round') {
        const c = locate(0, 0, 1);
        const r = hh / 2 - c[1];
        path.arc(w / 2, hh / 2, Math.abs(r), 0, Math.PI * 2);
      } else {
        pts.forEach((p, i) => (i ? path.lineTo(p[0], p[1]) : path.moveTo(p[0], p[1])));
        path.closePath();
      }
      const tw = (s.trackWidth as number) * dpr();
      // Pit lane under the track: iRacing's dashes, placed like the outline.
      if (mode === 'full' && s.showPitRoad !== false && map?.pit?.length) {
        // iRacing draws the lane as dashes, not always in order along it and sometimes two
        // lines side by side. Drawn here as one smooth lane: every dash point placed by where it
        // is beside the track, in order from the entry, averaged along short stretches into a
        // centre line, then drawn through.
        const dashes = map.pit.map(([a, z]) => [transform(a, w, hh), transform(z, w, hh)] as [Pt, Pt]);
        const ends = dashes.flat();
        // The track, sampled once, to tell how far round the lap a point lies beside.
        const SAMPLES = 600;
        const ring: Pt[] = Array.from({ length: SAMPLES }, (_, k) => locate(k / SAMPLES, 0, 1));
        const frac = (p: Pt) => {
          let best = 0;
          let bd = Infinity;
          for (let k = 0; k < SAMPLES; k++) {
            const d = (ring[k][0] - p[0]) ** 2 + (ring[k][1] - p[1]) ** 2;
            if (d < bd) {
              bd = d;
              best = k / SAMPLES;
            }
          }
          return best;
        };
        // The lane's ends: the dash ends furthest apart. Entry is the one the lap reaches first
        // with the lane following it (the shorter way round from entry to exit).
        let pair: [Pt, Pt] | null = null;
        let far = 0;
        for (const a of ends)
          for (const z of ends) {
            const d = Math.hypot(a[0] - z[0], a[1] - z[1]);
            if (d > far) {
              far = d;
              pair = [a, z];
            }
          }
        laneEnds = null;
        bluePct = null;
        const pw = Math.max(2 * dpr(), (tw * ((s.pitRoadWidth as number) ?? 65)) / 100);
        if (pair) {
          const [fa, fz] = [frac(pair[0]), frac(pair[1])];
          const aFirst = (fz - fa + 1) % 1 < (fa - fz + 1) % 1;
          laneEnds = aFirst ? { entry: pair[0], exit: pair[1], entryPct: fa, exitPct: fz } : { entry: pair[1], exit: pair[0], entryPct: fz, exitPct: fa };
          const span = (laneEnds.exitPct - laneEnds.entryPct + 1) % 1;
          // Every dash's ends and middle, by how far along the lane (0 at the entry).
          const along: [number, Pt][] = [];
          for (const [p, q] of dashes) {
            for (const pt of [p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2] as Pt, q]) {
              let r = (frac(pt) - laneEnds.entryPct + 1) % 1;
              if (r > span + (1 - span) / 2) r -= 1;
              along.push([r, pt]);
            }
          }
          along.sort((x, y) => x[0] - y[0]);
          // Averaged over short stretches of the lane: one centre line.
          const bins = Math.max(6, Math.min(160, Math.round(span * 900)));
          const lo = along[0]?.[0] ?? 0;
          const hi = along[along.length - 1]?.[0] ?? 0;
          const sums: [number, number, number][] = Array.from({ length: bins }, () => [0, 0, 0]);
          for (const [r, pt] of along) {
            const k = Math.min(bins - 1, Math.max(0, Math.floor(((r - lo) / Math.max(1e-6, hi - lo)) * bins)));
            sums[k][0] += pt[0];
            sums[k][1] += pt[1];
            sums[k][2] += 1;
          }
          let line: Pt[] = sums.filter((x) => x[2] > 0).map((x) => [x[0] / x[2], x[1] / x[2]]);
          // The real ends kept, and the line smoothed between them.
          line = [laneEnds.entry, ...line.slice(1, -1), laneEnds.exit];
          laneEnds.entrySide = laneEnds.entry;
          laneEnds.exitSide = laneEnds.exit;
          // The road on from the pit exit to the blue line (iRacing's merge line; some tracks
          // also have one before the entry): its dashes, in order along the track from the lane's
          // end they are by, averaged into a line as the lane is.
          const mergeDashes = (map.merge ?? []).map(([a, z]) => [transform(a, w, hh), transform(z, w, hh)] as [Pt, Pt]);
          const road = (nearExit: boolean): { pts: Pt[]; endPct: number | null } => {
            const ref = nearExit ? laneEnds!.exit : laneEnds!.entry;
            const other = nearExit ? laneEnds!.entry : laneEnds!.exit;
            const refPct = nearExit ? laneEnds!.exitPct : laneEnds!.entryPct;
            const pts: [number, Pt][] = [];
            for (const [p, q] of mergeDashes) {
              for (const pt of [p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2] as Pt, q]) {
                if (Math.hypot(pt[0] - ref[0], pt[1] - ref[1]) > Math.hypot(pt[0] - other[0], pt[1] - other[1])) continue;
                const r = nearExit ? (frac(pt) - refPct + 1) % 1 : (refPct - frac(pt) + 1) % 1;
                if (r < 0.25) pts.push([r, pt]);
              }
            }
            if (!pts.length) return { pts: [], endPct: null };
            pts.sort((x, y) => x[0] - y[0]);
            // The furthest point is the blue line, drawn by iRacing as a bar across the track:
            // the road runs beside the track up to it, and the bar's own ends are not road.
            const rEnd = pts[pts.length - 1][0];
            const roadPts = pts.filter((x) => x[0] < rEnd - 0.004);
            const endPct = (refPct + (nearExit ? rEnd : -rEnd) + 1) % 1;
            if (!roadPts.length) return { pts: [], endPct };
            const top = roadPts[roadPts.length - 1][0];
            const n = Math.max(3, Math.min(60, Math.round(top * 900)));
            const sums: [number, number, number][] = Array.from({ length: n }, () => [0, 0, 0]);
            for (const [r, pt] of roadPts) {
              const k = Math.min(n - 1, Math.floor((r / Math.max(1e-6, top)) * n));
              sums[k][0] += pt[0];
              sums[k][1] += pt[1];
              sums[k][2] += 1;
            }
            return { pts: sums.filter((x) => x[2] > 0).map((x) => [x[0] / x[2], x[1] / x[2]] as Pt), endPct };
          };
          const afterExit = road(true);
          const beforeEntry = road(false);
          line = [...beforeEntry.pts.reverse(), ...line, ...afterExit.pts];
          // Where the car is back on the circuit (the blue line), for the mark across the track.
          bluePct = afterExit.endPct;
          // iRacing's drawing stops a little short of the track: carried on into the track at a
          // shallow angle, as a lane blends in; with a merge road, up to its blue line.
          const ringLen = ring.reduce((sum, p, k) => sum + Math.hypot(p[0] - ring[(k + 1) % SAMPLES][0], p[1] - ring[(k + 1) % SAMPLES][1]), 0);
          const join = (end: Pt, dir: number): Pt | null => {
            const pct = frac(end);
            const t = locate(pct, 0, 1);
            const gap = Math.hypot(end[0] - t[0], end[1] - t[1]);
            if (gap < tw * 0.6) return null;
            return locate((pct + (dir * Math.min(gap * 2.5, ringLen * 0.03)) / Math.max(1, ringLen) + 1) % 1, 0, 1);
          };
          const toTrack = (end: Pt, pct: number | null, dir: number): Pt | null => {
            if (pct == null) return join(end, dir);
            // Beside the track up to the blue line, joining it there.
            const at = frac(end);
            const ahead = dir > 0 ? (pct - at + 1) % 1 : (at - pct + 1) % 1;
            if (ahead > 0.25) return join(end, dir);
            return locate(pct, 0, 1);
          };
          const inAt = toTrack(line[0], beforeEntry.endPct, -1);
          const outAt = toTrack(line[line.length - 1], afterExit.endPct, 1);
          if (inAt) line.unshift(inAt);
          if (outAt) line.push(outAt);
          const smooth = line.map((p, k) => (k === 0 || k === line.length - 1 ? p : ([(line[k - 1][0] + 2 * p[0] + line[k + 1][0]) / 4, (line[k - 1][1] + 2 * p[1] + line[k + 1][1]) / 4] as Pt)));
          const pit = new Path2D();
          pit.moveTo(smooth[0][0], smooth[0][1]);
          for (let k = 1; k < smooth.length - 1; k++) {
            const m: Pt = [(smooth[k][0] + smooth[k + 1][0]) / 2, (smooth[k][1] + smooth[k + 1][1]) / 2];
            pit.quadraticCurveTo(smooth[k][0], smooth[k][1], m[0], m[1]);
          }
          const last = smooth[smooth.length - 1];
          pit.lineTo(last[0], last[1]);
          // Clearly a lane of its own: round ends, and an edge like the track's so it stands
          // out from the background and from the track beside it.
          b.lineCap = 'round';
          b.lineJoin = 'round';
          if (s.pitRoadOutline !== false) {
            b.strokeStyle = s.outlineColor as string;
            b.lineWidth = pw + Math.max(2, (s.outlineWidth as number) || 2) * 2 * dpr();
            b.stroke(pit);
          }
          b.strokeStyle = s.pitRoadColor as string;
          b.lineWidth = pw;
          b.stroke(pit);
          b.lineCap = 'butt';
          // A marker at each end, in the pit entry/exit colour.
          if (s.showPitLane !== false) {
            for (const p of [laneEnds.entry, laneEnds.exit]) {
              b.beginPath();
              b.arc(p[0], p[1], Math.max(3 * dpr(), pw * 0.9), 0, Math.PI * 2);
              b.fillStyle = s.pitColor as string;
              b.fill();
              b.lineWidth = 1.5 * dpr();
              b.strokeStyle = 'rgba(0,0,0,0.85)';
              b.stroke();
            }
          }
        }
      }
      if ((s.outlineWidth as number) > 0) {
        b.strokeStyle = s.outlineColor as string;
        b.lineWidth = tw + (s.outlineWidth as number) * 2 * dpr();
        b.stroke(path);
      }
      b.strokeStyle = s.trackColor as string;
      b.lineWidth = tw;
      b.stroke(path);
      const labels: Label[] = [];
      if (s.cornerLabels !== 'none') {
        const turns = s.cornerLabels === 'name' ? [] : (map?.turns ?? []);
        for (const c of [...(map?.corners ?? []), ...turns]) {
          const text = cornerText(c);
          if (text) labels.push({ start: c.start, end: c.end, text });
        }
      }
      if (s.straightLabels) for (const c of map?.straights ?? []) labels.push({ start: c.start, end: c.end, text: c.name, dim: true });
      if (labels.length) drawLabels(b, nl, labels);
    };
    type Label = { start: number; end: number; text: string; dim?: boolean };

    /** A line across the track at a lap fraction. */
    const tick = (b: CanvasRenderingContext2D, pct: number, color: string, len: number, width: number, nl: number) => {
      for (let l = 0; l < (mode === 'flat' ? nl : 1); l++) {
        const p = locate(pct, l, nl);
        const q = locate(pct + 0.002, l, nl);
        const ang = Math.atan2(q[1] - p[1], q[0] - p[0]) + Math.PI / 2;
        b.strokeStyle = color;
        b.lineWidth = width * dpr();
        b.beginPath();
        b.moveTo(p[0] - Math.cos(ang) * len, p[1] - Math.sin(ang) * len);
        b.lineTo(p[0] + Math.cos(ang) * len, p[1] + Math.sin(ang) * len);
        b.stroke();
      }
    };

    /** The pit lane's ends on the official map, when it has one (set as the track is drawn). */
    let laneEnds: { entry: Pt; exit: Pt; entryPct: number; exitPct: number; entrySide?: Pt; exitSide?: Pt } | null = null;
    /** Where the pit exit's merge road ends: the blue line, across the track (lap fraction). */
    let bluePct: number | null = null;

    /** Sector lines and start/finish, drawn after the sector colours so they stay on top. */
    const drawTicks = (b: CanvasRenderingContext2D, nl: number) => {
      const across = (s.trackWidth as number) * dpr() / 2 + ((s.outlineWidth as number) + 3) * dpr();
      if (s.showSectors) {
        for (const sp of sectorStarts()) if (sp > 0) tick(b, sp, s.sectorColor as string, across * (s.sectorLineLength as number), s.sectorLineWidth as number, nl);
      }
      if (s.showStartFinish) tick(b, 0, '#ffffff', across * 1.3, 2.5, nl);
      // The pit exit's blue line, where the car is back on the circuit.
      if (s.showPitLane !== false && mode === 'full' && bluePct != null) tick(b, bluePct, (s.blueLineColor as string) || '#2f8cff', across * 1.15, 3, nl);
      if (s.showPitLane) {
        // Learned from the cars driving in and out, else the ends of iRacing's pit lane.
        for (const [pct, label] of [
          [map?.pitEntry ?? laneEnds?.entryPct, 'PIT IN'],
          [map?.pitExit ?? laneEnds?.exitPct, 'PIT OUT'],
        ] as [number | null | undefined, string][]) {
          if (pct == null) continue;
          tick(b, pct, s.pitColor as string, across, 2, nl);
          // Beyond the end of the official pit lane (clear of the lane and the track), else
          // on the inside of the track.
          // Its own place when learned from the cars; else where the official lane meets the track.
          const learned = label === 'PIT IN' ? map?.pitEntry != null : map?.pitExit != null;
          const side = mode === 'full' && laneEnds && !learned ? (label === 'PIT IN' ? laneEnds.entrySide : laneEnds.exitSide) : null;
          if (side) laneLabel(b, side, pct, label);
          else if (mode !== 'flat') pitLabel(b, pct, label, across, nl);
        }
      }
    };

    /** "PIT IN" / "PIT OUT" just past the lane's end, on the side away from the track. */
    const laneLabel = (b: CanvasRenderingContext2D, end: Pt, pct: number, label: string) => {
      const k = dpr();
      const t = locate(pct, 0, 1);
      let dx = end[0] - t[0];
      let dy = end[1] - t[1];
      const len = Math.hypot(dx, dy);
      if (len < 1) {
        // The lane ends on the track: off to the inside of the map.
        dx = canvas.width / 2 - end[0];
        dy = canvas.height / 2 - end[1];
      }
      const n = Math.hypot(dx, dy) || 1;
      family ||= getComputedStyle(root).getPropertyValue('--font') || 'sans-serif';
      const size = Math.max(7, (s.cornerFontSize as number) * 0.85) * k;
      b.font = `800 ${size}px ${family}`;
      const half = b.measureText(label).width / 2;
      const off = (s.trackWidth as number) * k + size * 0.9 + half * 0.6;
      const x = Math.min(canvas.width - half - 2, Math.max(half + 2, end[0] + (dx / n) * off));
      const y = Math.min(canvas.height - size, Math.max(size, end[1] + (dy / n) * off));
      b.textAlign = 'center';
      b.textBaseline = 'middle';
      b.lineWidth = 3 * k;
      b.strokeStyle = 'rgba(0,0,0,0.75)';
      b.strokeText(label, x, y);
      b.fillStyle = s.pitColor as string;
      b.fillText(label, x, y);
    };

    /** Small "PIT IN" / "PIT OUT" text on the inside of the track. */
    const pitLabel = (b: CanvasRenderingContext2D, pct: number, label: string, across: number, nl: number) => {
      const p = locate(pct, 0, nl);
      const q = locate(pct + 0.002, 0, nl);
      let nx = -(q[1] - p[1]);
      let ny = q[0] - p[0];
      const len = Math.hypot(nx, ny) || 1;
      nx /= len;
      ny /= len;
      // Towards the centre of the map.
      if ((p[0] + nx - canvas.width / 2) ** 2 + (p[1] + ny - canvas.height / 2) ** 2 > (p[0] - canvas.width / 2) ** 2 + (p[1] - canvas.height / 2) ** 2) {
        nx = -nx;
        ny = -ny;
      }
      const k = dpr();
      family ||= getComputedStyle(root).getPropertyValue('--font') || 'sans-serif';
      b.font = `700 ${Math.max(7, (s.cornerFontSize as number) * 0.8) * k}px ${family}`;
      b.textAlign = 'center';
      b.textBaseline = 'middle';
      b.fillStyle = s.pitColor as string;
      b.fillText(label, p[0] + nx * (across + 8 * k), p[1] + ny * (across + 8 * k));
    };

    const sectorStarts = (): number[] => {
      const st = cars?.sectorTimes?.starts;
      if (st?.length) return st;
      return map?.sectors?.length ? map.sectors : (cars?.sectors ?? []);
    };

    /** Colour for each sector of the focus car's lap, or null while it has no time to show. */
    const sectorColors = (st: SectorTimes): (string | null)[] => {
      const holding = st.lapEndAgo != null && st.lapEndAgo < (s.sectorHold as number);
      return st.last.map((x, k) => {
        if (!x) return null;
        if (x.lap !== st.lap && !(holding && x.lap === st.lap - 1)) return null;
        // Against what was chosen: your session best (the delta the app keeps: against your best
        // before this one), your best ever, or the fastest anyone has driven the sector.
        const ref =
          s.sectorRef === 'allTime' ? st.allTimeBest?.[k] : s.sectorRef === 'fastest' ? st.fastest?.[k] : s.sectorRef === 'garage61' ? st.garage61?.[k] : undefined;
        // Without a Garage 61 lap (none found yet, or another car followed): your session best.
        const g61Missing = s.sectorRef === 'garage61' && ref == null;
        const delta = s.sectorRef === 'session' || s.sectorRef == null || g61Missing ? x.delta : ref != null ? x.time - ref : null;
        if (delta == null || delta < 0.001) return s.sectorBestColor as string;
        return delta <= (s.sectorMargin as number) ? (s.sectorGoodColor as string) : (s.sectorSlowColor as string);
      });
    };

    /** Between two colours (#rrggbb), `t` of the way. */
    const mix = (a: string, b: string, t: number) => {
      const p = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) || 0);
      const [x, y] = [p(a), p(b)];
      return `rgb(${x.map((v, i) => Math.round(v + (y[i] - v) * t)).join(',')})`;
    };

    /** Paints the track between two lap fractions. */
    const paintSegment = (b: CanvasRenderingContext2D, from: number, to: number, color: string, nl: number) => {
      const span = to - from;
      const steps = Math.max(2, Math.ceil(span * (mode === 'full' ? Math.max(pts.length, 200) : 240)));
      for (let l = 0; l < (mode === 'flat' ? nl : 1); l++) {
        b.beginPath();
        for (let k = 0; k <= steps; k++) {
          const p = locate(from + (span * k) / steps - (k === steps ? 1e-6 : 0), l, nl);
          if (k) b.lineTo(p[0], p[1]);
          else b.moveTo(p[0], p[1]);
        }
        b.strokeStyle = color;
        b.lineWidth = (s.trackWidth as number) * dpr();
        b.stroke();
      }
    };

    /** A corner's label. Corners known only by name (no official turn number in the track
     *  data) show their name in every mode rather than a made-up number. */
    // Numbers only when numbers are chosen: a corner without one is left unlabelled.
    const cornerText = (c: { name: string; number: number; last?: number; label?: string }) => {
      // As iRacing's map writes it when it has a letter (T10a, T10a-10b).
      const num = c.label ? `${s.cornerPrefix}${c.label}` : c.number > 0 ? `${s.cornerPrefix}${c.number}${c.last && c.last > c.number ? `-${c.last}` : ''}` : '';
      if (s.cornerLabels === 'number') return num;
      if (s.cornerLabels === 'name') return c.name || num;
      return c.name && num ? `${num} ${c.name}` : num || c.name;
    };

    /** Corner (and straight) labels, pushed outwards from the track so they don't cover cars. */
    const drawLabels = (b: CanvasRenderingContext2D, nl: number, labels: Label[]) => {
      const w = canvas.width;
      const hh = canvas.height;
      const k = dpr();
      family ||= getComputedStyle(root).getPropertyValue('--font') || 'sans-serif';
      b.font = `600 ${(s.cornerFontSize as number) * k}px ${family}`;
      b.textAlign = 'center';
      b.textBaseline = 'middle';
      labels.forEach((c, i) => {
        const mid = c.end >= c.start ? (c.start + c.end) / 2 : ((c.start + c.end + 1) / 2) % 1;
        const p = locate(mid, 0, nl);
        const q = locate(mid + 0.003, 0, nl);
        let nx = -(q[1] - p[1]);
        let ny = q[0] - p[0];
        const len = Math.hypot(nx, ny) || 1;
        nx /= len;
        ny /= len;
        if (mode === 'flat') {
          nx = 0;
          ny = i % 2 ? 1 : -1;
        } else if ((p[0] + nx - w / 2) ** 2 + (p[1] + ny - hh / 2) ** 2 < (p[0] - w / 2) ** 2 + (p[1] - hh / 2) ** 2) {
          nx = -nx;
          ny = -ny;
        }
        const off = ((s.cornerOffset as number) + (s.trackWidth as number) / 2) * k;
        const label = c.text;
        const half = b.measureText(label).width / 2 + 4 * k;
        const fh = (s.cornerFontSize as number) * k;
        // Keep labels inside the overlay.
        const x = Math.min(w - half, Math.max(half, p[0] + nx * off));
        const y = Math.min(hh - fh, Math.max(fh, p[1] + ny * off));
        if (s.cornerBackground) {
          const tw = b.measureText(label).width + 6 * k;
          const th = (s.cornerFontSize as number) * 1.45 * k;
          b.fillStyle = 'rgba(0,0,0,0.6)';
          b.beginPath();
          b.roundRect(x - tw / 2, y - th / 2, tw, th, 3 * k);
          b.fill();
        }
        b.fillStyle = s.cornerColor as string;
        b.globalAlpha = c.dim ? 0.75 : 1;
        b.fillText(label, x, y + 0.5);
        b.globalAlpha = 1;
      });
    };

    // The track with its sector colours, sector lines and pit labels: drawn again only when one of
    // them changes (a few times a lap), then copied under the cars each frame. Tracing the sector
    // colours point by point on every frame was most of the overlay's work and garbage.
    let deco: HTMLCanvasElement | null = null;
    let rejoin: PitRejoin | null = null;
    const leaders = new Map<string, CarDot>();
    const list: CarDot[] = [];
    let decoKey = '';
    let decoBase: HTMLCanvasElement | null = null;
    let g61: Garage61 | null = null;

    /** The Garage 61 reference lap's braking (red) and throttle (green) points, on the track. */
    const drawMarkers = (b: CanvasRenderingContext2D, nl: number) => {
      const marks = s.g61Markers ? g61?.reference?.markers : undefined;
      if (!marks?.length) return;
      const r = Math.max(2, (s.trackWidth as number) * 0.55) * dpr();
      for (const m of marks) {
        const p = locate(m.pct, 0, nl);
        b.beginPath();
        b.arc(p[0], p[1], r, 0, Math.PI * 2);
        b.fillStyle = (m.kind === 'brake' ? s.g61BrakeColor : s.g61ThrottleColor) as string;
        b.fill();
        b.lineWidth = 1 * dpr();
        b.strokeStyle = 'rgba(0,0,0,0.8)';
        b.stroke();
      }
    };

    const draw = () => {
      if (fitCanvas(canvas) || !base) buildBase();
      const w = canvas.width;
      const hh = canvas.height;
      const laneIds = lanes();
      const nl = Math.max(1, laneIds.length);
      const cons = s.consistencyMap && cars?.consistency?.length ? cars.consistency : null;
      const st = s.sectorPerformance && !cons ? cars?.sectorTimes : undefined;
      const colors = st ? sectorColors(st) : [];
      const marks = s.g61Markers ? (g61?.reference?.markers?.length ?? 0) + (g61?.reference?.lapTime ?? 0) : 0;
      const key = `${w}x${hh}|${nl}|${colors.join()}|${st?.starts.join() ?? ''}|${sectorStarts().join()}|${marks}|${cons?.join() ?? ''}`;
      if (!deco || key !== decoKey || decoBase !== base) {
        deco ??= document.createElement('canvas');
        // Setting the size also clears it.
        deco.width = w;
        deco.height = hh;
        const d = deco.getContext('2d')!;
        d.drawImage(base!, 0, 0);
        d.lineCap = 'butt';
        d.lineJoin = 'round';
        colors.forEach((color, i) => {
          if (color && st) paintSegment(d, st.starts[i], st.starts[i + 1] ?? 1, color, nl);
        });
        // How consistent each stretch is: steady to shaky.
        if (cons) {
          const scale = Math.max(0.01, s.consistencyScale as number);
          cons.forEach((sd, k) => {
            const share = Math.min(1, sd / scale);
            paintSegment(d, k / cons.length, (k + 1) / cons.length, mix(s.steadyColor as string, s.shakyColor as string, share), nl);
          });
        }
        drawTicks(d, nl);
        drawMarkers(d, nl);
        decoKey = key;
        decoBase = base;
      }
      g.clearRect(0, 0, w, hh);
      g.drawImage(deco, 0, 0);
      if (!cars) return;
      // Each class's leader (the lowest position), for the leader ring.
      leaders.clear();
      for (const c of cars.cars) {
        const b = leaders.get(c.cls);
        if (!b || c.pos < b.pos) leaders.set(c.cls, c);
      }
      const focus = cars.focus;
      // Your car (or the one being watched): the theme's highlight or a colour of your own.
      // The theme can give it a colour of its own for the track map (Theme → Colours).
      const mine = s.playerThemeColor === false && s.playerColor ? (s.playerColor as string) : ((t.mapPlayerOwn === true ? t.mapPlayerColor : t.playerColor) as string);
      // Focus car last so it is drawn on top (one list, reused every frame).
      list.length = 0;
      for (const c of cars.cars) if (!(s.hidePitCars && c.pit && c.i !== focus)) list.push(c);
      list.sort((a, b) => (a.i === focus ? 1 : b.i === focus ? -1 : b.pos - a.pos));
      const font = Math.max(8, (s.dotSize as number) * 1.15) * dpr();
      family ||= getComputedStyle(root).getPropertyValue('--font') || 'sans-serif';
      const fontNormal = `700 ${font}px ${family}`;
      const fontFocus = `700 ${font * 1.1}px ${family}`;
      let curFont = '';
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      // Where you would come out after a stop: a dashed ring, under the cars.
      if (s.showRejoin && rejoin?.ready && !rejoin.inPits && rejoin.ghostPct != null) {
        const me = cars.cars.find((c) => c.i === focus);
        const at = locate(rejoin.ghostPct, nl > 1 && me ? Math.max(0, laneIds.indexOf(me.cls)) : 0, nl);
        const r = (s.dotSize as number) * dpr() * (s.playerScale as number) * 1.15;
        g.save();
        g.setLineDash([3 * dpr(), 2.5 * dpr()]);
        g.lineWidth = 2 * dpr();
        g.strokeStyle = s.rejoinColor as string;
        g.beginPath();
        g.arc(at[0], at[1], r, 0, Math.PI * 2);
        g.stroke();
        g.restore();
        g.font = `800 ${Math.max(7, (s.dotSize as number) * 0.95) * dpr()}px ${family}`;
        curFont = '';
        g.fillStyle = s.rejoinColor as string;
        g.fillText('PIT', at[0], at[1] - r - 6 * dpr());
      }
      // The Garage 61 reference lap where it was at this point of your lap.
      if (s.g61Ghost && cars.ghost != null) {
        const me = cars.cars.find((c) => c.i === focus);
        const at = locate(cars.ghost, nl > 1 && me ? Math.max(0, laneIds.indexOf(me.cls)) : 0, nl);
        const r = (s.dotSize as number) * dpr() * (s.playerScale as number) * 0.95;
        g.globalAlpha = 0.55;
        g.beginPath();
        g.arc(at[0], at[1], r, 0, Math.PI * 2);
        g.fillStyle = s.g61GhostColor as string;
        g.fill();
        g.globalAlpha = 1;
        g.lineWidth = 1.5 * dpr();
        g.strokeStyle = s.g61GhostColor as string;
        g.stroke();
      }
      for (const c of list) {
        const isFocus = c.i === focus;
        const at = locate(c.p, nl > 1 ? Math.max(0, laneIds.indexOf(c.cls)) : 0, nl);
        const x = at[0];
        const y = at[1];
        const r = (s.dotSize as number) * dpr() * (isFocus ? (s.playerScale as number) : 1);
        g.globalAlpha = s.dimPitCars && c.pit ? 0.4 : 1;
        g.beginPath();
        g.arc(x, y, r, 0, Math.PI * 2);
        g.fillStyle = isFocus ? mine : s.colorBy === 'single' ? (s.carColor as string) : c.c;
        g.fill();
        g.lineWidth = 1.5 * dpr();
        g.strokeStyle = c.off ? (t.warnColor as string) : 'rgba(0,0,0,0.85)';
        g.stroke();
        if (s.leaderRing && leaders.get(c.cls) === c) {
          g.beginPath();
          g.arc(x, y, r + 2.5 * dpr(), 0, Math.PI * 2);
          g.strokeStyle = '#ffffff';
          g.lineWidth = 1.5 * dpr();
          g.stroke();
        }
        const label = s.label === 'number' ? c.n : s.label === 'position' ? String(c.pos) : s.label === 'classPosition' ? String(c.cpos) : '';
        if (label) {
          const f = isFocus ? fontFocus : fontNormal;
          if (curFont !== f) {
            g.font = f;
            curFont = f;
          }
          g.fillStyle = isFocus ? onColor(mine) : s.colorBy === 'single' ? onColor(s.carColor as string) : onColor(c.c);
          g.fillText(label, x, y + 0.5);
        }
      }
      g.globalAlpha = 1;
      drawFlags(nl, laneIds);
    };

    /** A flag on a pole planted where it happened: yellow, or black with an orange disc (meatball). */
    const placed: [number, number, string][] = [];
    const drawFlags = (nl: number, laneIds: string[]) => {
      const marks = cars?.flags;
      if (!marks?.length) return;
      const k = dpr();
      const size = (s.flagSize as number) * k;
      const fw = size;
      const fh = size * 0.68;
      const pole = size * 1.15;
      placed.length = 0;
      for (const m of marks) {
        if (m.k === 'yellow' ? s.showYellowFlags === false : s.showMeatballFlags === false) continue;
        const car = cars?.cars.find((c) => c.i === m.i);
        let [x, y] = locate(m.p, nl > 1 && car ? Math.max(0, laneIds.indexOf(car.cls)) : 0, nl);
        // One flag of a kind per place (a pile-up), the other kind beside it.
        if (placed.some(([px, py, kind]) => kind === m.k && Math.hypot(px - x, py - y) < size)) continue;
        while (placed.some(([px, py]) => Math.abs(px - x) < fw && Math.abs(py - y) < size)) x += fw + 2 * k;
        placed.push([x, y, m.k]);
        const top = y - pole;
        g.save();
        g.shadowColor = 'rgba(0,0,0,0.85)';
        g.shadowBlur = 4 * k;
        // Pole: white over a dark edge, so it shows on any track colour.
        g.lineCap = 'round';
        g.strokeStyle = '#000';
        g.lineWidth = Math.max(3, size / 5);
        g.beginPath();
        g.moveTo(x, y);
        g.lineTo(x, top);
        g.stroke();
        g.shadowBlur = 0;
        g.strokeStyle = '#fff';
        g.lineWidth = Math.max(1.5, size / 10);
        g.stroke();
        g.shadowBlur = 4 * k;
        g.fillStyle = '#000';
        g.fillRect(x - k, top - k, fw + 2 * k, fh + 2 * k);
        g.shadowBlur = 0;
        g.fillStyle = m.k === 'yellow' ? '#ffd400' : '#000';
        g.fillRect(x, top, fw, fh);
        if (m.k === 'repair') {
          g.strokeStyle = '#fff';
          g.lineWidth = Math.max(1, size / 16);
          g.strokeRect(x, top, fw, fh);
          g.fillStyle = '#ff7a00';
          g.beginPath();
          g.arc(x + fw / 2, top + fh / 2, fh * 0.32, 0, Math.PI * 2);
          g.fill();
        }
        g.fillStyle = '#fff';
        g.strokeStyle = '#000';
        g.lineWidth = 1.5 * k;
        g.beginPath();
        g.arc(x, y, Math.max(2, size / 7), 0, Math.PI * 2);
        g.fill();
        g.stroke();
        g.restore();
      }
    };

    new ResizeObserver(() => {
      base = null;
      draw();
    }).observe(canvas);

    return {
      update(topic, data) {
        if (topic === 'trackmap') {
          map = data as TrackMap;
          base = null;
          const recording = (s.style as string) === 'full' && !map.points?.length;
          show(note, recording);
          text(
            note,
            map.building
              ? `Mapping the track from the cars on it… ${Math.round(map.progress * 100)}%`
              : map.recording
                ? `Recording track outline… ${Math.round(map.progress * 100)}%`
                : 'Drive one clean lap (from anywhere) to record the track outline',
          );
        } else if (topic === 'pitrejoin') {
          rejoin = data as PitRejoin;
          return;
        } else if (topic === 'garage61') {
          g61 = data as Garage61;
        } else if (topic === 'cars') {
          const prev = lanes().join();
          cars = data as Cars;
          if (mode === 'flat' && lanes().join() !== prev) base = null;
        }
        draw();
      },
    };
  },
};
