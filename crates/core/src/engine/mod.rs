//! Derived race state, recomputed every telemetry tick (60 Hz).

pub mod battle;
pub mod dashmap;
pub mod debrief;
pub mod dashsignals;
pub mod divebomb;
pub mod fuel;
pub mod incidents;
pub mod lapprofile;
pub mod memory;
pub mod laps;
pub mod pit;
pub mod pitcontrol;
pub mod pitservice;
pub mod race;
pub mod raceprep;
pub mod radar;
pub mod ratings;
pub mod sectors;
pub mod shiftpoints;
pub mod stintplan;
pub mod trackmap;
pub mod tyres;
pub mod weather;

use crate::config::{Config, Corner};
use crate::league::{ClassKey, Resolver};
use crate::model::{flags, surface, SessionDef, SessionInfo, Telemetry, MAX_CARS};
use std::collections::VecDeque;
use std::path::PathBuf;

/// Session states (irsdk_SessionState).
pub const STATE_RACING: i32 = 4;
pub const STATE_CHECKERED: i32 = 5;

/// Per-car data that only changes with the session info string or config.
#[derive(Debug, Clone, PartialEq)]
pub struct Static {
    pub idx: usize,
    pub class: ClassKey,
    /// Secondary class (League builder), if the driver has one.
    pub class2: Option<ClassKey>,
    pub name: String,
    pub abbrev: String,
    pub team: String,
    pub number: String,
    pub car: String,
    pub car_id: i64,
    pub user_id: i64,
    pub irating: i32,
    pub lic: String,
    pub lic_color: u32,
    pub club: String,
    /// Flair as sent by iRacing (shown where the country could not be recognised).
    pub flair: String,
    pub country: String,
    pub make: String,
    /// League team (Team builder): colour (None: none set), short name and logo files.
    pub team_color: Option<u32>,
    pub team_short: String,
    pub team_logo: String,
    pub team_logo_small: String,
    pub hidden: bool,
    /// iRacing car class (iRating is calculated per iRacing class even when league classes are shown).
    pub ir_class: i64,
    pub lic_class: char,
    /// Expected score against the drivers of the same iRacing class (for the iRating estimate).
    pub ir_expected: f32,
}

#[derive(Debug, Clone)]
pub struct LapRec {
    pub time: f32,
    pub wet: Option<bool>,
    pub at: f64,
    pub pit: bool,
    /// Driven (in part) under a caution or safety car: not the car's pace.
    pub caution: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CarHist {
    pub seen: bool,
    pub last_progress: f64,
    /// The car's time round its last clean lap, for the relative's gaps.
    pub profile: lapprofile::LapProfile,
    /// How far iRacing's count of laps started (CarIdxLap) runs ahead of the laps it credits
    /// (CarIdxLapCompleted, what its results and positions go by): normally 0 (on lap n+1 with
    /// n done). A tow, a reset or a lap not credited can leave it off by one or more for the
    /// rest of the race, which put a car a lap further on than it was.
    pub lap_offset: i32,
    pub lap_offset_read: bool,
    pub was_on_pit: bool,
    pub pit_stops: i32,
    /// Stops it stood in its box at (not drive-throughs): the stint planner's count.
    pub service_stops: i32,
    pub last_pit_lap: i32,
    pub stint_start_lap: i32,
    pub start_class_pos: i32,
    pub last_lap_seen: f32,
    pub pit_this_lap: bool,
    /// A caution was out at some point of this lap.
    pub caution_this_lap: bool,
    pub laps: VecDeque<LapRec>,
    /// Left the pits and has not crossed the line yet.
    pub out_lap: bool,
    /// Took the chequered flag.
    pub finished: bool,
    pub prev_completed: i32,
    /// Laps iRacing credits the car with while it is not in the world here (no position sent),
    /// and when the last was: it is still racing, out of sight.
    pub unseen: Option<(i32, f64)>,
    pub last_cross_at: f64,
    pub laps_led_overall: i32,
    pub laps_led_class: i32,
    /// Off track or stopped on track (i.e. causing a local yellow) until this session time.
    pub yellow_until: f64,
    /// Where on the lap (fraction) the yellow it is causing happened, and where it was given
    /// the meatball: for the track map, until the yellow clears or the flag is lowered.
    pub yellow_at: Option<f32>,
    pub repair_at: Option<f32>,
    speed_at: f64,
    speed_pct: f32,
    tick_at: f64,
    /// Estimated speed from track position, m/s.
    pub speed: f32,
    slow_since: Option<f64>,
    /// Off track since (cleared when back on).
    off_since: Option<f64>,
    /// Black flag seen; entered the pits while black-flagged; seconds stopped in the box.
    black: bool,
    pen_pit: bool,
    pen_stopped: f64,
    /// Last penalty served automatically detected ("DT" / "S&G 30s") and until when to show it.
    pub served: Option<(String, f64)>,
    pub pitted: bool,
    pub exit_completed: i32,
    /// Slow-down penalty (iRacing's furled black flag): since when, and the time given up so
    /// far compared with the car's normal pace. iRacing does not say how long it is.
    pub slowdown_since: Option<f64>,
    pub slowdown_lost: f32,
    slowdown_at: (f64, f32),
    /// Fuel put in at pit stops: the amount at the last stop (or so far at this one), the
    /// session total, and whether in litres (else % of a full tank). Lowest reading on this
    /// pit visit and what has gone in since.
    pub fuel_last: Option<f32>,
    pub fuel_total: f32,
    pub fuel_litres: bool,
    pub fuel_filling: bool,
    fuel_low: Option<f32>,
    fuel_now: f32,
    /// Time stationary in the pit box on this pit visit: serving a penalty (stop-and-go: the
    /// car is black-flagged while it waits) and being serviced (fuel, tyres, repairs). Stops
    /// finished on this visit, and the one under way.
    pit_now: PitStop,
    pit_cur: PitStop,
    /// The longest stop of this visit the game never showed in the car's pit stall (some
    /// cars' stall flag never comes): used when no stop in the stall was seen.
    unflagged: PitStop,
    /// The stop under way (see `BoxStop`).
    box_stop: Option<BoxStop>,
    /// The last stop's times (once the car has left the pit lane).
    pub pit_last: Option<PitStop>,
    /// On pit road (and in the world) last tick, and where and when the car drove onto it.
    lane_on: bool,
    lane_in: Option<(f64, f32)>,
    /// Off pit road since (time, lap fraction): kept on it for `LANE_GAP` in case the game
    /// only dropped the flag for a moment (it does for cars far from yours).
    lane_off: Option<(f64, f32)>,
    /// Driven on track since it joined (out of the world for `GONE_FOR` resets it): its stops
    /// are real stops, not starting the session in its box.
    raced: bool,
    gone_at: Option<f64>,
}

/// The leader's last lap takes at least this long (seconds): a crossing sooner after the white
/// flag came out is the one that started it.
const WHITE_LAP_MIN: f64 = 10.0;

/// Off pit road for less than this (seconds): still the same pit visit.
const LANE_GAP: f64 = 1.5;
/// Out of the world for longer than this (seconds): left the session or went to its garage.
const GONE_FOR: f64 = 5.0;

/// Le Mans Ultimate: cars closer than this (metres, centre to centre) are in each other.
const GHOST_M: f32 = 1.2;
/// ...seen this many times (updates) before qualifying is taken to be private.
const GHOST_HITS: u32 = 3;

/// A car on pit road that stays within this many metres of one spot may be standing in its
/// box. Generous, as other cars' positions wobble a little while they are jacked up and serviced.
const STILL_M: f32 = 2.0;
/// ...and it stood there from the first moment to the last it was this close to where it
/// mostly was: not the last metres rolling in, nor the first rolling away.
const NEAR_M: f32 = 1.0;
/// A stop counts once it lasts this long (seconds).
const STILL_FOR: f64 = 1.0;
/// Away from the spot for no longer than this (seconds) and no further than `AWAY_M`: the same
/// stop (a jump in the reported position, not the car driving off).
const AWAY_FOR: f64 = 3.0;
const AWAY_M: f32 = 8.0;

/// A car standing still on pit road: where it stopped, and each moment since (time, lap
/// fraction, black-flagged), with whether the game had it in its pit stall at any point.
#[derive(Debug, Clone, Default)]
struct BoxStop {
    anchor: f32,
    ticks: Vec<(f64, f32, bool)>,
    stall: bool,
    /// Moments away from the spot (a jump in the reported position, or the car having moved
    /// on to stop a little further along): kept until it is clear which.
    away: Vec<(f64, f32, bool)>,
    away_stall: bool,
}

impl BoxStop {
    /// The time stood: from the first moment to the last within `NEAR_M` of where the car
    /// mostly was, split into penalty (black-flagged) and service.
    fn stood(&self, track_m: f32) -> PitStop {
        if self.ticks.len() < 2 {
            return PitStop::default();
        }
        let mut ps: Vec<f32> = self.ticks.iter().map(|t| t.1).collect();
        ps.sort_by(f32::total_cmp);
        let mid = ps[ps.len() / 2];
        let near = |p: f32| {
            let d = (p - mid).abs();
            d.min(1.0 - d) * track_m <= NEAR_M
        };
        let (Some(a), Some(b)) = (self.ticks.iter().position(|t| near(t.1)), self.ticks.iter().rposition(|t| near(t.1))) else { return PitStop::default() };
        let mut out = PitStop::default();
        for w in self.ticks[a..=b].windows(2) {
            let dt = (w[1].0 - w[0].0).clamp(0.0, 1.0) as f32;
            if w[1].2 {
                out.penalty += dt;
            } else {
                out.service += dt;
            }
        }
        out
    }
}
/// Seconds a car stood in its pit box on one stop, split into the part spent serving a
/// penalty and the part being serviced.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PitStop {
    pub service: f32,
    pub penalty: f32,
}

impl PitStop {
    fn any(&self) -> bool {
        self.service + self.penalty >= 0.5
    }
}

/// Where a car is in its stint, for the "stint lap" column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stint {
    Pit,
    OutLap,
    /// Lap number within the stint (race lap number before the first stop).
    Lap(i32),
}

impl CarHist {
    /// Time in the pit box: at this stop while the car is standing in it or still in the pit
    /// lane after it (true), else at the last stop (false).
    pub fn pit_time(&self) -> Option<(PitStop, bool)> {
        let now = PitStop { service: self.pit_now.service + self.pit_cur.service, penalty: self.pit_now.penalty + self.pit_cur.penalty };
        if now.any() {
            Some((now, true))
        } else {
            self.pit_last.map(|p| (p, false))
        }
    }

    /// A stop that is over: counted if it lasted, was in the car's pit stall (not a queue in
    /// the lane) and the car drove in (not starting the session in its box, or towed there).
    fn close_box_stop(&mut self, track_m: f32) {
        self.pit_cur = PitStop::default();
        let Some(b) = self.box_stop.take() else { return };
        let p = b.stood(track_m);
        if !self.raced || ((p.service + p.penalty) as f64) < STILL_FOR {
            return;
        }
        if b.stall {
            self.pit_now.service += p.service;
            self.pit_now.penalty += p.penalty;
        } else if p.service + p.penalty > self.unflagged.service + self.unflagged.penalty {
            self.unflagged = p;
        }
    }

    /// Follows a car standing still in the pit lane (see `BoxStop`).
    fn track_box_stop(&mut self, c: &crate::model::CarTel, now: f64, black: bool, track_m: f32) {
        if !self.lane_on {
            self.close_box_stop(track_m);
            return;
        }
        let dist = |a: f32, b: f32| {
            let d = (a - b).abs();
            d.min(1.0 - d) * track_m
        };
        let stall = c.surface == surface::IN_PIT_STALL;
        let tick = (now, c.pct, black);
        let fresh = |ticks: Vec<(f64, f32, bool)>, stall: bool| BoxStop { anchor: ticks[0].1, ticks, stall, away: vec![], away_stall: false };
        match &mut self.box_stop {
            // Back at the spot after a jump: still the same stop.
            Some(b) if dist(c.pct, b.anchor) <= STILL_M => {
                b.away.clear();
                b.away_stall = false;
                b.ticks.push(tick);
                b.stall |= stall;
            }
            Some(b) if dist(c.pct, b.anchor) <= AWAY_M && b.away.first().is_none_or(|a| now - a.0 <= AWAY_FOR) => {
                b.away.push(tick);
                b.away_stall |= stall;
            }
            Some(b) if b.away.iter().any(|a| dist(c.pct, a.1) <= STILL_M) => {
                // Settled a little further along: a stop of its own from when it got there.
                let mut away = std::mem::take(&mut b.away);
                let away_stall = b.away_stall || stall;
                away.retain(|a| dist(a.1, c.pct) <= STILL_M);
                away.push(tick);
                self.close_box_stop(track_m);
                self.box_stop = Some(fresh(away, away_stall));
            }
            _ => {
                self.close_box_stop(track_m);
                self.box_stop = Some(fresh(vec![tick], stall));
            }
        }
        if let Some(b) = &self.box_stop {
            let p = b.stood(track_m);
            // Live: a stop in the stall, or while none has been, any stop after driving in.
            let counts = b.stall || !self.pit_now.any();
            self.pit_cur = if counts && self.raced && (p.service + p.penalty) as f64 >= STILL_FOR { p } else { PitStop::default() };
        }
    }

    /// Left the pit lane (or the car went to its garage): the stop, if it stopped, is done
    /// (and returned, the moment it is).
    fn end_pit_stop(&mut self, track_m: f32) -> Option<PitStop> {
        self.close_box_stop(track_m);
        // No stop seen in the stall: the longest one after driving in.
        if !self.pit_now.any() {
            self.pit_now = self.unflagged;
        }
        self.unflagged = PitStop::default();
        let done = self.pit_now.any().then_some(self.pit_now);
        if done.is_some() {
            self.pit_last = done;
        }
        self.pit_now = PitStop::default();
        done
    }

    /// Fuel put in at the last stop (or so far at this one) and over the session.
    pub fn fuel_added(&self) -> Option<(f32, f32)> {
        if self.fuel_filling {
            Some((self.fuel_now, self.fuel_total + self.fuel_now))
        } else {
            self.fuel_last.map(|l| (l, self.fuel_total))
        }
    }

    /// Follows the fuel level through pit visits: what goes in while on pit road is added.
    fn track_fuel(&mut self, reading: Option<(f32, bool)>, in_pits: bool) {
        let Some((f, litres)) = reading.filter(|_| in_pits) else {
            // Left the pit lane (or the car went to its garage): the stop is done.
            if self.fuel_low.take().is_some() && self.fuel_filling {
                self.fuel_last = Some(self.fuel_now);
                self.fuel_total += self.fuel_now;
            }
            self.fuel_filling = false;
            return;
        };
        self.fuel_litres = litres;
        let low = self.fuel_low.map_or(f, |l| l.min(f));
        self.fuel_low = Some(low);
        // More than reading noise (LMU tells fuel in steps of 1/255 of a tank).
        let step = if litres { 0.3 } else { 0.5 };
        if f - low > step {
            self.fuel_filling = true;
            self.fuel_now = f - low;
        }
    }

    /// Median of the last few non-pit laps; a robust pace estimate.
    pub fn pace(&self) -> Option<f32> {
        let mut v: Vec<f32> = self.laps.iter().rev().filter(|l| !l.pit && l.time > 0.0).take(5).map(|l| l.time).collect();
        if v.is_empty() {
            return None;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        Some(v[v.len() / 2])
    }
    /// The same over laps driven at racing speed: no pit lane, no caution or safety car.
    /// What the race clock and fuel calculator need: a few laps behind the safety car would
    /// otherwise make the race look laps shorter than it will be once it goes green.
    pub fn green_pace(&self) -> Option<f32> {
        let mut v: Vec<f32> = self.laps.iter().rev().filter(|l| !l.pit && !l.caution && l.time > 0.0).take(5).map(|l| l.time).collect();
        if v.is_empty() {
            return None;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        Some(v[v.len() / 2])
    }
    pub fn last(&self) -> Option<&LapRec> {
        self.laps.back()
    }
}

/// One entry of the computed running order.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub idx: usize,
    pub pos: i32,
    pub class_pos: i32,
    /// Gap to class leader; `None` with `gap_laps > 0` means laps down.
    pub gap: Option<f32>,
    pub gap_laps: i32,
    pub interval: Option<f32>,
    pub interval_laps: i32,
    /// The same against the overall leader and the car ahead overall, for one overall list.
    pub gap_overall: Option<f32>,
    pub gap_overall_laps: i32,
    pub interval_overall: Option<f32>,
    pub interval_overall_laps: i32,
}

#[derive(Debug, Clone)]
pub struct ClassSummary {
    pub key: ClassKey,
    pub count: usize,
    pub sof: i32,
    pub best_lap: Option<(usize, f32)>,
}

pub struct Engine {
    pub tel: Telemetry,
    pub info: SessionInfo,
    pub connected: bool,
    pub source: &'static str,
    pub cfg: Config,
    pub resolver: Resolver,
    pub statics: Vec<Option<Static>>,
    /// Bumped whenever `statics` is rebuilt, so the `drivers` topic is only re-sent then.
    pub statics_rev: u64,
    pub hist: Vec<CarHist>,
    pub order: Vec<Row>,
    pub classes: Vec<ClassSummary>,
    pub fuel: fuel::FuelTracker,
    /// Virtual energy used per lap (Le Mans Ultimate), in % of the allowance.
    pub energy: fuel::FuelTracker,
    /// Fuel use per car/track combination from earlier sessions.
    pub fuel_history: fuel::History,
    fuel_combo: String,
    /// The best rpm to change up in each gear, learned per car from the player's driving.
    pub shift: shiftpoints::ShiftPoints,
    pub weather: weather::WeatherTracker,
    pub battle: battle::BattleTracker,
    pub map: trackmap::Recorder,
    /// Your best laps (this session, all time) for the delta bar.
    pub laps: laps::LapRecorder,
    pub sectors: sectors::SectorTracker,
    pub incidents: incidents::IncidentTracker,
    /// The SimHub race dashboard's background signals and setting changes.
    pub dash: dashsignals::DashSignals,
    /// The SimHub race dashboard's track map picture, and when it was last looked at.
    pub dash_map: dashmap::DashMap,
    dash_map_at: f64,
    /// The accent your row's highlights were last drawn in (see `dashmap::me_rows`).
    pub dash_me_rows: Option<String>,
    pub pit: pit::PitTracker,
    /// How long your stops take for fuel and tyres, learned per car.
    pub pit_service: pitservice::PitService,
    /// Every car's sector times, the gap to each car at your laps, your stints, bookmarks.
    pub sector_times: race::SectorTimes,
    pub gap_history: race::GapHistory,
    pub stints: race::Stints,
    pub bookmarks: race::Bookmarks,
    /// The driver you picked as your rival (customer id).
    pub rival: Option<i64>,
    /// Your fastest lap in this car at this track, from iRacing: (car id, track id, seconds).
    pub iracing_best: Option<(i64, i64, f32)>,
    /// Your best and optimal laps from iRacing's lap files (the car and track you are at), and
    /// a count bumped when they change.
    pub iracing_laps: (Option<crate::garage61::Reference>, Option<crate::garage61::Reference>),
    pub iracing_laps_rev: u64,
    /// Garage 61's reference lap and numbers (for the car and track in it; see [`Engine::g61`]).
    pub garage61: crate::garage61::Live,
    pub garage61_rev: u64,
    /// The car close behind closing too fast as you brake (spotter topic).
    pub dive: divebomb::DiveBomb,
    /// The car as it was at your last race start, and your starts (pre-race check, starts).
    pub prep: raceprep::RacePrep,
    /// Every session driven, written out lap by lap (Race history).
    pub debrief: debrief::Recorder,
    /// Opponent profiles and incident maps, kept between sessions.
    pub memory: memory::Memory,
    /// Your car's fuel flow at full throttle (litres a second, smoothed), for the fuel coach.
    pub fuel_flow_full: f32,
    my_completed: i32,
    bookmarks_subsession: i64,
    /// The player's pit lane state this tick.
    pub pit_out: pit::PitOut,
    /// Corners of the current track (custom > downloaded > source-provided).
    pub corners: Vec<Corner>,
    pub corners_source: &'static str,
    /// Named straights of the track (the app's own track data).
    pub straights: Vec<Corner>,
    /// The official map drawn out of scale along the lap, pinned to the real lap (from an
    /// outline recorded by driving the track); None when it is close enough as drawn.
    pub lap_warp: Option<crate::corners::LapWarp>,
    /// What the corners were last worked out from (track, official map, recorded outline).
    corners_from: (i64, usize, usize, u64),
    /// Le Mans Ultimate's weather forecast, while LMU is read.
    pub lmu_forecast: Option<crate::source::lmu::extras::Forecast>,
    remote_track: Option<(i64, crate::corners::TrackData, &'static str)>,
    /// Starting grid (car indices, pole first) from qualifying, kept on disk per subsession.
    pub grid: Vec<usize>,
    grid_dir: Option<PathBuf>,
    grid_saved: (i64, Vec<usize>),
    /// Live iRating change estimate per car (races only).
    ir: Vec<Option<f32>>,
    /// Countries from the iRacing Data API for drivers the session info has none for.
    remote_countries: std::collections::BTreeMap<i64, String>,
    /// Session time the leader took the chequered flag.
    checkered_at: Option<f64>,
    /// The player's lap whose position was last written to the log (race only).
    logged_pos_lap: i32,
    /// When the game first showed the white flag this race (the leader on its last lap).
    white_at: Option<f64>,
    last_session: (i64, i32),
    last_state: i32,
    /// Le Mans Ultimate qualifying: times two cars were seen in the same spot on track (they
    /// pass through each other, so each driver is alone: private qualifying).
    ghost_hits: u32,
}

impl Engine {
    pub fn new(cfg: Config, data_dir: Option<PathBuf>) -> Self {
        let mut e = Self {
            tel: Telemetry::default(),
            info: SessionInfo::default(),
            connected: false,
            source: "none",
            resolver: Resolver::default(),
            cfg,
            statics: vec![None; MAX_CARS],
            statics_rev: 0,
            hist: vec![CarHist::default(); MAX_CARS],
            order: vec![],
            classes: vec![],
            fuel: Default::default(),
            energy: Default::default(),
            fuel_history: fuel::History::load(data_dir.as_ref().map(|d| d.join("fuel-history.json"))),
            shift: shiftpoints::ShiftPoints::load(data_dir.as_ref().map(|d| d.join("shift-points.json"))),
            fuel_combo: String::new(),
            weather: Default::default(),
            battle: Default::default(),
            map: trackmap::Recorder::new(data_dir.as_ref().map(|d| d.join("trackmaps"))),
            laps: laps::LapRecorder::new(data_dir.as_ref().map(|d| d.join("laps"))),
            incidents: Default::default(),
            dash: Default::default(),
            dash_map: dashmap::DashMap::new(data_dir.as_ref().map(|d| d.join("simhub"))),
            dash_map_at: f64::MIN,
            dash_me_rows: None,
            pit: pit::PitTracker::new(data_dir.as_ref().map(|d| d.join("pit-lines.json"))),
            pit_service: pitservice::PitService::new(data_dir.as_ref().map(|d| d.join("pit-service.json"))),
            sector_times: Default::default(),
            gap_history: Default::default(),
            stints: Default::default(),
            bookmarks: Default::default(),
            rival: None,
            iracing_best: None,
            iracing_laps: (None, None),
            iracing_laps_rev: 0,
            garage61: Default::default(),
            garage61_rev: 0,
            dive: Default::default(),
            prep: raceprep::RacePrep::load(data_dir.as_ref().map(|d| d.join("race-prep.json"))),
            debrief: debrief::Recorder::new(data_dir.as_ref().map(|d| d.join("history"))),
            memory: memory::Memory::load(data_dir.clone()),
            fuel_flow_full: 0.0,
            my_completed: -1,
            bookmarks_subsession: 0,
            pit_out: Default::default(),
            grid: vec![],
            grid_dir: data_dir.map(|d| d.join("grids")),
            grid_saved: (0, vec![]),
            ir: vec![None; MAX_CARS],
            sectors: Default::default(),
            corners: vec![],
            corners_source: "none",
            straights: vec![],
            lap_warp: None,
            corners_from: (0, 0, 0, 0),
            lmu_forecast: None,
            remote_track: None,
            remote_countries: Default::default(),
            checkered_at: None,
            logged_pos_lap: -1,
            white_at: None,
            last_session: (-1, -1),
            last_state: 0,
            ghost_hits: 0,
        };
        e.set_config(e.cfg.clone());
        e
    }

    pub fn set_config(&mut self, cfg: Config) {
        self.cfg = cfg;
        self.resolver = Resolver::new(self.pick_league());
        self.rebuild_statics();
        self.refresh_corners();
    }

    /// The league to apply to this session. Automatic: the league built for the session's
    /// iRacing league ID, or none (official races, other leagues). Otherwise the one picked.
    pub fn pick_league(&self) -> Option<crate::config::League> {
        let cfg = &self.cfg;
        if cfg.league_mode == "always" {
            return cfg.active_league.as_ref().and_then(|id| cfg.leagues.iter().find(|l| &l.id == id)).cloned();
        }
        let id = self.info.league_id;
        (id > 0).then(|| cfg.leagues.iter().find(|l| l.iracing_league_id == id)).flatten().cloned()
    }

    /// Corner data fetched or generated outside the engine for `track_id`.
    pub fn set_remote_corners(&mut self, track_id: i64, corners: Vec<Corner>, source: &'static str) {
        self.set_track_data(track_id, crate::corners::TrackData { corners, ..Default::default() }, source);
    }

    /// Track data (corners, straights, pit entry/exit) fetched outside the engine for `track_id`.
    pub fn set_track_data(&mut self, track_id: i64, data: crate::corners::TrackData, source: &'static str) {
        self.remote_track = Some((track_id, data, source));
        self.refresh_corners();
    }

    /// Downloaded data for the current track (straights, pit entry/exit), if any.
    pub fn track_data(&self) -> Option<&crate::corners::TrackData> {
        self.remote_track.as_ref().filter(|r| r.0 == self.info.track_id).map(|r| &r.1)
    }

    /// Short name for an iRacing car class ("GT3 Class" → "GT3"), by the app's own rules.
    fn short_class(&self, d: &crate::model::Driver) -> Option<String> {
        short_class_name(&d.class_name, self.cfg.short_class_names)
    }

    pub fn set_remote_countries(&mut self, c: std::collections::BTreeMap<i64, String>) {
        self.remote_countries = c;
        self.rebuild_statics();
    }

    /// iRacing's official map for the current track (its outline and turn numbers).
    pub fn set_official_map(&mut self, m: crate::engine::trackmap::TrackMap) {
        self.map.set_official(m);
        self.refresh_corners();
    }

    /// The corners: your own list for the track, else the turns of iRacing's map named from the
    /// app's own track data, else the built-in simulator's; and the straights and the fit of an
    /// out-of-scale map that go with them.
    fn refresh_corners(&mut self) {
        let id = self.info.track_id;
        let official = self.map.official.as_ref().filter(|m| m.track_id == id && !m.turns.is_empty());
        // An outline recorded by driving the track: where each point really is on the lap.
        let recorded = self.map.map.as_ref().filter(|m| m.track_id == id && matches!(m.source.as_str(), "recorded" | "library"));
        self.lap_warp = match (official, recorded) {
            (Some(o), Some(r)) if o.source == "iracing" => crate::corners::LapWarp::from_outlines(&o.points, &r.points, &o.turns),
            _ => None,
        };
        self.corners_from = (id, official.map_or(0, |o| o.turns.len()), recorded.map_or(0, |r| r.points.len()), self.map.official_rev());
        let names = official.and_then(|o| crate::trackdata::names_for(&self.info.track_name, o.turns.len()));
        // The turns where the car really is on the lap.
        let real: Vec<[f32; 2]> =
            official.map(|o| o.turns.iter().map(|t| [t[0], self.lap_warp.as_ref().map_or(t[1], |w| w.to_real(t[1]))]).collect()).unwrap_or_default();
        self.straights = crate::trackdata::straights(&real, names.as_ref());
        if let Some(c) = self.cfg.track_corners.get(&id.to_string()).filter(|c| !c.is_empty()) {
            self.corners = c.clone();
            self.corners_source = "custom";
        } else if !real.is_empty() {
            self.corners = crate::trackdata::corners_from_turns(&real, names.as_ref());
            self.corners_source = "iracing";
        } else if let Some((_, d, src)) = self.remote_track.as_ref().filter(|r| r.0 == id && !r.1.corners.is_empty()) {
            self.corners = d.corners.clone();
            self.corners_source = src;
        } else {
            self.corners.clear();
            self.corners_source = "none";
        }
        self.map.revision += 1;
    }

    /// Corners per lap, estimated from the track length when no corner data exists.
    pub fn corners_per_lap(&self) -> f32 {
        if !self.corners.is_empty() {
            self.corners.len() as f32
        } else {
            (self.info.track_length_km * 3.0).max(6.0)
        }
    }

    /// Compass heading (degrees, 0-360) of the focus car. The player's own yaw while driving;
    /// otherwise the direction of the track where the watched car is.
    pub fn focus_heading(&self) -> Option<f32> {
        let t = &self.tel;
        let idx = t.focus_idx()?;
        let is_player = usize::try_from(t.player_idx).ok() == Some(idx);
        let rad = if is_player && t.driving() { Some(t.yaw_north) } else { self.map.heading_at(t.cars[idx].pct).or_else(|| is_player.then_some(t.yaw_north)) };
        rad.map(|r| r.to_degrees().rem_euclid(360.0))
    }

    pub fn stint(&self, idx: usize) -> Stint {
        let (c, h) = (&self.tel.cars[idx], &self.hist[idx]);
        if c.on_pit_road {
            Stint::Pit
        } else if h.out_lap {
            Stint::OutLap
        } else if h.pitted {
            Stint::Lap((c.lap_completed - h.exit_completed).max(1))
        } else {
            Stint::Lap(c.lap.max(1))
        }
    }

    /// Incidents of a car this session (live for the player, from the session string otherwise).
    pub fn incidents(&self, idx: usize) -> i32 {
        if idx as i32 == self.tel.player_idx {
            self.tel.incidents
        } else {
            self.info.driver(idx).map(|d| d.incidents).unwrap_or(0)
        }
    }

    /// Other drivers' incident counts are hidden in many sessions; assume visible once any is non-zero.
    pub fn incidents_visible(&self, idx: usize) -> bool {
        idx as i32 == self.tel.player_idx || self.info.drivers.iter().any(|d| d.incidents > 0 && d.car_idx as i32 != self.tel.player_idx)
    }

    /// Fuel history key for the player's car at this track ("" while unknown).
    /// Garage 61's reference lap and numbers when they are for the car and track driven now.
    pub fn g61(&self) -> Option<&crate::garage61::Live> {
        let car = self.info.driver(self.info.player_car_idx.max(0) as usize).map(|d| d.car_id)?;
        (car > 0 && self.garage61.car_id == car && self.garage61.track_id == self.info.track_id).then_some(&self.garage61)
    }

    pub fn fuel_key(&self) -> String {
        let car = self.info.driver(self.info.player_car_idx.max(0) as usize).map(|d| d.car_id).unwrap_or(0);
        if car > 0 && self.info.track_id > 0 {
            fuel::History::key(car, self.info.track_id)
        } else {
            String::new()
        }
    }

    pub fn ir_delta(&self, idx: usize) -> Option<f32> {
        self.ir.get(idx).copied().flatten()
    }

    /// iRating change of every car if the race finished now. The field is every registered
    /// driver of the class (also those who have not loaded in yet), in running order; before
    /// the start, in grid order. Drivers who never took part count as non-starters.
    fn compute_ir(&mut self) {
        self.ir.iter_mut().for_each(|v| *v = None);
        if !self.is_race() {
            return;
        }
        let racing = self.tel.session_state >= STATE_RACING;
        let mut ordered: Vec<usize> = self.order.iter().map(|r| r.idx).collect();
        let registered = (0..MAX_CARS).filter(|&i| self.statics[i].is_some());
        for i in self.grid.iter().copied().chain(registered.collect::<Vec<_>>()) {
            if self.statics.get(i).is_some_and(|s| s.is_some()) && !ordered.contains(&i) {
                ordered.push(i);
            }
        }
        let mut classes: std::collections::BTreeMap<i64, Vec<usize>> = Default::default();
        for i in ordered {
            classes.entry(self.statics[i].as_ref().unwrap().ir_class).or_default().push(i);
        }
        for idxs in classes.values() {
            let expected: Vec<f32> = idxs.iter().map(|&i| self.statics[i].as_ref().unwrap().ir_expected).collect();
            let started: Vec<bool> = idxs.iter().map(|&i| !racing || self.hist[i].seen || self.tel.cars[i].in_world()).collect();
            for (k, c) in ratings::ir_changes(&expected, &started).into_iter().enumerate() {
                self.ir[idxs[k]] = Some(c);
            }
        }
    }

    /// The starting grid: qualifying results carried into the race, else the last qualifying
    /// session of the event, else the grid saved for this subsession (e.g. after a restart).
    fn refresh_grid(&mut self) {
        let sub = self.info.subsession_id;
        let path = self.grid_dir.as_ref().filter(|_| sub > 0).map(|d| d.join(format!("{sub}.json")));
        let order = self.qualify_order();
        if !order.is_empty() {
            if let Some(p) = path.filter(|_| self.grid_saved != (sub, order.clone())) {
                if let Some(d) = p.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(p, serde_json::to_string(&order).unwrap_or_default());
                self.grid_saved = (sub, order.clone());
            }
            self.grid = order;
        } else if let Some(saved) = path.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str::<Vec<usize>>(&s).ok()) {
            self.grid = saved;
        } else {
            self.grid.clear();
        }
    }

    /// The goals set for the car and track driven now.
    pub fn goal(&self) -> Option<&crate::config::Goal> {
        let me = usize::try_from(self.tel.player_idx).ok().and_then(|i| self.info.driver(i))?;
        self.cfg.goals.iter().find(|g| g.track_id == self.info.track_id && g.car.eq_ignore_ascii_case(&me.car_name) && g.is_set())
    }

    /// Opponent profiles and the track's incident map (see `memory`), and the fuel flow at full
    /// throttle.
    fn remember(&mut self) {
        let Some(me) = usize::try_from(self.tel.player_idx).ok().filter(|&i| i < self.tel.cars.len()) else { return };
        let cars: Vec<memory::CarNow> = (0..self.tel.cars.len())
            .filter(|&i| i != me && self.tel.cars[i].in_world())
            .filter_map(|i| {
                let s = self.static_of(i)?;
                Some(memory::CarNow { idx: i, user_id: s.user_id, name: s.name.clone(), gap: Some(self.relative_gap(me, i)) })
            })
            .collect();
        let dive = self.dive.alert.as_ref().map(|a| a.idx);
        self.memory.update(&self.tel, (self.info.subsession_id, self.tel.session_num), self.info.track_id, &cars, me, dive);
        // iRacing gives the fuel flow in kg an hour; its fuel weighs about 0.75 kg a litre.
        let t = &self.tel;
        if t.throttle > 0.97 && t.fuel_use_per_hour > 0.0 && t.is_on_track && !t.on_pit_road {
            let lps = t.fuel_use_per_hour / 0.75 / 3600.0;
            self.fuel_flow_full = if self.fuel_flow_full > 0.0 { self.fuel_flow_full * 0.995 + lps * 0.005 } else { lps };
        }
    }

    /// This session's lap for the race debrief (see `debrief`).
    fn record_debrief(&mut self) {
        let Some(me) = usize::try_from(self.tel.player_idx).ok().filter(|&i| i < self.tel.cars.len()) else { return };
        let Some(d) = self.info.driver(me) else { return };
        let Some(class) = self.static_of(me).map(|s| s.class.clone()) else { return };
        let field = self.statics.iter().flatten().filter(|x| x.class.id == class.id).count() as i32;
        let sof = self.classes.iter().find(|c| c.key.id == class.id).map_or(0, |c| c.sof);
        let c = &self.tel.cars[me];
        let (_, sr) = d.licence();
        let now = debrief::Now {
            key: (self.info.subsession_id, self.tel.session_num),
            source: self.source,
            track: format!("{} {}", self.info.track_display_name, self.info.track_config).trim().to_string(),
            track_id: self.info.track_id,
            session: self.session_def().map(|x| x.kind.clone()).unwrap_or_default(),
            is_race: self.is_race(),
            car: d.car_name.clone(),
            car_id: d.car_id,
            class: class.name.clone(),
            class_color: format!("#{:06x}", class.color & 0xFF_FFFF),
            field,
            sof,
            completed: c.lap_completed,
            last_lap: c.last_lap,
            time: self.tel.session_time,
            pos: c.class_position,
            overall: c.position,
            incidents: self.tel.incidents,
            fuel: self.tel.fuel_level,
            on_pit_road: c.on_pit_road,
            racing: self.tel.session_state >= STATE_RACING,
            ir: d.irating,
            sr,
            ir_estimate: self.ir_delta(me),
            sr_estimate: self.sr_delta(me),
        };
        self.debrief.goals = self.goal().cloned();
        self.debrief.update(&now);
    }

    pub fn sr_delta(&self, idx: usize) -> Option<f32> {
        let s = self.static_of(idx)?;
        if !self.incidents_visible(idx) {
            return None;
        }
        let c = &self.tel.cars[idx];
        let per_lap = self.corners_per_lap();
        let passed = if self.corners.is_empty() { c.pct.max(0.0) * per_lap } else { self.corners.iter().filter(|k| k.end <= c.pct).count() as f32 };
        let corners = c.lap_completed.max(0) as f32 * per_lap + passed;
        // Your licence class and safety rating now ("B 3.21"): no rating (another game, an AI
        // car), no estimate.
        let (_, sr) = self.info.driver(idx).map(|d| d.licence())?;
        if sr <= 0.0 {
            return None;
        }
        Some(ratings::sr_change(s.lic_class, sr, corners, self.incidents(idx)))
    }

    /// League points for the current running position, and the projected championship total.
    /// Best lap this session, from telemetry or (for cars no longer in the world) the results.
    pub fn best_lap(&self, idx: usize) -> Option<f32> {
        let b = self.tel.cars[idx].best_lap;
        if b > 0.0 {
            return Some(b);
        }
        self.result(idx).map(|r| r.fastest_time).filter(|&t| t > 0.0)
    }

    pub fn last_lap(&self, idx: usize) -> Option<f32> {
        let l = self.tel.cars[idx].last_lap;
        if l > 0.0 {
            return Some(l);
        }
        self.result(idx).map(|r| r.last_time).filter(|&t| t > 0.0)
    }

    fn result(&self, idx: usize) -> Option<&crate::model::ResultPos> {
        self.session_def().and_then(|d| d.results.iter().find(|r| r.car_idx == idx))
    }

    /// Qualifying order (car indices) for pole bonuses: carried-over results, else the last qualifying session.
    fn qualify_order(&self) -> Vec<usize> {
        if !self.info.qualify.is_empty() {
            return self.info.qualify.iter().map(|r| r.car_idx).collect();
        }
        let q = self.info.sessions.iter().rfind(|s| s.kind.to_lowercase().contains("qualify") && !s.results.is_empty());
        let mut res: Vec<&crate::model::ResultPos> = q.map(|s| s.results.iter().collect()).unwrap_or_default();
        res.sort_by_key(|r| r.position);
        res.iter().map(|r| r.car_idx).collect()
    }

    /// Cars in the same points group as `idx` (its class, or everyone for overall scoring).
    fn points_group(&self, idx: usize, overall: bool) -> Vec<usize> {
        let class = self.static_of(idx).map(|s| s.class.id.clone());
        self.order.iter().map(|r| r.idx).filter(|&i| overall || self.static_of(i).map(|s| &s.class.id) == class.as_ref()).collect()
    }

    pub fn points(&self, idx: usize) -> (Option<f32>, Option<f32>) {
        let Some(league) = self.resolver.league() else { return (None, None) };
        let (Some(r), Some(s)) = (self.row(idx), self.static_of(idx)) else { return (None, None) };
        if !self.is_race() {
            return (None, None);
        }
        let p = &league.points;
        let overall = p.basis == "overall";
        let pos = if overall { r.pos } else { r.class_pos };
        let fastest = if overall {
            self.classes.iter().filter_map(|c| c.best_lap).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0)
        } else {
            self.classes.iter().find(|c| c.key.id == s.class.id).and_then(|c| c.best_lap).map(|b| b.0)
        };
        let group = self.points_group(idx, overall);
        let pole = self.qualify_order().into_iter().find(|i| group.contains(i));
        let led = |i: usize| if overall { self.hist[i].laps_led_overall } else { self.hist[i].laps_led_class };
        let most = group.iter().copied().max_by_key(|&i| led(i)).filter(|&i| led(i) > 0);
        let pts = ratings::points(p, pos, fastest == Some(idx)).map(|base| {
            base + if pole == Some(idx) { p.pole_bonus } else { 0.0 }
                + if led(idx) > 0 { p.lap_led_bonus } else { 0.0 }
                + if most == Some(idx) { p.most_laps_led_bonus } else { 0.0 }
                + p.finish_bonus
        });
        let season = league.season_points.iter().find(|e| e.customer_id == s.user_id).map(|e| e.points);
        let total = match (season, pts) {
            (Some(a), Some(b)) => Some(a + b),
            (Some(a), None) => Some(a),
            (None, b) if !league.season_points.is_empty() => b,
            _ => None,
        };
        (pts, total)
    }

    pub fn set_session(&mut self, info: SessionInfo) {
        let track_changed = info.track_id != self.info.track_id;
        let league_changed = info.league_id != self.info.league_id;
        // The track's rubber as the game gives it for each session, in the log whenever it
        // changes: what the track state field shows, checked against the game.
        let rubber = |i: &SessionInfo| {
            i.sessions
                .iter()
                .map(|s| format!("{} {}: {}", s.num, s.kind, if s.rubber.trim().is_empty() { "-" } else { s.rubber.trim() }))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let now = rubber(&info);
        if !info.sessions.is_empty() && now != rubber(&self.info) {
            log::info!("track rubber by session (as the game gives it): {now}");
        }
        self.info = info;
        if league_changed {
            self.resolver = Resolver::new(self.pick_league());
        }
        if track_changed {
            self.map.load(self.info.track_id, &self.info.track_display_name);
        }
        self.rebuild_statics();
        self.refresh_grid();
        if track_changed {
            self.refresh_corners();
        }
    }

    fn rebuild_statics(&mut self) {
        let mut statics = vec![None; MAX_CARS];
        for d in &self.info.drivers {
            if d.car_idx >= MAX_CARS || d.is_spectator || d.is_pace_car || d.car_idx as i32 == self.info.pace_car_idx {
                continue;
            }
            let (name, team, hidden) = self.resolver.display(d);
            let lt = self.resolver.team_of(&team);
            let (team_color, team_short, team_logo, team_logo_small) = match lt {
                Some(t) => (crate::league::parse_color(&t.color), t.short.trim().to_string(), t.logo.clone(), t.logo_small.clone()),
                None => (None, String::new(), String::new(), String::new()),
            };
            let mut class = self.resolver.class_of(d);
            if class.id.starts_with("ir") {
                if let Some(short) = self.short_class(d) {
                    class.name = short;
                }
            }
            statics[d.car_idx] = Some(Static {
                idx: d.car_idx,
                class,
                class2: self.resolver.secondary_of(d),
                abbrev: if d.abbrev.is_empty() { name.clone() } else { d.abbrev.clone() },
                name,
                team,
                number: self.resolver.car_number(d),
                car: if d.car_short.is_empty() { d.car_name.clone() } else { d.car_short.clone() },
                car_id: d.car_id,
                user_id: d.user_id,
                irating: d.irating,
                lic: d.lic_string.clone(),
                lic_color: d.lic_color,
                club: d.club.clone(),
                flair: d.flair.clone(),
                country: Some(override_country(&self.resolver, d.user_id))
                    .filter(|c| !c.is_empty())
                    .or_else(|| (!d.country.is_empty()).then(|| d.country.clone()))
                    .or_else(|| self.remote_countries.get(&d.user_id).cloned())
                    .unwrap_or_default(),
                make: d.make.clone(),
                team_color,
                team_short,
                team_logo,
                team_logo_small,
                hidden,
                ir_class: d.class_id,
                lic_class: d.licence().0,
                ir_expected: 0.0,
            });
        }
        // Expected scores per iRacing class for the iRating estimate (iRatings only change with the session string).
        let mut groups: std::collections::BTreeMap<i64, Vec<usize>> = Default::default();
        for s in statics.iter().flatten() {
            groups.entry(s.ir_class).or_default().push(s.idx);
        }
        for idxs in groups.values() {
            let irs: Vec<i32> = idxs.iter().map(|&i| statics[i].as_ref().unwrap().irating).collect();
            for (k, e) in ratings::expected_scores(&irs).into_iter().enumerate() {
                statics[idxs[k]].as_mut().unwrap().ir_expected = e;
            }
        }
        // iRacing re-sends the session info every few seconds in a race (each results change):
        // the drivers' details are only sent out again to the overlays when they changed.
        if statics != self.statics {
            self.statics = statics;
            self.statics_rev += 1;
        }
    }

    /// Forget everything about the current session (simulator closed).
    pub fn reset(&mut self) {
        self.connected = false;
        self.tel = Telemetry::default();
        self.set_session(SessionInfo::default());
        self.hist = vec![CarHist::default(); MAX_CARS];
        self.order.clear();
        self.classes.clear();
        self.battle = Default::default();
        self.last_session = (-1, -1);
    }

    pub fn session_def(&self) -> Option<&SessionDef> {
        self.info.session(self.tel.session_num)
    }

    /// How a timed race ends (see `fuel::finish_lap`): iRacing runs one more lap after the
    /// leader's first crossing once the clock runs out (the white flag lap); Le Mans Ultimate
    /// ends the race at that crossing.
    pub fn lap_after_time(&self) -> bool {
        matches!(self.source, "iracing" | "mock")
    }

    /// The white flag is out this race (the leader on its last lap), and the leader has taken
    /// the chequered flag.
    pub fn white_flag_out(&self) -> bool {
        self.white_at.is_some()
    }

    pub fn leader_finished(&self) -> bool {
        self.checkered_at.is_some()
    }

    pub fn is_race(&self) -> bool {
        self.session_def().is_some_and(|s| s.is_race())
    }

    /// Driving alone in a private qualifying session, with the "hide other cars" switch on: the
    /// other cars are on track in sessions of their own, so they are not around you (relative,
    /// radar, track map, spotter, battle). iRacing: Lone Qualify (each driver alone, as in
    /// official races), not Open Qualify, where everyone is out together. Le Mans Ultimate does
    /// not say which kind its qualifying is: private once the other cars are seen to pass
    /// through each other (see `watch_ghosts`), open (everyone shows) until then.
    pub fn alone_on_track(&self) -> bool {
        self.cfg.lmu_private_qualifying
            && self.session_def().is_some_and(|s| {
                let qualifying = crate::config::session_category(&s.kind) == "qualifying";
                qualifying && if self.source == "lmu" { self.ghost_hits >= GHOST_HITS } else { s.kind.to_lowercase().contains("lone") }
            })
    }

    /// Every car's sectors, the gaps at your laps, and your stints.
    fn follow_race(&mut self) {
        let now = self.tel.session_time;
        let cars: Vec<(bool, bool, f32)> = self.tel.cars.iter().map(|c| (c.in_world(), c.on_pit_road, c.pct)).collect();
        self.sector_times.update(&self.info.sectors, now, &cars);
        let Some(me) = usize::try_from(self.tel.player_idx).ok().filter(|&i| i < MAX_CARS) else { return };
        let c = &self.tel.cars[me];
        let completed = self.my_completed >= 0 && c.lap_completed > self.my_completed;
        if c.in_world() {
            self.my_completed = c.lap_completed;
        }
        if completed {
            let reference = self.ref_lap(me);
            let mine = self.progress(me);
            let gaps: Vec<Option<f32>> = (0..MAX_CARS)
                .map(|i| {
                    (i != me && (self.tel.cars[i].in_world() || self.hist[i].seen) && self.static_of(i).is_some())
                        .then(|| ((self.progress(i) - mine) * reference as f64) as f32)
                })
                .collect();
            self.gap_history.push(c.lap_completed, gaps);
        }
        let driver = self.static_of(me).map(|s| (s.user_id, s.name.clone()));
        let (on_track, on_pit, last) = (self.tel.is_on_track && c.in_world(), self.tel.on_pit_road, c.last_lap);
        self.stints.update(now, on_track, on_pit, driver.as_ref().map(|(i, n)| (*i, n.as_str())), last, completed);
    }

    /// The car ahead of you in your class becomes your rival (or, if it already is, no rival).
    pub fn rival_ahead(&mut self) {
        let ahead = self.class_neighbour(-1).and_then(|i| self.static_of(i)).map(|s| s.user_id);
        self.rival = if ahead.is_some() && ahead == self.rival { None } else { ahead };
        log::info!("rival: {:?}", self.rival);
    }

    /// The car `dir` places from the focus car in its class (-1 ahead, +1 behind).
    pub fn class_neighbour(&self, dir: i32) -> Option<usize> {
        let me = self.tel.focus_idx()?;
        let cls = &self.static_of(me)?.class.id;
        let in_class: Vec<usize> = self.order.iter().map(|r| r.idx).filter(|&i| self.static_of(i).is_some_and(|s| &s.class.id == cls)).collect();
        let k = in_class.iter().position(|&i| i == me)? as i32 + dir;
        usize::try_from(k).ok().and_then(|k| in_class.get(k).copied())
    }

    /// Mark this moment to watch again: the car you are watching, where on the lap.
    pub fn bookmark(&mut self) {
        let Some(car) = self.tel.focus_idx() else { return };
        let c = &self.tel.cars[car];
        let place = self
            .corners
            .iter()
            .find(|k| if k.start <= k.end { (k.start - 0.01..=k.end + 0.01).contains(&c.pct) } else { c.pct >= k.start || c.pct <= k.end })
            .map(|k| if k.number > 0 { format!("T{}", k.number) } else { k.name.clone() })
            .unwrap_or_else(|| {
                let k = self.info.sectors.partition_point(|&s| s <= c.pct).max(1);
                format!("S{k}")
            });
        let number = self.static_of(car).map(|s| s.number.clone()).unwrap_or_default();
        log::info!("bookmark: lap {} {place}, car #{number}", c.lap);
        self.bookmarks.add(race::Bookmark { id: 0, session_num: self.tel.session_num, session_time: self.tel.session_time, lap: c.lap, place, car, number });
    }

    /// Le Mans Ultimate qualifying: two cars on track in the same spot (within `GHOST_M` on the
    /// map and along the lap, so not a bridge over the track) can only be ghosts of each other:
    /// private qualifying, where each driver drives alone. Counted until it is sure.
    fn watch_ghosts(&mut self) {
        if self.source != "lmu" || self.ghost_hits >= GHOST_HITS {
            return;
        }
        if !self.session_def().is_some_and(|s| crate::config::session_category(&s.kind) == "qualifying") {
            return;
        }
        let lap_m = self.info.track_length_km.max(0.5) * 1000.0;
        let on_track: Vec<([f32; 2], f32)> = self
            .tel
            .cars
            .iter()
            .filter(|c| c.in_world() && !c.on_pit_road && c.surface == surface::ON_TRACK)
            .filter_map(|c| c.pos.map(|p| (p, c.pct)))
            .collect();
        let found = on_track.iter().enumerate().any(|(i, a)| {
            on_track[i + 1..].iter().any(|b| {
                let along = (a.1 - b.1).abs();
                let along = along.min(1.0 - along) * lap_m;
                along < 3.0 && (a.0[0] - b.0[0]).hypot(a.0[1] - b.0[1]) < GHOST_M
            })
        });
        if found {
            self.ghost_hits += 1;
            if self.ghost_hits == GHOST_HITS {
                log::info!(
                    "qualifying: cars pass through each other, so it is private qualifying (other cars left off the relative, track map, radar and alerts)"
                );
            }
        }
    }

    pub fn under_caution(&self) -> bool {
        self.tel.session_flags & (flags::CAUTION | flags::CAUTION_WAVING) != 0
    }

    pub fn static_of(&self, idx: usize) -> Option<&Static> {
        self.statics.get(idx).and_then(|s| s.as_ref())
    }

    /// How far round the race a car is (laps and the fraction of this one), by the laps iRacing
    /// credits it with.
    pub fn progress(&self, idx: usize) -> f64 {
        let c = &self.tel.cars[idx];
        if c.in_world() {
            c.progress() - self.hist[idx].lap_offset as f64
        } else if let Some((done, at)) = self.hist[idx].unseen {
            // No position sent for it, but iRacing keeps crediting it with laps: on from its last
            // credited lap at its pace, not left where it was last seen.
            let since = ((self.tel.session_time - at) / self.ref_lap(idx).max(1.0) as f64).clamp(0.0, 0.99);
            (done as f64 + 1.0 + since).max(self.hist[idx].last_progress)
        } else {
            self.hist[idx].last_progress
        }
    }

    /// Reference lap time used to convert track distance into time.
    pub fn ref_lap(&self, idx: usize) -> f32 {
        if let Some(p) = self.hist.get(idx).and_then(|h| h.pace()) {
            return p;
        }
        self.est_lap(idx)
    }

    /// A car's racing pace (laps under caution or in the pits left out), else its class's
    /// estimate: for how many laps a race has left.
    pub fn green_lap(&self, idx: usize) -> f32 {
        self.hist.get(idx).and_then(|h| h.green_pace()).unwrap_or_else(|| self.est_lap(idx))
    }

    fn est_lap(&self, idx: usize) -> f32 {
        let est = self.info.driver(idx).map(|d| d.class_est_lap).unwrap_or(0.0);
        if est > 0.0 {
            est
        } else if self.info.est_lap_time > 0.0 {
            self.info.est_lap_time
        } else {
            100.0
        }
    }

    /// How far round its lap a car is, in time rather than distance (0..1): the sim's estimated
    /// time to the car's position over its class's estimated lap time. Unlike the raw estimated
    /// time this has no jump at the line (the raw value falls from the class lap time to zero,
    /// which is not the lap time gaps are scaled with), and it accounts for slow and fast parts
    /// of the track. Falls back to the distance fraction when the sim gives no estimate.
    pub fn lap_frac(&self, idx: usize) -> f32 {
        let c = &self.tel.cars[idx];
        let est = self.info.driver(idx).map(|d| d.class_est_lap).filter(|e| *e > 0.0).unwrap_or(self.info.est_lap_time);
        if est > 0.0 && c.est_time > 0.0 && c.est_time < est * 1.2 {
            (c.est_time / est).clamp(0.0, 0.9999)
        } else {
            c.pct.clamp(0.0, 0.9999)
        }
    }

    /// Time from `behind` to `ahead` in race terms. Returns (seconds, whole laps).
    pub fn time_between(&self, behind: usize, ahead: usize) -> (Option<f32>, i32) {
        let dp = self.progress(ahead) - self.progress(behind);
        if dp >= 1.0 {
            return (None, dp.floor() as i32);
        }
        if dp < 0.0 {
            return (Some(0.0), 0);
        }
        // On the car behind's own time round the lap, once it has driven a clean lap: how long
        // it takes to get to where the car ahead is.
        let (ca, cb) = (&self.tel.cars[ahead], &self.tel.cars[behind]);
        let prof = &self.hist[behind].profile;
        if ca.in_world() && cb.in_world() {
            if let (Some(ta), Some(tb), Some(l)) = (prof.time_at(ca.pct), prof.time_at(cb.pct), prof.lap_time()) {
                let t = (ta - tb).rem_euclid(l);
                // Near the line the lap count and the fraction can disagree on which side a car is.
                let along = (ca.pct - cb.pct).rem_euclid(1.0);
                let t = if (along - dp as f32).abs() > 0.5 { dp as f32 * l } else { t };
                return (Some(t.clamp(0.0, l)), 0);
            }
        }
        let l = self.ref_lap(behind);
        let df = (self.lap_frac(ahead) - self.lap_frac(behind)).rem_euclid(1.0);
        // Near the line the time and distance fractions can disagree on which side a car is.
        let df = if (df - dp as f32).abs() > 0.5 { dp as f32 } else { df };
        (Some((df * l).clamp(0.0, l)), 0)
    }

    /// On-track gap from the focus car to `idx` (positive = `idx` is ahead on track).
    pub fn relative_gap(&self, focus: usize, idx: usize) -> f32 {
        // On the focus car's own time round the lap, once it has driven a clean lap: how long it
        // takes to get to where the other car is (ahead), or since it was where it is (behind).
        // Timed by whoever has to cover the stretch between them: a car ahead by how long the
        // focus car takes to get to where it is, a car behind by how long it takes to get to the
        // focus car (in a multi-class race a much faster car behind is closer than a slower one
        // the same distance back). Each car's own time round its last clean lap.
        let (cf, ci) = (&self.tel.cars[focus], &self.tel.cars[idx]);
        if cf.in_world() && ci.in_world() {
            let mut along = ci.pct - cf.pct;
            if along > 0.5 {
                along -= 1.0;
            } else if along < -0.5 {
                along += 1.0;
            }
            if along < 0.0 {
                if let Some(t) = self.hist[idx].profile.time_to(ci.pct, cf.pct) {
                    return -t;
                }
            } else if let Some(t) = self.hist[focus].profile.time_to(cf.pct, ci.pct) {
                return t;
            }
            // The other car has no clean lap yet: on the focus car's.
            if let Some(g) = self.hist[focus].profile.gap(cf.pct, ci.pct) {
                return g;
            }
        }
        // Until then: by iRacing's estimated times against each class's lap-time estimate.
        let mut df = self.lap_frac(idx) - self.lap_frac(focus);
        if df > 0.5 {
            df -= 1.0;
        } else if df < -0.5 {
            df += 1.0;
        }
        let l = self.ref_lap(focus);
        (df * l).clamp(-l / 2.0, l / 2.0)
    }

    /// Advance all derived state after the source has written a new telemetry row.
    /// Each lap of a race, the player's position in the log: the app's (class and overall) and
    /// iRacing's own, so a report of a wrong position can be checked against what both said.
    fn log_position(&mut self) {
        if !self.is_race() {
            return;
        }
        let Ok(me) = usize::try_from(self.tel.player_idx) else { return };
        let done = self.tel.cars.get(me).map_or(0, |c| c.lap_completed);
        if done <= 0 || done == self.logged_pos_lap {
            return;
        }
        self.logged_pos_lap = done;
        let Some(r) = self.row(me) else { return };
        let c = &self.tel.cars[me];
        let classes = self.classes.len();
        let mine = self.classes.iter().find(|k| self.static_of(me).is_some_and(|s| s.class.id == k.key.id));
        log::info!(
            "position after lap {done}: P{} in class{} (of {}), P{} overall (of {}); iRacing says P{} in class, P{} overall{}",
            r.class_pos,
            mine.map(|k| format!(" {}", k.key.name)).unwrap_or_default(),
            mine.map_or(0, |k| k.count),
            r.pos,
            self.order.len(),
            c.class_position,
            c.position,
            if classes > 1 { format!(" ({classes} classes)") } else { String::new() }
        );
        // When the two disagree by a few places, the cars of the class they put in different
        // order, with what each count is made from, so the cause can be found from the log.
        if c.class_position > 0 && (r.class_pos - c.class_position).abs() >= 3 {
            let cls = self.static_of(me).map(|s| s.class.id.clone()).unwrap_or_default();
            let mut odd: Vec<(i32, String)> = self
                .order
                .iter()
                .filter(|o| self.static_of(o.idx).is_some_and(|s| s.class.id == cls))
                .filter_map(|o| {
                    let t = &self.tel.cars[o.idx];
                    if t.class_position <= 0 || (o.class_pos - t.class_position).abs() < 2 {
                        return None;
                    }
                    let number = self.static_of(o.idx).map_or("?", |s| s.number.as_str());
                    let state = if !t.in_world() { " out" } else if t.on_pit_road { " pit" } else { "" };
                    Some((
                        t.class_position,
                        format!(
                            "#{number} app P{} iR P{} lap {}/{} done at {:.3} (offset {}, last {:.1}){state}{}",
                            o.class_pos,
                            t.class_position,
                            t.lap,
                            t.lap_completed,
                            t.pct,
                            self.hist[o.idx].lap_offset,
                            t.last_lap,
                            if o.idx == me { " (you)" } else { "" }
                        ),
                    ))
                })
                .collect();
            odd.sort_by_key(|(p, _)| *p);
            let n = odd.len();
            log::info!(
                "position check: {n} car(s) of the class in a different order to iRacing's: {}{}",
                odd.iter().take(16).map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("; "),
                if n > 16 { " …" } else { "" }
            );
        }
    }

    pub fn tick(&mut self) {
        // A recorded outline or an official map arriving: the corners follow.
        let id = self.info.track_id;
        let official = self.map.official.as_ref().filter(|m| m.track_id == id).map_or(0, |o| o.turns.len());
        let recorded = self.map.map.as_ref().filter(|m| m.track_id == id && matches!(m.source.as_str(), "recorded" | "library")).map_or(0, |r| r.points.len());
        if (id, official, recorded, self.map.official_rev()) != self.corners_from {
            self.refresh_corners();
        }
        let key = (self.info.subsession_id, self.tel.session_num);
        if key != self.last_session {
            self.last_session = key;
            self.hist = vec![CarHist::default(); MAX_CARS];
            self.battle = Default::default();
            self.sectors = Default::default();
            self.fuel.new_session();
            self.energy.new_session();
            self.checkered_at = None;
            self.logged_pos_lap = -1;
            self.white_at = None;
            self.ghost_hits = 0;
            self.sector_times = Default::default();
            self.gap_history = Default::default();
            self.stints = Default::default();
            self.my_completed = -1;
            if self.info.subsession_id != self.bookmarks_subsession {
                self.bookmarks_subsession = self.info.subsession_id;
                self.bookmarks.clear();
            }
        }
        self.update_hist();
        self.watch_ghosts();
        self.follow_race();
        self.update_slowdowns();
        self.compute_order();
        self.log_position();
        self.compute_ir();
        let flags_now = self.tel.session_flags;
        let white_long_ago = self.white_at.is_none_or(|w| self.tel.session_time - w >= WHITE_LAP_MIN);
        if self.is_race()
            && self.tel.session_state >= STATE_CHECKERED
            && flags_now & flags::CHECKERED != 0
            && flags_now & flags::WHITE == 0
            && white_long_ago
            && self.checkered_at.is_none()
        {
            // The game shows the chequered flag: from the leader's crossing, if it has just
            // crossed. Not at the white flag: in an iRacing timed race the clock running out
            // brings the white flag, and everyone still has a lap to run.
            let now = self.tel.session_time;
            if let Some(leader) = self.order.first().map(|r| r.idx) {
                if now - self.hist[leader].last_cross_at < 2.0 {
                    self.checkered_at = Some(self.hist[leader].last_cross_at);
                    self.hist[leader].finished = true;
                }
            }
        }
        if self.tel.session_state == STATE_RACING && self.last_state != STATE_RACING && self.is_race() {
            for r in &self.order {
                self.hist[r.idx].start_class_pos = r.class_pos;
            }
        }
        self.last_state = self.tel.session_state;
        let caution = self.under_caution();
        // A different car or track: earlier laps' consumption does not apply.
        let combo = self.fuel_key();
        if combo != self.fuel_combo {
            self.fuel.clear();
            self.energy.clear();
            self.fuel_combo = combo.clone();
        }
        let counted = self.fuel.counted;
        self.fuel.update(&self.tel, caution, &self.cfg.fuel);
        if let Some(ve) = self.tel.virtual_energy {
            self.energy.update_level(ve, &self.tel, caution, &self.cfg.fuel);
        }
        // Each lap's fuel in the log: what the calculator measured, so it can be checked
        // against the game's own figures.
        if self.fuel.counted != counted {
            if let Some(l) = self.fuel.laps.back() {
                let avg = self.fuel.average(self.cfg.fuel.avg_laps);
                log::info!(
                    "fuel: lap {} used {:.3} ({:.3} -> {:.3} at the line, {:.1}s){}; average of the last {} counted: {}",
                    self.tel.lap_completed,
                    l.used,
                    l.start,
                    l.end,
                    l.time,
                    if l.why.is_empty() { String::new() } else { format!(", not counted: {}", l.why) },
                    self.cfg.fuel.avg_laps,
                    avg.map_or("none yet".into(), |a| format!("{a:.3}")),
                );
            }
        }
        if self.fuel.counted != counted && !combo.is_empty() {
            if let Some(lap) = self.fuel.laps.back().copied().filter(|l| l.valid && !l.caution && !l.pit) {
                let me = self.info.driver(self.info.player_car_idx.max(0) as usize);
                let car = me.map(|d| d.car_name.clone()).unwrap_or_default();
                let track = format!("{} {}", self.info.track_display_name, self.info.track_config).trim().to_string();
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
                self.fuel_history.add(&combo, &car, &track, &lap, now);
            }
        }
        self.weather.update(&self.tel);
        self.record_debrief();
        self.remember();
        // The player's own car (its path names it), learning where to change up.
        let car = self.info.driver(self.info.player_car_idx.max(0) as usize).map(|d| d.car_path.clone()).unwrap_or_default();
        self.shift.update(&self.tel, self.source, &car);
        // Le Mans Ultimate publishes where the cars are: its source builds the outline from that
        // (see source::lmu::map) instead of reckoning it from the player's heading.
        if self.source != "lmu" {
            self.map.update(&self.tel, &self.info);
        }
        let me = usize::try_from(self.tel.player_idx).ok().and_then(|i| self.static_of(i)).map(|s| s.name.clone()).unwrap_or_default();
        self.laps.update(&self.tel, &self.info, &me);
        self.sectors.update(&self.tel, &self.info.sectors);
        self.incidents.update(&self.tel, &self.info);
        // The dive-bomb alert (warned from the closest it may be: the overlay picks how early).
        let track_m = self.info.track_length_km * 1000.0;
        self.dive.update(&self.tel, if self.alone_on_track() { 0.0 } else { track_m }, 4.0, 2.0);
        // Race starts and the car's setup at them.
        {
            let me = usize::try_from(self.tel.player_idx).ok();
            let car_id = me.and_then(|i| self.info.driver(i)).map(|d| d.car_id).unwrap_or(0);
            let key = if car_id > 0 { format!("{}:{car_id}", self.source) } else { String::new() };
            let race = self.is_race();
            let green = self.tel.session_state == 4;
            let settings = crate::topics::car_settings(self).items;
            let position = me.and_then(|i| self.tel.cars.get(i)).map(|c| c.position).unwrap_or(0);
            let track = self.info.track_display_name.clone();
            self.prep.update(&self.tel, &key, &track, race, green, &settings, position);
        }
        {
            let bg = &self.cfg.simhub_dash.background;
            let laps = crate::topics::fuel_out(self).laps_in_tank;
            let race = self.is_race();
            let on: Vec<&'static str> =
                crate::config::DashSignal::ALL.iter().map(|s| s.0).filter(|id| dashsignals::active(id, &self.tel, laps, bg.low_fuel_laps, race)).collect();
            let set = crate::topics::car_settings(self);
            let settings: Vec<(&'static str, f32)> =
                dashsignals::WATCHED.iter().filter_map(|(id, _)| set.items.iter().find(|s| s.id == *id).map(|s| (*id, s.value))).collect();
            let car = usize::try_from(self.tel.player_idx).ok().and_then(|i| self.static_of(i)).map(|s| s.car.clone()).unwrap_or_default();
            self.dash.update(&on, &settings, &car);
        }
        // The dashboard's track map picture, looked at once a second (drawn when it changed).
        if (self.tel.session_time - self.dash_map_at).abs() >= 1.0 {
            self.dash_map_at = self.tel.session_time;
            if let Some((aspect, pts, colors)) = crate::topics::dash_map_input(self) {
                self.dash_map.update(&pts, aspect, &|i| colors[i]);
            }
            // Your row's highlights, in the accent: drawn again when it changes.
            let accent = self.cfg.simhub_dash.accent.clone();
            if self.dash_me_rows.as_ref() != Some(&accent) {
                if let (Some(dir), Some(c)) = (self.dash_map.dir(), crate::league::parse_color(&accent)) {
                    match dashmap::me_rows(dir, [(c >> 16) as u8, (c >> 8) as u8, c as u8]) {
                        Ok(()) => self.dash_me_rows = Some(accent),
                        Err(e) => {
                            log::warn!("simhub: your row's highlight could not be drawn: {e}");
                            self.dash_me_rows = Some(accent);
                        }
                    }
                }
            }
        }
        self.pit.update(&self.tel, self.info.track_id);
        // iRacing's black box (and the simulator's, to try it).
        if matches!(self.source, "iracing" | "mock") && self.tel.driving() {
            let me = usize::try_from(self.tel.player_idx).ok();
            let car_id = me.and_then(|i| self.static_of(i)).map_or(0, |s| s.car_id);
            let black = me.is_some_and(|i| self.tel.cars[i].session_flags & flags::BLACK != 0);
            self.pit_service.update(&self.tel, car_id, black);
        }
        let (entry, exit) = self.pit_lines();
        self.pit_out = self.pit.player(&self.tel, entry, exit, self.info.track_length_km * 1000.0, self.info.pit_speed_limit_kph);
        battle::update(self);
    }

    /// Pit entry and exit lines (lap fractions): learned from cars crossing them, else from
    /// the track data.
    pub fn pit_lines(&self) -> (Option<f32>, Option<f32>) {
        // Learned from the cars; the built-in simulator's track says where they are.
        let (le, lx) = self.pit.learned();
        let td = self.track_data();
        (le.or(td.and_then(|d| d.pit_entry)), lx.or(td.and_then(|d| d.pit_exit)))
    }

    /// Who is causing a yellow (off track, or stopped/crawling on track) and how black flags are served.
    fn track_incidents(h: &mut CarHist, c: &crate::model::CarTel, now: f64, track_km: f32, running: bool) {
        let tick_dt = (now - h.tick_at).clamp(0.0, 0.5);
        h.tick_at = now;
        let dt = now - h.speed_at;
        if !(0.0..=0.2).contains(&dt) {
            let mut dp = c.pct - h.speed_pct;
            if dp < -0.5 {
                dp += 1.0;
            }
            if dt > 0.0 && dt < 2.0 && h.seen {
                h.speed = (dp.max(0.0) * track_km.max(1.0) * 1000.0) / dt as f32;
            }
            h.speed_at = now;
            h.speed_pct = c.pct;
        }
        let off = c.surface == surface::OFF_TRACK;
        if off {
            h.off_since.get_or_insert(now);
        } else {
            h.off_since = None;
        }
        // Clipping a kerb or cutting a chicane (Monza's Roggia, say) reads as off track for a
        // moment without being an incident or a danger: it takes a while off, or being slow
        // off the track, to cause a yellow.
        let off_yellow = h.off_since.is_some_and(|t| now - t > OFF_YELLOW) || (off && h.speed < OFF_SLOW);
        let crawling = c.surface == surface::ON_TRACK && !c.on_pit_road && h.speed < 8.0 && running;
        if crawling {
            h.slow_since.get_or_insert(now);
        } else {
            h.slow_since = None;
        }
        if off_yellow || h.slow_since.is_some_and(|t| now - t > 1.5) {
            h.yellow_until = now + YELLOW_LINGER;
        }
        h.yellow_at = if now >= h.yellow_until {
            None
        } else {
            // Pinned where it happened; moved only if the car stops again somewhere else.
            match h.yellow_at {
                Some(p) if lap_metres(p, c.pct, track_km) < YELLOW_MOVED => Some(p),
                _ => Some(c.pct),
            }
        };
        h.repair_at = if c.session_flags & flags::REPAIR != 0 { h.repair_at.or(Some(c.pct)) } else { None };
        let black = c.session_flags & flags::BLACK != 0;
        if black {
            h.pen_pit |= c.on_pit_road;
            if c.on_pit_road && (c.surface == surface::IN_PIT_STALL || h.speed < 0.5) {
                h.pen_stopped += tick_dt;
            }
        } else if h.black {
            // Black flag cleared: if it was served in the pits, show how.
            if h.pen_pit {
                let label = if h.pen_stopped > 1.0 { format!("S&G {}s", h.pen_stopped.round()) } else { "DT".into() };
                h.served = Some((label, now + 15.0));
            }
            h.pen_pit = false;
            h.pen_stopped = 0.0;
        }
        h.black = black;
        // Standing in the pit box: on pit road and still, in the car's stall (not queueing),
        // from when it stopped to when it rolled away. Not from the speed estimate: other cars'
        // positions wobble while they are serviced, which read as moving and cut their stops.
        h.track_box_stop(c, now, black, track_km.max(0.5) * 1000.0);
    }

    /// Slow-down penalties: how long each has been out and the time given up so far (time
    /// taken minus what the stretch of track covered takes at the car's normal pace; the lap
    /// fraction is in time, so slow corners are not counted as time given up).
    fn update_slowdowns(&mut self) {
        let now = self.tel.session_time;
        let paces: Vec<f32> = (0..MAX_CARS).map(|i| self.ref_lap(i)).collect();
        let fracs: Vec<f32> = (0..MAX_CARS).map(|i| self.lap_frac(i)).collect();
        for (i, h) in self.hist.iter_mut().enumerate() {
            let c = &self.tel.cars[i];
            if c.session_flags & flags::FURLED == 0 || !c.in_world() {
                h.slowdown_since = None;
                h.slowdown_lost = 0.0;
                continue;
            }
            if h.slowdown_since.is_none() {
                h.slowdown_since = Some(now);
                h.slowdown_lost = 0.0;
            } else {
                let (at, frac) = h.slowdown_at;
                let dt = (now - at) as f32;
                let mut dp = fracs[i] - frac;
                if dp < -0.5 {
                    dp += 1.0;
                }
                // Time in the pits is not slowing down on track.
                if (0.0..0.5).contains(&dt) && (0.0..0.2).contains(&dp) && !c.on_pit_road {
                    h.slowdown_lost = (h.slowdown_lost + dt - dp * paces[i]).max(0.0);
                }
            }
            h.slowdown_at = (now, fracs[i]);
        }
    }

    /// Flags to show next to a driver's name.
    pub fn car_flags(&self, idx: usize) -> Vec<&'static str> {
        let c = &self.tel.cars[idx];
        let f = c.session_flags;
        let mut out = vec![];
        if f & flags::DISQUALIFY != 0 {
            out.push("disqualify");
        } else if f & flags::BLACK != 0 {
            out.push("black");
        }
        if f & flags::REPAIR != 0 {
            out.push("repair");
        }
        if f & flags::FURLED != 0 {
            // iRacing's slow-down penalty (for cutting the track).
            out.push("slow");
        }
        if self.tel.session_time < self.hist[idx].yellow_until {
            out.push("yellow");
        }
        if f & flags::BLUE != 0 {
            out.push("blue");
        }
        out
    }

    /// Penalty label: race control's penalty, how a black flag is being served, or one just served.
    pub fn penalty(&self, idx: usize) -> Option<(String, bool)> {
        let s = self.static_of(idx)?;
        if let Some(p) = self.cfg.penalties.iter().find(|p| p.customer_id == s.user_id && s.user_id != 0) {
            return Some((p.label(), false));
        }
        let h = &self.hist[idx];
        if h.black && h.pen_pit {
            return Some((if h.pen_stopped > 0.5 { format!("S&G {}s", h.pen_stopped.floor()) } else { "DT".into() }, false));
        }
        h.served.as_ref().filter(|(_, until)| self.tel.session_time < *until).map(|(l, _)| (l.clone(), true))
    }

    fn update_hist(&mut self) {
        let now = self.tel.session_time;
        let caution = self.under_caution();
        let racing = self.is_race() && self.tel.session_state >= STATE_RACING;
        // Running order from the previous tick decides who led the lap that just ended.
        let overall_leader = self.order.first().map(|r| r.idx);
        let class_leaders: Vec<usize> = self.order.iter().filter(|r| r.class_pos == 1).map(|r| r.idx).collect();
        let mut checkered_at = self.checkered_at;
        // The leader's crossing that ends the race: the first after its last lap began. iRacing
        // shows the white flag for that lap (when a timed race's clock runs out, the leader's
        // next crossing brings the white flag and there is one more lap); Le Mans Ultimate ends
        // a timed race at the leader's first crossing after the clock runs out. Or the laps done.
        if racing && self.tel.session_flags & flags::WHITE != 0 && self.white_at.is_none() {
            self.white_at = Some(now);
        }
        let def = self.session_def();
        let time_up = def.is_some_and(|d| d.time.is_some()) && self.tel.session_time_remain <= 0.5 && self.tel.session_time_remain > -1e6;
        let last_lap_run = if self.source == "lmu" { time_up } else { self.white_at.is_some_and(|w| now - w >= WHITE_LAP_MIN) };
        let laps_total = def.and_then(|d| d.laps).filter(|&l| l > 0);
        // The player's own fuel in litres where the game only tells it for the player (iRacing).
        let player = usize::try_from(self.tel.player_idx).ok();
        // Each car's lap time, to work out what a pass through the pit lane cost it.
        let refs: Vec<f32> = (0..MAX_CARS).map(|i| self.ref_lap(i)).collect();
        let mut refs = refs.into_iter();
        let lap_m = self.info.track_length_km.max(0.5) * 1000.0;
        let mut lane_losses: Vec<f32> = vec![];
        let my_fuel = (self.tel.fuel_level > 0.0).then_some(self.tel.fuel_level);
        for i in 0..MAX_CARS {
            let c = &self.tel.cars[i];
            let wet = self.info.tire_is_wet(c.tire_compound);
            let h = &mut self.hist[i];
            let fuel = match c.fuel {
                Some(f) => Some((f * 100.0, false)),
                None if player == Some(i) => my_fuel.map(|l| (l, true)),
                None => None,
            };
            h.track_fuel(fuel, c.on_pit_road && c.in_world());
            let pace = refs.next().unwrap_or(100.0);
            // On pit road, through a moment's gap in the game's flag.
            let raw_pit = c.on_pit_road && c.in_world();
            let on_pit = if raw_pit {
                h.lane_off = None;
                true
            } else if h.lane_on {
                let (t, _) = *h.lane_off.get_or_insert((now, c.pct));
                now - t < LANE_GAP
            } else {
                false
            };
            // Where and when it really left: the first moment off.
            let (out_t, out_p) = if on_pit { (now, c.pct) } else { h.lane_off.take().unwrap_or((now, c.pct)) };
            // Drove onto pit road (at speed, not starting in its box or towed or reset there:
            // from just behind where it was a moment ago).
            // By the lap fraction alone, either way round the line: near the start/finish line
            // the lap count and the fraction do not always turn over on the same tick.
            let moved = (c.pct as f64 - h.last_progress.rem_euclid(1.0)).rem_euclid(1.0);
            let drove = moved.min(1.0 - moved) * (lap_m as f64) < 150.0;
            // Driven on track since it joined. Not after it was put in its box (reset to the pits,
            // towed, back from the garage: a jump, not driving there) or out of the world a
            // while (left, or in the garage): its time sitting there is not a pit stop.
            if c.in_world() {
                h.gone_at = None;
                if h.seen && !drove {
                    h.raced = false;
                } else if !c.on_pit_road && h.speed > 5.0 {
                    h.raced = true;
                }
            } else if now - *h.gone_at.get_or_insert(now) > GONE_FOR {
                h.raced = false;
            }
            if on_pit && !h.lane_on && h.seen && h.speed > 5.0 && drove {
                h.lane_in = Some((now, c.pct));
            }
            if !on_pit {
                let stop = h.end_pit_stop(lap_m);
                if let Some(p) = stop {
                    if p.service >= 3.0 {
                        h.service_stops += 1;
                    }
                    let number = self.statics[i].as_ref().map_or("?", |s| s.number.as_str());
                    log::info!("pit: car #{number} stood {:.1} s in its box ({:.1} s serving a penalty)", p.service + p.penalty, p.penalty);
                }
                // Drove off pit road: the time the lane cost (over the same stretch at the car's
                // pace), the stop itself left out.
                if let Some((t0, p0)) = h.lane_in.take().filter(|_| h.lane_on && c.in_world() && out_p >= 0.0) {
                    let frac = (out_p - p0).rem_euclid(1.0);
                    let lane = (out_t - t0) as f32;
                    let stood = stop.map_or(0.0, |p| p.service + p.penalty);
                    let loss = lane - stood - frac * pace;
                    if frac * lap_m > 100.0 && frac < 0.4 && (5.0..400.0).contains(&lane) && (2.0..120.0).contains(&loss) {
                        let number = self.statics[i].as_ref().map_or("?", |s| s.number.as_str());
                        log::info!("pit lane: car #{number} lost {loss:.1} s driving through ({lane:.1} s on pit road, {stood:.1} s stood)");
                        lane_losses.push(loss);
                    }
                }
            }
            h.lane_on = on_pit;
            h.profile.update(c, now, pace);
            if !c.in_world() {
                h.yellow_at = None;
                h.repair_at = None;
                // Credited with a lap while out of sight: still racing (see `progress`).
                if h.seen && c.lap_completed > h.prev_completed {
                    h.unseen = Some((c.lap_completed, now));
                    h.prev_completed = c.lap_completed;
                }
                continue;
            }
            h.unseen = None;
            if h.seen && c.lap_completed > h.prev_completed {
                h.last_cross_at = now;
                if racing {
                    h.laps_led_overall += (overall_leader == Some(i)) as i32;
                    h.laps_led_class += class_leaders.contains(&i) as i32;
                }
                // The leader crossing with the race run: the chequered flag, from now on for
                // everyone crossing the line.
                if racing && checkered_at.is_none() && overall_leader == Some(i) && (last_lap_run || laps_total.is_some_and(|l| c.lap_completed >= l)) {
                    checkered_at = Some(now);
                }
                if checkered_at.is_some_and(|t| now >= t - 0.05) {
                    h.finished = true;
                }
            }
            h.prev_completed = c.lap_completed;
            Self::track_incidents(h, c, now, self.info.track_length_km, racing || self.tel.session_state == STATE_RACING);
            h.seen = true;
            // Laps started against laps credited, read mid-lap: near the line the two counters
            // and the fraction do not turn over on the same tick.
            if c.lap >= 0 && c.lap_completed >= 0 && (0.1..0.9).contains(&c.pct) {
                let offset = c.lap - 1 - c.lap_completed;
                // Written when it changes during the session (not on first sight).
                if offset != h.lap_offset && h.lap_offset_read {
                    let number = self.statics[i].as_ref().map_or("?", |s| s.number.as_str());
                    log::info!("laps: car #{number} on lap {} with {} credited (counted by the credited laps)", c.lap, c.lap_completed);
                }
                h.lap_offset = offset;
                h.lap_offset_read = true;
            }
            h.last_progress = c.progress() - h.lap_offset as f64;
            if c.on_pit_road {
                h.pit_this_lap = true;
            }
            h.caution_this_lap |= caution;
            if on_pit && !h.was_on_pit {
                h.pit_stops += 1;
                h.last_pit_lap = c.lap;
            }
            if !on_pit && h.was_on_pit {
                h.stint_start_lap = c.lap;
                h.out_lap = true;
                h.pitted = true;
                h.exit_completed = c.lap_completed;
            }
            if h.out_lap && c.lap_completed > h.exit_completed {
                h.out_lap = false;
            }
            h.was_on_pit = on_pit;
            if c.last_lap > 0.0 && (c.last_lap - h.last_lap_seen).abs() > 1e-4 {
                h.last_lap_seen = c.last_lap;
                h.laps.push_back(LapRec { time: c.last_lap, wet, at: now, pit: h.pit_this_lap, caution: h.caution_this_lap });
                h.pit_this_lap = c.on_pit_road;
                h.caution_this_lap = caution;
                if h.laps.len() > 30 {
                    h.laps.pop_front();
                }
            }
        }
        self.checkered_at = checkered_at;
        for v in lane_losses {
            self.pit.add_lane_loss(v);
        }
    }

    fn compute_order(&mut self) {
        let t = &self.tel;
        let race = self.is_race();
        let results = self.session_def().map(|s| s.results.as_slice()).unwrap_or(&[]);
        let result_pos = |idx: usize| results.iter().find(|r| r.car_idx == idx).map(|r| r.position).unwrap_or(0);
        let best = |idx: usize| {
            let b = t.cars[idx].best_lap;
            if b > 0.0 {
                return b;
            }
            results.iter().find(|r| r.car_idx == idx).map(|r| r.fastest_time).filter(|&v| v > 0.0).unwrap_or(f32::MAX)
        };
        // Before the start the standings show the grid, including drivers still loading in.
        let pre_start = race && t.session_state < STATE_RACING && !self.grid.is_empty();
        let grid_pos = |i: usize| self.grid.iter().position(|&g| g == i).map(|p| p as i32 + 1).unwrap_or(i32::MAX);
        // Every driver in the session is listed, also those in the garage or still loading in
        // (spectators and the pace car are not drivers).
        let mut idxs: Vec<usize> = (0..MAX_CARS).filter(|&i| self.statics[i].as_ref().is_some_and(|s| !s.hidden)).collect();
        let num = |i: usize| self.statics[i].as_ref().and_then(|s| s.number.parse::<i32>().ok()).unwrap_or(9999);
        let pos_or_max = |p: i32| if p > 0 { p } else { i32::MAX };
        if race && t.session_state == STATE_RACING {
            idxs.sort_by(|&a, &b| self.progress(b).total_cmp(&self.progress(a)));
        } else if pre_start {
            idxs.sort_by_key(|&i| (grid_pos(i), pos_or_max(t.cars[i].position), num(i)));
        } else if race {
            idxs.sort_by_key(|&i| {
                let p = if t.cars[i].position > 0 { t.cars[i].position } else { result_pos(i) };
                (pos_or_max(p), num(i))
            });
        } else {
            idxs.sort_by(|&a, &b| best(a).total_cmp(&best(b)).then(num(a).cmp(&num(b))));
        }

        let mut rows: Vec<Row> = Vec::with_capacity(idxs.len());
        let mut class_ids: Vec<String> = vec![];
        let mut class_count: Vec<i32> = vec![];
        let mut leader_of: Vec<usize> = vec![];
        let mut prev_of: Vec<usize> = vec![];
        for (n, &idx) in idxs.iter().enumerate() {
            let cid = &self.statics[idx].as_ref().unwrap().class.id;
            let ci = match class_ids.iter().position(|c| c == cid) {
                Some(ci) => ci,
                None => {
                    class_ids.push(cid.clone());
                    class_count.push(0);
                    leader_of.push(idx);
                    prev_of.push(idx);
                    class_ids.len() - 1
                }
            };
            class_count[ci] += 1;
            let mut row = Row { idx, pos: n as i32 + 1, class_pos: class_count[ci], ..Default::default() };
            if class_count[ci] > 1 {
                if race {
                    (row.gap, row.gap_laps) = self.time_between(idx, leader_of[ci]);
                    (row.interval, row.interval_laps) = self.time_between(idx, prev_of[ci]);
                } else if best(idx) < f32::MAX {
                    row.gap = Some(best(idx) - best(leader_of[ci]));
                    row.interval = Some(best(idx) - best(prev_of[ci]));
                }
            }
            if n > 0 {
                let (leader, prev) = (idxs[0], idxs[n - 1]);
                if race {
                    (row.gap_overall, row.gap_overall_laps) = self.time_between(idx, leader);
                    (row.interval_overall, row.interval_overall_laps) = self.time_between(idx, prev);
                } else if best(idx) < f32::MAX {
                    row.gap_overall = Some(best(idx) - best(leader));
                    row.interval_overall = Some(best(idx) - best(prev));
                }
            }
            prev_of[ci] = idx;
            rows.push(row);
        }
        self.order = rows;
        self.compute_classes();
    }

    fn compute_classes(&mut self) {
        let mut out: Vec<ClassSummary> = vec![];
        let mut irs: Vec<Vec<i32>> = vec![];
        for r in &self.order {
            let s = self.statics[r.idx].as_ref().unwrap();
            let i = match out.iter().position(|c| c.key.id == s.class.id) {
                Some(i) => i,
                None => {
                    out.push(ClassSummary { key: s.class.clone(), count: 0, sof: 0, best_lap: None });
                    irs.push(vec![]);
                    out.len() - 1
                }
            };
            out[i].count += 1;
            irs[i].push(s.irating);
            let b = self.best_lap(r.idx).unwrap_or(0.0);
            if b > 0.0 && out[i].best_lap.is_none_or(|(_, t)| b < t) {
                out[i].best_lap = Some((r.idx, b));
            }
        }
        for (c, ir) in out.iter_mut().zip(&irs) {
            c.sof = sof(ir);
        }
        out.sort_by(|a, b| a.key.order.total_cmp(&b.key.order));
        self.classes = out;
    }

    pub fn row(&self, idx: usize) -> Option<&Row> {
        self.order.iter().find(|r| r.idx == idx)
    }

    pub fn on_track(&self, idx: usize) -> bool {
        self.tel.cars[idx].surface == surface::ON_TRACK
    }
}

fn override_country(r: &Resolver, user_id: i64) -> String {
    r.league().and_then(|l| l.driver_overrides.iter().find(|o| o.customer_id == user_id)).map(|o| o.country.trim().to_uppercase()).unwrap_or_default()
}

/// The short name of an iRacing car class: the series' own name where iRacing's is wrong
/// ("Touring Car" is TCR, always), else, with short names on, its name without "Class" ("GT3
/// Class" → GT3) or the class it names (GT3, GT4, GTP, LMP2…). None: keep iRacing's name.
pub fn short_class_name(name: &str, shorten: bool) -> Option<String> {
    let name = name.trim();
    if name.eq_ignore_ascii_case("touring car") {
        return Some("TCR".into());
    }
    if !shorten || name.is_empty() {
        return None;
    }
    const KNOWN: &[(&str, &str)] =
        &[("mazda mx-5 cup", "MX-5"), ("global mazda mx-5 cup", "MX-5"), ("formula vee", "FV"), ("toyota gr86", "GR86"), ("super formula", "SF")];
    if let Some((_, s)) = KNOWN.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)) {
        return Some((*s).into());
    }
    let words: Vec<&str> = name.split_whitespace().collect();
    let bare: Vec<&str> = words.iter().copied().filter(|w| !w.eq_ignore_ascii_case("class")).collect();
    if bare.len() < words.len() && !bare.is_empty() && bare.join(" ").len() <= 8 {
        return Some(bare.join(" "));
    }
    // A one-make series (a Porsche GT3 Cup) is not the class its car is named after.
    if words.iter().any(|w| ["cup", "challenge", "trophy", "series"].contains(&w.to_ascii_lowercase().as_str())) {
        return None;
    }
    const TAGS: &[&str] = &["GTP", "LMP1", "LMP2", "LMP3", "LMH", "LMDh", "GTE", "GT1", "GT2", "GT3", "GT4", "TCR", "TA2"];
    let tags: Vec<&str> = TAGS.iter().copied().filter(|t| words.iter().any(|w| w.eq_ignore_ascii_case(t))).collect();
    (tags.len() == 1).then(|| tags[0].to_string())
}

/// Penalty / flag tracking that needs history (see [`Engine::track_incidents`]).
pub const YELLOW_LINGER: f64 = 5.0;
/// Off track for longer than this (seconds), or slower than `OFF_SLOW` (m/s, about 43 km/h)
/// while off, counts as causing a yellow. A car running wide or through a run-off at speed
/// for a second or two is not a danger to anyone.
pub const OFF_YELLOW: f64 = 2.5;
pub const OFF_SLOW: f32 = 12.0;
/// A car still causing a yellow this far (m) from where it began: the yellow has moved with it.
pub const YELLOW_MOVED: f32 = 400.0;

/// Metres between two lap fractions, the short way round.
fn lap_metres(a: f32, b: f32, track_km: f32) -> f32 {
    let d = (a - b).rem_euclid(1.0);
    d.min(1.0 - d) * track_km.max(0.5) * 1000.0
}

/// iRacing's strength-of-field formula.
pub fn sof(irs: &[i32]) -> i32 {
    let v: Vec<f64> = irs.iter().filter(|&&i| i > 0).map(|&i| i as f64).collect();
    if v.is_empty() {
        return 0;
    }
    let k = 1600.0 / std::f64::consts::LN_2;
    let sum: f64 = v.iter().map(|ir| (-ir / k).exp()).sum();
    (k * (v.len() as f64 / sum).ln()).round() as i32
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::CarTel;

    pub fn session_yaml(n: usize, race: bool) -> String {
        let mut s = String::from("WeekendInfo:\n TrackID: 1\n TrackDisplayName: Test\nSessionInfo:\n Sessions:\n - SessionNum: 0\n");
        s += &format!("   SessionType: {}\n   SessionLaps: 20\n", if race { "Race" } else { "Practice" });
        s += "DriverInfo:\n DriverCarIdx: 0\n DriverCarEstLapTime: 100.0\n Drivers:\n";
        for i in 0..n {
            let class = if i % 2 == 0 { 1 } else { 2 };
            s += &format!(" - CarIdx: {i}\n   UserName: Driver {i}\n   CarNumber: \"{i}\"\n   CarClassID: {class}\n   CarClassShortName: C{class}\n   CarClassEstLapTime: 100.0\n   IRating: {}\n", 1500 + i * 100);
        }
        s
    }

    pub fn engine(n: usize, race: bool) -> Engine {
        let mut e = Engine::new(Config::default(), None);
        e.set_session(SessionInfo::parse(&session_yaml(n, race)));
        e.tel.player_idx = 0;
        e.tel.session_state = STATE_RACING;
        e
    }

    pub fn place(e: &mut Engine, idx: usize, lap: i32, pct: f32) {
        e.tel.cars[idx] = CarTel { lap, lap_completed: lap - 1, pct, est_time: pct * 100.0, surface: surface::ON_TRACK, ..Default::default() };
    }

    #[test]
    fn iracing_lone_qualify_leaves_the_other_cars_off() {
        for (kind, alone) in [("Lone Qualify", true), ("Open Qualify", false), ("Race", false), ("Practice", false)] {
            let mut e = Engine::new(Config::default(), None);
            e.source = "iracing";
            e.set_session(SessionInfo::parse(&session_yaml(4, false).replace("SessionType: Practice", &format!("SessionType: {kind}"))));
            e.tel.player_idx = 0;
            e.tel.session_state = STATE_RACING;
            for (i, pct) in [0.10, 0.12, 0.08, 0.5].into_iter().enumerate() {
                place(&mut e, i, 1, pct);
            }
            e.tick();
            assert_eq!(e.alone_on_track(), alone, "{kind}");
            let rel = crate::topics::relative(&e);
            assert_eq!(rel.rows.len() == 1, alone, "{kind}: relative has {} rows", rel.rows.len());
            assert_eq!(crate::topics::cars(&e).cars.len() == 1, alone, "{kind}: track map");
            // The switch off: everyone shows, even in Lone Qualify.
            e.cfg.lmu_private_qualifying = false;
            assert!(!e.alone_on_track(), "{kind}, switched off");
            assert!(crate::topics::relative(&e).rows.len() > 1, "{kind}, switched off");
        }
    }

    #[test]
    fn lmu_qualifying_is_private_once_cars_pass_through_each_other() {
        let mut e = Engine::new(Config::default(), None);
        e.source = "lmu";
        e.set_session(SessionInfo::parse(&session_yaml(4, false).replace("SessionType: Practice", "SessionType: Qualify")));
        e.info.track_length_km = 5.0;
        e.tel.player_idx = 0;
        e.tel.session_state = STATE_RACING;
        let at = |e: &mut Engine, i: usize, pct: f32, x: f32| {
            place(e, i, 1, pct);
            e.tel.cars[i].pos = Some([x, 0.0]);
        };
        // Open: cars close, but never in the same spot (one alongside, 2.5 m apart).
        for k in 0..20 {
            let p = 0.1 + k as f32 * 0.001;
            at(&mut e, 0, p, p * 5000.0);
            at(&mut e, 1, p, p * 5000.0 + 2.5);
            at(&mut e, 2, 0.5, 2500.0);
            e.tick();
        }
        assert!(!e.alone_on_track(), "open qualifying: everyone shows");
        assert!(crate::topics::relative(&e).rows.len() > 1);
        // A car drives through another: private qualifying, for the rest of the session.
        for k in 0..5 {
            let p = 0.2 + k as f32 * 0.001;
            at(&mut e, 0, p, p * 5000.0);
            at(&mut e, 1, p + 0.00005, p * 5000.0 + 0.25);
            e.tick();
        }
        assert!(e.alone_on_track(), "private qualifying");
        assert_eq!(crate::topics::relative(&e).rows.len(), 1);
        assert_eq!(crate::topics::cars(&e).cars.len(), 1, "track map: only you");
        // Same spot on the map but far apart along the lap (a bridge): not counted.
        let mut f = Engine::new(Config::default(), None);
        f.source = "lmu";
        f.set_session(SessionInfo::parse(&session_yaml(4, false).replace("SessionType: Practice", "SessionType: Qualify")));
        f.info.track_length_km = 5.0;
        f.tel.player_idx = 0;
        for _ in 0..10 {
            at(&mut f, 0, 0.1, 500.0);
            at(&mut f, 1, 0.6, 500.0);
            f.tick();
        }
        assert!(!f.alone_on_track(), "a crossing is not a ghost");
        // In a race, never.
        let mut r = Engine::new(Config::default(), None);
        r.source = "lmu";
        r.set_session(SessionInfo::parse(&session_yaml(4, false).replace("SessionType: Practice", "SessionType: Race")));
        r.info.track_length_km = 5.0;
        for _ in 0..10 {
            at(&mut r, 0, 0.1, 500.0);
            at(&mut r, 1, 0.1, 500.2);
            r.tick();
        }
        assert!(!r.alone_on_track());
    }

    #[test]
    fn lap_times_with_sectors_and_the_best_possible_lap() {
        let mut e = engine(2, true);
        e.info.track_length_km = 3.0;
        place(&mut e, 1, 1, 0.2);
        // You drive 4 laps of about 90 s, 10 updates a second; the third is over track limits
        // (Le Mans Ultimate) and the second has a quick middle sector.
        let mut t = 0.0f64;
        let mut lap_start = 0.0f64;
        let mut lap = 1;
        let mut pct = 0.0f64;
        while lap <= 4 {
            let speed = if lap == 2 && (0.34..0.66).contains(&pct) { 1.0 / 85.0 } else { 1.0 / 90.0 };
            t += 0.1;
            pct += speed * 0.1;
            if pct >= 1.0 {
                pct -= 1.0;
                lap += 1;
                e.tel.cars[0].last_lap = (t - lap_start) as f32;
                // The game's best lap (track-limit laps do not count).
                if lap != 4 && (e.tel.cars[0].best_lap <= 0.0 || e.tel.cars[0].last_lap < e.tel.cars[0].best_lap) {
                    e.tel.cars[0].best_lap = e.tel.cars[0].last_lap;
                }
                lap_start = t;
            }
            e.tel.session_time = t;
            e.tel.cars[0] = CarTel {
                lap,
                lap_completed: lap - 1,
                pct: pct as f32,
                surface: surface::ON_TRACK,
                last_lap: e.tel.cars[0].last_lap,
                best_lap: e.tel.cars[0].best_lap,
                ..Default::default()
            };
            e.tel.lap_invalid = lap == 3 && pct > 0.5;
            e.tel.lap_current_time = (t - lap_start) as f32;
            e.tick();
        }
        let out = crate::topics::laptimes(&e);
        let json = serde_json::to_string(&out).unwrap();
        // Newest first; lap 1's first sector is not timed (the timing starts with the car).
        let laps: Vec<i32> = out.laps.iter().map(|l| l.lap).collect();
        assert_eq!(laps, [4, 3, 2, 1], "{json}");
        assert_eq!(out.laps[3].sectors[0], None);
        let l2 = out.laps.iter().find(|l| l.lap == 2).unwrap();
        assert_eq!(l2.sectors.len(), 3);
        assert!(l2.sectors.iter().all(|s| s.is_some()), "{json}");
        assert!((l2.time.unwrap() - 88.6).abs() < 0.3, "official time: {json}");
        assert!(l2.pb, "the quickest lap is the personal best: {json}");
        assert!(out.laps.iter().find(|l| l.lap == 3).unwrap().invalid, "track limits");
        assert!(!l2.invalid);
        // Best possible lap: the best of each sector, from different laps.
        let theo = out.theoretical.unwrap();
        assert!(theo <= l2.time.unwrap() + 0.2 && theo > 85.0, "{json}");
        assert_eq!(out.current_lap, 5);
        assert!(out.current_time.is_some_and(|c| (0.0..10.0).contains(&c)));
    }

    #[test]
    fn league_teams_give_their_colour_short_name_and_logos() {
        use crate::config::{League, LeagueTeam};
        let mut e = engine(3, true);
        let cfg = Config {
            league_mode: "always".into(),
            active_league: Some("l".into()),
            leagues: vec![League {
                id: "l".into(),
                teams: vec![
                    LeagueTeam {
                        name: "Red Bull Racing".into(),
                        short: "RBR".into(),
                        color: "#1e41ff".into(),
                        logo: "0123456789abcdef.png".into(),
                        ..Default::default()
                    },
                    LeagueTeam { name: "No Colour GP".into(), ..Default::default() },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        e.set_config(cfg);
        // iRacing's team names (team events): matched ignoring case.
        let y = session_yaml(3, true)
            .replace("UserName: Driver 1\n", "UserName: Driver 1\n   TeamName: red bull racing \n")
            .replace("UserName: Driver 2\n", "UserName: Driver 2\n   TeamName: No Colour GP\n");
        e.set_session(SessionInfo::parse(&y));
        let s1 = e.statics[1].as_ref().unwrap();
        assert_eq!((s1.team_color, s1.team_short.as_str(), s1.team_logo.as_str()), (Some(0x1e41ff), "RBR", "0123456789abcdef.png"));
        assert_eq!(e.statics[2].as_ref().unwrap().team_color, None, "a team with no colour");
        assert_eq!(e.statics[0].as_ref().unwrap().team_color, None, "no team");
        let json = crate::topics::Topic::Drivers.build(&e);
        assert!(json.contains(r##""teamColor":"#1e41ff","teamShort":"RBR","teamLogo":"/team-logos/0123456789abcdef.png","teamLogoSmall":"""##), "{json}");
        assert!(json.contains(r#""teamColor":"","teamShort":"","teamLogo":"","teamLogoSmall":"""#), "{json}");
    }

    #[test]
    fn drivers_details_only_resent_when_they_change() {
        let mut e = engine(4, true);
        let rev = e.statics_rev;
        // iRacing re-sends the session info with new results every few seconds.
        e.set_session(SessionInfo::parse(&session_yaml(4, true)));
        assert_eq!(e.statics_rev, rev, "same drivers: not sent again");
        e.set_session(SessionInfo::parse(&session_yaml(4, true).replace("UserName: Driver 2", "UserName: Driver Two")));
        assert_eq!(e.statics_rev, rev + 1, "a changed name is sent");
        assert_eq!(e.statics[2].as_ref().unwrap().name, "Driver Two");
    }

    #[test]
    fn fuel_put_in_by_the_player_in_litres() {
        let mut e = engine(2, true);
        place(&mut e, 0, 3, 0.95);
        place(&mut e, 1, 3, 0.50);
        e.tel.fuel_level = 8.0;
        e.tick();
        // In the pit box: 41.5 litres go in, then back out on track.
        e.tel.cars[0].on_pit_road = true;
        for l in [8.0, 7.9, 20.0, 35.0, 49.4] {
            e.tel.fuel_level = l;
            e.tick();
        }
        assert_eq!(e.hist[0].fuel_added().map(|a| a.0), Some(41.5));
        assert!(e.hist[0].fuel_filling);
        e.tel.cars[0].on_pit_road = false;
        e.tick();
        let a = crate::topics::extras(&e, 0).fuel_added.unwrap();
        assert_eq!((a.last, a.total, a.unit, a.filling), (41.5, 41.5, "L", false));
        // iRacing does not tell other cars' fuel.
        assert!(crate::topics::extras(&e, 1).fuel_added.is_none());
    }

    #[test]
    fn relative_gaps_follow_the_cars_own_time_round_the_lap() {
        // Two cars 10 s apart on a 100 s lap that is slow over its first half (two thirds of the
        // time) and fast over the second, and iRacing's estimated times useless (three times
        // too long for the class's estimate). Once a lap has been driven the gap is the real one,
        // wherever on the lap they are.
        let mut e = engine(2, true);
        let pct_at = |s: f64| -> f32 {
            let s = s.rem_euclid(100.0);
            (if s < 200.0 / 3.0 { s / (200.0 / 3.0) * 0.5 } else { 0.5 + (s - 200.0 / 3.0) / (100.0 / 3.0) * 0.5 }) as f32
        };
        let mut gaps = vec![];
        let mut t = 0.0f64;
        while t < 400.0 {
            for (i, behind) in [(0usize, 0.0f64), (1, 10.0)] {
                let s = (t - behind).max(0.0);
                let lap = (s / 100.0).floor() as i32 + 1;
                e.tel.cars[i] = CarTel { lap, lap_completed: lap - 1, pct: pct_at(s), est_time: pct_at(s) * 300.0, surface: surface::ON_TRACK, ..Default::default() };
            }
            e.tel.session_time = t;
            e.tick();
            if t > 330.0 && (t * 60.0).round() as i64 % 300 == 0 {
                gaps.push(e.relative_gap(0, 1));
            }
            t += 1.0 / 60.0;
        }
        assert!(!gaps.is_empty());
        for g in gaps {
            assert!((g + 10.0).abs() < 0.3, "car 1 is 10 s behind, relative says {g}");
        }
        // The standings' interval says the same.
        let (gap, laps) = e.time_between(1, 0);
        assert_eq!(laps, 0);
        assert!((gap.unwrap() - 10.0).abs() < 0.3, "{gap:?}");
    }

    #[test]
    fn a_car_behind_is_timed_by_how_long_it_takes_to_reach_you() {
        // You lap in 100 s, the car behind (another class) in 50 s at the same proportions round
        // the lap. 0.1 of the lap behind you it is 5 s away by its own pace (10 s by yours).
        let mut e = engine(2, true);
        let mut t = 0.0f64;
        while t < 260.0 {
            for (i, lap_s) in [(0usize, 100.0f64), (1, 50.0)] {
                let s = t / lap_s;
                let lap = s.floor() as i32 + 1;
                e.tel.cars[i] = CarTel { lap, lap_completed: lap - 1, pct: s.fract() as f32, surface: surface::ON_TRACK, ..Default::default() };
            }
            e.tel.session_time = t;
            e.tick();
            t += 1.0 / 60.0;
        }
        e.tel.cars[0].pct = 0.6;
        e.tel.cars[1].pct = 0.5;
        assert!((e.relative_gap(0, 1) + 5.0).abs() < 0.2, "{}", e.relative_gap(0, 1));
        // Ahead of you, the same 0.1 of the lap is 10 s: how long you take to get there.
        e.tel.cars[1].pct = 0.7;
        assert!((e.relative_gap(0, 1) - 10.0).abs() < 0.2, "{}", e.relative_gap(0, 1));
    }

    #[test]
    fn a_car_out_of_sight_still_credited_with_laps_keeps_its_place() {
        // Car 2 (your class) drops out of the world 0.1 of a lap ahead of you, but iRacing goes
        // on crediting it with laps: it stays ahead, not passed where it was last seen.
        let mut e = engine(4, true);
        place(&mut e, 0, 5, 0.50);
        place(&mut e, 2, 5, 0.60);
        e.tel.session_time = 100.0;
        e.tick();
        e.tel.cars[2] = CarTel { lap: -1, lap_completed: 4, pct: -1.0, surface: surface::NOT_IN_WORLD, ..Default::default() };
        e.tick();
        // It crosses the line out of sight (credited with lap 5) while you are just short of it.
        place(&mut e, 0, 5, 0.95);
        e.tel.session_time = 160.0;
        e.tel.cars[2].lap_completed = 5;
        e.tick();
        // You cross and drive on; it goes on at its pace (100 s a lap): still ahead.
        place(&mut e, 0, 6, 0.05);
        e.tel.session_time = 170.0;
        e.tick();
        assert_eq!(e.row(2).unwrap().class_pos, 1, "still ahead");
        assert_eq!(e.row(0).unwrap().class_pos, 2);
        // One that is not credited with laps (in the garage) stays where it was: you pass it.
        let mut e = engine(4, true);
        place(&mut e, 0, 5, 0.50);
        place(&mut e, 2, 5, 0.60);
        e.tick();
        e.tel.cars[2] = CarTel { lap: -1, lap_completed: 4, pct: -1.0, surface: surface::NOT_IN_WORLD, ..Default::default() };
        e.tick();
        place(&mut e, 0, 6, 0.20);
        e.tick();
        assert_eq!(e.row(0).unwrap().class_pos, 1);
    }

    #[test]
    fn a_position_far_from_iracings_is_written_out_car_by_car() {
        // Six cars in one class (even car numbers), the app and iRacing far apart for the
        // player: the check runs over the class without trouble.
        let mut e = engine(12, true);
        for i in 0..12 {
            place(&mut e, i, 5, 0.9 - i as f32 * 0.05);
        }
        for (k, i) in (0..12).step_by(2).enumerate() {
            e.tel.cars[i].class_position = 6 - k as i32;
        }
        e.tick();
        assert_eq!(e.row(0).unwrap().class_pos, 1);
        assert_eq!(e.logged_pos_lap, 4, "the lap was written to the log");
        // Not again for the same lap.
        e.tick();
        assert_eq!(e.logged_pos_lap, 4);
    }

    #[test]
    fn race_order_goes_by_the_laps_iracing_credits() {
        // Cars 0 and 2 in one class, on the same lap by what iRacing credits (5 done); car 2's
        // lap counter ran a lap ahead (a tow, say). It is behind on track, and stays behind.
        let mut e = engine(4, true);
        place(&mut e, 0, 6, 0.50);
        place(&mut e, 1, 6, 0.60);
        place(&mut e, 2, 7, 0.40);
        e.tel.cars[2].lap_completed = 5;
        place(&mut e, 3, 6, 0.30);
        e.tick();
        assert_eq!(e.row(0).unwrap().class_pos, 1);
        assert_eq!(e.row(2).unwrap().class_pos, 2);
        let order: Vec<usize> = e.order.iter().map(|r| r.idx).collect();
        assert_eq!(order, vec![1, 0, 2, 3]);
        // Near the line, where the counters turn over a tick apart, it keeps what it learned.
        e.tel.cars[2].pct = 0.02;
        e.tick();
        assert_eq!(e.row(2).unwrap().class_pos, 2);
    }

    #[test]
    fn race_order_and_class_gaps() {
        let mut e = engine(4, true);
        place(&mut e, 0, 3, 0.50);
        place(&mut e, 1, 3, 0.60);
        place(&mut e, 2, 3, 0.40);
        place(&mut e, 3, 2, 0.90);
        e.tick();
        let order: Vec<usize> = e.order.iter().map(|r| r.idx).collect();
        assert_eq!(order, vec![1, 0, 2, 3]);
        // Overall: one leader (car 1); car 0 leads its class but is 10 s behind overall.
        assert_eq!(e.row(1).unwrap().gap_overall, None);
        let r0 = e.row(0).unwrap();
        assert_eq!(r0.class_pos, 1);
        assert!((r0.gap_overall.unwrap() - 10.0).abs() < 1e-3, "{:?}", r0.gap_overall);
        assert!((r0.interval_overall.unwrap() - 10.0).abs() < 1e-3);
        let r2 = e.row(2).unwrap();
        assert!((r2.gap_overall.unwrap() - 20.0).abs() < 1e-3, "{:?}", r2.gap_overall);
        assert!((r2.interval_overall.unwrap() - 10.0).abs() < 1e-3);
        assert_eq!(r2.class_pos, 2);
        assert!((r2.gap.unwrap() - 10.0).abs() < 1e-3, "{:?}", r2.gap);
        let r3 = e.row(3).unwrap();
        assert_eq!(r3.class_pos, 2);
        assert!((r3.gap.unwrap() - 70.0).abs() < 1e-3, "{:?}", r3.gap);
        place(&mut e, 3, 1, 0.90);
        e.tick();
        assert_eq!(e.row(3).unwrap().gap_laps, 1);
    }

    #[test]
    fn standings_list_drivers_in_the_garage() {
        for race in [false, true] {
            let mut e = engine(3, race);
            place(&mut e, 0, 3, 0.5);
            place(&mut e, 1, 3, 0.6);
            // Car 2 is connected but has never left the garage.
            e.tel.cars[2] = CarTel { surface: surface::NOT_IN_WORLD, pct: -1.0, ..Default::default() };
            e.tick();
            let mut order: Vec<usize> = e.order.iter().map(|r| r.idx).collect();
            order.sort();
            assert_eq!(order, vec![0, 1, 2], "race: {race}");
            assert_eq!(e.order.last().map(|r| r.idx), Some(2), "in the garage, listed last");
        }
    }

    #[test]
    fn relative_wraps_across_line() {
        let mut e = engine(2, true);
        place(&mut e, 0, 3, 0.95);
        place(&mut e, 1, 4, 0.05);
        assert!((e.relative_gap(0, 1) - 10.0).abs() < 1e-3);
        assert!((e.relative_gap(1, 0) + 10.0).abs() < 1e-3);
    }

    #[test]
    fn chequered_flag_laps_led_and_bonus_points() {
        use crate::config::{League, PointsConfig};
        let cfg = Config {
            leagues: vec![League {
                id: "l".into(),
                points: PointsConfig {
                    table: vec![25.0, 18.0, 15.0],
                    basis: "overall".into(),
                    lap_led_bonus: 1.0,
                    most_laps_led_bonus: 2.0,
                    finish_bonus: 0.5,
                    ..Default::default()
                },
                ..Default::default()
            }],
            active_league: Some("l".into()),
            league_mode: "always".into(),
            ..Default::default()
        };
        let mut e = engine(3, true);
        e.set_config(cfg);
        let lap = |e: &mut Engine, t: f64, cars: [(i32, f32); 3]| {
            e.tel.session_time = t;
            for (i, (l, p)) in cars.into_iter().enumerate() {
                place(e, i, l, p);
                e.tel.cars[i].lap_completed = l - 1;
            }
            e.tick();
        };
        lap(&mut e, 0.0, [(1, 0.95), (1, 0.90), (1, 0.85)]);
        // Car 0 leads across the line twice.
        lap(&mut e, 10.0, [(2, 0.01), (1, 0.97), (1, 0.93)]);
        lap(&mut e, 110.0, [(3, 0.01), (2, 0.97), (2, 0.93)]);
        assert_eq!(e.hist[0].laps_led_overall, 2);
        assert_eq!(e.points(0).0, Some(25.0 + 1.0 + 2.0 + 0.5));
        assert_eq!(e.points(1).0, Some(18.5));
        // Chequered flag: the leader finishes, the others when they next cross the line.
        e.tel.session_state = STATE_CHECKERED;
        e.tel.session_flags = flags::CHECKERED;
        lap(&mut e, 210.0, [(4, 0.01), (2, 0.99), (2, 0.98)]);
        assert!(e.hist[0].finished);
        assert!(!e.hist[1].finished);
        lap(&mut e, 212.0, [(4, 0.03), (3, 0.01), (2, 0.99)]);
        assert!(e.hist[1].finished);
        assert!(!e.hist[2].finished);
    }

    #[test]
    fn chequered_flag_waits_for_the_leader() {
        // An iRacing timed race: the clock runs out mid-lap, the leader's next crossing brings
        // the white flag, the one after that the chequered flag. Whether or not the game already
        // calls the session "chequered" when the clock runs out.
        for state_at_time_up in [STATE_RACING, STATE_CHECKERED] {
            let mut e = engine(2, true);
            e.source = "iracing";
            let lap = |e: &mut Engine, t: f64, cars: [(i32, f32); 2]| {
                e.tel.session_time = t;
                for (i, (l, p)) in cars.into_iter().enumerate() {
                    place(e, i, l, p);
                    e.tel.cars[i].lap_completed = l - 1;
                }
                e.tick();
            };
            lap(&mut e, 0.0, [(3, 0.50), (3, 0.90)]);
            // The clock runs out mid-lap.
            e.tel.session_time_remain = 0.0;
            e.tel.session_state = state_at_time_up;
            lap(&mut e, 10.0, [(3, 0.60), (3, 0.95)]);
            // The leader crosses: the white flag, one lap to go.
            e.tel.session_flags = flags::WHITE;
            lap(&mut e, 40.0, [(4, 0.01), (3, 0.98)]);
            assert!(e.checkered_at.is_none() && !e.hist[0].finished, "white flag at {state_at_time_up}");
            // The other car crosses: its last lap too.
            lap(&mut e, 42.0, [(4, 0.03), (4, 0.01)]);
            assert!(!e.hist[1].finished);
            // The leader crosses again: the chequered flag.
            e.tel.session_state = STATE_CHECKERED;
            e.tel.session_flags = flags::CHECKERED;
            lap(&mut e, 140.0, [(5, 0.01), (4, 0.97)]);
            assert!(e.hist[0].finished && !e.hist[1].finished);
            lap(&mut e, 143.0, [(5, 0.03), (5, 0.01)]);
            assert!(e.hist[1].finished);
        }
    }

    #[test]
    fn chequered_flag_in_le_mans_ultimate_at_the_first_crossing_after_time_up() {
        let mut e = engine(2, true);
        e.source = "lmu";
        e.info.sessions[0].time = Some(1200.0);
        let lap = |e: &mut Engine, t: f64, cars: [(i32, f32); 2]| {
            e.tel.session_time = t;
            for (i, (l, p)) in cars.into_iter().enumerate() {
                place(e, i, l, p);
                e.tel.cars[i].lap_completed = l - 1;
            }
            e.tick();
        };
        e.tel.session_time_remain = 30.0;
        lap(&mut e, 0.0, [(3, 0.90), (3, 0.50)]);
        e.tel.session_time_remain = 0.0;
        lap(&mut e, 10.0, [(3, 0.95), (3, 0.60)]);
        assert!(!e.hist[1].finished);
        lap(&mut e, 40.0, [(4, 0.01), (3, 0.70)]);
        assert!(e.hist[0].finished);
        lap(&mut e, 42.0, [(4, 0.60), (4, 0.01)]);
        assert!(e.hist[1].finished);
    }

    #[test]
    fn gaps_do_not_jump_at_the_line() {
        let mut e = engine(2, true);
        e.tick();
        // Real pace (110 s) differs from the sim's class estimate (100 s, used by est_time).
        e.hist[0].laps.push_back(LapRec { time: 110.0, wet: None, at: 0.0, pit: false, caution: false });
        let mut last: Option<(f32, f32)> = None;
        // Car 1 runs 4% ahead of car 0 and crosses the line during this.
        for k in 0..40 {
            let p0 = 0.94 + k as f32 * 0.001;
            let p1 = p0 + 0.04;
            place(&mut e, 0, 3, p0);
            let (lap1, p1) = if p1 >= 1.0 { (4, p1 - 1.0) } else { (3, p1) };
            place(&mut e, 1, lap1, p1);
            e.tick();
            let rel = e.relative_gap(0, 1);
            let race = e.time_between(0, 1).0.unwrap();
            assert!((rel - 4.4).abs() < 0.05, "relative {rel} at {k}");
            if let Some((r0, t0)) = last {
                assert!((rel - r0).abs() < 0.05 && (race - t0).abs() < 0.05, "jump at {k}: {r0}->{rel}, {t0}->{race}");
            }
            last = Some((rel, race));
        }
    }

    #[test]
    fn grid_from_qualifying_before_the_start() {
        use crate::model::ResultPos;
        let mut e = engine(4, true);
        let mut info = e.info.clone();
        info.qualify = [3usize, 1, 0, 2].iter().enumerate().map(|(p, &car_idx)| ResultPos { position: p as i32 + 1, car_idx, ..Default::default() }).collect();
        e.set_session(info);
        // Parade laps; only two cars have loaded in so far.
        e.tel.session_state = 3;
        for car in e.tel.cars.iter_mut().take(4) {
            *car = Default::default();
            car.pct = -1.0;
        }
        place(&mut e, 0, 0, 0.9);
        place(&mut e, 2, 0, 0.95);
        e.tick();
        let order: Vec<usize> = e.order.iter().map(|r| r.idx).collect();
        assert_eq!(order, [3, 1, 0, 2]);
        // iRating estimates use the whole field from the start, not just the cars loaded in.
        let total: f32 = (0..4).filter_map(|i| e.ir_delta(i)).sum();
        assert!(total.abs() < 5.0, "{total}");
        assert!(e.ir_delta(3).unwrap() > 0.0 && e.ir_delta(2).unwrap() < 0.0);
        assert!((0..4).all(|i| e.ir_delta(i).unwrap().abs() < 150.0));
    }

    #[test]
    fn touring_car_is_tcr() {
        let mut y = session_yaml(2, true);
        y = y.replace("CarClassShortName: C", "CarClassShortName: Touring Car C");
        let mut e = engine(2, true);
        e.set_session(SessionInfo::parse(&y.replace("Touring Car C0", "Touring Car").replace("Touring Car C1", "Touring Car")));
        assert_eq!(e.static_of(0).unwrap().class.name, "TCR");
    }

    #[test]
    fn league_follows_the_session() {
        use crate::config::League;
        let league = |id: &str, lid: i64| League { id: id.into(), name: id.into(), iracing_league_id: lid, ..Default::default() };
        let cfg = Config { leagues: vec![league("a", 111), league("b", 0)], active_league: Some("b".into()), ..Default::default() };
        let mut e = engine(2, true);
        e.set_config(cfg.clone());
        // Official race (no league ID): no league, even though one is selected.
        assert!(e.resolver.league().is_none());
        let mut info = e.info.clone();
        info.league_id = 111;
        e.set_session(info);
        assert_eq!(e.resolver.league_name(), Some("a"));
        // Another league's session: none of ours.
        let mut info = e.info.clone();
        info.league_id = 222;
        e.set_session(info);
        assert!(e.resolver.league().is_none());
        // "Always use" keeps the selected league whatever the session.
        e.set_config(Config { league_mode: "always".into(), ..cfg });
        assert_eq!(e.resolver.league_name(), Some("b"));
    }

    #[test]
    fn a_quick_cut_is_not_a_yellow() {
        let mut e = engine(2, true);
        let mut info = e.info.clone();
        info.track_length_km = 5.8;
        e.set_session(info);
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.9);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tick();
        };
        let mut t = 0.0;
        let mut pct = 0.1;
        // About 58 m/s (0.0005 of a 5.8 km lap every 0.05 s).
        let mut drive = |e: &mut Engine, secs: f64, surf: i32| {
            let end = t + secs;
            while t < end {
                t += 0.05;
                pct += 0.0005;
                step(e, t, pct, surf);
            }
        };
        drive(&mut e, 2.0, surface::ON_TRACK);
        // Over the kerbs for half a second at speed: no yellow.
        drive(&mut e, 0.5, surface::OFF_TRACK);
        drive(&mut e, 0.5, surface::ON_TRACK);
        assert!(e.car_flags(1).is_empty(), "{:?}", e.car_flags(1));
        // Through a run-off at speed for two seconds: still not a danger.
        drive(&mut e, 2.0, surface::OFF_TRACK);
        drive(&mut e, 0.5, surface::ON_TRACK);
        assert!(e.car_flags(1).is_empty(), "{:?}", e.car_flags(1));
        // Off for three seconds: a yellow.
        drive(&mut e, 3.0, surface::OFF_TRACK);
        assert_eq!(e.car_flags(1), vec!["yellow"]);
    }

    #[test]
    fn yellow_and_black_flag_penalties() {
        let mut e = engine(2, true);
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, pit: bool, flags: u32| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].on_pit_road = pit;
            e.tel.cars[1].session_flags = flags;
            e.tick();
        };
        // Driving normally: no flags.
        for k in 0..10 {
            step(&mut e, k as f64 * 0.25, 0.1 + k as f32 * 0.002, surface::ON_TRACK, false, 0);
        }
        assert!(e.car_flags(1).is_empty());
        // Off track and stopped (spun into the gravel): causes a yellow that lingers after
        // rejoining.
        for k in 0..4 {
            step(&mut e, 3.0 + k as f64 * 0.1, 0.13, surface::OFF_TRACK, false, 0);
        }
        step(&mut e, 4.0, 0.14, surface::ON_TRACK, false, 0);
        assert_eq!(e.car_flags(1), vec!["yellow"]);
        // Black flag served as a stop & go of ~3 seconds.
        let mut t = 20.0;
        step(&mut e, t, 0.98, surface::APPROACHING_PITS, true, flags::BLACK);
        assert_eq!(e.car_flags(1), vec!["black"]);
        for _ in 0..30 {
            t += 0.1;
            step(&mut e, t, 0.01, surface::IN_PIT_STALL, true, flags::BLACK);
        }
        assert!(e.penalty(1).unwrap().0.starts_with("S&G"));
        step(&mut e, t + 0.1, 0.02, surface::APPROACHING_PITS, true, 0);
        let (label, served) = e.penalty(1).unwrap();
        assert_eq!(label, "S&G 3s");
        assert!(served);
        // A race-control penalty takes precedence.
        let mut cfg = e.cfg.clone();
        cfg.penalties = vec![crate::config::Penalty { customer_id: e.static_of(1).unwrap().user_id, kind: "sg".into(), seconds: 40.0, ..Default::default() }];
        e.set_config(cfg);
        assert_eq!(e.penalty(1).unwrap().0, "S&G 40s");
    }

    #[test]
    fn safety_car_laps_do_not_shorten_the_race() {
        let mut e = engine(2, true);
        // Car 1 leads: five green laps of 100 s, then three behind the safety car of 160 s.
        let mut t = 0.0;
        for (k, (lap, sc)) in [(100.0, false); 5].into_iter().chain([(160.0, true); 3]).enumerate() {
            t += 1.0;
            e.tel.session_time = t;
            e.tel.session_flags = if sc { flags::CAUTION } else { 0 };
            place(&mut e, 0, 3 + k as i32, 0.4);
            place(&mut e, 1, 3 + k as i32, 0.5);
            e.tick();
            // The lap ends (its time shows a moment later), still under the same flag.
            e.tel.cars[1].last_lap = lap + k as f32 * 0.001;
            e.tick();
        }
        let laps: Vec<bool> = e.hist[1].laps.iter().map(|l| l.caution).collect();
        assert_eq!(laps, [false, false, false, false, false, true, true, true]);
        // Its recent laps are the safety car's; its racing pace is still 100 s.
        assert!(e.ref_lap(1) > 159.0);
        assert!((e.green_lap(1) - 100.0).abs() < 0.01, "{}", e.green_lap(1));
        // Your fuel laps: the safety car's are left out of your lap time even when counted.
        e.cfg.fuel.any_laps = true;
        e.fuel.any_laps = true;
        for (time, caution) in [(100.0, false), (100.0, false), (150.0, true), (150.0, true)] {
            let why = if caution { "caution" } else { "" };
            e.fuel.laps.push_back(fuel::FuelLap { used: 2.0, time, valid: !caution, start: 0.0, end: 0.0, why, caution, pit: false, session: 0 });
        }
        assert_eq!(e.fuel.lap_time(5), Some(100.0));
        // A 30-minute race with 1000 s left: planned at 100 s laps, not 160 s.
        let clock = crate::topics::race_clock(&e, 0);
        assert!((clock.leader_lap - 100.0).abs() < 0.01 && (clock.player_lap - 100.0).abs() < 0.01);
    }

    #[test]
    fn laps_to_go_in_a_race_over_a_set_number_of_laps() {
        // 20 laps; on lap 11 (10 done) a quarter round: 9.75 laps to go, not 8.75.
        let mut e = engine(2, true);
        for i in 0..2 {
            place(&mut e, i, 11, 0.25 + i as f32 * 0.01);
            e.tel.cars[i].lap_completed = 10;
        }
        e.tick();
        let me = 0;
        let left = fuel::laps_remaining(&crate::topics::race_clock(&e, me)).unwrap();
        assert!((left - 9.75).abs() < 1e-3, "{left}");
    }

    #[test]
    fn timed_race_laps_to_go_against_the_race_as_driven() {
        // A 20-minute race, two cars at a steady 99 s and 104 s a lap, you the slower one: the
        // laps to go worked out every 10 s against the laps you then drive to the flag (the
        // leader's first crossing after the clock runs out, each car's next one after it).
        let mut e = engine(2, true);
        e.info.sessions[0].laps = None;
        e.info.sessions[0].time = Some(1200.0);
        e.tel.player_idx = 1;
        // Ended by the clock alone (no flags from the game here).
        e.source = "lmu";
        let (lead, me) = (99.0f64, 104.0f64);
        let mut predictions: Vec<(f64, f64)> = vec![];
        let mut t = 0.0;
        let mut finished_at = None;
        while t < 1500.0 && finished_at.is_none() {
            t += 0.1;
            e.tel.session_time = t;
            e.tel.session_time_remain = 1200.0 - t;
            for (i, lap) in [(0, lead), (1, me)] {
                // Both start their first lap at the green, at the line.
                let done = t / lap;
                place(&mut e, i, done as i32 + 1, (done.fract()) as f32);
                e.tel.cars[i].lap_completed = done as i32;
                if done >= 1.0 {
                    e.tel.cars[i].last_lap = lap as f32;
                }
            }
            e.tick();
            if (t * 10.0).round() as i64 % 100 == 0 && t > 150.0 && t < 1150.0 {
                if let Some(left) = fuel::laps_remaining(&crate::topics::race_clock(&e, 1)) {
                    predictions.push((t / me, left));
                }
            }
            if e.hist[1].finished {
                finished_at = Some(t / me);
            }
        }
        let end = finished_at.expect("you finished");
        // The leader: 12.1 laps done at 1200 s, so the flag at 13 (1287 s); you finish the lap you
        // are on then.
        assert!((end - (13.0 * lead / me).ceil()).abs() < 0.01, "{end}");
        for (done, left) in predictions {
            assert!((done + left - end.round()).abs() < 0.01, "at {done:.2} laps done: {left:.2} to go, finished at {end:.2}");
        }
    }

    #[test]
    fn timed_race_laps_to_go_in_iracing_with_the_white_flag_lap() {
        // The same race in iRacing: when the clock runs out, the leader's next crossing brings
        // the white flag and the race runs one more lap; the app's chequered flag (the leader's
        // crossing after the white flag, each car's next one) decides who finished when. The
        // laps to go, worked out all race long (and on the white flag lap), match.
        let mut e = engine(2, true);
        e.info.sessions[0].laps = None;
        e.info.sessions[0].time = Some(1200.0);
        e.tel.player_idx = 1;
        e.source = "iracing";
        let (lead, me) = (99.0f64, 104.0f64);
        let mut predictions: Vec<(f64, f64)> = vec![];
        let mut t = 0.0;
        let mut finished_at = None;
        let mut leader_done = 0;
        let mut crossings_after_time = 0;
        while t < 1600.0 && finished_at.is_none() {
            t += 0.1;
            e.tel.session_time = t;
            e.tel.session_time_remain = (1200.0 - t).max(0.0);
            for (i, lap) in [(0, lead), (1, me)] {
                let done = t / lap;
                place(&mut e, i, done as i32 + 1, (done.fract()) as f32);
                e.tel.cars[i].lap_completed = done as i32;
                if done >= 1.0 {
                    e.tel.cars[i].last_lap = lap as f32;
                }
            }
            // The game's flags at the leader's crossings once the clock has run out.
            let ld = (t / lead) as i32;
            if ld > leader_done {
                leader_done = ld;
                if t >= 1200.0 {
                    crossings_after_time += 1;
                    if crossings_after_time == 1 {
                        e.tel.session_flags = flags::WHITE;
                    } else if crossings_after_time == 2 {
                        e.tel.session_flags = flags::CHECKERED;
                        e.tel.session_state = STATE_CHECKERED;
                    }
                }
            }
            e.tick();
            if (t * 10.0).round() as i64 % 100 == 0 && t > 150.0 {
                if let Some(left) = fuel::laps_remaining(&crate::topics::race_clock(&e, 1)) {
                    predictions.push((t / me, left));
                }
            }
            if e.hist[1].finished {
                finished_at = Some(t / me);
            }
        }
        let end = finished_at.expect("you finished");
        // The leader: 12.1 laps done at 1200 s, the white flag at 13 (1287 s), the chequered
        // flag at 14 (1386 s); you finish the lap you are on then: 14 laps.
        assert!((end - (14.0 * lead / me).ceil()).abs() < 0.01, "{end}");
        assert!(predictions.len() > 100);
        for (done, left) in predictions {
            assert!((done + left - end.round()).abs() < 0.01, "at {done:.2} laps done: {left:.2} to go, finished at {end:.2}");
        }
        // Before the race, from its time and the same pace: 14 laps for the leader.
        assert_eq!(fuel::race_laps(None, Some(1200.0), lead as f32, true), Some((14.0, false)));
    }

    #[test]
    fn flags_pinned_on_the_map_until_cleared() {
        let mut e = engine(2, true);
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, flags: u32| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5 + t as f32 * 0.008);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].session_flags = flags;
            e.tick();
        };
        for k in 0..10 {
            step(&mut e, k as f64 * 0.25, 0.1 + k as f32 * 0.002, surface::ON_TRACK, 0);
        }
        assert_eq!((e.hist[1].yellow_at, e.hist[1].repair_at), (None, None));
        // Spins into the gravel at 0.13 and is given the meatball.
        for k in 0..4 {
            step(&mut e, 3.0 + k as f64 * 0.1, 0.13, surface::OFF_TRACK, flags::REPAIR);
        }
        assert_eq!(e.hist[1].yellow_at, Some(0.13));
        assert_eq!(e.hist[1].repair_at, Some(0.13));
        // Rejoins and drives on: both stay where it happened while the yellow lingers.
        step(&mut e, 4.0, 0.135, surface::ON_TRACK, flags::REPAIR);
        assert_eq!(e.hist[1].yellow_at, Some(0.13));
        let marks = crate::topics::cars(&e).flags;
        assert_eq!(marks.iter().map(|m| (m.i, m.k)).collect::<Vec<_>>(), vec![(1, "yellow"), (1, "repair")]);
        // Yellow cleared once back up to speed; the meatball until the flag is lowered.
        for k in 0..40 {
            step(&mut e, 4.25 + k as f64 * 0.25, 0.14 + k as f32 * 0.002, surface::ON_TRACK, flags::REPAIR);
        }
        assert_eq!(e.hist[1].yellow_at, None);
        assert_eq!(e.hist[1].repair_at, Some(0.13));
        step(&mut e, 15.0, 0.3, surface::ON_TRACK, 0);
        assert_eq!(e.hist[1].repair_at, None);
        assert!(crate::topics::cars(&e).flags.is_empty());
    }

    #[test]
    fn pit_time_service_and_penalty() {
        let mut e = engine(2, true);
        e.info.track_length_km = 1.0;
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, pit: bool, flags: u32| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].on_pit_road = pit;
            e.tel.cars[1].session_flags = flags;
            e.tick();
        };
        let mut t = 0.0;
        // Drives down the pit lane (not counted), stands in the box for 20 s, drives out.
        let stop = |e: &mut Engine, t: &mut f64, secs: f64, black_for: f64, wobble: bool| {
            for k in 0..10 {
                *t += 0.1;
                step(e, *t, 0.93 + k as f32 * 0.002, surface::ON_TRACK, false, 0);
            }
            for k in 0..20 {
                *t += 0.1;
                step(e, *t, 0.95 + k as f32 * 0.002, surface::APPROACHING_PITS, true, if black_for > 0.0 { flags::BLACK } else { 0 });
            }
            let start = *t;
            let mut k = 0;
            while *t < start + secs {
                *t += 0.1;
                k += 1;
                let f = if *t - start < black_for { flags::BLACK } else { 0 };
                // Another car's stop as the game reports it: its position wobbling a few
                // centimetres as it is jacked up, and the "in stall" flag coming and going.
                // Now and then the position jumps a few metres for a moment.
                let (pct, surf) = if wobble {
                    let jump = if k % 97 == 0 { 0.004 } else { 0.0 };
                    (0.01 + jump + if k % 2 == 0 { 0.00001 } else { -0.00001 }, if k % 3 == 0 { surface::APPROACHING_PITS } else { surface::IN_PIT_STALL })
                } else {
                    (0.01, surface::IN_PIT_STALL)
                };
                step(e, *t, pct, surf, true, f);
            }
            // Live while the stop goes on.
            assert!(e.hist[1].pit_time().unwrap().1);
            for k in 0..20 {
                *t += 0.1;
                step(e, *t, 0.012 + k as f32 * 0.002, surface::ON_TRACK, true, 0);
            }
            // Off pit road (counted as off once it stays off a moment).
            for k in 0..20 {
                *t += 0.1;
                step(e, *t, 0.06 + k as f32 * 0.003, surface::ON_TRACK, false, 0);
            }
            e.hist[1].pit_time().unwrap()
        };
        assert!(e.hist[1].pit_time().is_none());
        // A service stop.
        let (p, live) = stop(&mut e, &mut t, 20.0, 0.0, false);
        assert!(!live);
        assert!((p.service - 20.0).abs() < 0.5 && p.penalty == 0.0, "{p:?}");
        // The lap it came in on is kept for the Pit lap column.
        assert_eq!(crate::topics::extras(&e, 1).pit_lap, Some(e.hist[1].last_pit_lap));
        assert!(e.hist[1].last_pit_lap > 0);
        let x = crate::topics::extras(&e, 1).pit_time.unwrap();
        assert!(!x.live && (x.service - 20.0).abs() < 0.5);
        // A stop-and-go: black-flagged the whole time it stands there.
        t += 60.0;
        let (p, _) = stop(&mut e, &mut t, 10.0, 99.0, false);
        assert!((p.penalty - 10.0).abs() < 0.5 && p.service == 0.0, "{p:?}");
        // The penalty served first, then serviced in the same stop.
        t += 60.0;
        let (p, _) = stop(&mut e, &mut t, 40.0, 10.0, false);
        assert!((p.penalty - 10.0).abs() < 0.5 && (p.service - 30.0).abs() < 0.5, "{p:?}");
        // A 38 s stop by another car, wobbling and flickering: the whole 38 s.
        t += 60.0;
        let (p, _) = stop(&mut e, &mut t, 38.0, 0.0, true);
        assert!((p.service - 38.0).abs() < 0.5 && p.penalty == 0.0, "{p:?}");
        // The other car never stopped.
        assert!(e.hist[0].pit_time().is_none());
    }

    #[test]
    fn pit_time_with_the_pit_entry_at_the_line_and_no_stall_flag() {
        // Monza: the pit lane starts just before the line, where the lap count can turn over a
        // tick before the lap fraction does. And this car's stall flag never comes.
        let mut e = engine(2, true);
        e.info.track_length_km = 1.0;
        let mut t = 0.0;
        let step = |e: &mut Engine, t: f64, lap: i32, pct: f32, surf: i32, pit: bool| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            e.tel.cars[1] = crate::model::CarTel { lap, pct, est_time: pct * 100.0, surface: surf, on_pit_road: pit, ..Default::default() };
            e.tick();
        };
        for k in 0..30 {
            t += 0.1;
            step(&mut e, t, 5, 0.94 + k as f32 * 0.0015, surface::ON_TRACK, false);
        }
        // Onto pit road at 0.985 with the lap already counted as 6.
        t += 0.1;
        step(&mut e, t, 6, 0.986, surface::APPROACHING_PITS, true);
        for k in 0..10 {
            t += 0.1;
            step(&mut e, t, 6, (0.988 + k as f32 * 0.0015) % 1.0, surface::APPROACHING_PITS, true);
        }
        // 8 s waiting behind a car, then 32 s in the box: neither flagged as the stall.
        for _ in 0..80 {
            t += 0.1;
            step(&mut e, t, 6, 0.004, surface::APPROACHING_PITS, true);
        }
        for k in 0..10 {
            t += 0.1;
            step(&mut e, t, 6, 0.006 + k as f32 * 0.0015, surface::APPROACHING_PITS, true);
        }
        for _ in 0..320 {
            t += 0.1;
            step(&mut e, t, 6, 0.025, surface::APPROACHING_PITS, true);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 6, 0.027 + k as f32 * 0.002, surface::APPROACHING_PITS, true);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 6, 0.08 + k as f32 * 0.003, surface::ON_TRACK, false);
        }
        let (p, live) = e.hist[1].pit_time().expect("a pit time");
        assert!(!live);
        assert!((31.0..33.5).contains(&p.service), "{p:?}");
    }

    #[test]
    fn pit_time_survives_the_pit_road_flag_dropping_for_a_moment() {
        // A car far from yours: the game drops its pit road flag (and its place in the world)
        // for a moment during its stop. Still one 30 s stop, counted once.
        let mut e = engine(2, true);
        e.info.track_length_km = 1.0;
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, pit: bool| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].on_pit_road = pit;
            e.tick();
        };
        let mut t = 0.0;
        for k in 0..30 {
            t += 0.1;
            step(&mut e, t, 0.80 + k as f32 * 0.003, surface::ON_TRACK, false);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.89 + k as f32 * 0.002, surface::APPROACHING_PITS, true);
        }
        let stops = e.hist[1].pit_stops;
        for k in 0..300 {
            t += 0.1;
            match k {
                100..=105 => step(&mut e, t, 0.93, surface::APPROACHING_PITS, false),
                200..=204 => step(&mut e, t, -1.0, surface::NOT_IN_WORLD, false),
                _ => step(&mut e, t, 0.93, surface::IN_PIT_STALL, true),
            }
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.932 + k as f32 * 0.002, surface::APPROACHING_PITS, true);
        }
        for k in 0..30 {
            t += 0.1;
            step(&mut e, t, 0.98 + k as f32 * 0.003, surface::ON_TRACK, false);
        }
        let (p, live) = e.hist[1].pit_time().unwrap();
        assert!(!live);
        assert!((29.0..31.0).contains(&p.service), "{p:?}");
        assert_eq!(e.hist[1].pit_stops, stops);
    }

    #[test]
    fn reset_to_the_pits_is_not_a_pit_stop() {
        // Practice: driving, then reset to the pits (put in the box at once, not driven there),
        // sitting there 30 s, driving out. No pit time. A real stop after that still counts.
        let mut e = engine(2, false);
        e.info.track_length_km = 1.0;
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, pit: bool| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].on_pit_road = pit;
            e.tick();
        };
        let mut t = 0.0;
        for k in 0..50 {
            t += 0.1;
            step(&mut e, t, 0.40 + k as f32 * 0.003, surface::ON_TRACK, false);
        }
        for _ in 0..300 {
            t += 0.1;
            step(&mut e, t, 0.93, surface::IN_PIT_STALL, true);
        }
        let drive_out = |e: &mut Engine, t: &mut f64| {
            for k in 0..20 {
                *t += 0.1;
                step(e, *t, 0.932 + k as f32 * 0.002, surface::APPROACHING_PITS, true);
            }
            for k in 0..30 {
                *t += 0.1;
                step(e, *t, 0.98 + k as f32 * 0.003, surface::ON_TRACK, false);
            }
        };
        drive_out(&mut e, &mut t);
        assert!(e.hist[1].pit_time().is_none(), "{:?}", e.hist[1].pit_time());
        // Round and into the pits for a real stop.
        for k in 0..200 {
            t += 0.1;
            step(&mut e, t, (0.07 + k as f32 * 0.004) % 1.0, surface::ON_TRACK, false);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.89 + k as f32 * 0.002, surface::APPROACHING_PITS, true);
        }
        for _ in 0..200 {
            t += 0.1;
            step(&mut e, t, 0.93, surface::IN_PIT_STALL, true);
        }
        drive_out(&mut e, &mut t);
        let (p, _) = e.hist[1].pit_time().expect("the real stop");
        assert!((19.0..21.0).contains(&p.service), "{p:?}");
    }

    #[test]
    fn pit_time_is_the_time_stood_in_the_box_only() {
        let mut e = engine(2, true);
        e.info.track_length_km = 1.0;
        let step = |e: &mut Engine, t: f64, pct: f32, surf: i32, pit: bool| {
            e.tel.session_time = t;
            place(e, 0, 3, 0.5);
            place(e, 1, 3, pct);
            e.tel.cars[1].surface = surf;
            e.tel.cars[1].on_pit_road = pit;
            e.tick();
        };
        let mut t = 0.0;
        // Starting the session in its box and sitting there: no stop.
        for _ in 0..300 {
            t += 0.1;
            step(&mut e, t, 0.01, surface::IN_PIT_STALL, true);
        }
        assert!(e.hist[1].pit_time().is_none());
        for k in 0..50 {
            t += 0.1;
            step(&mut e, t, 0.02 + k as f32 * 0.004, surface::ON_TRACK, k < 5);
        }
        assert!(e.hist[1].pit_time().is_none());
        // Round to the pit entry, in, a 12 s wait in a queue in the lane (not its stall).
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.90 + k as f32 * 0.003, surface::ON_TRACK, k >= 10);
        }
        for _ in 0..120 {
            t += 0.1;
            step(&mut e, t, 0.96, surface::APPROACHING_PITS, true);
        }
        // Rolls the last metres into its box slowly over 2 s (1 km track: 0.001 = 1 m), stands
        // 30 s, rolls out slowly.
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.9952 + k as f32 * 0.00025, surface::IN_PIT_STALL, true);
        }
        for _ in 0..300 {
            t += 0.1;
            step(&mut e, t, 0.99995, surface::IN_PIT_STALL, true);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, (0.99995 + k as f32 * 0.00025) % 1.0, surface::IN_PIT_STALL, true);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.005 + k as f32 * 0.003, surface::ON_TRACK, true);
        }
        for k in 0..20 {
            t += 0.1;
            step(&mut e, t, 0.07 + k as f32 * 0.003, surface::ON_TRACK, false);
        }
        let (p, live) = e.hist[1].pit_time().unwrap();
        assert!(!live);
        // 30 s and the moments within a metre either side, not the queue or the slow rolling.
        assert!((30.0..32.0).contains(&p.service), "{p:?}");
        assert_eq!(p.penalty, 0.0);
    }

    #[test]
    fn corners_come_from_the_official_map_named_by_the_app() {
        let mut e = engine(2, true);
        e.info.track_name = "monza full".into();
        e.tick();
        assert_eq!(e.corners_source, "none");
        let turns: Vec<[f32; 2]> =
            [0.08, 0.09, 0.2, 0.3, 0.31, 0.4, 0.45, 0.6, 0.61, 0.62, 0.85].iter().enumerate().map(|(i, p)| [(i + 1) as f32, *p]).collect();
        let map = crate::engine::trackmap::TrackMap {
            track_id: e.info.track_id,
            name: "Monza".into(),
            points: vec![[0.5, 0.5]; 500],
            source: "iracing".into(),
            version: 2,
            pit: vec![],
            merge: vec![],
            turns,
        };
        e.set_official_map(map);
        assert_eq!(e.corners_source, "iracing");
        assert_eq!(e.corners.len(), 7);
        assert_eq!((e.corners[5].number, e.corners[5].last, e.corners[5].name.as_str()), (8, 10, "Variante Ascari"));
        // The track map sends them as they are, with no turns left over.
        let out = crate::topics::trackmap(&e);
        assert_eq!(out.corners.len(), 7);
        assert!(out.turns.is_empty());
        // Your own list wins.
        let mut cfg = e.cfg.clone();
        cfg.track_corners
            .insert(e.info.track_id.to_string(), vec![Corner { name: "Mine".into(), number: 1, last: 0, start: 0.1, end: 0.2, ..Default::default() }]);
        e.set_config(cfg);
        assert_eq!((e.corners_source, e.corners[0].name.as_str()), ("custom", "Mine"));
    }

    #[test]
    fn class_short_names_by_the_apps_own_rules() {
        assert_eq!(short_class_name("Touring Car", false).as_deref(), Some("TCR"));
        assert_eq!(short_class_name("GT3 Class", true).as_deref(), Some("GT3"));
        assert_eq!(short_class_name("GT4 Class", true).as_deref(), Some("GT4"));
        assert_eq!(short_class_name("LMP2", true).as_deref(), Some("LMP2"));
        assert_eq!(short_class_name("IMSA LMP2 Class", true).as_deref(), Some("LMP2"));
        assert_eq!(short_class_name("Global Mazda MX-5 Cup", true).as_deref(), Some("MX-5"));
        assert_eq!(short_class_name("GT3 Class", false), None);
        // A one-make cup is not the class its car is built to: its own name stays.
        assert_eq!(short_class_name("Porsche 911 GT3 Cup", true), None);
        assert_eq!(short_class_name("Ferrari 296 Challenge", true), None);
    }

    #[test]
    fn strength_of_field() {
        assert_eq!(sof(&[2000, 2000]), 2000);
        let s = sof(&[1000, 3000]);
        assert!(s > 1000 && s < 3000);
    }
}

#[cfg(test)]
mod perf {
    use super::tests::{engine, place};
    use crate::topics::Topic;

    /// `cargo test --release -p apex-core perf -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn tick_and_topics() {
        let n = 60;
        let mut e = engine(n, true);
        e.info.track_length_km = 5.0;
        let reps = 3000;
        let t0 = std::time::Instant::now();
        for k in 0..reps {
            e.tel.session_time = k as f64 / 60.0;
            for i in 0..n {
                place(&mut e, i, 3 + (k / 600) as i32, ((i as f32 * 0.013 + k as f32 * 0.0004) % 1.0).abs());
            }
            e.tick();
        }
        let tick = t0.elapsed() / reps;
        println!("tick: {tick:?}");
        // A full-size iRacing session string (60 drivers, three sessions of results, the setup):
        // re-sent every few seconds in a race.
        let y = big_session_yaml(n);
        let reps = 50;
        let t0 = std::time::Instant::now();
        for _ in 0..reps {
            e.set_session(crate::model::SessionInfo::parse(&y));
        }
        println!("session info {} KB: {:?}", y.len() / 1024, t0.elapsed() / reps);
        for t in Topic::ALL {
            let t0 = std::time::Instant::now();
            let mut len = 0;
            for _ in 0..300 {
                len = t.build(&e).len();
            }
            println!("{:10} {:?}  {} bytes", t.name(), t0.elapsed() / 300, len);
        }
    }

    fn big_session_yaml(n: usize) -> String {
        let mut s = String::from("---\nWeekendInfo:\n TrackName: spa 2024 up\n TrackID: 525\n TrackLength: 6.93 km\n TrackDisplayName: Circuit de Spa-Francorchamps\n TrackConfigName: Grand Prix\n SeriesID: 228\n SubSessionID: 71234567\n LeagueID: 0\n Official: 1\n EventType: Race\n WeekendOptions:\n  StandingStart: 1\n  IncidentLimit: 25\n");
        s += "SessionInfo:\n Sessions:\n";
        for (num, kind) in ["Practice", "Qualify", "Race"].iter().enumerate() {
            s += &format!(" - SessionNum: {num}\n   SessionLaps: unlimited\n   SessionTime: 1800.0000 sec\n   SessionType: {kind}\n   SessionName: {}\n   SessionTrackRubberState: moderate usage\n   ResultsPositions:\n", kind.to_uppercase());
            for i in 0..n {
                s += &format!("   - Position: {}\n     ClassPosition: {}\n     CarIdx: {i}\n     Lap: 12\n     Time: 1234.5678\n     FastestLap: 7\n     FastestTime: 138.1234\n     LastTime: 139.4321\n     LapsLed: 0\n     LapsComplete: 12\n     JokerLapsComplete: 0\n     LapsDriven: 12.0000\n     Incidents: 2\n     ReasonOutId: 0\n     ReasonOutStr: Running\n", i + 1, i / 2);
            }
            s += "   ResultsFastestLap:\n   - CarIdx: 3\n     FastestLap: 7\n     FastestTime: 137.9000\n   ResultsAverageLapTime: 140.1234\n   ResultsNumCautionFlags: 0\n   ResultsNumCautionLaps: 0\n   ResultsNumLeadChanges: 0\n   ResultsLapsComplete: 12\n   ResultsOfficial: 0\n";
        }
        s += "DriverInfo:\n DriverCarIdx: 0\n DriverCarEstLapTime: 138.5\n Drivers:\n";
        for i in 0..n {
            s += &format!(" - CarIdx: {i}\n   UserName: Firstname Lastname{i}\n   AbbrevName: Lastname{i}, F\n   Initials: FL\n   UserID: {}\n   TeamID: 0\n   TeamName: Firstname Lastname{i}\n   CarNumber: \"{i}\"\n   CarNumberRaw: {i}\n   CarPath: bmwm4gt3\n   CarClassID: 4083\n   CarID: 132\n   CarIsPaceCar: 0\n   CarIsAI: 0\n   CarIsElectric: 0\n   CarScreenName: BMW M4 GT3\n   CarScreenNameShort: BMW M4 GT3\n   CarClassShortName: GT3 Class\n   CarClassRelSpeed: 0\n   CarClassLicenseLevel: 0\n   CarClassMaxFuelPct: 1.000 %\n   CarClassWeightPenalty: 0.000 kg\n   CarClassPowerAdjust: 0.000 %\n   CarClassDryTireSetLimit: 0 %\n   CarClassColor: 0xffda59\n   CarClassEstLapTime: 138.5000\n   IRating: {}\n   LicLevel: 18\n   LicSubLevel: 349\n   LicString: A 3.49\n   LicColor: 0x0153db\n   IsSpectator: 0\n   CarDesignStr: 1,ffffff,000000,ff0000\n   HelmetDesignStr: 1,ffffff,000000,ff0000\n   SuitDesignStr: 1,ffffff,000000,ff0000\n   BodyType: 0\n   FaceType: 0\n   HelmetType: 0\n   CarNumberDesignStr: 0,0,ffffff,777777,000000\n   CarSponsor_1: 0\n   CarSponsor_2: 0\n   ClubName: Benelux\n   ClubID: 7\n   DivisionName: Division 3\n   DivisionID: 2\n   FlairName: Belgium\n   FlairID: 22\n   CurDriverIncidentCount: 2\n   TeamIncidentCount: 2\n", 100000 + i, 1500 + i * 30);
        }
        s += "CarSetup:\n UpdateCount: 3\n";
        for k in 0..120 {
            s += &format!(" Setting{k}: {k}.00 mm\n");
        }
        s
    }
}
