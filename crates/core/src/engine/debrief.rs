//! Race debrief: every session you drive, written out as a report (one JSON file each in the
//! data folder's `history`), lap by lap: your lap time, position in class and overall,
//! incidents, fuel, pit laps; and the session's car, track, field, your start and finish, the
//! iRating and SR estimate at the end, and how your practice goals went. The file is written
//! after each lap, so a session cut short (the game closing) still has what was driven.
//!
//! Your actual iRating and SR change are filled in later: the game only has your new ratings
//! once the next session loads, so the last race's report is updated then.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LapRow {
    pub lap: i32,
    /// Seconds (0: no time, e.g. a lap cut short or not timed).
    pub time: f32,
    pub pos: i32,
    pub overall: i32,
    /// Incidents so far this session, at the end of the lap.
    pub incidents: i32,
    /// Fuel in the tank at the line (litres; 0 when the game does not say).
    pub fuel: f32,
    /// Some of the lap on pit road.
    pub pit: bool,
    /// No incident and not on pit road: what consistency and clean streaks count.
    pub clean: bool,
}

/// Practice goals and how they went (see `config::Goal`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GoalResult {
    pub lap: Option<f32>,
    pub lap_met: bool,
    pub consistency: Option<f32>,
    pub consistency_met: bool,
    pub clean_laps: Option<u32>,
    pub clean_met: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    pub id: String,
    /// Unix seconds the session started being recorded.
    pub date: i64,
    pub source: String,
    pub track: String,
    pub track_id: i64,
    /// "Race", "Practice", "Lone Qualify"... as the game names it.
    pub session: String,
    pub subsession: i64,
    pub car: String,
    pub car_id: i64,
    pub class: String,
    pub class_color: String,
    pub field: i32,
    pub sof: i32,
    pub start_pos: i32,
    pub finish_pos: i32,
    pub laps: Vec<LapRow>,
    pub ir_start: i32,
    pub sr_start: f32,
    pub ir_estimate: Option<f32>,
    pub sr_estimate: Option<f32>,
    pub ir_actual: Option<i32>,
    pub sr_actual: Option<f32>,
    pub goals: Option<GoalResult>,
}

impl Report {
    pub fn best_lap(&self) -> Option<f32> {
        self.laps.iter().map(|l| l.time).filter(|t| *t > 0.0).reduce(f32::min)
    }

    /// The best lap with no incident and no pit lane: the one that counts for a lap goal.
    pub fn best_clean_lap(&self) -> Option<f32> {
        self.clean_times().into_iter().reduce(f32::min)
    }

    pub fn incidents(&self) -> i32 {
        self.laps.last().map_or(0, |l| l.incidents)
    }

    /// Clean laps with a time, in order.
    pub fn clean_times(&self) -> Vec<f32> {
        self.laps.iter().filter(|l| l.clean && l.time > 0.0).map(|l| l.time).collect()
    }

    /// Consistency: the spread (standard deviation, seconds) of the last `n` clean laps, once
    /// there are at least three; laps far off the best (a spin, traffic) are left out.
    pub fn consistency(&self, n: usize) -> Option<f32> {
        let best = self.best_clean_lap()?;
        let times: Vec<f32> = self.clean_times().into_iter().filter(|t| *t <= best * 1.07).collect();
        let last = &times[times.len().saturating_sub(n)..];
        if last.len() < 3 {
            return None;
        }
        let mean = last.iter().sum::<f32>() / last.len() as f32;
        Some((last.iter().map(|t| (t - mean).powi(2)).sum::<f32>() / last.len() as f32).sqrt())
    }

    /// Clean laps in a row at the end, and the longest run of them this session.
    pub fn clean_streak(&self) -> (u32, u32) {
        let (mut now, mut best) = (0u32, 0u32);
        for l in &self.laps {
            now = if l.clean { now + 1 } else { 0 };
            best = best.max(now);
        }
        (now, best)
    }

    /// A short summary for the list of sessions (no laps).
    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id, "date": self.date, "source": self.source, "track": self.track, "session": self.session,
            "car": self.car, "class": self.class, "classColor": self.class_color, "field": self.field, "sof": self.sof,
            "startPos": self.start_pos, "finishPos": self.finish_pos, "laps": self.laps.len(), "best": self.best_lap(),
            "incidents": self.incidents(), "irEstimate": self.ir_estimate, "irActual": self.ir_actual,
            "srEstimate": self.sr_estimate, "srActual": self.sr_actual, "goals": self.goals,
        })
    }
}

/// What the recorder needs from the engine each tick (kept apart so it can be tested).
#[derive(Debug, Clone, Default)]
pub struct Now {
    pub key: (i64, i32),
    pub source: &'static str,
    pub track: String,
    pub track_id: i64,
    pub session: String,
    pub is_race: bool,
    pub car: String,
    pub car_id: i64,
    pub class: String,
    pub class_color: String,
    pub field: i32,
    pub sof: i32,
    pub completed: i32,
    pub last_lap: f32,
    /// Session time (s), for waiting on a lap's time.
    pub time: f64,
    pub pos: i32,
    pub overall: i32,
    pub incidents: i32,
    pub fuel: f32,
    pub on_pit_road: bool,
    pub racing: bool,
    pub ir: i32,
    pub sr: f32,
    pub ir_estimate: Option<f32>,
    pub sr_estimate: Option<f32>,
}

#[derive(Debug, Default)]
pub struct Recorder {
    dir: Option<PathBuf>,
    pub cur: Option<Report>,
    completed: i32,
    lap_incidents: i32,
    lap_pit: bool,
    /// The last race recorded, for its actual rating change once the next session loads.
    last_race: Option<(PathBuf, i32, f32)>,
    /// Goals for the car and track being driven (set by the engine).
    pub goals: Option<crate::config::Goal>,
    session_num: i32,
    /// The game gives a lap's time a moment after the line: the row waiting for it, the
    /// time the car showed at the line (the lap before's) and until when to wait.
    pending: Option<(usize, f32, f64)>,
}

impl Recorder {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self { dir, completed: -1, ..Default::default() }
    }

    pub fn update(&mut self, n: &Now) {
        if n.key.1 < 0 || n.car.is_empty() {
            return;
        }
        let same = self.cur.as_ref().is_some_and(|r| r.subsession == n.key.0) && self.session_num == n.key.1;
        if !same {
            self.finish();
            self.start(n);
        }
        let Some(r) = self.cur.as_mut() else { return };
        // The start: your position as the race goes green.
        if n.is_race && n.racing && r.start_pos == 0 && n.pos > 0 {
            r.start_pos = n.pos;
        }
        self.lap_pit |= n.on_pit_road;
        if n.completed > self.completed && self.completed >= 0 && n.completed >= 1 {
            let clean = n.incidents == self.lap_incidents && !self.lap_pit;
            // The time shown at the line is still the lap before's: the lap's own comes in a
            // moment (filled in below); none if it never does.
            self.pending = Some((r.laps.len(), n.last_lap, n.time + 5.0));
            r.laps.push(LapRow {
                lap: n.completed,
                time: 0.0,
                pos: n.pos,
                overall: n.overall,
                incidents: n.incidents,
                fuel: n.fuel,
                pit: self.lap_pit,
                clean,
            });
            r.finish_pos = n.pos;
            r.ir_estimate = n.ir_estimate;
            r.sr_estimate = n.sr_estimate;
            r.field = n.field.max(r.field);
            r.sof = if n.sof > 0 { n.sof } else { r.sof };
            r.goals = self.goals.as_ref().map(|g| g.result(r));
            self.lap_incidents = n.incidents;
            self.lap_pit = n.on_pit_road;
            self.save();
        }
        if n.completed != self.completed {
            self.completed = n.completed;
            self.lap_incidents = n.incidents;
        }
        // The lap's time arriving: into its row (and the goals worked out again with it).
        if let Some((row, stale, until)) = self.pending {
            let fresh = n.last_lap > 0.0 && (n.last_lap - stale).abs() > 1e-4;
            // No change in 5 s: the game gave the time with the line itself (as Le Mans Ultimate
            // and the built-in race do), so the time shown is the lap's.
            let timed_out = n.time > until;
            if fresh || timed_out {
                self.pending = None;
                if n.last_lap > 0.0 {
                    if let Some(r) = self.cur.as_mut() {
                        if let Some(l) = r.laps.get_mut(row) {
                            l.time = n.last_lap;
                        }
                        r.goals = self.goals.as_ref().map(|g| g.result(r));
                    }
                    self.save();
                }
            }
        }
    }

    fn start(&mut self, n: &Now) {
        // Your new ratings are in: the last race's actual change.
        if let Some((path, ir, sr)) = self.last_race.take() {
            if n.ir > 0 && (n.ir != ir || (n.sr - sr).abs() > 0.004) {
                if let Some(mut old) = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<Report>(&s).ok()) {
                    if old.ir_actual.is_none() {
                        old.ir_actual = Some(n.ir - ir);
                        old.sr_actual = (sr > 0.0 && n.sr > 0.0).then(|| ((n.sr - sr) * 100.0).round() / 100.0);
                        let _ = std::fs::write(&path, serde_json::to_string(&old).unwrap_or_default());
                        log::info!("debrief: {} race's rating change {:+} iRating, SR {:+.2}", old.track, n.ir - ir, n.sr - sr);
                    }
                }
            } else {
                self.last_race = Some((path, ir, sr));
            }
        }
        let date = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let slug: String = format!("{}-{}", n.track, n.session).chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let slug = slug.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
        self.cur = Some(Report {
            id: format!("{date}-{}", &slug[..slug.len().min(60)]),
            date,
            source: n.source.into(),
            track: n.track.clone(),
            track_id: n.track_id,
            session: n.session.clone(),
            subsession: n.key.0,
            car: n.car.clone(),
            car_id: n.car_id,
            class: n.class.clone(),
            class_color: n.class_color.clone(),
            field: n.field,
            sof: n.sof,
            ir_start: n.ir,
            sr_start: n.sr,
            ..Default::default()
        });
        self.session_num = n.key.1;
        self.pending = None;
        self.completed = n.completed;
        self.lap_incidents = n.incidents;
        self.lap_pit = n.on_pit_road;
    }

    /// The session ended (another started, or the game closed): its report stays as written.
    pub fn finish(&mut self) {
        if let Some(r) = self.cur.take() {
            if !r.laps.is_empty() && r.session.to_lowercase().contains("race") {
                if let Some(p) = self.path(&r.id) {
                    self.last_race = Some((p, r.ir_start, r.sr_start));
                }
            }
        }
    }

    fn path(&self, id: &str) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(format!("{id}.json")))
    }

    fn save(&self) {
        let (Some(r), Some(dir)) = (self.cur.as_ref(), self.dir.as_ref()) else { return };
        if r.laps.is_empty() {
            return;
        }
        let _ = std::fs::create_dir_all(dir);
        if let Some(p) = self.path(&r.id) {
            let _ = std::fs::write(p, serde_json::to_string(r).unwrap_or_default());
        }
    }
}

/// The reports in `dir`, newest first.
pub fn list(dir: &std::path::Path) -> Vec<Report> {
    let mut out: Vec<Report> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|s| serde_json::from_str::<Report>(&s).ok())
        .collect();
    out.sort_by_key(|r| std::cmp::Reverse(r.date));
    out
}

/// A report's id is safe as a file name (no paths).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now(completed: i32, last: f32, pos: i32, inc: i32, pit: bool) -> Now {
        Now {
            key: (77, 2),
            source: "iracing",
            track: "Spa".into(),
            track_id: 163,
            session: "Race".into(),
            is_race: true,
            car: "BMW M4 GT3".into(),
            class: "GT3".into(),
            completed,
            last_lap: last,
            pos,
            overall: pos + 5,
            incidents: inc,
            fuel: 50.0 - completed as f32 * 2.5,
            on_pit_road: pit,
            racing: true,
            ir: 2500,
            sr: 3.2,
            ..Default::default()
        }
    }

    #[test]
    fn a_session_is_written_lap_by_lap_and_the_rating_change_filled_in_later() {
        let dir = std::env::temp_dir().join(format!("apex-debrief-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut r = Recorder::new(Some(dir.clone()));
        // A game that gives the time with the line: taken after the wait.
        {
            let mut r2 = Recorder::new(None);
            let mut n = now(0, 0.0, 6, 0, false);
            r2.update(&n);
            n.completed = 1;
            n.last_lap = 120.5;
            n.time = 10.0;
            r2.update(&n);
            n.time = 16.0;
            r2.update(&n);
            assert_eq!(r2.cur.as_ref().unwrap().laps[0].time, 120.5);
        }
        // Each lap's time shows a tick after the line (as in the game): the row gets that one.
        let mut t = 0.0;
        let mut step = |r: &mut Recorder, c: i32, last: f32, pos: i32, inc: i32, pit: bool| {
            t += 1.0;
            let mut n = now(c, last, pos, inc, pit);
            n.time = t;
            r.update(&n);
        };
        step(&mut r, 0, 0.0, 6, 0, false);
        step(&mut r, 1, 0.0, 5, 0, false);
        step(&mut r, 1, 138.2, 5, 0, false);
        step(&mut r, 1, 138.2, 5, 2, false);
        step(&mut r, 2, 138.2, 4, 2, false); // 2x during lap 2
        step(&mut r, 2, 137.6, 4, 2, false);
        step(&mut r, 2, 137.6, 4, 2, true); // through the pit lane during lap 3
        step(&mut r, 3, 137.6, 4, 2, false);
        step(&mut r, 3, 137.9, 4, 2, false);
        step(&mut r, 4, 137.9, 3, 2, false);
        step(&mut r, 4, 137.1, 3, 2, false);
        let cur = r.cur.clone().unwrap();
        assert_eq!(cur.laps.len(), 4);
        assert_eq!((cur.start_pos, cur.finish_pos), (6, 3));
        assert_eq!(cur.laps.iter().map(|l| l.clean).collect::<Vec<_>>(), vec![true, false, false, true]);
        assert_eq!(cur.laps.iter().map(|l| l.time).collect::<Vec<_>>(), vec![138.2, 137.6, 137.9, 137.1], "each lap its own time, not the one before");
        assert_eq!(cur.best_lap(), Some(137.1));
        assert_eq!(cur.incidents(), 2);
        // Written out as it goes.
        let saved = list(&dir);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].laps.len(), 4);
        // The next session loads with the new ratings: the race's actual change.
        let mut next = now(0, 0.0, 1, 0, false);
        next.key = (78, 0);
        next.session = "Practice".into();
        next.ir = 2541;
        next.sr = 3.27;
        r.update(&next);
        let race = list(&dir).into_iter().find(|x| x.session == "Race").unwrap();
        assert_eq!(race.ir_actual, Some(41));
        assert_eq!(race.sr_actual, Some(0.07));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn consistency_and_clean_streaks() {
        let lap = |t: f32, clean: bool| LapRow { time: t, clean, ..Default::default() };
        let r = Report { laps: vec![lap(90.4, true), lap(90.0, true), lap(99.0, true), lap(90.2, true), lap(90.1, false), lap(90.3, true), lap(90.1, true)], ..Default::default() };
        let c = r.consistency(5).unwrap();
        assert!(c > 0.05 && c < 0.2, "{c}: the 99 s lap left out");
        assert_eq!(r.clean_streak(), (2, 4));
    }
}
