//! What the rival, sector compare, stint and bookmark features follow through a session:
//! every car's sector times, the gap to every car each time you cross the line, your stints
//! and who drove them, and moments you bookmarked to watch again.

use serde::Serialize;
use std::collections::VecDeque;

/// One car's sector times: the lap under way and the last full lap.
#[derive(Debug, Clone, Default)]
pub struct CarSectors {
    k: Option<usize>,
    entered: f64,
    prev_pct: f32,
    clean: bool,
    pub current: Vec<Option<f32>>,
    pub last: Vec<Option<f32>>,
    /// Its best time in each sector this session (clean sectors only).
    pub best: Vec<Option<f32>>,
}

/// Every car's sector times, from where they are on the lap.
#[derive(Debug, Default)]
pub struct SectorTimes {
    starts: Vec<f32>,
    pub cars: Vec<CarSectors>,
}

impl SectorTimes {
    /// `starts`: sector start lap fractions (beginning with 0); `cars`: (in world and on track,
    /// on pit road, lap fraction) per car.
    pub fn update(&mut self, starts: &[f32], now: f64, cars: &[(bool, bool, f32)]) {
        let starts: Vec<f32> = if starts.is_empty() { vec![0.0] } else { starts.to_vec() };
        if starts != self.starts || self.cars.len() != cars.len() {
            self.starts = starts;
            self.cars = vec![CarSectors::default(); cars.len()];
        }
        let n = self.starts.len();
        for (c, &(running, pit, pct)) in self.cars.iter_mut().zip(cars) {
            if c.current.len() != n {
                c.current = vec![None; n];
                c.last = vec![None; n];
                c.best = vec![None; n];
            }
            if !running || !(0.0..1.0).contains(&pct) {
                c.k = None;
                continue;
            }
            let k = self.starts.partition_point(|&s| s <= pct).saturating_sub(1);
            match c.k {
                None => {
                    // Picked up mid-sector: its first sector is not timed.
                    c.k = Some(k);
                    c.entered = now;
                    c.clean = false;
                }
                Some(was) if was != k => {
                    let step = (pct - c.prev_pct + 1.5).rem_euclid(1.0) - 0.5;
                    let next = (was + 1) % n;
                    if k == next && step > 0.0 {
                        if c.clean {
                            let time = (now - c.entered) as f32;
                            c.current[was] = Some(time);
                            if c.best[was].is_none_or(|b| time < b) {
                                c.best[was] = Some(time);
                            }
                        }
                        if k == 0 {
                            // Over the line: the lap is done.
                            c.last = std::mem::replace(&mut c.current, vec![None; n]);
                        }
                    } else {
                        // Reset, tow or backwards: start again from here.
                        if k == 0 || k < was {
                            c.current = vec![None; n];
                        }
                    }
                    c.k = Some(k);
                    c.entered = now;
                    c.clean = !pit && k == next;
                }
                _ => {}
            }
            if pit {
                c.clean = false;
            }
            c.prev_pct = pct;
        }
    }
}

/// The gap to every car each time you crossed the line: `(your lap, seconds ahead of you per car)`.
#[derive(Debug, Default)]
pub struct GapHistory {
    pub laps: VecDeque<(i32, Vec<Option<f32>>)>,
}

impl GapHistory {
    pub fn push(&mut self, lap: i32, gaps: Vec<Option<f32>>) {
        if self.laps.back().is_some_and(|(l, _)| *l == lap) {
            return;
        }
        self.laps.push_back((lap, gaps));
        if self.laps.len() > 200 {
            self.laps.pop_front();
        }
    }

    /// One car's gap at each of your laps (the last `n`).
    pub fn of(&self, idx: usize, n: usize) -> Vec<[f32; 2]> {
        let v: Vec<[f32; 2]> = self.laps.iter().filter_map(|(l, g)| g.get(idx).copied().flatten().map(|g| [*l as f32, (g * 100.0).round() / 100.0])).collect();
        v[v.len().saturating_sub(n)..].to_vec()
    }
}

/// One driver's share of your car (team races).
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DriverTime {
    pub user_id: i64,
    pub name: String,
    pub secs: f32,
    pub laps: i32,
}

/// Your stints and who drove the car.
#[derive(Debug, Default)]
pub struct Stints {
    pub stint_start: Option<f64>,
    pub stint_laps: i32,
    stint_lap_times: Vec<f32>,
    pub stint_number: i32,
    on_pit: bool,
    last_lap_seen: f32,
    prev_t: f64,
    pub drivers: Vec<DriverTime>,
}

impl Stints {
    /// `driving`: on track and moving (not in the garage or the box); `last_lap`: the car's
    /// last lap time (a new one: a lap done).
    pub fn update(&mut self, now: f64, on_track: bool, on_pit: bool, driver: Option<(i64, &str)>, last_lap: f32, completed: bool) {
        let dt = (now - self.prev_t).clamp(0.0, 0.5) as f32;
        self.prev_t = now;
        // A stint starts as you leave the pit lane (or are first seen on track).
        if on_track && !on_pit && (self.on_pit || self.stint_start.is_none()) {
            self.stint_start = Some(now);
            self.stint_laps = 0;
            self.stint_lap_times.clear();
            self.stint_number += 1;
        }
        self.on_pit = on_pit || !on_track;
        if let Some((id, name)) = driver.filter(|_| on_track) {
            let d = match self.drivers.iter_mut().position(|d| d.user_id == id) {
                Some(i) => &mut self.drivers[i],
                None => {
                    self.drivers.push(DriverTime { user_id: id, name: name.to_string(), secs: 0.0, laps: 0 });
                    self.drivers.last_mut().unwrap()
                }
            };
            d.secs += dt;
            if completed {
                d.laps += 1;
            }
        }
        if completed && on_track {
            self.stint_laps += 1;
            if last_lap > 0.0 && (last_lap - self.last_lap_seen).abs() > 1e-3 {
                self.stint_lap_times.push(last_lap);
            }
        }
        self.last_lap_seen = last_lap;
    }

    /// Average of the stint's laps (out lap and slow laps left out: within 107% of the best).
    pub fn stint_avg(&self) -> Option<f32> {
        let best = self.stint_lap_times.iter().copied().fold(f32::MAX, f32::min);
        let v: Vec<f32> = self.stint_lap_times.iter().copied().filter(|t| *t <= best * 1.07).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
    }
}

/// A moment marked to watch again.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: u32,
    pub session_num: i32,
    pub session_time: f64,
    pub lap: i32,
    /// Where on the lap ("T5", a corner's name, or "S2").
    pub place: String,
    /// The car being watched, and its number.
    pub car: usize,
    pub number: String,
}

#[derive(Debug, Default)]
pub struct Bookmarks {
    pub list: Vec<Bookmark>,
    next: u32,
    pub revision: u64,
}

impl Bookmarks {
    pub fn add(&mut self, mut b: Bookmark) {
        self.next += 1;
        b.id = self.next;
        self.list.push(b);
        if self.list.len() > 200 {
            self.list.remove(0);
        }
        self.revision += 1;
    }

    pub fn remove(&mut self, id: u32) {
        self.list.retain(|b| b.id != id);
        self.revision += 1;
    }

    pub fn clear(&mut self) {
        self.list.clear();
        self.revision += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sector_times_of_every_car() {
        let mut s = SectorTimes::default();
        let starts = [0.0, 0.3, 0.7];
        // One car, a lap of 100 s at an even pace, starting just before the line.
        let mut t = 0.0;
        let mut pct = 0.95f32;
        while t < 210.0 {
            s.update(&starts, t, &[(true, false, pct)]);
            t += 0.1;
            pct = (pct + 0.001).rem_euclid(1.0);
        }
        let last = &s.cars[0].last;
        assert!(last.iter().all(|v| v.is_some()), "{last:?}");
        assert!((last[0].unwrap() - 30.0).abs() < 0.3 && (last[1].unwrap() - 40.0).abs() < 0.3 && (last[2].unwrap() - 30.0).abs() < 0.3, "{last:?}");
    }

    #[test]
    fn stints_and_drivers() {
        let mut s = Stints::default();
        // Driver A: 60 s on track (one lap of 59 s), then the pits, then driver B.
        let mut t = 0.0;
        for i in 0..600 {
            s.update(t, true, false, Some((1, "A")), if i >= 590 { 59.0 } else { 0.0 }, i == 590);
            t += 0.1;
        }
        for _ in 0..100 {
            s.update(t, true, true, Some((1, "A")), 59.0, false);
            t += 0.1;
        }
        for _ in 0..300 {
            s.update(t, true, false, Some((2, "B")), 59.0, false);
            t += 0.1;
        }
        assert_eq!(s.stint_number, 2);
        assert_eq!(s.drivers.len(), 2);
        assert!((s.drivers[0].secs - 70.0).abs() < 0.5 && s.drivers[0].laps == 1, "{:?}", s.drivers);
        assert!((s.drivers[1].secs - 30.0).abs() < 0.5);
        assert!((s.stint_start.unwrap() - 70.0).abs() < 0.2);
    }
}
