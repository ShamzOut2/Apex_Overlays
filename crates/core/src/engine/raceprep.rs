//! Getting the start right: what the car was set to at your last race start in it (for the
//! pre-race check: fuel, brake bias, traction control, ABS, engine map), and your starts (for
//! start practice: reaction to the green, the launch, 0–100 km/h, the first 200 m and the
//! places gained or lost by the first corner). Both kept on disk, per car.

use crate::model::{surface, CarSetting, Telemetry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Starts kept per car.
const KEEP: usize = 60;
/// Standing still this long (s) on track arms a practice launch.
const ARM_SECS: f64 = 1.0;
/// Moving: above this (m/s).
const MOVING: f32 = 1.0;
/// 100 km/h in m/s.
const KMH100: f32 = 27.777_78;
/// The first stretch timed, metres.
const FIRST_M: f32 = 200.0;
/// How long after the start the places gained are counted (s): about the first corner.
const FIRST_CORNER_SECS: f64 = 20.0;

/// What the car was set to as a race went green.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct RaceSetup {
    pub fuel: f32,
    /// Setting id ("brakeBias", "tc", "abs", "engineMap"...) and value; brake bias in front %.
    pub settings: Vec<(String, f32)>,
    /// Unix seconds.
    pub at: i64,
    pub track: String,
}

/// One start.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Start {
    /// "race" (from the start lights) or "practice" (from standing still).
    pub kind: String,
    /// Seconds from the green to moving (race starts only).
    pub reaction: Option<f32>,
    /// Revs as the car began to move.
    pub launch_rpm: f32,
    /// Seconds from moving to 100 km/h, and to 200 m.
    pub to100: Option<f32>,
    pub to200m: Option<f32>,
    /// The engine fell below this share of the launch revs in the first two seconds: bogged
    /// down (too few revs, or the clutch dropped).
    pub bogged: bool,
    /// Places at the green and about the first corner (race starts only).
    pub grid: Option<i32>,
    pub first_corner: Option<i32>,
    pub at: i64,
    pub track: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    setups: BTreeMap<String, RaceSetup>,
    starts: BTreeMap<String, Vec<Start>>,
}

/// A start under way: when it was armed or went green, and what has been measured so far.
#[derive(Debug, Clone)]
struct Live {
    start: Start,
    /// Session time the green came (race), and the car began to move.
    green: Option<f64>,
    moved: Option<f64>,
    dist: f32,
    min_rpm: f32,
    last_t: f64,
}

#[derive(Debug, Default)]
pub struct RacePrep {
    path: Option<PathBuf>,
    saved: Saved,
    /// Standing still on track since (session time), for a practice launch.
    still_since: Option<f64>,
    live: Option<Live>,
    /// The last tick's start lights / session state, to see the green come.
    was_green: bool,
    /// Bumped with each start recorded or setup saved.
    pub revision: u64,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

impl RacePrep {
    pub fn load(path: Option<PathBuf>) -> Self {
        let saved = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self { path, saved, ..Default::default() }
    }

    fn save(&self) {
        if let (Some(p), Ok(json)) = (&self.path, serde_json::to_string(&self.saved)) {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, json);
        }
    }

    /// What the car was set to at your last race start in it.
    pub fn last_setup(&self, car: &str) -> Option<&RaceSetup> {
        self.saved.setups.get(car)
    }

    /// Your starts in a car, oldest first.
    pub fn starts(&self, car: &str) -> &[Start] {
        self.saved.starts.get(car).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// A start under way: (kind, seconds since moving, speed so far reached 100?).
    pub fn live_kind(&self) -> Option<&str> {
        self.live.as_ref().map(|l| l.start.kind.as_str())
    }

    /// Ready for a practice launch: standing still on track.
    pub fn armed(&self, t: &Telemetry) -> bool {
        self.live.is_none() && self.still_since.is_some_and(|s| t.session_time - s >= ARM_SECS)
    }

    /// One telemetry tick. `car` keys what is kept ("iracing:132"), `race` says the session is
    /// a race, `green` that it has just gone (or is) green, `settings` the car's settings now
    /// (brake bias in front %), `position` your place.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, t: &Telemetry, car: &str, track: &str, race: bool, green: bool, settings: &[CarSetting], position: i32) {
        if car.is_empty() {
            return;
        }
        let me = usize::try_from(t.player_idx).ok().and_then(|i| t.cars.get(i));
        let on_track = t.driving() && !t.on_pit_road && me.is_some_and(|c| c.surface == surface::ON_TRACK);
        // The race goes green: keep how the car is set, and time the start from here.
        let went_green = green && !self.was_green;
        self.was_green = green;
        if went_green && race && t.driving() {
            self.saved.setups.insert(
                car.to_string(),
                RaceSetup { fuel: t.fuel_level, settings: settings.iter().map(|s| (s.id.to_string(), s.value)).collect(), at: now(), track: track.to_string() },
            );
            self.revision += 1;
            self.save();
            // A standing start: the car is still on the grid.
            if t.speed < MOVING {
                self.live = Some(Live {
                    start: Start { kind: "race".into(), grid: (position > 0).then_some(position), at: now(), track: track.to_string(), ..Default::default() },
                    green: Some(t.session_time),
                    moved: None,
                    dist: 0.0,
                    min_rpm: f32::MAX,
                    last_t: t.session_time,
                });
            }
        }
        // Standing still on track arms a practice launch (not in a race, where the lights do).
        if on_track && t.speed < 0.3 && !race {
            self.still_since.get_or_insert(t.session_time);
        } else if t.speed >= 0.3 || !on_track {
            if self.live.is_none() && !race && on_track && t.speed >= 0.3 && self.still_since.is_some_and(|s| t.session_time - s >= ARM_SECS) {
                self.live = Some(Live {
                    start: Start { kind: "practice".into(), at: now(), track: track.to_string(), ..Default::default() },
                    green: None,
                    moved: None,
                    dist: 0.0,
                    min_rpm: f32::MAX,
                    last_t: t.session_time,
                });
            }
            self.still_since = None;
        }
        let Some(l) = self.live.as_mut() else { return };
        // Into the pits, off the track or stopped again before it is done: not a start.
        if !t.driving() || t.on_pit_road || (l.moved.is_some() && t.speed < 0.3) {
            self.live = None;
            return;
        }
        let dt = (t.session_time - l.last_t).clamp(0.0, 0.2) as f32;
        l.last_t = t.session_time;
        if l.moved.is_none() && t.speed >= MOVING {
            l.moved = Some(t.session_time);
            l.start.launch_rpm = t.rpm.round();
            l.start.reaction = l.green.map(|g| ((t.session_time - g) as f32 * 1000.0).round() / 1000.0);
        }
        let Some(moved) = l.moved else {
            // Still on the grid long after the green: something else is going on.
            if l.green.is_some_and(|g| t.session_time - g > 10.0) {
                self.live = None;
            }
            return;
        };
        let since = t.session_time - moved;
        l.dist += t.speed * dt;
        if since < 2.0 && since > 0.2 {
            l.min_rpm = l.min_rpm.min(t.rpm);
        }
        let r3 = |v: f64| ((v * 1000.0).round() / 1000.0) as f32;
        if l.start.to100.is_none() && t.speed >= KMH100 {
            l.start.to100 = Some(r3(since));
        }
        if l.start.to200m.is_none() && l.dist >= FIRST_M {
            l.start.to200m = Some(r3(since));
        }
        let race_done = l.start.kind != "race" || since >= FIRST_CORNER_SECS;
        if race_done && l.start.to200m.is_some() && (l.start.to100.is_some() || since > 12.0) {
            let mut s = l.start.clone();
            s.bogged = l.start.launch_rpm > 0.0 && l.min_rpm < l.start.launch_rpm * 0.55;
            if s.kind == "race" {
                s.first_corner = (position > 0).then_some(position);
            }
            self.live = None;
            let list = self.saved.starts.entry(car.to_string()).or_default();
            list.push(s);
            if list.len() > KEEP {
                list.remove(0);
            }
            self.revision += 1;
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CarTel;

    fn tel(time: f64, speed: f32, rpm: f32) -> Telemetry {
        let mut t = Telemetry { session_time: time, speed, rpm, player_idx: 0, is_on_track: true, ..Default::default() };
        t.cars = vec![CarTel { surface: surface::ON_TRACK, ..Default::default() }];
        t
    }

    #[test]
    fn a_practice_launch_is_timed() {
        let mut p = RacePrep::default();
        let mut time = 0.0;
        // Standing still for 2 s, then 8 m/s² to 40 m/s.
        while time < 2.0 {
            p.update(&tel(time, 0.0, 4000.0), "iracing:1", "spa", false, false, &[], 0);
            time += 1.0 / 60.0;
        }
        assert!(p.armed(&tel(time, 0.0, 4000.0)));
        let mut v = 0.0;
        while time < 12.0 {
            v = (v + 8.0 / 60.0f32).min(40.0);
            p.update(&tel(time, v, 6000.0), "iracing:1", "spa", false, false, &[], 0);
            time += 1.0 / 60.0;
        }
        let s = p.starts("iracing:1");
        assert_eq!(s.len(), 1, "{s:?}");
        let s = &s[0];
        assert_eq!(s.kind, "practice");
        assert!(s.reaction.is_none());
        // 0 → 27.8 m/s at 8 m/s²: about 3.4 s; 200 m: about 7.1 s (to 40 m/s at 5 s, then at 40).
        assert!((s.to100.unwrap() - 3.35).abs() < 0.2, "{:?}", s.to100);
        assert!((s.to200m.unwrap() - 7.4).abs() < 0.4, "{:?}", s.to200m);
        assert!(!s.bogged);
    }

    #[test]
    fn a_race_start_keeps_the_setup_and_the_reaction() {
        let mut p = RacePrep::default();
        let bb = [CarSetting { id: "brakeBias", value: 54.5, max: None }];
        let mut t = tel(10.0, 0.0, 5000.0);
        t.fuel_level = 60.0;
        p.update(&t, "iracing:1", "spa", true, false, &bb, 5);
        p.update(&tel(10.5, 0.0, 5000.0), "iracing:1", "spa", true, true, &bb, 5);
        assert_eq!(p.last_setup("iracing:1").map(|s| s.settings.clone()), Some(vec![("brakeBias".to_string(), 54.5)]));
        let mut time = 10.5;
        let mut v = 0.0f32;
        while time < 35.0 {
            time += 1.0 / 60.0;
            if time > 10.8 {
                v = (v + 7.0 / 60.0).min(45.0);
            }
            p.update(&tel(time, v, 6500.0), "iracing:1", "spa", true, true, &bb, 3);
        }
        let s = &p.starts("iracing:1")[0];
        assert_eq!(s.kind, "race");
        assert!((s.reaction.unwrap() - 0.45).abs() < 0.05, "{:?}", s.reaction);
        assert_eq!((s.grid, s.first_corner), (Some(5), Some(3)));
    }
}
