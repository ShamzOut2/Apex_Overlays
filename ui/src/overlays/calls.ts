// Strategy calls: the race engineer's figures on screen, a line each: undercut, where you would
// rejoin if you stopped now, fuel saving, the tyre call in the rain, the next stop and driver
// change. Lines with nothing to say are left out; with none at all, the overlay is hidden.

import { h, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Engineer, Status } from '../lib/types';

const SAMPLE: Engineer = {
  connected: true, race: true, lap: 12,
  undercut: [{ kind: 'undercut', car: { idx: 2, number: '12', name: 'Jules Moreau', className: 'GT3', classColor: '#ff5888', gap: 0.9, notes: [] }, margin: 0.6 }],
  rejoin: { loss: 31.4, at: 0.12, corner: 'T2 Raidillon', around: [{ idx: 5, number: '118', name: 'Emma Clarke', className: 'GT3', classColor: '#ff5888', gap: 1.4, notes: [] }], faster: [{ idx: 1, number: '6', name: 'Laurens Vanthoor', className: 'GTP', classColor: '#ffda59', gap: -6, notes: [] }, 8] },
  opponents: [],
  coach: { lapTime: null, corner: '', loss: 0, vs: '' },
  fuelSave: { savePerLap: 0.12, liftPerLap: 0.6, corners: ['T1 La Source', 'T18 Bus Stop'] },
  weather: { call: 'wetsSoon', laps: null, wetness: 3, trend: 'wetting', onWets: false },
  stint: { available: true, stops: 1, lapsPerStint: 21, nextStopLap: 14, nextDriver: '', changeDue: false },
  risk: [],
  incident: null,
  facts: { position: 8, classPosition: 3, classCars: 10, ahead: null, behind: null, aheadTrend: null, behindTrend: null, lastLap: 138.2, bestLap: 137.6, incidents: 2, incidentLimit: 17, lapsLeft: 9, timeLeft: 720, fuelLaps: 6.2, fuelToAdd: 12, fuelAtFinish: -7.5, fuelPerLap: 2.66, tank: 106 },
};

const WEATHER: Record<string, string> = { wets: 'Box for wets', slicks: 'Box for slicks', wetsSoon: 'Wets soon: the track is getting wetter', slicksSoon: 'Slicks soon: the track is drying' };

export const calls: OverlayDef = {
  kind: 'calls',
  since: '2.3.0',
  cpu: 'low',
  name: 'Strategy calls',
  description: 'The race engineer’s figures on screen: an undercut on the car ahead, where you would rejoin if you pitted now (and any faster car arriving), how much fuel to save and where to lift, the tyre call in the rain, and the next stop and driver change. Hidden while there is nothing to say.',
  topics: ['engineer', 'status'],
  size: [380, 150],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    { key: 'showUndercut', label: 'Undercut', type: 'bool', default: true, group: 'What to show' },
    { key: 'showRejoin', label: 'Where I would rejoin', type: 'bool', default: true, group: 'What to show' },
    { key: 'showFuel', label: 'Fuel saving', type: 'bool', default: true, group: 'What to show' },
    { key: 'showWeather', label: 'Tyre call in the rain', type: 'bool', default: true, group: 'What to show' },
    { key: 'showStint', label: 'Next stop and driver change', type: 'bool', default: true, group: 'What to show' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('calls');
    const list = h('div', 'cl-list');
    root.append(list);
    let editing = false;
    const line = (tag: string, body: string, cls = '') => {
      const r = h('div', `cl-row ${cls}`);
      r.append(h('span', 'cl-tag', tag), h('span', 'cl-body', body));
      return r;
    };
    const draw = (d: Engineer) => {
      const rows: HTMLElement[] = [];
      const u = d.undercut.find((x) => x.kind === 'undercut' && x.car);
      const cover = d.undercut.find((x) => x.kind === 'cover' && x.car && x.margin < 0);
      if (s.showUndercut !== false && u?.car) rows.push(line('UNDERCUT', `On #${u.car.number} ${u.car.name}: pit now, out ~${Math.abs(u.margin).toFixed(1)}s ${u.margin >= 0 ? 'ahead' : 'behind'}`, u.margin >= 0 ? 'good' : ''));
      else if (s.showUndercut !== false && cover?.car) rows.push(line('COVER', `#${cover.car.number} ${cover.car.name} could undercut you`, 'warn'));
      const r = d.rejoin;
      if (s.showRejoin !== false && r.at != null) {
        const near = r.around[0];
        const where = near ? `${near.gap > 0 ? 'behind' : 'ahead of'} #${near.number} ${near.name}` : 'in clear air';
        rows.push(line('REJOIN', `${where}${r.corner ? ` at ${r.corner}` : ''}${r.faster ? ` · ${r.faster[0].className} #${r.faster[0].number} ${Math.round(r.faster[1])}s later` : ''} (stop ${Math.round(r.loss)}s)`));
      }
      if (s.showFuel !== false && d.fuelSave) {
        // The saving that would cut a stop: one stop left, none; more, one fewer.
        const imp = ctx.units === 'imperial';
        const save = imp ? `${(d.fuelSave.savePerLap / 3.785).toFixed(3)} gal` : `${d.fuelSave.savePerLap.toFixed(2)} L`;
        const where = d.fuelSave.corners.slice(0, 2).join(', ');
        rows.push(line('FUEL', `Save ${save}/lap ${(d.stint.stops ?? 0) <= 1 ? 'to skip the stop' : 'to save a stop'}: lift ${d.fuelSave.liftPerLap.toFixed(1)}s a lap${where ? ` into ${where}` : ''}`, 'warn'));
      }
      if (s.showWeather !== false && d.weather.call) rows.push(line('TYRES', WEATHER[d.weather.call], d.weather.call.endsWith('Soon') ? '' : 'warn'));
      if (s.showStint !== false && d.stint.available && d.stint.stops) rows.push(line('STOP', `${d.stint.stops} to go${d.stint.nextStopLap != null ? ` · next on lap ${d.stint.nextStopLap}` : ''}${d.stint.nextDriver ? ` · ${d.stint.nextDriver} next` : ''}`, d.stint.changeDue ? 'warn' : ''));
      list.replaceChildren(...rows);
      toggle(root, 'auto-hidden', !rows.length);
    };
    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          if (editing) draw(SAMPLE);
          return;
        }
        if (!editing) draw(data as Engineer);
      },
    };
  },
};
