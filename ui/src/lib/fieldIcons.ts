// Icons for the session details (headers of the relative and standings, the session info
// overlay): line drawings in the text's colour, one per field.

import { h } from './dom';

const P = (d: string) => d;

/** Each field's icon: the inside of a 24 x 24 SVG drawn with lines (round ends). */
const ICONS: Record<string, string> = {
  // A flag on a pole: the kind of session.
  sessionType: P('<path d="M5 21V4"/><path d="M5 4h11l-2 4 2 4H5"/>'),
  // A label.
  session: P('<path d="M3 12V5a2 2 0 0 1 2-2h7l9 9-9 9-9-9z"/><circle cx="8" cy="8" r="1.4"/>'),
  // A circuit, with its start line.
  track: P('<path d="M5 18.5h11a3.5 3.5 0 0 0 1-6.9l-4.6-1.3a2 2 0 0 1 .6-3.9H18a2 2 0 0 0 0-4H8a4 4 0 0 0-4 4v9.6a2.5 2.5 0 0 0 1 2z"/><path d="M9 16v5"/>'),
  // An hourglass: what is left.
  time: P('<path d="M6 3h12M6 21h12"/><path d="M7 3c0 5 10 5 10 9s-10 4-10 9"/><path d="M17 3c0 5-10 5-10 9s10 4 10 9"/>'),
  // A lap: an arrow round a loop.
  lap: P('<path d="M20 12a8 8 0 1 1-2.3-5.7"/><path d="M20 4v4h-4"/>'),
  // The laps left, estimated: a loop with a question of time.
  estLaps: P('<path d="M20 12a8 8 0 1 1-2.3-5.7"/><path d="M20 4v4h-4"/><path d="M12 8v4l2.5 1.5"/>'),
  // A clock.
  clock: P('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>'),
  // A thermometer over the road.
  trackTemp: P('<path d="M10 14.5V5a2 2 0 1 1 4 0v9.5a3.5 3.5 0 1 1-4 0z"/><path d="M3 21h18"/>'),
  // A thermometer with air round it.
  airTemp: P('<path d="M10 14.5V5a2 2 0 1 1 4 0v9.5a3.5 3.5 0 1 1-4 0z"/><path d="M17 7h3M17 11h4"/>'),
  // A drop: how wet the track is.
  wetness: P('<path d="M12 3s6 6.5 6 11a6 6 0 0 1-12 0c0-4.5 6-11 6-11z"/>'),
  // Tyre marks: the rubber laid down.
  trackState: P('<path d="M7 3v18M17 3v18"/><path d="M7 7h2M7 11h2M7 15h2M15 9h2M15 13h2M15 17h2"/>'),
  // A cloud with rain.
  rain: P('<path d="M7 15a4 4 0 0 1 .6-8 5 5 0 0 1 9.6 1.5A3.3 3.3 0 0 1 17 15z"/><path d="M8 18l-1 3M12 18l-1 3M16 18l-1 3"/>'),
  // An umbrella: declared wet.
  declared: P('<path d="M3 12a9 9 0 0 1 18 0z"/><path d="M12 12v6a2 2 0 0 0 4 0"/>'),
  // A sun behind a cloud.
  skies: P('<path d="M8 4v1M3.5 8.5h1M5 5l.8.8M11.2 5.8 12 5"/><path d="M5.6 11a3 3 0 1 1 5.8-1.5"/><path d="M8 19a4 4 0 0 1 .4-8 5 5 0 0 1 9.5 1.6A3.2 3.2 0 0 1 17.8 19z"/>'),
  // Wind.
  wind: P('<path d="M3 9h11a3 3 0 1 0-3-3"/><path d="M3 13h15a3 3 0 1 1-3 3"/><path d="M3 17h7"/>'),
  // Drops in the air: humidity.
  humidity: P('<path d="M9 4s4 4.4 4 7.4a4 4 0 0 1-8 0C5 8.4 9 4 9 4z"/><path d="M17 11s3 3.2 3 5.4a3 3 0 0 1-6 0c0-2.2 3-5.4 3-5.4z"/>'),
  // A podium: strength of field.
  // A stopwatch: Garage 61 lap times (best, optimal, team best).
  g61Best: P('<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5"/><path d="M10 2h4"/>'),
  g61Optimal: P('<circle cx="12" cy="13" r="8"/><path d="M8.5 13l2.5 2.5 4.5-5"/><path d="M10 2h4"/>'),
  g61Team: P('<circle cx="12" cy="13" r="8"/><path d="M12 9v4"/><path d="M10 2h4"/><path d="M8 17h8"/>'),
  sof: P('<path d="M3 20h18"/><path d="M9 20V9h6v11"/><path d="M3 20v-6h6M15 20v-8h6v8"/>'),
  // Cars: a car seen from the side.
  cars: P('<path d="M4 16v-3l2-4.5A2 2 0 0 1 7.8 7h8.4a2 2 0 0 1 1.8 1.5L20 13v3"/><path d="M3 16h18"/><circle cx="7.5" cy="17" r="1.7"/><circle cx="16.5" cy="17" r="1.7"/>'),
  // A warning triangle: incidents.
  incidents: P('<path d="M12 4 21 20H3z"/><path d="M12 10v4M12 17v.5"/>'),
  // A chequered flag.
  flags: P('<path d="M5 21V4"/><path d="M5 4h14v9H5"/><path d="M9 4v9M13 4v9M5 8.5h14"/>'),
  // A trophy: the league.
  league: P('<path d="M8 4h8v5a4 4 0 0 1-8 0z"/><path d="M8 6H5a3 3 0 0 0 3 4M16 6h3a3 3 0 0 1-3 4"/><path d="M12 13v4M8.5 20h7"/>'),
};

/** The icon for session field `id` (null for one without). */
export function fieldIcon(id: string): HTMLElement | null {
  const inner = ICONS[id];
  if (!inner) return null;
  const el = h('span', 'fld-icon');
  el.innerHTML = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;
  return el;
}
