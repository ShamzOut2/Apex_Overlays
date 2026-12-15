// Dive-bomb alert: while you brake for a corner, the car close behind is closing so fast it
// cannot stop behind you. Warned before you turn in, so you can leave room or defend.

import { h, show, style, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { DiveAlert, Spotter, Status } from '../lib/types';

/** How early it warns: the closing speed (m/s) and time to reach you (s) it takes. */
const SENSITIVITY: Record<string, [number, number]> = { early: [4, 2.0], normal: [6, 1.5], late: [8, 1.0] };

export const diveAlert: OverlayDef = {
  kind: 'diveAlert',
  since: '2.0.2',
  cpu: 'low',
  name: 'Dive-bomb alert',
  description:
    'Warns while you brake for a corner if the car close behind is closing so fast it cannot stop behind you, before you turn in: leave room or defend instead of being hit.',
  topics: ['spotter', 'status'],
  rates: { spotter: 30 },
  size: [280, 90],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    {
      key: 'sensitivity',
      label: 'Warn',
      type: 'select',
      default: 'normal',
      options: [
        ['early', 'Early (a car closing at all fast)'],
        ['normal', 'Normal'],
        ['late', 'Late (only a car that will surely hit you)'],
      ],
      group: 'Behaviour',
      help: 'How fast the car behind must be closing, and how soon it would reach you, for a warning',
    },
    { key: 'showDetails', label: 'How far back and how fast it is closing', type: 'bool', default: true, group: 'What to show' },
    { key: 'beep', label: 'A beep with the warning', type: 'bool', default: false, group: 'Behaviour', help: 'From this overlay’s window (in OBS too, if it captures overlay audio)' },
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
    },
    { key: 'warnColor', label: 'Warning', type: 'color', default: '#ffb020', group: 'Colours' },
    { key: 'dangerColor', label: 'Danger', type: 'color', default: '#ff3b3b', group: 'Colours' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('dive-alert');
    root.classList.toggle('modern', (s.look ?? 'modern') === 'modern');
    style(root, '--dv-warn', s.warnColor as string);
    style(root, '--dv-danger', s.dangerColor as string);
    const arrow = h('div', 'dv-arrow');
    arrow.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6-6 6 6"/><path d="M6 16l6-6 6 6"/></svg>';
    const title = h('div', 'dv-title');
    const detail = h('div', 'dv-detail');
    const words = h('div', 'dv-words');
    words.append(title, detail);
    root.append(arrow, words);
    show(detail, s.showDetails !== false);
    const [minClosing, maxTtc] = SENSITIVITY[s.sensitivity as string] ?? SENSITIVITY.normal;
    let editing = false;
    let was = false;
    let audio: AudioContext | null = null;

    const beep = (danger: boolean) => {
      if (!s.beep) return;
      try {
        audio ??= new AudioContext();
        const o = audio.createOscillator();
        const g = audio.createGain();
        o.frequency.value = danger ? 1100 : 820;
        g.gain.value = 0.12;
        o.connect(g).connect(audio.destination);
        o.start();
        o.stop(audio.currentTime + 0.12);
      } catch {
        /* No sound here. */
      }
    };

    const draw = (a: DiveAlert | null) => {
      const on = !!a;
      toggle(root, 'dv-on', on);
      toggle(root, 'dv-danger', a?.level === 'danger');
      if (!a) {
        was = false;
        return;
      }
      if (!was) beep(a.level === 'danger');
      was = true;
      text(title, a.level === 'danger' ? 'CAR DIVING — LEAVE ROOM' : 'CAR CLOSING FAST BEHIND');
      text(detail, `${Math.round(a.gap)} m back · closing ${Math.round(a.closing * 3.6)} km/h`);
    };

    return {
      update(topic, data) {
        if (topic === 'status') {
          editing = !!(data as Status).editMode;
          draw(editing ? { idx: 0, gap: 14, closing: 9, timeToContact: 0.9, level: 'danger' } : null);
          return;
        }
        if (editing) return;
        const d = (data as Spotter).dive ?? null;
        draw(d && d.closing >= minClosing && d.timeToContact <= maxTtc ? d : null);
      },
    };
  },
};
