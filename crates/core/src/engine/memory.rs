//! What the app remembers between sessions about the people you race and the tracks you race
//! at (kept in the data folder):
//! - opponent profiles (`opponents.json`), by iRacing member: sessions together, laps seen,
//!   how often they go off track, how often they dived on you (the dive-bomb alert), and how
//!   often you picked up an incident with them close by;
//! - incident maps (`risk/<track>.json`): where round the lap cars go off track and where you
//!   picked up incidents, in 100 slices of the lap.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{surface, Telemetry};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub name: String,
    pub sessions: u32,
    pub laps: u32,
    pub offtracks: u32,
    /// Dive-bomb alerts with them as the car diving.
    pub dives: u32,
    /// Incidents you picked up with them within a second of you.
    pub incidents_near: u32,
    /// Unix seconds last raced.
    pub last: i64,
}

impl Profile {
    /// Short things worth knowing about them, most telling first (none until there is enough).
    pub fn notes(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.dives >= 2 {
            out.push(format!("has dived on you {} times", self.dives));
        }
        if self.incidents_near >= 2 {
            out.push(format!("near you for {} of your incidents", self.incidents_near));
        }
        if self.laps >= 15 {
            let rate = self.offtracks as f32 / self.laps as f32;
            if rate >= 0.15 {
                out.push(format!("off track about once every {} laps", (1.0 / rate).round().max(1.0) as i32));
            }
        }
        out
    }
}

/// The incident map of a track: counts per slice of the lap (100 slices).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct RiskMap {
    pub offtracks: Vec<u32>,
    pub mine: Vec<u32>,
}

impl Default for RiskMap {
    fn default() -> Self {
        Self { offtracks: vec![0; 100], mine: vec![0; 100] }
    }
}

impl RiskMap {
    /// The slices where most went wrong, worst first: (lap fraction at the slice's middle, count).
    /// Your own incidents count three times an off-track by anyone.
    pub fn hot(&self, n: usize) -> Vec<(f32, u32)> {
        let mut v: Vec<(usize, u32)> = (0..100).map(|i| (i, self.offtracks.get(i).copied().unwrap_or(0) + 3 * self.mine.get(i).copied().unwrap_or(0))).filter(|x| x.1 > 0).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        // Neighbouring slices are the same corner: the busiest of each run only.
        let mut out: Vec<(f32, u32)> = Vec::new();
        for (i, c) in v {
            let at = (i as f32 + 0.5) / 100.0;
            if out.iter().all(|(o, _)| ((o - at).abs()).min(1.0 - (o - at).abs()) > 0.03) {
                out.push((at, c));
            }
            if out.len() >= n {
                break;
            }
        }
        out
    }
}

/// An incident of yours: how many points, your total after it, the car closest to you then
/// (within a second, the likely other party in contact) and where (lap fraction). `n` counts
/// them, so each is told once.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MyIncident {
    pub n: u32,
    pub points: i32,
    pub total: i32,
    pub with: Option<usize>,
    pub pct: f32,
    /// You were off the track when it came.
    pub off_track: bool,
}

#[derive(Debug, Default)]
pub struct Memory {
    pub last_incident: Option<MyIncident>,
    dir: Option<PathBuf>,
    pub opponents: BTreeMap<i64, Profile>,
    pub risk: RiskMap,
    risk_track: i64,
    session: (i64, i32),
    seen: std::collections::BTreeSet<i64>,
    surface: Vec<i32>,
    completed: Vec<i32>,
    my_incidents: i32,
    dive_from: Option<usize>,
    /// An incident still adding up: iRacing can raise one event in steps (1x, then 2x as it
    /// becomes a loss of control), so it is told once the points stop changing, and when.
    building: Option<(MyIncident, f64)>,
    dirty: bool,
    saved_at: f64,
}

/// One car as the memory needs it.
pub struct CarNow {
    pub idx: usize,
    pub user_id: i64,
    pub name: String,
    /// Seconds from you on track (positive: ahead), when known.
    pub gap: Option<f32>,
}

impl Memory {
    pub fn load(dir: Option<PathBuf>) -> Self {
        let opponents = dir.as_ref().and_then(|d| std::fs::read(d.join("opponents.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut m = Self::default();
        m.dir = dir;
        m.opponents = opponents;
        m
    }

    pub fn profile(&self, user_id: i64) -> Option<&Profile> {
        (user_id > 0).then(|| self.opponents.get(&user_id)).flatten()
    }

    /// One tick: the cars in the session, your incidents, the car diving on you (if any), and
    /// the track.
    pub fn update(&mut self, t: &Telemetry, key: (i64, i32), track_id: i64, cars: &[CarNow], me: usize, dive: Option<usize>) {
        if track_id != self.risk_track {
            self.save();
            self.risk_track = track_id;
            self.risk = self.dir.as_ref().filter(|_| track_id > 0).and_then(|d| std::fs::read(d.join("risk").join(format!("{track_id}.json"))).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        }
        if key != self.session {
            self.session = key;
            self.seen.clear();
            self.surface.clear();
            self.completed.clear();
            self.my_incidents = t.incidents;
            self.building = None;
        }
        // One slot per car the game gives (however many that is, now or later).
        if self.surface.len() < t.cars.len() {
            self.surface.resize(t.cars.len(), surface::NOT_IN_WORLD);
            self.completed.resize(t.cars.len(), -1);
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        for c in cars {
            if c.user_id <= 0 || c.idx == me || c.idx >= t.cars.len() {
                continue;
            }
            let tel = &t.cars[c.idx];
            let p = self.opponents.entry(c.user_id).or_default();
            if self.seen.insert(c.user_id) {
                p.sessions += 1;
                p.name = c.name.clone();
                p.last = now;
                self.dirty = true;
            }
            // Laps they drove, and going off track (from on it).
            if self.completed[c.idx] >= 0 && tel.lap_completed > self.completed[c.idx] {
                p.laps += (tel.lap_completed - self.completed[c.idx]).min(3) as u32;
                self.dirty = true;
            }
            self.completed[c.idx] = tel.lap_completed;
            if self.surface[c.idx] == surface::ON_TRACK && tel.surface == surface::OFF_TRACK {
                p.offtracks += 1;
                let slice = ((tel.pct.rem_euclid(1.0)) * 100.0) as usize;
                if let Some(v) = self.risk.offtracks.get_mut(slice.min(99)) {
                    *v += 1;
                }
                self.dirty = true;
            }
            self.surface[c.idx] = tel.surface;
        }
        // A new dive on you: counted once per event.
        if dive != self.dive_from {
            if let Some(d) = dive {
                if let Some(c) = cars.iter().find(|c| c.idx == d && c.user_id > 0) {
                    self.opponents.entry(c.user_id).or_default().dives += 1;
                    self.dirty = true;
                }
            }
            self.dive_from = dive;
        }
        // Your incidents: where, and who was close.
        if t.incidents > self.my_incidents {
            let nearest = cars.iter().filter(|c| c.idx != me && c.gap.is_some_and(|g| g.abs() <= 1.0)).min_by(|a, b| a.gap.unwrap_or(9.0).abs().total_cmp(&b.gap.unwrap_or(9.0).abs())).map(|c| c.idx);
            let added = t.incidents - self.my_incidents;
            match self.building.as_mut() {
                // More points within moments of the last: the same event, raised.
                Some((b, at)) if t.session_time - *at < 2.0 => {
                    b.points += added;
                    b.total = t.incidents;
                    b.with = b.with.or(nearest);
                    b.off_track |= t.cars.get(me).is_some_and(|m| m.surface == surface::OFF_TRACK);
                    *at = t.session_time;
                }
                _ => {
                    if let Some((b, _)) = self.building.take() {
                        self.last_incident = Some(b);
                    }
                    let n = self.last_incident.map_or(0, |i| i.n) + 1;
                    self.building = Some((
                        MyIncident {
                            n,
                            points: added,
                            total: t.incidents,
                            with: nearest,
                            pct: t.cars.get(me).map_or(0.0, |m| m.pct),
                            off_track: t.cars.get(me).is_some_and(|m| m.surface == surface::OFF_TRACK),
                        },
                        t.session_time,
                    ));
                    // Where it went wrong, and who was close: once per event.
                    if let Some(m) = t.cars.get(me) {
                        let slice = ((m.pct.rem_euclid(1.0)) * 100.0) as usize;
                        if let Some(v) = self.risk.mine.get_mut(slice.min(99)) {
                            *v += 1;
                        }
                    }
                    for c in cars.iter().filter(|c| c.user_id > 0 && c.idx != me && c.gap.is_some_and(|g| g.abs() <= 1.0)) {
                        self.opponents.entry(c.user_id).or_default().incidents_near += 1;
                    }
                }
            }
            self.dirty = true;
        }
        self.my_incidents = t.incidents;
        // Settled (no more points for 2 s): told.
        if self.building.as_ref().is_some_and(|(_, at)| t.session_time - *at >= 2.0 || t.session_time < *at) {
            self.last_incident = self.building.take().map(|(b, _)| b);
        }
        if self.dirty && (t.session_time - self.saved_at).abs() > 60.0 {
            self.saved_at = t.session_time;
            self.save();
        }
    }

    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let Some(dir) = self.dir.as_ref() else { return };
        let _ = std::fs::create_dir_all(dir.join("risk"));
        let _ = std::fs::write(dir.join("opponents.json"), serde_json::to_vec(&self.opponents).unwrap_or_default());
        if self.risk_track > 0 {
            let _ = std::fs::write(dir.join("risk").join(format!("{}.json", self.risk_track)), serde_json::to_vec(&self.risk).unwrap_or_default());
        }
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CarTel;

    #[test]
    fn remembers_who_goes_off_and_who_dives_and_where_it_goes_wrong() {
        let mut t = Telemetry { cars: vec![CarTel { surface: surface::ON_TRACK, pct: 0.2, lap_completed: 1, ..Default::default() }; 3], ..Default::default() };
        let cars = |gap: f32| vec![CarNow { idx: 1, user_id: 42, name: "Max Dunlop".into(), gap: Some(gap) }, CarNow { idx: 2, user_id: 7, name: "Kenji Arai".into(), gap: Some(5.0) }];
        let mut m = Memory::load(None);
        m.update(&t, (1, 0), 9, &cars(0.5), 0, None);
        // Car 1 goes off at 41% of the lap and dives on you; you pick up an incident with it close.
        t.cars[1].surface = surface::OFF_TRACK;
        t.cars[1].pct = 0.415;
        t.incidents = 1;
        t.session_time = 10.0;
        m.update(&t, (1, 0), 9, &cars(0.5), 0, Some(1));
        // Raised to 2x a moment later (loss of control): still one incident, told once settled.
        t.incidents = 2;
        t.session_time = 10.5;
        m.update(&t, (1, 0), 9, &cars(0.5), 0, Some(1));
        assert!(m.last_incident.is_none(), "not told while it may still change");
        t.session_time = 13.0;
        t.cars[1].surface = surface::ON_TRACK;
        t.cars[1].lap_completed = 3;
        m.update(&t, (1, 0), 9, &cars(0.5), 0, Some(1));
        let p = m.profile(42).unwrap();
        assert_eq!((p.sessions, p.offtracks, p.dives, p.incidents_near, p.laps), (1, 1, 1, 1, 2));
        assert_eq!(m.profile(7).unwrap().incidents_near, 0, "5 s away");
        assert_eq!(m.risk.offtracks[41], 1);
        assert_eq!(m.risk.mine[20], 1);
        let inc = m.last_incident.unwrap();
        assert_eq!((inc.n, inc.points, inc.total, inc.with), (1, 2, 2, Some(1)), "one 2x, car 1 was 0.5 s away");
        let hot = m.risk.hot(3);
        assert!((hot[0].0 - 0.205).abs() < 0.01, "your incident counts most: {hot:?}");
        // Enough laps and events: notes.
        let p = Profile { dives: 3, incidents_near: 2, laps: 20, offtracks: 5, ..Default::default() };
        assert_eq!(p.notes().len(), 3);
    }
}
