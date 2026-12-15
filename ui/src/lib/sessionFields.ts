// Session detail fields shared by the Session info overlay and the
// customisable headers of the relative and standings.

import * as f from './format';
import { columnOn, columns, type ColumnDef, type SettingDef } from './settings';
import type { Session } from './types';

export const SESSION_FIELDS: ColumnDef[] = [
  { id: 'sessionType', label: 'Session type', info: 'Practice, Qualifying, Race, Warmup…' },
  { id: 'session', label: 'Session name', info: 'The session’s own name, as the game gives it.' },
  { id: 'track', label: 'Track', info: 'Track name.' },
  { id: 'time', label: 'Time / laps left', info: 'Time left in timed sessions, laps left in lap races.' },
  { id: 'lap', label: 'Leader lap', info: 'The leader’s lap, with the race length (Lap count in timed races sets how timed races show it).' },
  { id: 'estLaps', label: 'Estimated laps', info: 'Laps left in a timed session, estimated from the time left and the lap times.' },
  { id: 'clock', label: 'Time of day', info: 'The time of day in the sim.' },
  { id: 'trackTemp', label: 'Track temp', info: 'Track surface temperature.' },
  { id: 'airTemp', label: 'Air temp', info: 'Air temperature.' },
  { id: 'wetness', label: 'Track wetness', info: 'How wet the surface is (dry, damp, wet…).' },
  { id: 'trackState', label: 'Track state', info: 'Rubber on the track: clean, low usage, moderate…' },
  { id: 'rain', label: 'Rain', info: 'Rain falling now.' },
  { id: 'declared', label: 'Declared wet', info: 'Whether the session has been declared wet.' },
  { id: 'skies', label: 'Sky', info: 'Cloud cover.' },
  { id: 'wind', label: 'Wind', info: 'Wind speed and direction.' },
  { id: 'humidity', label: 'Humidity', info: 'Relative humidity.' },
  { id: 'sof', label: 'Strength of field — SOF', info: 'The field’s strength of field (from iRatings).' },
  { id: 'cars', label: 'Cars', info: 'Cars in the session.' },
  { id: 'incidents', label: 'Incidents — INC', info: 'Your incident points, against the limit when there is one.' },
  { id: 'flags', label: 'Flags', info: 'The flag out now (yellow, blue, white…).' },
  { id: 'league', label: 'League name', info: 'The league’s name, from the League builder.' },
  { id: 'g61Best', label: 'Garage 61 best', info: 'Your best lap here on Garage 61 (this car and track).' },
  { id: 'g61Optimal', label: 'Garage 61 optimal', info: 'Your optimal lap here on Garage 61: your best sectors put together.' },
  { id: 'g61Team', label: 'Garage 61 team best', info: 'The fastest lap here in your Garage 61 teams: the target.' },
];

/** Friendly session type: iRacing reports e.g. "Lone Qualify" or "Offline Testing". */
export function sessionType(d: Session): string {
  const t = (d.sessionType || '').toLowerCase();
  if (t.includes('qualify')) return 'Qualifying';
  if (t.includes('warm')) return 'Warmup';
  if (t.includes('test')) return 'Testing';
  if (t.includes('heat')) return 'Heat';
  if (t.includes('race')) return 'Race';
  if (t.includes('practice')) return 'Practice';
  return d.sessionType || '';
}

export const FIELD_LABELS: Record<string, string> = {
  sessionType: 'SESSION',
  track: 'TRACK',
  session: 'SESSION',
  time: 'REMAINING',
  lap: 'LAP',
  estLaps: 'EST. LAPS',
  clock: 'TIME',
  trackTemp: 'TRACK',
  airTemp: 'AIR',
  wetness: 'SURFACE',
  trackState: 'TRACK STATE',
  rain: 'RAIN',
  declared: 'DECLARED WET',
  skies: 'SKY',
  wind: 'WIND',
  humidity: 'HUMIDITY',
  sof: 'SOF',
  cars: 'CARS',
  incidents: 'INC',
  flags: 'FLAG',
  league: 'LEAGUE',
  g61Best: 'G61 BEST',
  g61Optimal: 'G61 OPTIMAL',
  g61Team: 'G61 TEAM',
};

/** Columns-type setting for picking and ordering header fields. */
export const headerFields = (on: string[]) => columns(SESSION_FIELDS, on);

export type TimedLaps = 'infinity' | 'estimate' | 'length' | 'count';

/** Settings for the lap count in timed sessions and the estimated laps left (headers and the
 *  session overlay). */
export function lapSettings(group: string, when: (v: Record<string, unknown>) => boolean = () => true, fieldsKey = 'headerFields'): SettingDef[] {
  return [
    {
      key: 'timedLaps',
      when,
      label: 'Lap count in timed races',
      type: 'select',
      default: 'infinity',
      options: [
        ['infinity', 'Lap 12/∞'],
        ['estimate', 'Lap 12/~24 (estimated laps)'],
        ['length', 'Lap 6/12.89 (race length in laps at the leader’s pace)'],
        ['count', 'Lap 12'],
      ],
      group,
    },
    {
      key: 'raceLengthSeparator',
      when: (v) => when(v) && v.timedLaps === 'length',
      label: 'Between the lap and the race length',
      type: 'text',
      default: '/',
      group,
      help: 'Any character or text, e.g. / or - or “of”',
    },
    {
      key: 'estDecimals',
      when: (v) => when(v) && (columnOn(v, 'estLaps', fieldsKey) || v.timedLaps === 'length'),
      label: 'Estimated laps: decimals',
      type: 'number',
      default: 1,
      min: 0,
      max: 3,
      group,
      help: 'Estimated laps left (the time left over your lap time) and the race length (Lap 6-12.89), in timed sessions',
    },
  ];
}

export interface FieldOpts {
  clock24?: boolean;
  tempTrend?: boolean;
  /** Short forms suit compact headers ("42:10", "SOF 2.3k"). */
  compact?: boolean;
  /** Timed races: show the lap as "12/∞", "12/~24" (estimated) or just "12" (iRacing may
   *  report a lap cap like 50). */
  timedLaps?: TimedLaps;
  /** Decimals of the estimated laps left. */
  estDecimals?: number;
  /** Between the lap and the race length ("6/12.89"). */
  lengthSeparator?: string;
}

/** Display value of a field; '' when there is nothing to show. */
export function fieldValue(id: string, d: Session, u: f.Units, o: FieldOpts = {}): string {
  switch (id) {
    case 'sessionType':
      return sessionType(d);
    case 'session':
      return d.sessionName || d.sessionType || '';
    case 'track':
      return d.trackName + (d.trackConfig && !o.compact ? ` – ${d.trackConfig}` : '');
    case 'time':
      // A lap race (even one with a time cap) counts down its laps; a timed one its time.
      if (d.lapsRemain != null && (d.limitedBy === 'laps' || d.timeRemain == null)) return `${d.lapsRemain} ${d.lapsRemain === 1 ? 'lap' : 'laps'}`;
      return d.timeRemain != null ? f.duration(d.timeRemain) : '';
    case 'lap': {
      if (!d.leaderLap) return '';
      // In a timed race the lap count is open-ended even if iRacing reports a lap cap.
      const timed = o.timedLaps ?? 'infinity';
      const total =
        d.limitedBy === 'laps' && d.lapsTotal
          ? `/${d.lapsTotal}`
          : d.timeTotal != null
          ? timed === 'estimate' && d.estLapsTotal != null
            ? `/~${d.estLapsTotal}`
            : timed === 'length' && d.estRaceLaps != null
              ? `${o.lengthSeparator ?? '/'}${d.estRaceLaps.toFixed(o.estDecimals ?? 1)}`
              : timed === 'count'
              ? ''
              : '/∞'
          : d.lapsTotal
            ? `/${d.lapsTotal}`
            : '';
      return `${o.compact ? 'Lap ' : ''}${d.leaderLap}${total}`;
    }
    case 'estLaps':
      // A lap race knows its laps: nothing to estimate.
      return d.estLapsLeft == null || d.limitedBy === 'laps' ? '' : `~${d.estLapsLeft.toFixed(o.estDecimals ?? 1)}${o.compact ? ' laps' : ''}`;
    case 'clock':
      return f.clock(d.timeOfDay, o.clock24 ?? true);
    case 'trackTemp': {
      const trend = o.tempTrend !== false && Math.abs(d.trackTempDelta) >= 0.3 ? (d.trackTempDelta > 0 ? ' ▲' : ' ▼') : '';
      return `${o.compact ? 'Track ' : ''}${f.temp(d.trackTemp, u)}${trend}`;
    }
    case 'airTemp':
      return `${o.compact ? 'Air ' : ''}${f.temp(d.airTemp, u)}`;
    case 'wetness':
      return d.wetnessLabel;
    case 'trackState':
      return trackState(d.trackState, o.compact);
    case 'rain':
      return d.precipitation > 0 ? `${o.compact ? 'Rain ' : ''}${Math.round(d.precipitation * 100)}%` : o.compact ? '' : 'None';
    case 'declared':
      return o.compact ? (d.declaredWet ? 'Declared wet' : '') : d.declaredWet ? 'Yes' : 'No';
    case 'skies':
      return d.skies;
    case 'wind':
      return `${o.compact ? 'Wind ' : ''}${Math.round(f.speed(d.windSpeed, u))} ${f.speedUnit(u)} ${f.compass(d.windDir)}`;
    case 'humidity':
      return `${o.compact ? 'Hum ' : ''}${Math.round(d.humidity * 100)}%`;
    case 'sof':
      return d.sof ? `${o.compact ? 'SOF ' : ''}${f.sof(d.sof)}` : '';
    case 'cars':
      return `${d.numCars}${o.compact ? ' cars' : ''}`;
    case 'incidents':
      return incidentText(d.incidents, d.incidentLimits ?? (d.incidentLimit ? [d.incidentLimit] : []));
    case 'flags':
      return d.flags.map((x) => x.replace(/([A-Z])/g, ' $1').toLowerCase()).join(', ');
    case 'league':
      return d.league ?? '';
    case 'g61Best':
      return d.g61Best != null ? f.lapTime(d.g61Best) : '';
    case 'g61Optimal':
      return d.g61Optimal != null ? f.lapTime(d.g61Optimal) : '';
    case 'g61Team':
      return d.g61Team != null ? f.lapTime(d.g61Team) : '';
    default:
      return '';
  }
}

/** iRacing's rubber state in sentence case ("Moderately high usage"); compact headers get
 *  a short form ("Rubber: mod. high"). */
export function trackState(raw: string | undefined, compact = false): string {
  const t = (raw ?? '').trim().toLowerCase();
  if (!t) return '';
  if (compact) {
    const short = t.replace('moderately', 'mod.').replace(/\s*usage$/, '');
    return `Rubber: ${short}`;
  }
  return t.charAt(0).toUpperCase() + t.slice(1);
}

/** Incident limits still ahead of `now`: the ones already reached drop out. */
export function limitsAhead(now: number, limits: number[]): number[] {
  return limits.filter((l) => l > now);
}

/** "9x / 10x / 20x": incidents now, then each limit still ahead. */
export function incidentText(now: number, limits: number[]): string {
  return [`${now}x`, ...limitsAhead(now, limits).map((l) => `${l}x`)].join(' / ');
}

/** How close `now` is to the next limit, counted from the last one reached (or 0): under half
 *  way 'ok', under three quarters 'warn', else 'bad'; past every limit 'bad'; '' when there are
 *  none. */
export function incidentTone(now: number, limits: number[]): 'ok' | 'warn' | 'bad' | '' {
  if (!limits.length) return '';
  const next = limitsAhead(now, limits)[0];
  if (next == null) return 'bad';
  const reached = limits.filter((l) => l <= now);
  const prev = reached.length ? reached[reached.length - 1] : 0;
  const share = (now - prev) / (next - prev);
  return share < 0.5 ? 'ok' : share < 0.75 ? 'warn' : 'bad';
}

/**
 * The incident colours (green, orange, red), for a field list kept under `fieldsKey`: how
 * far the count is from the last limit reached to the next one (under 50%, under 75%, the
 * rest), starting again at each limit.
 */
export function incidentColorSettings(group: string, fieldsKey: string, when: (v: Record<string, unknown>) => boolean = () => true): SettingDef[] {
  const on = (v: Record<string, unknown>) => when(v) && columnOn(v, 'incidents', fieldsKey);
  const colored = (v: Record<string, unknown>) => on(v) && v.incColors !== false;
  return [
    { key: 'incColors', when: on, label: 'Colour the incident count', type: 'bool', default: true, group, help: 'By how close it is to the next limit (a penalty or the disqualification), counted from the last one reached: green under half way, orange to three quarters, red after; it starts again at each limit' },
    { key: 'incColorOk', when: colored, label: 'Incidents: under 50% of the way', type: 'color', default: '#3ddc84', group },
    { key: 'incColorWarn', when: colored, label: 'Incidents: 50% to 74%', type: 'color', default: '#ff9f1a', group },
    { key: 'incColorBad', when: colored, label: 'Incidents: 75% and over', type: 'color', default: '#ff4d4d', group },
  ];
}

/**
 * The incidents field into `el`: the count in its colour (see incidentColorSettings), then the
 * limits still ahead ("9x / 17x / 25x"). Drawn again only when something changed.
 */
export function incidentField(el: HTMLElement, d: Session, s: Record<string, unknown>) {
  const limits = d.incidentLimits ?? (d.incidentLimit ? [d.incidentLimit] : []);
  const now = d.incidents;
  const tone = s.incColors === false ? '' : incidentTone(now, limits);
  const color = tone === 'ok' ? s.incColorOk : tone === 'warn' ? s.incColorWarn : tone === 'bad' ? s.incColorBad : '';
  const key = `${now}|${limits.join(',')}|${color}`;
  if (el.dataset.inc === key) return;
  el.dataset.inc = key;
  const count = document.createElement('span');
  count.className = 'inc-count';
  count.textContent = `${now}x`;
  if (color) count.style.color = color as string;
  const rest = limitsAhead(now, limits).map((l) => ` / ${l}x`).join('');
  el.replaceChildren(count, rest);
}

/** Data attribute used to colour the flags field. */
export function flagKind(d: Session): string {
  const fl = d.flags;
  if (fl.includes('red')) return 'red';
  if (fl.some((x) => x.startsWith('yellow') || x.startsWith('caution'))) return 'yellow';
  if (fl.includes('blue')) return 'blue';
  if (fl.includes('white')) return 'white';
  if (fl.includes('checkered')) return 'checkered';
  if (fl.includes('green')) return 'green';
  return '';
}
