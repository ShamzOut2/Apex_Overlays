import { h } from '../lib/dom';
import { smoothnessSetting, type OverlayDef } from '../lib/overlay';
import type { G61Reference, Garage61, Player } from '../lib/types';
import { inputTrace, TRACE_SETTINGS } from './inputTrace';

/** The input trace on its own, to place apart from the pedal bars and wheel. */
export const inputGraph: OverlayDef = {
  kind: 'inputGraph',
  cpu: 'high',
  fill: true,
  name: 'Input graph',
  description:
    'The scrolling throttle, brake and clutch trace on its own, so it can sit anywhere on screen. Switch the graph off in Driver inputs if you use this instead.',
  topics: ['player'],
  smooth: 'player',
  extraTopics: (v) => (v.g61Trace ? (['garage61'] as const) : []),
  size: [360, 110],
  regions: [['.trace', 'traceSeconds']],
  settings: [
    smoothnessSetting('Trace', 'the trace'),
    ...TRACE_SETTINGS,
    { key: 'showClutch', label: 'Clutch', type: 'bool', default: true, group: 'Trace' },
    { key: 'background', label: 'Darker background behind the graph', type: 'bool', default: true, group: 'Look' },
    { key: 'throttleColor', label: 'Throttle', type: 'color', default: '#3ddc84', group: 'Colours' },
    { key: 'brakeColor', label: 'Brake', type: 'color', default: '#ff4d4d', group: 'Colours' },
    { key: 'clutchColor', when: (v) => v.showClutch !== false, label: 'Clutch', type: 'color', default: '#4da3ff', group: 'Colours' },
    { key: 'absColor', when: (v) => v.absHighlight !== false, label: 'ABS', type: 'color', default: '#ffd84d', group: 'Colours' },
    { key: 'steeringColor', when: (v) => v.traceSteering === true, label: 'Steering', type: 'color', default: '#e6e9ef', group: 'Colours' },
  ],
  commonDefaults: { hideWhenNotDriving: true },
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('input-graph');
    root.classList.toggle('plain', !s.background);
    const canvas = h('canvas', 'trace');
    root.append(canvas);
    let g61Ref: G61Reference | null = null;
    const trace = inputTrace(canvas, s, () => !!s.showClutch, () => g61Ref);
    return {
      update(topic, data) {
        if (topic === 'garage61') {
          g61Ref = (data as Garage61).reference;
          return;
        }
        if (topic === 'player') trace.push(data as Player);
      },
    };
  },
};
