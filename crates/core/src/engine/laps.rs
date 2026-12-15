//! Reference laps recorded from your own driving, for the delta bar: your best lap this
//! session and your all-time best for the car and track (saved to disk, so it carries over
//! between sessions). A lap counts when it was driven from line to line without going off
//! track or onto pit road.

use crate::garage61::{Reference, REF_STEPS};
use crate::model::{surface, SessionInfo, Telemetry};
use std::path::PathBuf;

/// How long after the line to wait for iRacing's official lap time.
const SETTLE: f64 = 1.0;

/// A finished lap's samples, when it finished, whether it was clean, and its time from line to
/// line by the sim clock (when both crossings were seen).
type Pending = (Vec<(f32, f32)>, f64, bool, Option<f32>);

#[derive(Default)]
pub struct LapRecorder {
    dir: Option<PathBuf>,
    /// Car and track ("<car id>-<track id>") the references belong to.
    combo: String,
    session_key: (i64, i32),
    lap: i32,
    /// Session time the lap in progress began: when the car crossed the line, worked out
    /// between the ticks either side of it. The live delta and the recorded laps both count
    /// from it, so the delta at the line is the gap between the lap times.
    lap_start: f64,
    /// `lap_start` was seen (the line crossed while driving), so the lap clock runs.
    clock_ok: bool,
    /// The last tick: session time, lap distance and lap, to place the line between ticks.
    prev: Option<(f64, f32, i32)>,
    /// Sector starts (lap fractions, beginning with 0) for the optimal lap.
    starts: Vec<f32>,
    /// Your best time in each sector from clean laps: this session and ever (this car and
    /// track, kept on disk). The optimal lap is their sum.
    pub best_sectors: Vec<Option<f64>>,
    pub best_sectors_ever: Vec<Option<f64>>,
    /// A lap that beat a best you already had: how many so far, which best ("session" or
    /// "allTime") and the lap time. Only bests that replaced an earlier one count.
    pub improved: Option<(u64, &'static str, f64)>,
    improved_n: u64,
    /// (lap distance, seconds into the lap) of the lap in progress.
    samples: Vec<(f32, f32)>,
    valid: bool,
    /// A finished lap waiting for its official time, when it finished, and whether it was clean.
    pending: Option<Pending>,
    pub session: Option<Reference>,
    pub all_time: Option<Reference>,
    /// Bumped whenever a reference changes, so the topic is only re-sent then.
    pub revision: u64,
    /// Your last full lap (clean or not) with the bests as they stood before it, for the
    /// corner times; `last_rev` is bumped with each.
    pub last: Option<LastLap>,
    pub last_rev: u64,
    /// Your recent clean laps this session (time at each step), for the consistency map.
    recent: std::collections::VecDeque<Vec<f32>>,
    /// How much each stretch of the lap varies from lap to lap on those laps (standard
    /// deviation, seconds), `CONSISTENCY_SEGMENTS` of them; empty under 3 laps.
    pub consistency: Vec<f32>,
    pub consistency_laps: usize,
}

/// The lap is split into this many stretches for the consistency map.
pub const CONSISTENCY_SEGMENTS: usize = 60;
/// Clean laps the consistency map is worked out from.
const CONSISTENCY_LAPS: usize = 8;

/// How much each stretch of the lap varies between laps: the standard deviation of its time
/// over the laps (each the time at every step of the lap, as `resample` makes them).
pub fn consistency(laps: &[Vec<f32>], segments: usize) -> Vec<f32> {
    if laps.len() < 3 || segments == 0 {
        return vec![];
    }
    let n = laps[0].len();
    if n < segments + 1 || laps.iter().any(|l| l.len() != n) {
        return vec![];
    }
    (0..segments)
        .map(|k| {
            let (a, b) = (k * (n - 1) / segments, (k + 1) * (n - 1) / segments);
            let v: Vec<f32> = laps.iter().map(|l| l[b] - l[a]).collect();
            let mean = v.iter().sum::<f32>() / v.len() as f32;
            let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (v.len() - 1) as f32;
            (var.sqrt() * 1000.0).round() / 1000.0
        })
        .collect()
}

/// A lap just driven, and the best laps it is measured against (before it could beat them).
#[derive(Debug, Clone)]
pub struct LastLap {
    pub lap_time: f32,
    pub valid: bool,
    /// Seconds into the lap at each step of lap distance (as `Reference::times`).
    pub times: Vec<f32>,
    pub session: Option<Reference>,
    pub all_time: Option<Reference>,
}

/// Time at each step of lap distance from a lap's samples, ending at the official lap time.
pub fn resample(samples: &[(f32, f32)], lap_time: f32) -> Option<Vec<f32>> {
    let first = samples.first()?;
    let last = samples.last()?;
    if first.0 > 0.03 || last.0 < 0.97 || lap_time <= 0.0 {
        return None;
    }
    let mut pts: Vec<(f32, f32)> = vec![(0.0, 0.0)];
    pts.extend(samples.iter().copied().filter(|p| p.0 > 0.0 && p.0 < 1.0));
    pts.push((1.0, lap_time));
    let mut out = Vec::with_capacity(REF_STEPS + 1);
    let mut j = 0;
    for k in 0..=REF_STEPS {
        let x = k as f32 / REF_STEPS as f32;
        while j + 1 < pts.len() - 1 && pts[j + 1].0 < x {
            j += 1;
        }
        let (a, b) = (pts[j], pts[(j + 1).min(pts.len() - 1)]);
        let t = if b.0 > a.0 { a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0) } else { a.1 };
        out.push(t.clamp(0.0, lap_time));
    }
    // Keep it rising: a jitter in the samples must not make time run backwards.
    for k in 1..out.len() {
        out[k] = out[k].max(out[k - 1]);
    }
    Some(out)
}

/// Seconds spent in each sector of a lap (`times` as `Reference::times`, `starts` the sector
/// starts beginning with 0).
pub fn sector_times(times: &[f32], starts: &[f32]) -> Vec<f64> {
    let n = times.len().saturating_sub(1).max(1);
    let at = |x: f32| -> f64 {
        let x = x.clamp(0.0, 1.0) * n as f32;
        let i = (x as usize).min(n - 1);
        (times[i] + (times[(i + 1).min(n)] - times[i]) * (x - i as f32)) as f64
    };
    (0..starts.len()).map(|k| at(starts.get(k + 1).copied().unwrap_or(1.0)) - at(starts[k])).collect()
}

/// A reference lap that makes sense: starts at 0, keeps rising, and reaches each part of the
/// lap in a believable share of the lap time. Laps recorded before 0.9.6 could take the
/// previous lap's time for their first moments (iRacing's lap timer resets a little after the
/// line), which made the whole lap read as that time and the delta count down to the line.
pub fn plausible(times: &[f32], lap_time: f32) -> bool {
    let n = times.len();
    if n < 11 || lap_time <= 0.0 {
        return false;
    }
    let at = |x: f32| times[((n - 1) as f32 * x).round() as usize] / lap_time;
    times.windows(2).all(|w| w[1] >= w[0])
        && at(0.0) < 0.01
        && at(0.1) < 0.4
        && (0.15..0.85).contains(&at(0.5))
        && at(0.9) > 0.6
        && (at(1.0) - 1.0).abs() < 0.01
}

impl LapRecorder {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self { dir, ..Default::default() }
    }

    fn file(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(format!("{}.json", self.combo)))
    }

    pub fn update(&mut self, t: &Telemetry, info: &SessionInfo, driver: &str) {
        let me = usize::try_from(info.player_car_idx).ok();
        let car_id = me.and_then(|i| info.driver(i)).map(|d| d.car_id).unwrap_or(0);
        if car_id == 0 || info.track_id == 0 {
            return;
        }
        let combo = format!("{car_id}-{}", info.track_id);
        if combo != self.combo {
            self.combo = combo;
            self.all_time = self.file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str::<Reference>(&s).ok());
            // A broken reference (see `plausible`) is forgotten, so a good lap can replace it.
            if self.all_time.as_ref().is_some_and(|r| !plausible(&r.times, r.lap_time as f32)) {
                log::info!("lap reference for {} was not a usable lap; removed", self.combo);
                self.all_time = None;
                if let Some(f) = self.file() {
                    let _ = std::fs::remove_file(f);
                }
            }
            self.session = None;
            self.recent.clear();
            self.consistency.clear();
            self.consistency_laps = 0;
            self.best_sectors = vec![None; self.starts.len()];
            self.best_sectors_ever = self.load_sectors();
            self.restart(t.lap);
            self.revision += 1;
        }
        let starts = crate::engine::sectors::SectorTracker::starts_from(&info.sectors);
        if starts != self.starts {
            self.starts = starts;
            self.best_sectors = vec![None; self.starts.len()];
            self.best_sectors_ever = self.load_sectors();
            self.revision += 1;
        }
        let key = (info.subsession_id, t.session_num);
        if key != self.session_key {
            self.session_key = key;
            if self.session.take().is_some() {
                self.revision += 1;
            }
            self.recent.clear();
            self.consistency.clear();
            self.consistency_laps = 0;
            self.best_sectors = vec![None; self.starts.len()];
            self.restart(t.lap);
        }
        if self.pending.as_ref().is_some_and(|(_, at, _, _)| t.session_time - at >= SETTLE) {
            if let Some((samples, _, valid, timed)) = self.pending.take() {
                self.finish(&samples, t.lap_last_time, timed, driver, valid);
            }
        }
        if !t.driving() {
            self.restart(t.lap);
            self.prev = None;
            return;
        }
        if t.lap != self.lap {
            // The line lies between the last tick of the old lap and this one: at the share
            // of that distance before it (a tick is 1/60 s, a few metres at speed).
            let crossed = match self.prev {
                Some((pt, pp, pl)) if pl == t.lap - 1 && pp > 0.9 && t.lap_dist_pct < 0.1 && t.session_time > pt => {
                    let before = 1.0 - pp;
                    let share = before / (before + t.lap_dist_pct).max(1e-6);
                    Some(pt + (t.session_time - pt) * share as f64)
                }
                _ => None,
            };
            if self.samples.len() > 20 {
                // Line to line, when the lap began at a crossing too.
                let timed = crossed.filter(|_| self.clock_ok).map(|c| (c - self.lap_start) as f32);
                self.pending = Some((std::mem::take(&mut self.samples), t.session_time, self.valid, timed));
            }
            self.restart(t.lap);
            self.lap_start = crossed.unwrap_or(t.session_time);
            self.clock_ok = true;
        }
        self.prev = Some((t.session_time, t.lap_dist_pct, t.lap));
        let surf = me.map(|i| t.cars[i].surface).unwrap_or(surface::ON_TRACK);
        // A lap counts only from a line crossing seen while driving: its clock starts there.
        if t.on_pit_road || surf == surface::OFF_TRACK || surf == surface::NOT_IN_WORLD || !self.clock_ok {
            self.valid = false;
        }
        // Time into the lap by the sim clock from the moment the lap began: iRacing's own lap
        // timer still shows the previous lap's time for a moment after the line.
        let p = (t.lap_dist_pct, (t.session_time - self.lap_start).max(0.0) as f32);
        match self.samples.last() {
            // A reset or tow moves the car backwards: the lap no longer counts.
            Some(l) if p.0 < l.0 - 0.01 => self.valid = false,
            Some(l) if p.0 <= l.0 => {}
            None if p.0 > 0.03 => self.valid = false,
            _ => self.samples.push(p),
        }
    }

    fn restart(&mut self, lap: i32) {
        self.lap = lap;
        self.samples.clear();
        self.valid = true;
        self.clock_ok = false;
    }

    /// Seconds into the lap in progress, from the moment the line was crossed (None until
    /// the line has been crossed while driving: an out lap, or just after a reset).
    pub fn lap_clock(&self, t: &Telemetry) -> Option<f32> {
        (self.clock_ok && t.lap == self.lap && t.driving()).then(|| (t.session_time - self.lap_start).max(0.0) as f32)
    }

    /// The best sectors summed: your optimal lap from clean laps (this session, or ever).
    pub fn optimal(&self, ever: bool) -> Option<f64> {
        let b = if ever { &self.best_sectors_ever } else { &self.best_sectors };
        (!b.is_empty() && b.iter().all(Option::is_some)).then(|| b.iter().flatten().sum())
    }

    fn sectors_file(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(format!("{}-sectors.json", self.combo)))
    }

    /// Best sectors ever for this car and track, if saved with the same sector starts; else
    /// those of the all-time best lap.
    fn load_sectors(&self) -> Vec<Option<f64>> {
        let saved =
            self.sectors_file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str::<(Vec<f32>, Vec<Option<f64>>)>(&s).ok());
        match saved {
            Some((starts, best)) if starts == self.starts && best.len() == starts.len() => best,
            _ => self
                .all_time
                .as_ref()
                .map(|r| sector_times(&r.times, &self.starts).into_iter().map(Some).collect())
                .unwrap_or_else(|| vec![None; self.starts.len()]),
        }
    }

    /// A full lap: kept as the last lap (for the corner times), and if clean, as the session
    /// or all-time best when it beats them.
    fn finish(&mut self, samples: &[(f32, f32)], official: f32, timed: Option<f32>, driver: &str, valid: bool) {
        let Some(&(pct, time)) = samples.last() else { return };
        // The lap's own time, line to line; else from its last moment.
        let estimate = timed.unwrap_or(time / pct.max(0.5));
        // iRacing's time for the lap, when it is this lap's: it shows the previous lap's for a
        // while after the line, often within a few tenths of this one's.
        let tolerance = if timed.is_some() { 0.05 } else { estimate * 0.02 };
        let lap_time = if official > 0.0 && (official - estimate).abs() < tolerance { official } else { estimate };
        let Some(times) = resample(samples, lap_time) else { return };
        if !plausible(&times, lap_time) {
            return;
        }
        self.last = Some(LastLap { lap_time, valid, times: times.clone(), session: self.session.clone(), all_time: self.all_time.clone() });
        self.last_rev += 1;
        if !valid {
            return;
        }
        // The consistency map, from this lap and the last few clean ones.
        self.recent.push_back(times.clone());
        while self.recent.len() > CONSISTENCY_LAPS {
            self.recent.pop_front();
        }
        let laps: Vec<Vec<f32>> = self.recent.iter().cloned().collect();
        self.consistency = consistency(&laps, CONSISTENCY_SEGMENTS);
        self.consistency_laps = self.recent.len();
        // Best sectors from this clean lap.
        let mut ever_changed = false;
        if self.best_sectors.len() == self.starts.len() && self.best_sectors_ever.len() == self.starts.len() {
            for (k, v) in sector_times(&times, &self.starts).into_iter().enumerate() {
                if self.best_sectors[k].is_none_or(|b| v < b) {
                    self.best_sectors[k] = Some(v);
                }
                if self.best_sectors_ever[k].is_none_or(|b| v < b) {
                    self.best_sectors_ever[k] = Some(v);
                    ever_changed = true;
                }
            }
            self.revision += 1;
        }
        if ever_changed {
            if let (Some(f), Ok(json)) = (self.sectors_file(), serde_json::to_string(&(&self.starts, &self.best_sectors_ever))) {
                if let Some(d) = f.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(f, json);
            }
        }
        let r = |source: &str| Reference {
            driver: driver.to_string(),
            lap_time: lap_time as f64,
            source: source.into(),
            times: times.clone(),
            ..Default::default()
        };
        let lap = lap_time as f64;
        if self.session.as_ref().is_some_and(|s| lap < s.lap_time) {
            self.improved_n += 1;
            self.improved = Some((self.improved_n, "session", lap));
        }
        if self.all_time.as_ref().is_some_and(|s| lap < s.lap_time) {
            self.improved_n += 1;
            self.improved = Some((self.improved_n, "allTime", lap));
        }
        if self.session.as_ref().is_none_or(|s| (lap_time as f64) < s.lap_time) {
            self.session = Some(r("session"));
            self.revision += 1;
        }
        if self.all_time.as_ref().is_none_or(|s| (lap_time as f64) < s.lap_time) {
            let best = r("allTime");
            if let (Some(f), Ok(json)) = (self.file(), serde_json::to_string(&best)) {
                if let Some(d) = f.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(f, json);
            }
            self.all_time = Some(best);
            self.revision += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_a_lap() {
        let samples: Vec<(f32, f32)> = (0..=99).map(|i| (i as f32 / 100.0 + 0.001, i as f32 * 0.9)).collect();
        let t = resample(&samples, 90.0).unwrap();
        assert_eq!(t.len(), REF_STEPS + 1);
        assert_eq!(t[0], 0.0);
        assert_eq!(*t.last().unwrap(), 90.0);
        assert!((t[REF_STEPS / 2] - 45.0).abs() < 0.2, "{}", t[REF_STEPS / 2]);
        // A lap joined halfway round is not a reference.
        assert!(resample(&samples[50..], 90.0).is_none());
    }

    #[test]
    fn records_clean_laps_and_keeps_the_best() {
        use crate::model::SessionInfo;
        let dir = std::env::temp_dir().join(format!("apex-laps-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut rec = LapRecorder::new(Some(dir.clone()));
        let info = SessionInfo::parse("WeekendInfo:\n TrackID: 7\nDriverInfo:\n DriverCarIdx: 0\n Drivers:\n - CarIdx: 0\n   UserName: Me\n   CarID: 33\n");
        let mut t = Telemetry { is_on_track: true, player_idx: 0, ..Default::default() };
        t.cars[0].surface = surface::ON_TRACK;
        let mut now = 0.0;
        // The step onto the line is at the pace of the lap that ends there.
        let mut step = 0.5f64;
        // Out lap from the middle of the track, then laps of 100 s, 95 s (off track) and 98 s.
        let mut drive = |t: &mut Telemetry, lap: i32, from: f32, secs: f32, off: bool| {
            let n = 200;
            for i in 0..n {
                let pct = from + (1.0 - from) * i as f32 / n as f32;
                t.lap = lap;
                t.lap_dist_pct = pct;
                t.lap_current_time = secs * pct;
                t.cars[0].surface = if off && i == 50 { surface::OFF_TRACK } else { surface::ON_TRACK };
                now += if i == 0 { step } else { (secs / n as f32) as f64 };
                step = (secs / n as f32) as f64;
                t.session_time = now;
                rec.update(t, &info, "Me");
            }
            t.lap_last_time = secs;
        };
        drive(&mut t, 1, 0.5, 100.0, false);
        drive(&mut t, 2, 0.0, 100.0, false);
        drive(&mut t, 3, 0.0, 95.0, true);
        drive(&mut t, 4, 0.0, 98.0, false);
        drive(&mut t, 5, 0.0, 120.0, false);
        let best = rec.session.as_ref().unwrap();
        assert!((best.lap_time - 98.0).abs() < 0.01, "{}", best.lap_time);
        assert!(dir.join("33-7.json").exists());
        // A new recorder (next session) still has the all-time best.
        let mut again = LapRecorder::new(Some(dir.clone()));
        again.update(&t, &info, "Me");
        assert!(again.session.is_none());
        assert!((again.all_time.as_ref().unwrap().lap_time - 98.0).abs() < 0.01);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delta_at_the_line_is_the_gap_between_lap_times() {
        use crate::model::SessionInfo;
        let dir = std::env::temp_dir().join(format!("apex-laps-line-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut rec = LapRecorder::new(Some(dir.clone()));
        let mut info = SessionInfo::parse("WeekendInfo:\n TrackID: 7\nDriverInfo:\n DriverCarIdx: 0\n Drivers:\n - CarIdx: 0\n   UserName: Me\n   CarID: 33\n");
        info.sectors = vec![0.0, 1.0 / 3.0, 2.0 / 3.0];
        let mut t = Telemetry { is_on_track: true, player_idx: 0, ..Default::default() };
        t.cars[0].surface = surface::ON_TRACK;
        // Laps by their sector times; the line never falls on a tick.
        let laps: [[f64; 3]; 4] = [[33.0, 33.0, 34.0], [33.0, 33.0, 34.0], [32.0, 34.0, 33.0], [34.0, 32.0, 33.5]];
        let ends: Vec<f64> = laps
            .iter()
            .scan(7.3, |acc, l| {
                *acc += l.iter().sum::<f64>();
                Some(*acc)
            })
            .collect();
        let at = |time: f64| -> Option<(i32, f32)> {
            let mut start = 7.3;
            for (k, l) in laps.iter().enumerate() {
                if time < ends[k] {
                    let mut into = time - start;
                    for (j, sec) in l.iter().enumerate() {
                        if into < *sec {
                            return Some((k as i32 + 1, ((j as f64 + into / sec) / 3.0) as f32));
                        }
                        into -= sec;
                    }
                }
                start = ends[k];
            }
            None
        };
        let dt = 1.0 / 60.0;
        let mut now = 7.3 + 0.0041;
        let mut ref_last: Option<Vec<f32>> = None;
        let mut before_line: Option<(f32, f32)> = None;
        let mut events = vec![];
        while let Some((lap, pct)) = at(now) {
            if lap > 1 && t.lap != lap {
                t.lap_last_time = laps[(lap - 2) as usize].iter().sum::<f64>() as f32;
            }
            t.lap = lap;
            t.lap_dist_pct = pct;
            t.session_time = now;
            rec.update(&t, &info, "Me");
            if let Some(ev) = rec.improved.filter(|e| events.last() != Some(&e.0)) {
                events.push(ev.0);
            }
            // The last tick of lap 4 before the line, against the best lap (lap 3).
            if lap == 4 {
                ref_last = rec.session.as_ref().map(|r| r.times.clone());
                before_line = rec.lap_clock(&t).map(|c| (pct, c));
            }
            now += dt;
        }
        // Let lap 4's official time settle.
        t.lap = 5;
        t.lap_dist_pct = 0.01;
        t.lap_last_time = 99.5;
        for _ in 0..90 {
            now += dt;
            t.session_time = now;
            rec.update(&t, &info, "Me");
        }
        let (pct, clock) = before_line.unwrap();
        let times = ref_last.unwrap();
        let n = times.len() - 1;
        let x = pct * n as f32;
        let i = (x as usize).min(n - 1);
        let reference = times[i] + (times[i + 1] - times[i]) * (x - i as f32);
        // Lap 4 (99.5 s) against lap 3 (99 s): +0.5 at the line, not a jump to it.
        let delta = clock - reference;
        assert!((delta - 0.5).abs() < 0.02, "delta at the line {delta}");
        assert!((rec.session.as_ref().unwrap().lap_time - 99.0).abs() < 1e-3);
        // Lap 3 beat the session and the all-time best (lap 2's 100 s); lap 4 nothing.
        assert_eq!(rec.improved.map(|i| (i.1, (i.2 * 1000.0).round())), Some(("allTime", 99000.0)));
        assert_eq!(events.len(), 1, "{:?} {:?}", events, rec.improved);
        // Optimal from the best sectors of clean laps: 32 + 32 + 33.
        let opt = rec.optimal(false).unwrap();
        assert!((opt - 97.0).abs() < 0.05, "{opt}");
        assert!((rec.optimal(true).unwrap() - opt).abs() < 1e-9);
        assert!(dir.join("33-7-sectors.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_best_counts_as_soon_as_it_is_driven() {
        use crate::model::SessionInfo;
        let mut rec = LapRecorder::new(None);
        let info = SessionInfo::parse("WeekendInfo:\n TrackID: 7\nDriverInfo:\n DriverCarIdx: 0\n Drivers:\n - CarIdx: 0\n   UserName: Me\n   CarID: 33\n");
        let mut t = Telemetry { is_on_track: true, player_idx: 0, ..Default::default() };
        t.cars[0].surface = surface::ON_TRACK;
        // 60 ticks a second; laps of 100.0, 99.6 and 99.8 s. iRacing's last lap time still
        // shows the lap before for a few seconds after the line.
        let laps = [100.0f64, 100.0, 99.6, 99.8];
        let mut now = 0.0;
        let mut shown = 0.0f32;
        let mut done: Vec<f64> = vec![];
        let mut seen = vec![];
        for (k, secs) in laps.iter().enumerate() {
            let start = now;
            while now - start < *secs {
                t.lap = k as i32 + 1;
                t.lap_dist_pct = ((now - start) / secs) as f32;
                t.session_time = now;
                // The official time arrives 3 s after the line.
                if let Some(&d) = done.last() {
                    if now - start > 3.0 {
                        shown = d as f32;
                    }
                }
                t.lap_last_time = shown;
                rec.update(&t, &info, "Me");
                if now - start > 1.5 && seen.len() == k {
                    seen.push(rec.session.as_ref().map(|r| r.lap_time));
                }
                now += 1.0 / 60.0;
            }
            done.push(*secs);
        }
        // Lap 1 began mid-air (no line crossing): lap 2's 100 s is the first best, 1.5 s after
        // its line; lap 3's 99.6 s 1.5 s after its own, not a lap later with the wrong time.
        assert_eq!(seen[2].map(|v| (v * 10.0).round()), Some(1000.0));
        assert_eq!(seen[3].map(|v| (v * 10.0).round()), Some(996.0));
    }

    #[test]
    fn ignores_the_previous_laps_time_after_the_line() {
        use crate::model::SessionInfo;
        let dir = std::env::temp_dir().join(format!("apex-laps-stale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // A reference saved by an older version: flat at about the lap time from the start.
        let broken = Reference {
            driver: "Me".into(),
            lap_time: 21.725,
            source: "allTime".into(),
            times: (0..=REF_STEPS).map(|k| if k == 0 { 0.0 } else { 21.6 + 0.125 * k as f32 / REF_STEPS as f32 }).collect(),
            ..Default::default()
        };
        std::fs::write(dir.join("33-7.json"), serde_json::to_string(&broken).unwrap()).unwrap();
        let mut rec = LapRecorder::new(Some(dir.clone()));
        let info = SessionInfo::parse("WeekendInfo:\n TrackID: 7\nDriverInfo:\n DriverCarIdx: 0\n Drivers:\n - CarIdx: 0\n   UserName: Me\n   CarID: 33\n");
        let mut t = Telemetry { is_on_track: true, player_idx: 0, ..Default::default() };
        t.cars[0].surface = surface::ON_TRACK;
        rec.update(&t, &info, "Me");
        assert!(rec.all_time.is_none(), "the broken reference is dropped");
        assert!(!dir.join("33-7.json").exists());
        let mut now = 0.0;
        for lap in 1..=3 {
            let n = 400;
            for i in 0..n {
                let pct = i as f32 / n as f32;
                t.lap = lap;
                t.lap_dist_pct = pct;
                // iRacing's timer shows the previous lap's 21.7 s for the first few ticks.
                t.lap_current_time = if i < 5 && lap > 1 { 21.7 } else { 21.7 * pct };
                now += 21.7 / n as f64;
                t.session_time = now;
                rec.update(&t, &info, "Me");
            }
            t.lap_last_time = 21.7;
        }
        let best = rec.session.as_ref().expect("a reference lap");
        assert!((best.lap_time - 21.7).abs() < 0.05, "{}", best.lap_time);
        let half = best.times[REF_STEPS / 2];
        assert!((half - 10.85).abs() < 0.3, "half way in {half} s, not the previous lap's time");
        assert!(plausible(&best.times, best.lap_time as f32));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod consistency_tests {
    use super::*;

    #[test]
    fn varies_only_where_the_laps_differ() {
        // Four laps of 100 s at an even pace, one losing 0.6 s in the middle of the lap.
        let even = |extra: f32| (0..=REF_STEPS).map(|k| k as f32 / REF_STEPS as f32 * 100.0 + if k > REF_STEPS / 2 { extra } else { 0.0 }).collect::<Vec<_>>();
        let laps = vec![even(0.0), even(0.0), even(0.6), even(0.0)];
        let c = consistency(&laps, 10);
        assert_eq!(c.len(), 10);
        assert!(c[0] < 0.001 && c[9] < 0.001, "{c:?}");
        assert!((c[5] - 0.3).abs() < 0.01 && c[4] < 0.001, "{c:?}");
        assert!(consistency(&laps[..2], 10).is_empty());
    }
}
