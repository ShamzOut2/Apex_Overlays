// The driver table columns to pick from (standings and relative): short name, the code shown on
// the overlay's header ("Name — CODE"), and what each one shows (the ⓘ beside it).

import type { ColumnDef } from './settings';

const FUEL_LMU = 'Every car in Le Mans Ultimate; only you in iRacing';

const ALL: Record<string, ColumnDef> = {
  pos: { id: 'pos', label: 'Class position — POS', info: 'Position in the car’s class (the overall position in a one-class race).' },
  overall: { id: 'overall', label: 'Overall position — OVR', info: 'Position across all classes.' },
  number: { id: 'number', label: 'Number — #', info: 'Car number, on a badge in the class colour (with the secondary class accent when the League builder gives one).' },
  flag: { id: 'flag', label: 'Country — NAT', info: 'The driver’s country, as a flag or a code (Column style).' },
  name: { id: 'name', label: 'Driver', info: 'Driver name in the name format you pick, shortened to the character limit. Can show the team name instead in team events.' },
  team: { id: 'team', label: 'Team', info: 'Team name (team events), in full or short form.' },
  teamLogo: { id: 'teamLogo', label: 'Team logo', info: 'The team’s logo from the Team builder, full or small.' },
  class2: { id: 'class2', label: 'Secondary class — 2ND', info: 'The secondary class set in the League builder, as a chip in its colour.' },
  make: { id: 'make', label: 'Manufacturer — MAKE', info: 'Car manufacturer, as a logo or name (Column style).' },
  class: { id: 'class', label: 'Class', info: 'Class name as a chip in the class colour, or as a badge.' },
  car: { id: 'car', label: 'Car', info: 'Car model.' },
  license: { id: 'license', label: 'Licence — LIC', info: 'iRacing licence class and safety rating, in the licence colour.' },
  irating: { id: 'irating', label: 'iRating — IR', info: 'iRating, with the estimated gain or loss for the current position (can be turned off).' },
  srDelta: { id: 'srDelta', label: 'SR change — SR ±', info: 'Estimated safety rating gain or loss this session, from incidents and corners driven.' },
  incidents: { id: 'incidents', label: 'Incidents — INC', info: 'Incident points this session.' },
  gained: { id: 'gained', label: 'Places gained — +/−', info: 'Positions gained (▲) or lost (▼) since the start of the race.' },
  gap: { id: 'gap', label: 'Gap to leader — GAP', info: 'Time behind the leader (laps when lapped). The class leader, or overall in a single overall list.' },
  interval: { id: 'interval', label: 'Interval — INT', info: 'Time to the car ahead (in class, or overall in a single overall list).' },
  lastLap: { id: 'lastLap', label: 'Last lap — LAST', info: 'Last lap time: purple for the fastest in class, green for the driver’s personal best.' },
  bestLap: { id: 'bestLap', label: 'Best lap — BEST', info: 'Best lap time this session, purple when it is the fastest in class.' },
  laps: { id: 'laps', label: 'Laps — LAPS', info: 'Laps completed.' },
  lap: { id: 'lap', label: 'Current lap — LAP', info: 'The lap the car is on.' },
  stint: { id: 'stint', label: 'Stint — STINT', info: 'Laps since the last pit stop; your out-lap text on the lap out of the pits, and PIT while in the pit lane.' },
  pits: { id: 'pits', label: 'Pit stops — STOPS', info: 'Pit stops made this session.' },
  tire: { id: 'tire', label: 'Tyres — TYRE', info: 'Tyres fitted: wet or dry.' },
  points: { id: 'points', label: 'League points — PTS', info: 'Points the current position would score in the race, from the League builder points table.' },
  fuelLeft: { id: 'fuelLeft', label: 'Fuel left — FUEL', lmu: FUEL_LMU, info: 'Fuel or virtual energy left; red when under 10% of a tank.' },
  fuelAdded: { id: 'fuelAdded', label: 'Fuel last stop — FUEL+', lmu: FUEL_LMU, info: 'Fuel added at the last pit stop (live while filling).' },
  pitTime: { id: 'pitTime', label: 'Pit time — PIT TIME', info: 'Time stood in the box at the last stop. A stop-and-go penalty shows as S&G; a service stop that also served a penalty is marked +P.' },
  pitLap: { id: 'pitLap', label: 'Last stop lap — PIT LAP', info: 'The lap of the last pit stop.' },
  fuelTotal: { id: 'fuelTotal', label: 'Fuel this session — FUEL Σ', lmu: FUEL_LMU, info: 'All the fuel added in pit stops this session.' },
  seasonPoints: { id: 'seasonPoints', label: 'Championship — CHAMP', info: 'Projected championship total: points so far plus what the current position would score.' },
  g61Best: { id: 'g61Best', label: 'Garage 61 best — G61', info: 'Your teammates’ (and your) best lap here on Garage 61, for drivers in your Garage 61 teams: who is quickest in this car at this track, e.g. in team events.' },
};

/** These columns, in this order. */
export const driverColumns = (ids: string[], over: Record<string, Partial<ColumnDef>> = {}): ColumnDef[] => ids.map((id) => ({ ...ALL[id], ...over[id] }));
