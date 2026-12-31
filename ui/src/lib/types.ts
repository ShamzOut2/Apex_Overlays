// Payload shapes of the topics streamed by the core (see crates/core/src/topics.rs).

export interface ClassInfo {
  id: string;
  name: string;
  color: string;
  count: number;
  sof: number;
}

export interface Session {
  /** Your car, its class as the game names it, and which of the app's car classes it is. */
  playerCar?: string;
  playerClass?: string;
  playerCarClass?: string | null;
  connected: boolean;
  source: string;
  units: 'metric' | 'imperial';
  trackId: number;
  trackName: string;
  trackConfig: string;
  trackLengthKm: number;
  trackCity: string;
  trackCountry: string;
  sessionType: string;
  sessionName: string;
  sessionState: string;
  /** Rubber on the track, iRacing's words ("clean", "moderately high usage"…); "" if unknown. */
  trackState: string;
  isRace: boolean;
  timeRemain: number | null;
  timeTotal: number | null;
  lapsRemain: number | null;
  lapsTotal: number | null;
  /** What ends the session: its laps (they run out before the clock), its time, or ''. */
  limitedBy?: 'laps' | 'time' | '';
  leaderLap: number;
  /** Timed sessions: laps left at your pace (time left over your lap time), and the lap the
   *  session should end on (the leader's in a race). */
  estLapsLeft: number | null;
  estLapsTotal: number | null;
  /** Timed sessions: the race's length in laps at the leader's pace (laps done plus those left by the clock). */
  estRaceLaps: number | null;
  timeOfDay: number;
  trackTemp: number;
  trackTempDelta: number;
  airTemp: number;
  wetness: number;
  wetnessLabel: string;
  precipitation: number;
  declaredWet: boolean;
  weatherTrend: 'drying' | 'stable' | 'wetting';
  windSpeed: number;
  windDir: number;
  humidity: number;
  fog: number;
  skies: string;
  airPressure: number;
  flags: string[];
  sof: number;
  classes: ClassInfo[];
  incidents: number;
  incidentLimit: number | null;
  /** Every incident count that brings a penalty or the disqualification, in order. */
  incidentLimits?: number[];
  numCars: number;
  league: string | null;
  leagueId: number;
  official: boolean;
  subsessionId: number;
  /** Garage 61, for the car and track now: your best, your optimal lap, your teams' best. */
  g61Best?: number | null;
  g61Optimal?: number | null;
  g61Team?: number | null;
}

export interface Player {
  onTrack: boolean;
  speed: number;
  rpm: number;
  gear: number;
  throttle: number;
  brake: number;
  clutch: number;
  steering: number;
  steeringMax: number;
  abs: boolean;
  shiftRpm: number;
  /** The best rpm to change up in this gear, learned from your driving (null until it is). */
  shiftLearned?: number | null;
  redline: number;
  lap: number;
  lapPct: number;
  lapTime: number;
  /** Seconds into this lap from when you crossed the line (the delta bar's clock); null on an out lap. */
  lapClock?: number | null;
  lastLap: number | null;
  bestLap: number | null;
  deltaBest: number | null;
  fuel: number;
  onPitRoad: boolean;
  position: number;
  classPosition: number;
  incidents: number;
  latG: number;
  longG: number;
  /** Compass heading of the followed car (you, or the camera car when spectating), degrees; null if unknown. */
  heading: number | null;
  /** Start lights: 'ready' (red), 'set', 'go' (green) or '' when not showing. */
  start?: '' | 'ready' | 'set' | 'go';
  /** Seconds until a race's get-in-car / warm-up countdown ends; null outside it. */
  raceStartIn?: number | null;
  /** A race is forming up / on its parade laps. */
  gridding?: boolean;
  /** Rolling start: the pace laps, the last one ("one lap to green"), the green flag; '' otherwise. */
  rolling?: '' | 'pacing' | 'oneToGreen' | 'green';
}

export interface CarDot {
  i: number;
  p: number;
  n: string;
  c: string;
  cls: string;
  pos: number;
  cpos: number;
  pit: boolean;
  off: boolean;
}

export interface Cars {
  focus: number | null;
  player: number | null;
  sectors: number[];
  cars: CarDot[];
  sectorTimes: SectorTimes;
  /** Where a car caused a yellow, or was given the meatball (`repair`), until it clears. */
  flags?: FlagMark[];
  /** Where the Garage 61 reference lap is at your lap's time (ghost car), lap fraction. */
  ghost?: number;
  /** How much each stretch of your lap varies between your recent clean laps (s), equal
   *  stretches from the line; missing under 3 laps. */
  consistency?: number[];
  consistencyLaps?: number;
}

export interface FlagMark {
  i: number;
  p: number;
  k: 'yellow' | 'repair';
}

export interface SectorTime {
  lap: number;
  time: number;
  /** Against the previous best (negative = new best); null for the first time. */
  delta: number | null;
}

export interface SectorTimes {
  starts: number[];
  last: (SectorTime | null)[];
  lap: number;
  lapEndAgo: number | null;
  /** Per sector: your best this session, your best ever, the fastest in your class this session. */
  sessionBest?: (number | null)[];
  allTimeBest?: (number | null)[];
  fastest?: (number | null)[];
  /** The Garage 61 reference lap's sector times. */
  garage61?: (number | null)[];
}

export interface Driver {
  idx: number;
  number: string;
  name: string;
  abbrev: string;
  team: string;
  car: string;
  classId: string;
  className: string;
  classColor: string;
  /** Secondary class (League builder): '' when the driver has none. */
  class2Id: string;
  class2Name: string;
  class2Color: string;
  userId: number;
  carId: number;
  irating: number;
  license: string;
  licenseColor: string;
  club: string;
  /** Flair (country flag choice) exactly as iRacing sent it. */
  flair: string;
  /** ISO country code ('' if unknown); may be 'GB-SCT' style for UK nations. */
  country: string;
  make: string;
  /** League team (Team builder): colour ('' for none), short name, logo URLs ('' for none). */
  teamColor: string;
  teamShort: string;
  teamLogo: string;
  teamLogoSmall: string;
  isPlayer: boolean;
  isFocus: boolean;
}

/** Per-car extras shared by relative and standings rows. */
export interface Extras {
  lap: number;
  stintState: 'pit' | 'out' | 'lap';
  stintLap: number | null;
  bestLap: number | null;
  lastLap: number | null;
  /** Best lap is the fastest of the class. */
  classBest: boolean;
  /** Last lap was the driver's personal best. */
  lastIsPb: boolean;
  /** Has taken the chequered flag. */
  finished: boolean;
  lapsLed: number;
  /** Flags for this car: yellow (caused one), black, disqualify, repair (meatball), slow (slow-down penalty), blue. */
  flags: string[];
  /** "DT", "S&G 40s", "+5s"…, and whether it was just served. */
  penalty: string | null;
  penaltyServed: boolean;
  incidents: number | null;
  irDelta: number | null;
  srDelta: number | null;
  points: number | null;
  seasonPoints: number | null;
  /** Serving a slow-down penalty: for how long, and the time given up so far (estimated). */
  slowdown: { seconds: number; lost: number } | null;
  /** Fuel put in at stops (LMU: every car; iRacing: only the player): at the last stop (or so
   *  far at this one) and over the session, in litres ("L") or % of a full tank ("%"). */
  fuelAdded: { last: number; total: number; unit: 'L' | '%'; filling: boolean } | null;
  /** Fuel or virtual energy left (LMU: every car; iRacing: you). */
  fuelLeft: { value: number; unit: 'L' | '%'; energy: boolean } | null;
  /** Seconds stood in the pit box at the last stop, or at this one while it goes on (live):
   *  being serviced, and serving a penalty (stop-and-go, while black-flagged). */
  pitTime: { service: number; penalty: number; live: boolean } | null;
  /** The lap the car last came into the pits on (null before its first stop). */
  pitLap: number | null;
}

export interface RelRow extends Driver, Extras {
  /** On-track gap to the focus car (positive = ahead). */
  gap: number;
  gapLeader: number | null;
  gapLeaderLaps: number;
  interval: number | null;
  intervalLaps: number;
  position: number;
  classPosition: number;
  lapDiff: number;
  onPitRoad: boolean;
  offTrack: boolean;
  tireWet: boolean | null;
}

export interface Relative {
  rows: RelRow[];
  /** A team event (drivers share cars). */
  teamRacing?: boolean;
}

export interface StandRow extends Driver, Extras {
  position: number;
  classPosition: number;
  gap: number | null;
  gapLaps: number;
  interval: number | null;
  intervalLaps: number;
  /** Gap and interval overall (to P1 and the car ahead), for a single overall list. */
  gapOverall: number | null;
  gapOverallLaps: number;
  intervalOverall: number | null;
  intervalOverallLaps: number;
  isClassBest: boolean;
  laps: number;
  onPitRoad: boolean;
  inWorld: boolean;
  pitStops: number;
  stintLaps: number;
  positionsGained: number | null;
  tireWet: boolean | null;
  progress: number;
}

export interface StandClass extends ClassInfo {
  bestLap: number | null;
  rows: StandRow[];
}

export interface Standings {
  isRace: boolean;
  /** A team event (drivers share cars). */
  teamRacing?: boolean;
  focusClass: string | null;
  classes: StandClass[];
}

export interface Fuel {
  level: number;
  capacity: number;
  pct: number;
  perLapAvg: number | null;
  perLapLast: number | null;
  perLapMax: number | null;
  lapsSampled: number;
  /** How many of the last clean laps the average is over. */
  avgLaps: number;
  /** Every lap is averaged, not only clean ones. */
  anyLaps: boolean;
  lapsInTank: number | null;
  usePerHour: number;
  lapsRemaining: number | null;
  lapTime: number | null;
  fuelToFinish: number | null;
  fuelToAdd: number | null;
  stops: number | null;
  lapsPerTank: number | null;
  targetPerLap: number | null;
  savePerLap: number | null;
  windowOpensLap: number | null;
  windowClosesLap: number | null;
  marginLaps: number;
  history: number[];
  /** What this car used at this track in earlier sessions. */
  expected: { car: string; track: string; perLap: number; max: number; lapTime: number; laps: number; updated: number } | null;
  estimateFrom: 'session' | 'history' | 'garage61' | 'none';
  /** The race ahead, before it starts (practice, qualifying, the grid): its laps (exact when
   *  set by laps, else from its time and your lap time), fuel for all of it with your margin,
   *  stops starting with a full tank, and what to start with. */
  race: {
    laps: number;
    exact: boolean;
    minutes: number | null;
    lapTime: number;
    fuel: number | null;
    stops: number | null;
    startFuel: number | null;
    from: 'session' | 'settings';
  } | null;
  /** This lap against the fuel per lap you can use: "save" (the per lap that makes the finish
   *  on fewer stops) or "average"; what this point of the lap should have used and what it
   *  has (delta = expected - used, above 0 under it), and the lap if the rest goes the same. */
  coach: { against: 'save' | 'average'; perLap: number; used: number; expected: number; delta: number; projected: number | null } | null;
}

export interface BattleCar extends Driver {
  position: number;
  classPosition: number;
  gap: number | null;
  gapLaps: number;
  trend: number | null;
  lapsToCatch: number | null;
  lastLap: number | null;
  bestLap: number | null;
  onPitRoad: boolean;
  tireWet: boolean | null;
  inBattle: boolean;
}

export interface BattlePair {
  ahead: BattleCar | null;
  behind: BattleCar | null;
}

export interface Battle {
  /** Same class position battle, overall running order, nearest cars on track. */
  class: BattlePair;
  overall: BattlePair;
  track: BattlePair;
  myLastLap: number | null;
  myBestLap: number | null;
  maxGap: number;
  /** A team event (drivers share cars). */
  teamRacing?: boolean;
}

export type TyreRecommendation = 'stayOut' | 'considerWets' | 'boxForWets' | 'considerSlicks' | 'boxForSlicks' | 'noWets';

export interface Tyres {
  current: 'dry' | 'wet' | 'unknown';
  carHasWets: boolean;
  recommendation: TyreRecommendation;
  confidence: number;
  wetsAllowed: boolean;
  wetness: number;
  wetnessLabel: string;
  precipitation: number;
  trend: 'drying' | 'stable' | 'wetting';
  fieldOnWets: number;
  fieldTotal: number;
  wetPace: number | null;
  dryPace: number | null;
  reasons: string[];
}

export interface TrackMap {
  trackId: number;
  trackName: string;
  points: [number, number][] | null;
  /** The pit lane as dashes (each from one end to the other), official maps only. */
  pit?: [[number, number], [number, number]][];
  /** The road on from the pit exit to the blue line, as dashes like `pit`. */
  merge?: [[number, number], [number, number]][];
  source: string | null;
  recording: boolean;
  /** Being built from the cars on track (Le Mans Ultimate) rather than recorded from your lap. */
  building?: boolean;
  progress: number;
  sectors: number[];
  /** Numbered as iRacing's own map numbers the turns, when known. */
  corners: Corner[];
  /** iRacing's turns that no corner covers (number only). */
  turns?: Corner[];
  /** custom: your own list; iracing: iRacing's map turns, named by the app. */
  cornersSource: 'custom' | 'iracing' | 'mock' | 'none';
  /** Named straights (the app's own track data). */
  straights: Corner[];
  pitEntry: number | null;
  pitExit: number | null;
}

/** Shift-light data of the player's car. */
export interface CarInfo {
  carPath: string;
  carName: string;
  source: 'iracing';
  slFirst: number;
  slShift: number;
  slLast: number;
  slBlink: number;
  redline: number;
}

export interface Corner {
  name: string;
  number: number;
  /** The last turn of a corner made of several (Bus Stop, T18-19). */
  last?: number;
  /** The turn number as iRacing's map writes it when it has a letter ("10a", "10a-10b"). */
  label?: string;
  start: number;
  end: number;
}

export interface G61Lap {
  /** Garage 61's lap id. */
  id?: string;
  /** Its telemetry may be downloaded (only such a lap can be compared with). */
  telemetry?: boolean;
  driver: string;
  lapTime: number;
  date: string;
  isMe: boolean;
}

export interface G61Reference {
  driver: string;
  lapTime: number;
  /** personal, team; for the delta bar also teams, team:<slug>, world, session, allTime. */
  source: string;
  /** Seconds into the lap at equal steps of lap distance (first = start, last = finish). */
  times: number[];
  /** Garage 61 laps: what the driver did at the same steps (lists empty when not in its telemetry). */
  trace?: { speed: number[]; throttle: number[]; brake: number[]; gear: number[] };
  /** Where the Garage 61 lap braked and got back on the throttle (lap fraction). */
  markers?: { pct: number; kind: 'brake' | 'throttle' }[];
}

export interface G61Stats {
  laps: number;
  cleanLaps: number;
  hours: number;
  events: number;
  days: number;
  hereLaps: number;
  hereCleanLaps: number;
  hereHours: number;
}

export interface Garage61 {
  status: 'disabled' | 'noToken' | 'waiting' | 'loading' | 'ok' | 'unmapped' | 'error';
  message: string;
  user: string;
  car: string;
  track: string;
  personalBest: G61Lap | null;
  teamBest: G61Lap | null;
  leaderboard: G61Lap[];
  /** Which laps were searched, e.g. "Current season · 25–35 °C · dry". */
  filters: string;
  reference: G61Reference | null;
  referenceNote: string;
  teams: { slug: string; name: string }[];
  /** Reference laps the delta bars asked for: personal, teams, team:<slug>, world. */
  references: Record<string, G61Reference>;
  referenceNotes: Record<string, string>;
  /** Fastest lap you can see on Garage 61, telemetry or not. */
  worldBest: G61Lap | null;
  /** Your optimal lap here on Garage 61 (best sectors of your laps put together). */
  optimal?: number | null;
  bestSectors?: number[];
  /** Fuel per lap on your clean laps here (median), and from how many laps. */
  fuelPerLap?: number | null;
  fuelLaps?: number;
  /** Your driving on Garage 61 over the last 12 months. */
  stats?: G61Stats | null;
  /** Your analyses with laps in this car here, newest first. */
  analyses?: { id: string; laps: G61Lap[] }[];
  analysesNote?: string;
  permissions?: string[];
  /** The reference lap in iRacing's lap files: where it went, or why not. */
  ghostNote?: string;
  /** The conditions the "like now" reference lap was found in, e.g. "26–38 °C · dry". */
  conditions?: string;
}

/** Your own reference laps, recorded by the app (`delta` topic). */
export interface DeltaRefs {
  session: G61Reference | null;
  allTime: G61Reference | null;
  /** Your fastest lap here from iRacing (its shape from your own best here, else an even pace). */
  iracing?: G61Reference | null;
  /** Your optimal lap from iRacing's lap file (best sectors joined). */
  iracingOptimal?: G61Reference | null;
  /** Your optimal lap from clean laps (best sectors summed): this session, and ever. */
  optimalSession?: number | null;
  optimalAllTime?: number | null;
  /** The last lap that beat a best you had: `n` counts up with each. */
  improved?: { n: number; kind: 'session' | 'allTime'; lapTime: number } | null;
}

export interface Status {
  connected: boolean;
  /** The game being read: 'iracing', 'lmu', 'mock', or '' while looking for one. */
  source: string;
  editMode: boolean;
  visible: boolean;
  version: string;
}

export interface OverlayInstance {
  id: string;
  kind: string;
  name: string;
  enabled: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  settings: Record<string, unknown>;
  /** Its own position and size in VR, once moved there (the screen ones otherwise). */
  vrRect?: { x: number; y: number; width: number; height: number } | null;
}

export interface ClassRules {
  carIds: number[];
  carNames: string[];
  carNumbers: string[];
  customerIds: number[];
  teamNames: string[];
  driverNames: string[];
  iracingClassIds: number[];
  /** iRacing car classes by name ("GT3", "*LMP2*"). */
  iracingClassNames?: string[];
}

export interface LeagueClass {
  id: string;
  name: string;
  color: string;
  rules: ClassRules;
  /** Leagues from before 1.5.3 only: 'secondary' was a class used only as drivers' secondary
   *  class. Classes have no kind now (see `upgradeRoles`). */
  role?: 'main' | 'secondary' | '';
}

export interface DriverOverride {
  customerId: number;
  /** iRacing name, pulled from a session (reference only). */
  name: string;
  /** League car number; replaces the sim number in overlays when set. */
  carNumber: string;
  /** Their main class: a league class id (overrides class rules), '' to go by the rules, '-' for none. */
  classId: string;
  /** Their secondary class (any league class: a Rookie Cup, a Pro-Am trophy), '' for none. */
  class2Id?: string;
  displayName: string;
  teamName: string;
  country: string;
  hidden: boolean;
}

export interface PointsConfig {
  table: number[];
  defaultPoints: number;
  basis: 'class' | 'overall';
  fastestLapBonus: number;
  poleBonus: number;
  lapLedBonus: number;
  mostLapsLedBonus: number;
  finishBonus: number;
  systemName: string;
  description: string;
}

export interface SeasonEntry {
  customerId: number;
  name: string;
  points: number;
  position: number;
}

export interface League {
  id: string;
  name: string;
  classes: LeagueClass[];
  driverOverrides: DriverOverride[];
  fallback: 'iracing' | 'other';
  iracingLeagueId: number;
  seasonId: number;
  seasonName: string;
  points: PointsConfig;
  seasonPoints: SeasonEntry[];
  importedAt: string;
  /** Leave out class tags in names: "(P) Max Power" shows as "Max Power". */
  stripNameClass: boolean;
  /** Show drivers with no class at all ("—" picked and no 2nd class); off leaves them off every overlay. */
  showUnclassed?: boolean;
  /** Team builder: a driver is in the team named on their roster row (or iRacing's team name). */
  teams: LeagueTeam[];
}

export interface LeagueTeam {
  name: string;
  /** Used where space is tight. */
  short: string;
  /** "#rrggbb", or "" for none (the class colour is used instead). */
  color: string;
  /** Logo files (served at /team-logos/<file>), "" for none: the full logo and a small badge. */
  logo: string;
  logoSmall: string;
  /** Other leagues (ids) this team is kept in step with. */
  shared: string[];
}

export interface LeagueImport {
  status: 'working' | 'ok' | 'error';
  message: string;
  leagueId: number;
  seasons: { seasonId: number; name: string; active: boolean }[];
  id: string | null;
}

export interface SavedTheme {
  name: string;
  theme: Record<string, unknown>;
}

/** One thing the SimHub race dashboard's background shows. */
export interface DashSignal {
  id: string;
  on: boolean;
  color: string;
  /** "glow" round the edges, "fill" the whole background, "border" a frame. */
  style: string;
  intensity: number;
  /** "steady", "flash" or "pulse". */
  effect: string;
  /** Seconds from when it starts (0: while it lasts). */
  hold: number;
}

export interface SimhubDash {
  left: string;
  right: string;
  accent: string;
  background: { enabled: boolean; signals: DashSignal[]; lowFuelLaps: number };
  /** Names longer than this are cut short ("A. Papadopo…"), in the standings and relative boxes. */
  nameMaxStandings?: number;
  nameMaxRelative?: number;
  /** The views a tap steps through (empty: all). */
  views?: string[];
  /** What each of the 8 chips along the bottom shows. */
  chips?: string[];
  /** "car" (the car's own shift points) or "percent" (shiftFirst / shiftAt, % of the redline). */
  shiftLights?: string;
  shiftFirst?: number;
  shiftAt?: number;
  /** The rev bar starts at this % of the redline. */
  revStart?: number;
  /** "leader" or "ahead"; "last" or "best". */
  standingsGap?: string;
  standingsTime?: string;
  showLicence?: boolean;
  showIrChange?: boolean;
  /** "session", "alltime" or "game". */
  deltaTo?: string;
  /** The key a tap on the gear box presses ("" none). */
  ignitionKey?: string;
  /** The Evo dashboard's view: "TIMING" or "CAR". */
  evoView?: string;
  /** The all-in-one dashboard's dashboard: "PIT", "RACE" or "EVO". */
  which?: string;
}

export interface Config {
  version: number;
  server: { port: number; lanAccess: boolean };
  units: 'auto' | 'metric' | 'imperial';
  theme: Record<string, unknown>;
  overlays: OverlayInstance[];
  /** VR (desktop app with SteamVR). */
  vr: { enabled: boolean; mode: 'auto' | 'steamvr' | 'openxr'; distance: number; width: number; height: number; offset: number };
  /** The SimHub race dashboard: its boxes' views, accent colour and background signals. */
  simhubDash?: SimhubDash;
  /** Pit stop controls: how much each press changes. */
  pitControls?: { fuelStep: number; pressureStep: number; planExtraLaps: number; method?: string };
  hotkeys: {
    toggleEdit: string;
    toggleVisibility: string;
    /** Switch to the next saved layout. */
    nextLayout: string;
    /** Layout id → hotkey. */
    layouts: Record<string, string>;
    /** Overlay id → hotkey that shows / hides it. */
    overlays: Record<string, string>;
    /** Recentre VR (SteamVR's seated position). */
    vrRecenter: string;
    /** Mark this moment to watch again. */
    bookmark?: string;
    /** The car ahead in your class becomes your rival. */
    rival?: string;
    /** Pit stop action → hotkey. */
    pit?: Record<string, string>;
    /** Action → wheel or button box button ("joy:<device>:b<n>"). */
    buttons?: Record<string, string>;
  };
  /** Saved arrangements of overlays, and the one in use. */
  layouts: SavedLayout[];
  activeLayout: string;
  /** The game the overlays and layouts above belong to; the other games' are in gameSets. */
  layoutGame?: string;
  gameSets?: Record<string, { overlays: OverlayInstance[]; layouts: SavedLayout[]; activeLayout: string }>;
  fuel: { avgLaps: number; marginLaps: number; includeCautionLaps: boolean; includePitLaps: boolean; anyLaps: boolean; raceMinutes: number; raceLaps: number };
  /** Pit rejoin: your stop (0 = from the stops seen) and the pit lane time until measured. */
  pitRejoin?: { stopSeconds: number; laneSeconds: number; share: boolean; useShared: boolean };
  shiftPoints?: { share: boolean; useShared: boolean };
  tyres: { wetThreshold: number; dryThreshold: number; useField: boolean; useCrossover: boolean; crossoverMargin: number };
  battle: { maxGap: number };
  leagues: League[];
  activeLeague: string | null;
  /** 'auto': the league matching the session's iRacing league ID (none otherwise); 'always': activeLeague. */
  leagueMode: 'auto' | 'always';
  garage61: {
    enabled: boolean;
    token: string;
    /** Connected with a Garage 61 sign-in: the tokens (masked as "__keep__") and whose account. */
    oauthAccess?: string;
    oauthRefresh?: string;
    oauthExpires?: number;
    oauthName?: string;
    includeTeam: boolean;
    refreshMinutes: number;
    period: string;
    reference: 'personal' | 'team' | 'analysis' | 'off';
    matchConditions: boolean;
    tempRange: number;
    /** The analysis lap to compare with (Garage 61 lap id); empty: the fastest in the latest analysis. */
    analysisLap?: string;
    /** Put the reference lap's ghost file into iRacing's lap files (iRacing's own delta). */
    ghostToIracing?: boolean;
  };
  savedThemes: SavedTheme[];
  trackCorners: Record<string, Corner[]>;
  iracingApi: { clientId: string; clientSecretMasked: string; username: string; passwordMasked: string };
  ratingsOfficialOnly: boolean;
  autoCheckUpdates: boolean;
  /** "Remind me later" / "skip this version" from the update pop-up (until: unix seconds, null = skip). */
  updatePostpone: { version: string; until: number | null } | null;
  /** The "What's new" screen: the version it was last shown for, and the one before it. */
  whatsNew?: { seen: string; from: string };
  penalties: Penalty[];
  moveAllTogether: boolean;
  /** "single": one window per monitor for all its overlays; "separate": one per overlay. */
  overlayWindows?: string;
  /** Practice goals, per car and track. */
  goals?: Goal[];
  /** Race plans (Stint planner), and the one in use ('': the one for the car and track). */
  stintPlans?: RacePlan[];
  activeStintPlan?: string;
  shortClassNames: boolean;
  /** Track map outline: iRacing's official map when available, or the one recorded from your driving. */
  trackOutline: 'iracing' | 'recorded';
  /** 'balanced': timing tables a few times a second; 'full': everything 60 times a second. */
  updateRate: 'fast' | 'balanced' | 'full';
  /** Which game to read: whichever is running, or one chosen by hand. */
  game?: 'auto' | 'iracing' | 'lmu';
  /** Le Mans Ultimate's qualifying is private: other cars left off the relative and radar. */
  lmuPrivateQualifying?: boolean;
  /** Closing the settings window: ask, close everything, or keep the overlays running. */
  closeAction: 'ask' | 'quit' | 'keep';
  trayOnPitExit?: boolean;
  /** Animations in the settings window (off: none). */
  uiAnimations?: boolean;
  startupSplash?: boolean;
}

export interface Penalty {
  id: string;
  customerId: number;
  name: string;
  kind: 'dt' | 'sg' | 'time' | 'other';
  seconds: number;
  note: string;
}

export interface UpdateState {
  status: 'unsupported' | 'idle' | 'checking' | 'none' | 'available' | 'downloading' | 'installing' | 'error';
  current?: string;
  version?: string;
  notes?: string;
  /** Every version since the installed one, newest first (`notes` is only the newest's). */
  releases?: { version: string; notes: string }[];
  progress?: number;
  message?: string;
}

export interface Spotter {
  /** 'left', 'right', 'both', 'left2' (two cars left), 'right2', or '' when clear. */
  state: '' | 'left' | 'right' | 'both' | 'left2' | 'right2';
  /** Metres each car alongside is ahead of you (negative = behind), when known. */
  left: number[];
  right: number[];
  /** The car behind closing too fast as you brake (dive-bomb alert). */
  dive?: DiveAlert;
}

/** A car of another class you will meet (see crates/core/src/topics.rs traffic). */
export interface TrafficCar {
  idx: number;
  number: string;
  name: string;
  car: string;
  className: string;
  classColor: string;
  /** Behind and faster (catching you), or ahead and slower (you catching it). */
  behind: boolean;
  gap: number;
  meetIn: number;
  at: number;
  corner: string;
  pace: number;
}
export interface Traffic {
  cars: TrafficCar[];
}

/** The race engineer's figures (crates/core/src/topics.rs engineer). */
export interface EngCar {
  idx: number;
  number: string;
  name: string;
  className: string;
  classColor: string;
  gap: number;
  notes: string[];
}
export interface Engineer {
  connected: boolean;
  race: boolean;
  lap: number;
  undercut: { kind: 'undercut' | 'cover'; car: EngCar | null; margin: number }[];
  rejoin: { loss: number; at: number | null; corner: string; around: EngCar[]; faster: [EngCar, number] | null };
  opponents: EngCar[];
  coach: { lapTime: number | null; corner: string; loss: number; vs: string };
  fuelSave: { savePerLap: number; liftPerLap: number; corners: string[] } | null;
  weather: { call: '' | 'wets' | 'slicks' | 'wetsSoon' | 'slicksSoon'; laps: number | null; wetness: number; trend: string; onWets: boolean | null };
  stint: { available: boolean; stops: number | null; lapsPerStint: number | null; nextStopLap: number | null; nextDriver: string; changeDue: boolean };
  risk: [string, number][];
  incident: { n: number; points: number; total: number; kind: 'contact' | 'contactOrControl' | 'control' | 'controlNear' | 'offTrack' | 'other'; with: EngCar | null; corner: string } | null;
  facts: {
    position: number;
    classPosition: number;
    classCars: number;
    ahead: EngCar | null;
    behind: EngCar | null;
    aheadTrend: number | null;
    behindTrend: number | null;
    lastLap: number | null;
    bestLap: number | null;
    incidents: number;
    incidentLimit: number | null;
    lapsLeft: number | null;
    timeLeft: number | null;
    fuelLaps: number | null;
    fuelToAdd: number | null;
    fuelAtFinish: number | null;
    fuelPerLap: number | null;
    tank: number;
  };
}

/** Practice goals for this car and track, and how the session is going. */
export interface GoalsLive {
  set: boolean;
  car: string;
  track: string;
  trackId: number;
  lap: number | null;
  best: number | null;
  consistency: number | null;
  spread: number | null;
  cleanLaps: number | null;
  streak: number;
  bestStreak: number;
  lapMet: boolean;
  consistencyMet: boolean;
  cleanMet: boolean;
}

/** A practice goal (Config.goals). */
export interface Goal {
  car: string;
  trackId: number;
  track: string;
  lap?: number | null;
  consistency?: number | null;
  cleanLaps?: number | null;
}

/** A session in the race history (summary, see crates/core/src/engine/debrief.rs). */
export interface HistorySummary {
  id: string;
  date: number;
  source: string;
  track: string;
  session: string;
  car: string;
  class: string;
  classColor: string;
  field: number;
  sof: number;
  startPos: number;
  finishPos: number;
  laps: number;
  best: number | null;
  incidents: number;
  irEstimate: number | null;
  irActual: number | null;
  srEstimate: number | null;
  srActual: number | null;
  goals: GoalResult | null;
}
export interface GoalResult {
  lap: number | null;
  lapMet: boolean;
  consistency: number | null;
  consistencyMet: boolean;
  cleanLaps: number | null;
  cleanMet: boolean;
}
export interface HistoryLap {
  lap: number;
  time: number;
  pos: number;
  overall: number;
  incidents: number;
  fuel: number;
  pit: boolean;
  clean: boolean;
}
export interface HistoryReport extends Omit<HistorySummary, 'laps' | 'best' | 'incidents'> {
  trackId: number;
  carId: number;
  subsession: number;
  irStart: number;
  srStart: number;
  laps: HistoryLap[];
}

export interface DiveAlert {
  idx: number;
  /** Metres behind you, closing speed (m/s), time to reach you (s). */
  gap: number;
  closing: number;
  timeToContact: number;
  level: 'warn' | 'danger';
}

/** One start (start practice). */
export interface StartRec {
  kind: 'race' | 'practice';
  reaction: number | null;
  launchRpm: number;
  to100: number | null;
  to200m: number | null;
  bogged: boolean;
  grid: number | null;
  firstCorner: number | null;
  at: number;
  track: string;
}

/** The pre-race check and your starts (`prep` topic). */
export interface Prep {
  beforeRace: boolean;
  checks: { id: string; label: string; value: string; note: string; level: 'ok' | 'warn' | 'info' }[];
  starts: {
    armed: boolean;
    live: 'race' | 'practice' | null;
    recent: StartRec[];
    count: number;
    bestTo100: number | null;
    avgTo100: number | null;
    bestReaction: number | null;
    avgReaction: number | null;
    trendTo100: number | null;
    placesGained: number | null;
  };
}

export interface IncidentCar {
  idx: number;
  name: string;
  number: string;
  /** Metres ahead of you (negative = behind) when it happened. */
  dist: number;
  /** Their own incident count rose by 4 or more just after. */
  confirmed: boolean;
}

export interface Incident {
  points: number;
  kind: 'offTrack' | 'lossOfControl' | 'objectContact' | 'carContact' | 'heavyContact';
  label: string;
  total: number;
  lap: number;
  sessionNum: number;
  sessionName: string;
  sessionTime: number;
  involved: IncidentCar[];
}

export interface Incidents {
  total: number;
  limit: number | null;
  /** A replay is playing: the replay buttons work. */
  canReplay: boolean;
  sessionNum: number;
  list: Incident[];
}

export interface Pit {
  phase: '' | 'entry' | 'lane' | 'box' | 'exit' | 'out';
  /** Metres to the pit entry / exit line. */
  toEntry: number | null;
  toExit: number | null;
  /** m/s */
  speed: number;
  /** Pit speed limit, m/s (0 = unknown). */
  limit: number;
  limiter: boolean;
  service: '' | 'wait' | 'go';
  repair: number;
  optRepair: number;
  /** Seconds since crossing the pit exit line. */
  sinceExit: number | null;
  /** The garage (setup) screen is up. */
  garage?: boolean;
}

/** What Apex Overlays itself uses (the `monitor` topic, once a second). */
export interface Monitor {
  cpu: number;
  cpuApp: number;
  cpuWindows: number;
  /** The windows' CPU: drawing them on screen (GPU process), and the pages themselves. */
  cpuGpu?: number;
  cpuPages?: number;
  systemCpu: number;
  memoryMb: number;
  memoryAppMb: number;
  memoryWindowsMb: number;
  processes: number;
  sentKbps: number;
  messagesPerSec: number;
  clients: number;
  telemetryHz: number;
  tickUs: number;
  engineCpu: number;
  uptime: number;
  cores: number;
  /** Each overlay window's own drawing cost, costliest first. */
  overlays?: OverlayCost[];
  /** Recording a drive now, and the last one recorded (in the car, off pit road). */
  driving?: boolean;
  lastDrive?: DriveReport | null;
}

export interface DriveReport {
  seconds: number;
  cpu: number;
  cpuApp: number;
  cpuWindows: number;
  systemCpu: number;
  cpuGpu: number;
  cpuPages: number;
  peakAt: number;
  peakCpu: number;
  peakCpuApp: number;
  peakCpuWindows: number;
  peakSystemCpu: number;
  peakCpuGpu: number;
  peakCpuPages: number;
  peakOverlays: OverlayCost[];
  overlays: OverlayCost[];
  /** Seconds above 8% of the PC. */
  secondsHigh: number;
}

export interface OverlayCost {
  id: string;
  kind: string;
  name: string;
  /** Milliseconds of work per second (10 is 1% of one CPU core). */
  ms: number;
  /** Updates drawn per second. */
  updates: number;
  hidden: boolean;
}

export interface SavedLayout {
  id: string;
  name: string;
  overlays: OverlayInstance[];
  /** Session types it is switched to automatically: practice, qualifying, warmup, race. */
  sessions: string[];
  /** Car classes it is for: ids of CAR_CLASSES (gt3, tcr…) or a game's class name exactly. */
  classes?: string[];
  /** Particular cars it is for, by the game's name for them. */
  cars?: string[];
}

/** A car ahead causing a yellow or carrying the meatball (see crates/core/src/safety.rs). */
export interface Hazard extends Driver, Extras {
  flag: 'yellow' | 'repair';
  reason: 'stopped' | 'slow' | 'offTrack' | 'rejoining' | 'damaged';
  /** Seconds and metres ahead of you. */
  gap: number;
  distance: number;
  /** m/s */
  speed: number;
  position: number;
  classPosition: number;
  tireWet: boolean | null;
}

/** A car of a faster class behind you. */
export interface Approach extends Driver, Extras {
  /** Seconds and metres behind you. */
  gap: number;
  distance: number;
  /** Seconds a lap faster than you. */
  fasterBy: number;
  /** Seconds until they reach you. */
  catchIn: number | null;
  speed: number;
  position: number;
  classPosition: number;
  tireWet: boolean | null;
}

/** A car ahead serving a slow-down penalty: a chance to pass it. */
export interface Overtake extends Driver, Extras {
  /** Seconds and metres ahead of you. */
  gap: number;
  distance: number;
  /** Their speed and yours, m/s. */
  speed: number;
  mySpeed: number;
  position: number;
  classPosition: number;
  tireWet: boolean | null;
}

export interface Safety {
  hazards: Hazard[];
  approaching: Approach[];
  overtakes: Overtake[];
}

/** VR status from the desktop app (`vr` topic). */
export interface VrState {
  status: 'off' | 'waiting' | 'on' | 'error';
  message: string;
  overlays: number;
}

/** Sky words shared by both games. */
export type Sky = 'clear' | 'light' | 'partly' | 'mostly' | 'overcast' | 'drizzle' | 'lightRain' | 'rain' | 'heavyRain' | 'storm';

export interface ForecastPoint {
  /** Minutes from now (negative: already begun). */
  minutes: number;
  sky: Sky;
  /** Air temperature, °C. */
  temp: number;
  /** Chance of rain, 0-1. */
  rain: number;
}

export interface Forecast {
  game: string;
  /** Minutes left in the session; null when it runs on laps. */
  minutesLeft: number | null;
  /** Seconds since midnight at the track. */
  timeOfDay: number;
  now: { sky: Sky; air: number; track: number; rain: number; wetness: number };
  points: ForecastPoint[];
  /** Why there is no forecast ('' when there is one). */
  note: string;
}

export interface LapRow {
  lap: number;
  time: number | null;
  sectors: (number | null)[];
  pit: boolean;
  /** Taken away for track limits (Le Mans Ultimate). */
  invalid: boolean;
  pb: boolean;
  classBest: boolean;
}

export interface LapTimes {
  car: number | null;
  currentLap: number;
  currentTime: number | null;
  currentSectors: (number | null)[];
  currentInvalid: boolean;
  /** Newest first. */
  laps: LapRow[];
  bestLap: number | null;
  bestSectors: (number | null)[];
  /** The best of each sector added up: the best possible lap. */
  theoretical: number | null;
  classBest: number | null;
}

/** Le Mans Ultimate's virtual energy, in % of the allowance. */
export interface Energy {
  available: boolean;
  game: string;
  level: number | null;
  battery: number | null;
  perLapAvg: number | null;
  perLapLast: number | null;
  lapsInTank: number | null;
  lapsRemaining: number | null;
  toFinish: number | null;
  toAdd: number | null;
  stops: number | null;
  targetPerLap: number | null;
  windowOpensLap: number | null;
  windowClosesLap: number | null;
  marginLaps: number;
  history: number[];
}

export interface RadarCar {
  idx: number;
  /** Metres to the right (+) / left (-), and ahead (+) / behind (-). */
  x: number;
  y: number;
  color: string;
  number: string;
}

export interface Radar {
  /** Driving in a game that gives car positions (Le Mans Ultimate). */
  active: boolean;
  range: number;
  carLength: number;
  cars: RadarCar[];
}

/** A setting changed from the wheel (`carsettings` topic). */
export interface CarSetting {
  id: string;
  value: number;
  /** The highest step, where the game says (Le Mans Ultimate). */
  max: number | null;
}

export interface CarSettings {
  game: string;
  driving: boolean;
  items: CarSetting[];
}

/** One wheel's tyre and brake (`tyredata` topic): temperatures °C, pressure kPa, wear = tread left %. */
export interface WheelData {
  /** Across the tyre, left to right as seen from above. */
  temps: [number, number, number] | null;
  carcass: number | null;
  pressure: number | null;
  wear: number | null;
  brake: number | null;
  flat: boolean;
}

export interface TyreData {
  game: string;
  driving: boolean;
  /** Read as you drive (Le Mans Ultimate), or measured at the last stop (iRacing). */
  live: boolean;
  optimal: number | null;
  /** Front-left, front-right, rear-left, rear-right. */
  wheels: [WheelData, WheelData, WheelData, WheelData] | null;
}

/** A monitor (desktop app only): its place and size on the desktop in the logical pixels
 *  overlay positions use, its resolution in pixels and its scaling (1.25 = 125%). */
export interface ScreenMonitor {
  index: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  resolution: [number, number];
  scale: number;
  primary: boolean;
}

/** A car you would come out near after a stop. */
export interface RejoinCar {
  idx: number;
  number: string;
  name: string;
  team?: string;
  teamShort?: string;
  classColor: string;
  sameClass: boolean;
  /** Seconds from you on track after the stop (ahead positive). */
  gap: number;
  /** Laps ahead (+1) or behind (-1) of you in the race. */
  laps: number;
}

/** Where you would rejoin if you pitted now. */
export interface PitRejoin {
  /** A team event (drivers share cars). */
  teamRacing?: boolean;
  ready: boolean;
  inPits: boolean;
  race: boolean;
  loss: number;
  lane: number;
  /** Stops the pit lane time was measured from (0: the time set in the settings). */
  laneMeasured: number;
  stop: number;
  stopFrom: 'plan' | 'set' | 'you' | 'class' | 'none';
  /** The stop set in the black box, timed from the car's measured stops. */
  plan: { fuelL: number; fuelSecs: number; tyres: number; tyreSecs: number; parallel: boolean; base: number; stood: number } | null;
  /** "you": your own stops in this car; "community": shared stops. */
  planFrom: 'you' | 'community' | null;
  /** Mandatory repairs left (s), included in the stop. */
  repair: number;
  /** [now, after]. */
  position: [number, number] | null;
  classPosition: [number, number] | null;
  ahead: RejoinCar | null;
  behind: RejoinCar | null;
  ghostPct: number | null;
}

/** Your last lap, corner by corner (each corner with the straight after it). */
export interface CornerTimes {
  lapTime: number | null;
  valid: boolean;
  by: 'corners' | 'sectors' | 'lap' | '';
  segments: { number: number; last: number; name: string; label?: string }[];
  vs: { source: 'session' | 'allTime' | 'garage61'; lapTime: number; delta: number; deltas: number[] }[];
  /** The Garage 61 reference lap per segment: its lowest speed (m/s) and gear there. */
  reference?: { minSpeed: number | null; gear: number | null }[];
}

/** Your next pit stop as set in iRacing's black box. */
export interface PitPlan {
  available: boolean;
  fuel: boolean;
  /** Litres asked for, and what will go in (no more than fits). */
  fuelAdd: number;
  fuelFits: number;
  level: number;
  capacity: number;
  /** LF, RF, LR, RR. */
  tyres: [boolean, boolean, boolean, boolean];
  /** kPa, where the car has them. */
  pressures: (number | null)[];
  compound: string | null;
  compoundWet: boolean;
  tearoff: boolean;
  fastRepair: boolean;
  fastRepairsUsed: number;
  /** -1 unlimited, null not stated. */
  fastRepairsLimit: number | null;
  repair: number;
  optRepair: number;
}

/** A car you are racing (Rival, Sector compare). */
export interface RivalCar {
  idx: number;
  number: string;
  name: string;
  team?: string;
  teamShort?: string;
  classColor: string;
  pos: number;
  classPos: number;
  /** Seconds ahead of you on the road (behind: negative). */
  gap: number;
  /** Change in gap per lap, recent laps. */
  trend: number | null;
  lastLap: number | null;
  bestLap: number | null;
  sectorsLast: (number | null)[];
  sectorsNow: (number | null)[];
  /** [your lap, gap] at each of your laps. */
  history: [number, number][];
}

export interface RivalData {
  /** A team event (drivers share cars). */
  teamRacing?: boolean;
  sectors: number;
  me: RivalCar | null;
  ahead: RivalCar | null;
  behind: RivalCar | null;
  rival: RivalCar | null;
}

export interface PlanDriver {
  name: string;
  minMinutes: number;
  maxMinutes: number;
}

export interface StintEdit {
  driver?: number | null;
  laps?: number | null;
  tyres?: boolean | null;
}

/** A race plan (crates/core/src/engine/stintplan.rs). */
export interface RacePlan {
  id: string;
  name: string;
  car: string;
  trackId: number;
  track: string;
  length: 'time' | 'laps';
  minutes: number;
  laps: number;
  start: string;
  /** A timed race's finish: the overall leader's lap time (0: yours), and the white flag lap
   *  after the clock runs out (iRacing) or not (Le Mans Ultimate). */
  leaderLapTime: number;
  lapAfterTime: boolean;
  lapTime: number;
  fuelPerLap: number;
  tank: number;
  reserveLaps: number;
  laneLoss: number;
  fuelRate: number;
  tyreSecs: number;
  tyresParallel: boolean;
  stopBase: number;
  driverChangeSecs: number;
  tyreEvery: number;
  maxStintMinutes: number;
  stintsInARow: number;
  stintCount: number;
  drivers: PlanDriver[];
  edits: StintEdit[];
}

export interface PlannedStint {
  index: number;
  driver: number;
  driverName: string;
  laps: number;
  locked: boolean;
  startLap: number;
  endLap: number;
  startSecs: number;
  endSecs: number;
  fuel: number;
  tyres: boolean;
  stopSecs: number;
  driverChange: boolean;
  current: boolean;
}

export interface PlanDriverTotal {
  name: string;
  secs: number;
  laps: number;
  stints: number;
  share: number;
  short: boolean;
  over: boolean;
}

export interface BuiltPlan {
  ok: boolean;
  totalLaps: number;
  raceSecs: number;
  maxLaps: number;
  stints: PlannedStint[];
  drivers: PlanDriverTotal[];
  pitSecs: number;
  fuelTotal: number;
  warnings: string[];
}

export interface PlanFigures {
  car: string;
  trackId: number;
  track: string;
  raceMinutes: number | null;
  raceLaps: number | null;
  lapAfterTime: boolean;
  leaderLapTime: number | null;
  lapTime: number | null;
  fuelPerLap: number | null;
  tank: number | null;
  reserveLaps: number;
  laneLoss: number;
  laneMeasured: number;
  fuelRate: number | null;
  tyreSecs: number | null;
  tyresParallel: boolean | null;
  stopBase: number | null;
  stopsMeasured: number;
  drivers: string[];
}

/** The plan in use, worked out again from the race (`live`), else as made. */
export interface StintPlanLive {
  active: boolean;
  id: string;
  name: string;
  live: boolean;
  plan: {
    built: BuiltPlan;
    stint: number;
    stintsTotal: number;
    stintsPlanned: number;
    boxLap: number | null;
    boxIn: number | null;
    boxFuel: number | null;
    boxTyres: boolean;
    nextDriver: string | null;
    plannedBoxLap: number | null;
    saveForFewer: number | null;
    stopping: boolean;
  };
  here: PlanFigures | null;
}

export interface StintData {
  available: boolean;
  teamRacing: boolean;
  stint: number;
  stintSecs: number | null;
  stintLaps: number;
  stintAvg: number | null;
  onPit: boolean;
  drivers: { userId: number; name: string; secs: number; laps: number }[];
  currentDriver: number;
  lapsLeft: number | null;
  timeLeft: number | null;
  lapsPerTank: number | null;
  stops: number | null;
  stopLoss: number | null;
}

export interface Bookmark {
  id: number;
  sessionNum: number;
  sessionTime: number;
  lap: number;
  place: string;
  car: number;
  number: string;
}

/** A wheel or button box button pressed (desktop app on Windows). */
export interface ControllerPress {
  button: string;
  label: string;
  device: string;
  seq: number;
}

/** A controller the app reads. */
export interface ControllerDevice {
  id: string;
  name: string;
}

/** SimHub: found, the plugin installed, and the answer to "install". */
export interface SimhubState {
  found: boolean;
  folder: string | null;
  installed: boolean;
  running: boolean;
  busy?: boolean;
  message?: string;
  error?: string;
}

/** What a pit stop control did ("Fuel: 42.0 L"). */
export interface PitCmd {
  text: string;
  ok: boolean;
  action: string;
  seq: number;
}

export interface TopicMap {
  controller: ControllerPress;
  controllers: ControllerDevice[];
  simhub: SimhubState;
  pitcmd: PitCmd;
  rival: RivalData;
  stint: StintData;
  stintplan: StintPlanLive;
  bookmarks: { list: Bookmark[] };
  prep: Prep;
  traffic: Traffic;
  goals: GoalsLive;
  engineer: Engineer;
  /** A question for the race engineer (a button or push to talk). */
  ask: { q: string; at: number; n: number };
  pitplan: PitPlan;
  pitrejoin: PitRejoin;
  cornertimes: CornerTimes;
  monitors: ScreenMonitor[];
  /** One window for all overlays: each monitor's host window (its place, in the logical pixels
   *  overlay positions use) and the overlays it holds, in drawing order. */
  hosts: Record<string, HostInfo>;
  laptimes: LapTimes;
  energy: Energy;
  radar: Radar;
  carsettings: CarSettings;
  tyredata: TyreData;
  forecast: Forecast;
  session: Session;
  player: Player;
  /** In the car and on pit road: sent only when it changes. */
  presence: Presence;
  cars: Cars;
  relative: Relative;
  standings: Standings;
  fuel: Fuel;
  battle: Battle;
  tyres: Tyres;
  trackmap: TrackMap;
  car: CarInfo;
  spotter: Spotter;
  incidents: Incidents;
  pit: Pit;
  safety: Safety;
  delta: DeltaRefs;
  monitor: Monitor;
  vr: VrState;
  garage61: Garage61;
  status: Status;
  config: Config;
  leagueImport: LeagueImport;
  update: UpdateState;
}

export interface Presence {
  onTrack: boolean;
  onPitRoad: boolean;
}

export interface HostInfo {
  x: number;
  y: number;
  width: number;
  height: number;
  ids: string[];
}

export type TopicName = keyof TopicMap;
