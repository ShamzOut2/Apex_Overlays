import { h, text, toggle, steady } from '../lib/dom';
import { fieldIcon } from '../lib/fieldIcons';
import type { OverlayDef } from '../lib/overlay';
import { FIELD_LABELS, fieldValue, flagKind, headerFields, incidentColorSettings, incidentField, lapSettings, type TimedLaps } from '../lib/sessionFields';
import { enabledColumns } from '../lib/settings';
import type { Session } from '../lib/types';

export const session: OverlayDef = {
  kind: 'session',
  designs: true,
  cpu: 'low',
  name: 'Session info',
  description: 'Track & air temperature (with trend), wetness, rain, wind, sky, time remaining, sim clock, SOF, incidents and flags. Pick and order any fields.',
  topics: ['session'],
  size: [900, 52],
  settings: [
    { key: 'fields', label: 'Fields', type: 'columns', ...headerFields(['session', 'time', 'clock', 'trackTemp', 'airTemp', 'wetness', 'rain', 'wind', 'sof', 'incidents']), group: 'Fields' },
    { key: 'layout', label: 'Layout', type: 'select', default: 'bar', options: [['bar', 'Horizontal bar'], ['stack', 'Vertical list']], group: 'Layout' },
    { key: 'showLabels', label: 'Show labels', type: 'bool', default: true, group: 'Layout' },
    { key: 'showIcons', label: 'Show icons', type: 'bool', default: true, group: 'Layout', help: 'A small icon for each field, beside its label (or its value without labels)' },
    { key: 'clock24', label: '24-hour clock', type: 'bool', default: true, group: 'Format' },
    ...lapSettings('Format', undefined, 'fields'),
    { key: 'showTempTrend', label: 'Track temperature trend arrow', type: 'bool', default: true, group: 'Format' },
    ...incidentColorSettings('Colours', 'fields'),
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('session-info', `layout-${s.layout}`);
    const cells: Record<string, HTMLElement> = {};
    const items: Record<string, HTMLElement> = {};
    for (const id of enabledColumns(s.fields)) {
      const item = h('div', `item f-${id}`);
      const icon = s.showIcons !== false ? fieldIcon(id) : null;
      const v = h('div', 'value');
      if (s.showLabels) {
        const label = h('div', 'label');
        if (icon) label.append(icon);
        label.append(FIELD_LABELS[id] ?? id);
        item.append(label, v);
      } else {
        // No label: the icon beside the value.
        const row = h('div', 'value-row');
        if (icon) row.append(icon);
        row.append(v);
        item.append(row);
      }
      root.append(item);
      cells[id] = v;
      items[id] = item;
    }
    return {
      update(topic, data) {
        if (topic !== 'session') return;
        const d = data as Session;
        const u = ctx.units;
        for (const [id, el] of Object.entries(cells)) {
          // The incident count in its colour (how close it is to the next limit).
          if (id === 'incidents') {
            incidentField(el, d, s);
            continue;
          }
          text(el, fieldValue(id, d, u, { clock24: s.clock24 as boolean, tempTrend: s.showTempTrend as boolean, timedLaps: s.timedLaps as TimedLaps, estDecimals: s.estDecimals as number, lengthSeparator: s.raceLengthSeparator as string }) || '–');
        }
        if (cells.wetness) {
          toggle(cells.wetness, 'wet', d.wetness >= 4);
          toggle(cells.wetness, 'damp', d.wetness === 2 || d.wetness === 3);
        }
        if (cells.flags) cells.flags.dataset.flag = flagKind(d);
        // Each item keeps the widest it has been: the ones after it do not shift as a value
        // gets narrower.
        for (const it of Object.values(items)) steady(it);
      },
    };
  },
};
