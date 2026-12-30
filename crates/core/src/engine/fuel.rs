//! Per-lap fuel consumption tracking and race fuel calculator.

use crate::config::FuelConfig;
use crate::model::Telemetry;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default)]
pub struct FuelLap {
    pub used: f32,
    pub time: f32,
    pub valid: bool,
    /// The fuel at the line when the lap began and when it ended.
    pub start: f32,
    pub end: f32,
    /// Why the lap is left out of the average ("" when it counts).
    pub why: &'static str,
    /// Under a caution or safety car, or through the pit lane, at some point of the lap
    /// (whether or not such laps go in the average).
    pub caution: bool,
    pub pit: bool,
    /// The session it was driven in (see `FuelTracker::session`).
    pub session: u32,
}

#[derive(Debug, Default)]
pub struct FuelTracker {
    /// Counts sessions, so a race's average can leave practice and qualifying laps out once
    /// it has laps of its own.
    session: u32,
    lap_start_fuel: Option<f32>,
    lap_start_completed: i32,
    pit: bool,
    caution: bool,
    refuel: bool,
    prev_fuel: f32,
    prev_lap_time: f32,
    pub laps: VecDeque<FuelLap>,
    /// Laps counted so far (also past the 50 kept in `laps`), to notice new ones.
    pub counted: u64,
    /// Average every lap, not only clean ones (FuelConfig::any_laps).
    pub any_laps: bool,
    /// Fuel used so far this lap at each of `SHAPE` steps of lap distance (NaN: not yet).
    cur_shape: Vec<f32>,
    /// Share of a lap's fuel used by each step of the lap, from the last clean lap: fuel goes
    /// on the straights, so the save coach expects more used there than a straight line would.
    shape: Option<Vec<f32>>,
}

/// Steps of lap distance the fuel use is recorded at (the save coach's lap shape).
const SHAPE: usize = 50;

impl FuelTracker {
    pub fn new_session(&mut self) {
        // Keep consumption history across sessions (practice data is useful for the race until
        // it has laps of its own), but start lap tracking afresh.
        self.lap_start_fuel = None;
        self.session += 1;
    }

    pub fn update(&mut self, t: &Telemetry, caution: bool, cfg: &FuelConfig) {
        self.update_level(t.fuel_level, t, caution, cfg);
    }

    /// The same for another level than the fuel's (Le Mans Ultimate's virtual energy, in %).
    pub fn update_level(&mut self, fuel: f32, t: &Telemetry, caution: bool, cfg: &FuelConfig) {
        self.any_laps = cfg.any_laps;
        if fuel > self.prev_fuel + 0.05 {
            self.refuel = true;
        }
        self.pit |= t.on_pit_road;
        self.caution |= caution;
        // Fuel used by this point of the lap, once per step.
        if let Some(start) = self.lap_start_fuel.filter(|_| t.lap_completed == self.lap_start_completed && (0.0..1.0).contains(&t.lap_dist_pct)) {
            if self.cur_shape.len() != SHAPE + 1 {
                self.cur_shape = vec![f32::NAN; SHAPE + 1];
            }
            let k = ((t.lap_dist_pct * SHAPE as f32) as usize).min(SHAPE);
            if self.cur_shape[k].is_nan() {
                self.cur_shape[k] = (start - fuel).max(0.0);
            }
        }
        if t.lap_completed != self.lap_start_completed {
            if let Some(start) = self.lap_start_fuel {
                if t.lap_completed == self.lap_start_completed + 1 {
                    let used = start - fuel;
                    let why = if used <= 0.0 {
                        "no fuel used"
                    } else if self.prev_lap_time <= 1.0 {
                        // No lap time: a lap started off the line (from the grid or the pits).
                        "partial lap"
                    } else if self.refuel {
                        "refuelled"
                    } else if !t.is_on_track {
                        "not on track"
                    } else if !cfg.include_pit_laps && self.pit {
                        "pit lane"
                    } else if !cfg.include_caution_laps && self.caution {
                        "caution"
                    } else {
                        ""
                    };
                    if why.is_empty() {
                        if let Some(shape) = lap_shape(&self.cur_shape, used) {
                            self.shape = Some(shape);
                        }
                    }
                    self.laps.push_back(FuelLap {
                        used,
                        time: self.prev_lap_time,
                        valid: why.is_empty(),
                        start,
                        end: fuel,
                        why,
                        caution: self.caution,
                        pit: self.pit,
                        session: self.session,
                    });
                    self.counted += 1;
                    if self.laps.len() > 50 {
                        self.laps.pop_front();
                    }
                }
            }
            self.lap_start_fuel = t.is_on_track.then_some(fuel);
            self.lap_start_completed = t.lap_completed;
            self.cur_shape = vec![f32::NAN; SHAPE + 1];
            self.pit = t.on_pit_road;
            self.caution = caution;
            self.refuel = false;
        }
        self.prev_fuel = fuel;
        self.prev_lap_time = t.lap_current_time;
    }

    /// Fuel used since the line this lap, while on track.
    pub fn lap_used(&self) -> Option<f32> {
        self.lap_start_fuel.map(|s| (s - self.prev_fuel).max(0.0))
    }

    /// Share of a lap's fuel normally used by this point of the lap (0..1): from the last
    /// clean lap's shape, else in proportion to the distance.
    pub fn share_at(&self, pct: f32) -> f32 {
        let pct = pct.clamp(0.0, 1.0);
        match &self.shape {
            Some(s) => {
                let x = pct * SHAPE as f32;
                let k = (x as usize).min(SHAPE - 1);
                s[k] + (s[k + 1] - s[k]) * (x - k as f32)
            }
            None => pct,
        }
    }

    /// Forget the laps (another car or track: their consumption does not apply).
    pub fn clear(&mut self) {
        self.laps.clear();
        self.lap_start_fuel = None;
    }

    /// Whether a lap goes in the average: a clean one, or with "every lap" on, a pit-lane or
    /// caution lap too (never one you refuelled on, or with no fuel used).
    pub fn counts(&self, l: &FuelLap) -> bool {
        l.valid || (self.any_laps && matches!(l.why, "pit lane" | "caution"))
    }

    pub fn valid(&self, n: usize) -> impl Iterator<Item = &FuelLap> {
        self.laps.iter().rev().filter(|l| self.counts(l)).take(n.max(1))
    }

    /// Fuel per lap from the last `n` laps that count:
    /// - this session's laps only, once it has two (practice and qualifying, often driven
    ///   harder or on another map, stop counting in the race);
    /// - from four laps on, a lap far from the others (a spin, a long tow, a lap stuck in
    ///   traffic) is left out: more than 8% from the middle one;
    /// - the newest laps count most (each lap back counts 0.8 of the one after it), as use
    ///   drifts through a stint (a lighter car, worn tyres, a settled pace).
    pub fn average(&self, n: usize) -> Option<f32> {
        let own = self.laps.iter().filter(|l| l.session == self.session && self.counts(l)).count() >= 2;
        let used: Vec<f32> = self.laps.iter().rev().filter(|l| self.counts(l) && (!own || l.session == self.session)).take(n.max(1)).map(|l| l.used).collect();
        if used.is_empty() {
            return None;
        }
        let mid = {
            let mut sorted = used.clone();
            sorted.sort_by(f32::total_cmp);
            sorted[sorted.len() / 2]
        };
        let (mut sum, mut weight, mut w) = (0.0, 0.0, 1.0);
        for u in &used {
            // With "every lap" on, the pit and caution laps are meant to count: none left out.
            if self.any_laps || used.len() < 4 || (u - mid).abs() <= mid * 0.08 {
                sum += u * w;
                weight += w;
            }
            w *= 0.8;
        }
        (weight > 0.0).then(|| sum / weight)
    }

    pub fn max(&self, n: usize) -> Option<f32> {
        self.valid(n).map(|l| l.used).reduce(f32::max)
    }

    /// Your lap time at racing speed: clean laps only, never one behind the safety car or
    /// through the pits, even where those count for the fuel average.
    pub fn lap_time(&self, n: usize) -> Option<f32> {
        let v: Vec<f32> = self.laps.iter().rev().filter(|l| l.valid && !l.caution && !l.pit && l.time > 0.0).take(n.max(1)).map(|l| l.time).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
    }
}

/// A lap's fuel use as shares of the whole at each step (0 at the line, 1 at the end), from
/// what was used by each step; steps not seen are filled in between. None for a lap with too
/// few steps seen (a tow, a reset).
fn lap_shape(used_at: &[f32], total: f32) -> Option<Vec<f32>> {
    if total <= 0.0 || used_at.len() != SHAPE + 1 || used_at.iter().filter(|v| !v.is_nan()).count() < SHAPE * 8 / 10 {
        return None;
    }
    let mut s: Vec<f32> = used_at.iter().map(|v| v / total).collect();
    s[0] = 0.0;
    s[SHAPE] = 1.0;
    // Fill the gaps between known steps, and keep it rising from 0 to 1.
    let mut last = 0;
    for k in 1..=SHAPE {
        if s[k].is_nan() {
            continue;
        }
        for j in last + 1..k {
            s[j] = s[last] + (s[k] - s[last]) * (j - last) as f32 / (k - last) as f32;
        }
        last = k;
    }
    for k in 1..=SHAPE {
        s[k] = s[k].clamp(s[k - 1], 1.0);
    }
    Some(s)
}

/// What a car used per lap at a track in earlier sessions. Small on purpose: a running
/// average rather than every lap.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComboRecord {
    pub car: String,
    pub track: String,
    /// Running average over (about) the last 20 valid laps.
    pub per_lap: f32,
    pub max: f32,
    pub lap_time: f32,
    pub laps: u32,
    /// Unix time of the last lap counted.
    pub updated: i64,
}

/// Fuel use per car and track combination, kept on disk between sessions (a few KB).
#[derive(Debug, Default)]
pub struct History {
    path: Option<PathBuf>,
    pub combos: BTreeMap<String, ComboRecord>,
}

/// Combinations kept; the least recently driven are dropped beyond this.
const MAX_COMBOS: usize = 300;
/// Laps the running average remembers.
const WINDOW: f32 = 20.0;

impl History {
    pub fn load(path: Option<PathBuf>) -> Self {
        let combos = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self { path, combos }
    }

    pub fn key(car_id: i64, track_id: i64) -> String {
        format!("{car_id}:{track_id}")
    }

    pub fn get(&self, key: &str) -> Option<&ComboRecord> {
        self.combos.get(key).filter(|c| c.laps > 0 && c.per_lap > 0.0)
    }

    /// Count one valid lap and save.
    pub fn add(&mut self, key: &str, car: &str, track: &str, lap: &FuelLap, now: i64) {
        let c = self.combos.entry(key.to_string()).or_default();
        c.car = car.to_string();
        c.track = track.to_string();
        let n = (c.laps as f32).min(WINDOW - 1.0);
        c.per_lap = (c.per_lap * n + lap.used) / (n + 1.0);
        // Highest recent lap, slowly forgetting old peaks.
        c.max = if c.laps == 0 { lap.used } else { (c.max * 0.99).max(lap.used) };
        if lap.time > 0.0 {
            c.lap_time = if c.lap_time > 0.0 { (c.lap_time * n + lap.time) / (n + 1.0) } else { lap.time };
        }
        c.laps += 1;
        c.updated = now;
        if self.combos.len() > MAX_COMBOS {
            if let Some(oldest) = self.combos.iter().min_by_key(|(_, c)| c.updated).map(|(k, _)| k.clone()) {
                self.combos.remove(&oldest);
            }
        }
        self.save();
    }

    fn save(&self) {
        let Some(p) = &self.path else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, serde_json::to_string(&self.combos).unwrap_or_default());
    }
}

/// Inputs for the race-length estimate.
pub struct RaceClock {
    /// Total race laps (laps-limited race).
    pub laps_total: Option<i32>,
    /// Seconds left in a timed session.
    pub time_remaining: Option<f64>,
    /// Laps done (completed laps and the share of the one under way), the leader's and yours.
    pub leader_progress: f64,
    pub leader_lap: f32,
    pub player_progress: f64,
    pub player_lap: f32,
    /// How a timed race ends once the clock runs out (the app's chequered flag works the same
    /// way): the leader's next crossing brings the white flag and the race runs one more lap
    /// (iRacing), else that crossing ends it (Le Mans Ultimate).
    pub lap_after_time: bool,
    /// The white flag is out: the leader is on its last lap.
    pub white_flag: bool,
    /// The leader has taken the chequered flag.
    pub leader_finished: bool,
}

/// The leader's lap the clock runs out on is finished at the line; in iRacing a timed race
/// then runs one more lap (the white flag lap). Laps done when the race ends, from the laps
/// done when the clock runs out.
pub fn finish_lap(at_zero: f64, lap_after_time: bool) -> f64 {
    (at_zero - 1e-3).ceil().max(0.0) + if lap_after_time { 1.0 } else { 0.0 }
}

/// Fractional laps the player still has to drive, including the current one: to the first
/// crossing after the leader takes the chequered flag.
pub fn laps_remaining(c: &RaceClock) -> Option<f64> {
    if c.leader_lap <= 0.0 || c.player_lap <= 0.0 {
        return None;
    }
    let ll = c.leader_lap as f64;
    let mut t_end: Option<f64> = None;
    if let Some(total) = c.laps_total {
        t_end = Some(((total as f64) - c.leader_progress).max(0.0) * ll);
    }
    if let Some(rem) = c.time_remaining.filter(|r| *r >= 0.0 && *r < 1e6) {
        let at_zero = c.leader_progress + rem / ll;
        let finish = (finish_lap(at_zero, c.lap_after_time) - c.leader_progress).max(0.0) * ll;
        t_end = Some(t_end.map_or(finish, |t| t.min(finish)));
    }
    if c.leader_finished {
        // The flag is out: everyone finishes at their next crossing.
        t_end = Some(0.0);
    } else if c.white_flag {
        // The leader is on its last lap: the race ends when it next crosses the line.
        t_end = Some(((c.leader_progress + 1e-6).floor() + 1.0 - c.leader_progress).max(0.0) * ll);
    }
    let t_end = t_end?;
    let p_end = c.player_progress + t_end / c.player_lap as f64;
    Some(((p_end - 1e-3).ceil() - c.player_progress).max(0.0))
}

/// Laps a race will be, before it starts: its lap count, or for a timed race the laps that
/// fit in its time at `lap_time` (the leader finishes the lap they are on when the clock hits
/// zero, and in iRacing one more: see `finish_lap`), whichever ends it first. `exact`: set by
/// laps rather than estimated from the time.
pub fn race_laps(laps: Option<i32>, secs: Option<f64>, lap_time: f32, lap_after_time: bool) -> Option<(f32, bool)> {
    let by_laps = laps.filter(|&l| l > 0).map(|l| l as f32);
    let by_time = secs.filter(|&t| t > 0.0 && t < 1e6 && lap_time > 0.0).map(|t| finish_lap(t / lap_time as f64, lap_after_time).max(1.0) as f32);
    match (by_laps, by_time) {
        (Some(l), Some(t)) if t < l => Some((t, false)),
        (Some(l), _) => Some((l, true)),
        (None, Some(t)) => Some((t, false)),
        (None, None) => None,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    pub fuel_to_finish: f32,
    pub fuel_to_add: f32,
    pub stops: i32,
    pub laps_per_tank: f32,
    /// Consumption per lap that would make the current fuel last to the flag.
    pub target_per_lap: f32,
    /// Laps from now until a single stop can fill to the end (pit window opens).
    pub window_opens_in: f32,
    /// Laps from now until the tank runs dry (pit window closes).
    pub window_closes_in: f32,
}

pub fn plan(level: f32, capacity: f32, per_lap: f32, laps_left: f32, margin_laps: f32) -> Plan {
    if per_lap <= 0.0 {
        return Plan::default();
    }
    let need = (laps_left + margin_laps) * per_lap;
    let short = (need - level).max(0.0);
    let stops = if short <= 0.0 {
        0
    } else if capacity > 0.0 {
        (short / capacity).ceil() as i32
    } else {
        1
    };
    let laps_per_tank = if capacity > 0.0 { capacity / per_lap } else { 0.0 };
    Plan {
        fuel_to_finish: need,
        fuel_to_add: if capacity > 0.0 { short.min(capacity - level.min(capacity)) } else { short },
        stops,
        laps_per_tank,
        target_per_lap: if laps_left > 0.0 { level / (laps_left + margin_laps) } else { 0.0 },
        // The next stop can come once the stops left after it, each a full tank, reach the end.
        window_opens_in: (laps_left + margin_laps - laps_per_tank * stops.max(1) as f32).max(0.0),
        window_closes_in: level / per_lap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lap_shape_for_the_save_coach() {
        // Half the fuel goes in the first fifth of the lap (a long straight); some steps missed.
        let used: Vec<f32> = (0..=SHAPE)
            .map(|k| {
                if k % 7 == 3 {
                    f32::NAN
                } else {
                    let x = k as f32 / SHAPE as f32;
                    if x < 0.2 {
                        x / 0.2 * 1.5
                    } else {
                        1.5 + (x - 0.2) / 0.8 * 1.5
                    }
                }
            })
            .collect();
        let s = lap_shape(&used, 3.0).unwrap();
        let mut f = FuelTracker::default();
        assert!((f.share_at(0.2) - 0.2).abs() < 1e-6, "no shape yet: by distance");
        f.shape = Some(s);
        assert!((f.share_at(0.2) - 0.5).abs() < 0.02 && (f.share_at(1.0) - 1.0).abs() < 1e-6 && f.share_at(0.0) == 0.0);
        // Too few steps seen: no shape.
        assert!(lap_shape(&vec![f32::NAN; SHAPE + 1], 3.0).is_none());
    }

    #[test]
    fn history_keeps_a_running_average() {
        let dir = std::env::temp_dir().join(format!("apex-fuel-{}", std::process::id()));
        let path = dir.join("fuel-history.json");
        let mut h = History::load(Some(path.clone()));
        let key = History::key(132, 18);
        for (i, used) in [3.0, 3.2, 2.8, 3.0].iter().enumerate() {
            h.add(
                &key,
                "BMW M4 GT3",
                "Road America",
                &FuelLap { used: *used, time: 140.0, valid: true, start: 0.0, end: 0.0, why: "", caution: false, pit: false, session: 0 },
                i as i64,
            );
        }
        let c = h.get(&key).unwrap();
        assert!((c.per_lap - 3.0).abs() < 1e-4 && c.laps == 4 && c.max > 3.1 && c.max < 3.2);
        // Saved and loaded again.
        let again = History::load(Some(path));
        assert_eq!(again.get(&key), Some(c));
        // Older laps fade out of the running average.
        let mut h = again;
        for i in 0..60 {
            h.add(
                &key,
                "BMW M4 GT3",
                "Road America",
                &FuelLap { used: 2.5, time: 140.0, valid: true, start: 0.0, end: 0.0, why: "", caution: false, pit: false, session: 0 },
                10 + i,
            );
        }
        assert!((h.get(&key).unwrap().per_lap - 2.5).abs() < 0.05);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn plan_numbers() {
        // 30 laps to go + 1 margin at 3 L a lap: 93 L needed, 20 L in a 60 L tank.
        let p = plan(20.0, 60.0, 3.0, 30.0, 1.0);
        assert_eq!(p.stops, 2);
        assert!((p.fuel_to_finish - 93.0).abs() < 1e-4);
        // The next stop fills the tank (73 L short, only 40 L fit).
        assert!((p.fuel_to_add - 40.0).abs() < 1e-4);
        assert!((p.laps_per_tank - 20.0).abs() < 1e-4);
        // Dry in 6.67 laps; two full tanks after the next stop reach the end from any lap.
        assert!((p.window_closes_in - 20.0 / 3.0).abs() < 1e-4);
        assert_eq!(p.window_opens_in, 0.0);
        // One stop: from when one full tank reaches the end.
        let p = plan(20.0, 60.0, 3.0, 25.0, 1.0);
        assert_eq!(p.stops, 1);
        assert!((p.window_opens_in - 6.0).abs() < 1e-4);
        assert!((p.fuel_to_add - 40.0).abs() < 1e-4);
        // Enough: no stop.
        let p = plan(60.0, 60.0, 3.0, 15.0, 1.0);
        assert_eq!((p.stops, p.fuel_to_add), (0, 0.0));
    }

    #[test]
    fn lap_race_remaining() {
        let c = RaceClock { laps_total: Some(20), time_remaining: None, leader_progress: 10.25, leader_lap: 100.0, player_progress: 10.25, player_lap: 100.0, lap_after_time: true, white_flag: false, leader_finished: false };
        assert!((laps_remaining(&c).unwrap() - 9.75).abs() < 1e-6);
        // Lapped player finishes when crossing the line after the leader.
        let c = RaceClock { player_progress: 9.5, player_lap: 105.0, ..c };
        assert!((laps_remaining(&c).unwrap() - 9.5).abs() < 1e-6);
    }

    #[test]
    fn timed_race_remaining() {
        // Le Mans Ultimate: 2.5 laps at zero → the leader finishes lap 8, i.e. 3 more laps.
        let c = RaceClock { laps_total: None, time_remaining: Some(250.0), leader_progress: 5.0, leader_lap: 100.0, player_progress: 5.0, player_lap: 100.0, lap_after_time: false, white_flag: false, leader_finished: false };
        assert!((laps_remaining(&c).unwrap() - 3.0).abs() < 1e-6);
        // iRacing: crossing the line at lap 8 brings the white flag, one more lap: 4.
        let c = RaceClock { lap_after_time: true, ..c };
        assert!((laps_remaining(&c).unwrap() - 4.0).abs() < 1e-6);
        // The clock ran out (iRacing) with the leader half way round lap 9: it finishes that
        // lap (the white flag) and one more.
        let c = RaceClock { time_remaining: Some(0.0), leader_progress: 8.5, player_progress: 8.5, ..c };
        assert!((laps_remaining(&c).unwrap() - 1.5).abs() < 1e-6);
        // The white flag is out (leader a quarter round its last lap): to its next crossing.
        let c = RaceClock { white_flag: true, leader_progress: 9.25, player_progress: 9.0, ..c };
        assert!((laps_remaining(&c).unwrap() - 1.0).abs() < 1e-6, "{:?}", laps_remaining(&c));
        // The leader has the flag: you finish at your next crossing.
        let c = RaceClock { leader_finished: true, white_flag: false, leader_progress: 10.0, player_progress: 9.6, ..c };
        assert!((laps_remaining(&c).unwrap() - 0.4).abs() < 1e-6);
    }

    #[test]
    fn race_length_before_the_start() {
        // 40 minutes at 1:42: 23.5 laps fit, so the leader finishes the 24th (Le Mans Ultimate),
        // and in iRacing that crossing is the white flag: 25.
        assert_eq!(race_laps(None, Some(2400.0), 102.0, false), Some((24.0, false)));
        assert_eq!(race_laps(None, Some(2400.0), 102.0, true), Some((25.0, false)));
        // Exactly 20 laps' time: the leader crosses the line as the clock reaches zero.
        assert_eq!(race_laps(None, Some(2000.0), 100.0, false), Some((20.0, false)));
        assert_eq!(race_laps(None, Some(2000.0), 100.0, true), Some((21.0, false)));
        assert_eq!(race_laps(Some(30), None, 100.0, true), Some((30.0, true)));
        // Laps and time: whichever comes first.
        assert_eq!(race_laps(Some(30), Some(1500.0), 100.0, true), Some((16.0, false)));
        assert_eq!(race_laps(Some(10), Some(3600.0), 100.0, true), Some((10.0, true)));
        assert_eq!(race_laps(None, Some(2400.0), 0.0, true), None);
        assert_eq!(race_laps(None, None, 100.0, true), None);
    }

    #[test]
    fn a_lap_with_no_time_is_not_counted() {
        let cfg = FuelConfig::default();
        let mut f = FuelTracker::default();
        let mut t = Telemetry { is_on_track: true, ..Default::default() };
        let mut step = |f: &mut FuelTracker, done: i32, fuel: f32, time: f32| {
            t.lap_completed = done;
            t.lap_current_time = time;
            t.fuel_level = fuel;
            f.update(&t, false, &cfg);
        };
        // From the grid: no lap time until the line.
        step(&mut f, -1, 52.0, 0.0);
        step(&mut f, 0, 52.0, 0.0);
        step(&mut f, 0, 51.0, 0.0);
        step(&mut f, 1, 50.8, 0.0);
        assert_eq!(f.laps.back().unwrap().why, "partial lap");
        step(&mut f, 1, 48.0, 100.0);
        step(&mut f, 2, 47.2, 0.1);
        assert!(f.laps.back().unwrap().valid);
    }

    #[test]
    fn fuel_plan() {
        let p = plan(30.0, 100.0, 2.0, 40.0, 1.0);
        assert_eq!(p.fuel_to_finish, 82.0);
        assert_eq!(p.fuel_to_add, 52.0);
        assert_eq!(p.stops, 1);
        assert_eq!(p.window_closes_in, 15.0);
        let p = plan(90.0, 100.0, 2.0, 100.0, 0.0);
        assert_eq!(p.stops, 2);
        assert_eq!(p.fuel_to_add, 10.0);
    }

    #[test]
    fn the_race_average_leaves_practice_out_and_odd_laps() {
        let lap = |used: f32, session: u32| FuelLap { used, time: 90.0, valid: true, session, ..Default::default() };
        let mut f = FuelTracker::default();
        // Qualifying laps at 2.6, then the race.
        f.laps.extend([lap(2.6, 0), lap(2.6, 0), lap(2.6, 0)]);
        f.new_session();
        f.laps.push_back(lap(2.4, 1));
        // One race lap: practice still counts.
        assert!(f.average(5).unwrap() > 2.45);
        f.laps.push_back(lap(2.4, 1));
        // Two: the race's own.
        assert!((f.average(5).unwrap() - 2.4).abs() < 1e-5);
        // A lap stuck behind a slow car (much less fuel) is left out; the newest count most.
        f.laps.extend([lap(1.9, 1), lap(2.36, 1), lap(2.32, 1)]);
        let a = f.average(5).unwrap();
        assert!(a > 2.33 && a < 2.37, "{a}");
    }

    #[test]
    fn every_lap_or_clean_laps_only() {
        let lap = |used: f32, why: &'static str| FuelLap {
            used,
            time: 90.0,
            valid: why.is_empty(),
            start: 0.0,
            end: 0.0,
            why,
            caution: why == "caution",
            pit: why == "pit lane",
            session: 0,
        };
        let mut f = FuelTracker::default();
        f.laps.extend([lap(3.0, ""), lap(2.0, "pit lane"), lap(2.4, "caution"), lap(0.0, "refuelled"), lap(3.2, "")]);
        // Clean laps only: 3.0 and 3.2.
        // The newer lap counts more: (3.2 + 3.0 × 0.8) / 1.8.
        assert!((f.average(5).unwrap() - (3.2 + 3.0 * 0.8) / 1.8).abs() < 1e-5);
        // Every lap: the pit and caution laps too, never the refuelled one.
        f.any_laps = true;
        assert!((f.average(5).unwrap() - (3.2 + 2.4 * 0.8 + 2.0 * 0.64 + 3.0 * 0.512) / (1.0 + 0.8 + 0.64 + 0.512)).abs() < 1e-5);
    }

    #[test]
    fn tracks_consumption() {
        let mut f = FuelTracker::default();
        let cfg = FuelConfig::default();
        let mut t = Telemetry { is_on_track: true, fuel_level: 50.0, ..Default::default() };
        f.update(&t, false, &cfg);
        for lap in 1..=3 {
            t.fuel_level -= 2.5;
            t.lap_current_time = 90.0;
            f.update(&t, false, &cfg);
            t.lap_completed = lap;
            t.lap_current_time = 0.0;
            f.update(&t, false, &cfg);
        }
        // First lap starts mid-way (no lap start reference) so only 2 full laps count.
        assert_eq!(f.laps.len(), 2);
        assert!((f.average(5).unwrap() - 2.5).abs() < 1e-4);
        assert_eq!(f.lap_time(5), Some(90.0));
    }
}
