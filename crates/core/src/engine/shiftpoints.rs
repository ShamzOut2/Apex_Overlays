//! The best rpm to change up in each gear, learned from the player's own driving: at full
//! throttle, in a straight line, how hard the car pulls at each rpm in each gear, and each
//! gear's ratio (speed per rpm). At any speed the car could be in this gear or the next: the
//! best change is where the next gear would pull harder than this one. No data from anywhere
//! but the car's own telemetry.

use crate::model::Telemetry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Rpm per bin of the pull measured.
const BIN: f32 = 100.0;
/// Readings a bin needs before it counts.
const MIN_SAMPLES: u32 = 6;
/// Ratio readings kept per gear (the middle one is used).
const RATIOS: usize = 240;
/// Gears learned (1..).
const GEARS: usize = 10;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Gear {
    /// Speed (m/s) per rpm, recent readings.
    pub ratios: Vec<f32>,
    /// Rpm bin → (sum of the pull in m/s², readings).
    pub pull: BTreeMap<u32, (f32, u32)>,
}

impl Gear {
    fn ratio(&self) -> Option<f32> {
        if self.ratios.len() < 30 {
            return None;
        }
        let mut v = self.ratios.clone();
        v.sort_by(f32::total_cmp);
        Some(v[v.len() / 2])
    }

    /// The pull at `rpm` (m/s²), from the bins either side (none outside what was driven).
    fn pull_at(&self, rpm: f32) -> Option<f32> {
        let at = |b: u32| self.pull.get(&b).filter(|(_, n)| *n >= MIN_SAMPLES).map(|(s, n)| s / *n as f32);
        let x = rpm / BIN - 0.5;
        let lo = x.floor().max(0.0) as u32;
        match (at(lo), at(lo + 1)) {
            (Some(a), Some(b)) => Some(a + (b - a) * (x - lo as f32).clamp(0.0, 1.0)),
            (Some(a), None) | (None, Some(a)) if (x - x.round()).abs() < 0.5 => Some(a),
            _ => None,
        }
    }

    /// The rpm range driven at full throttle with enough readings.
    fn range(&self) -> Option<(f32, f32)> {
        let bins: Vec<u32> = self.pull.iter().filter(|(_, (_, n))| *n >= MIN_SAMPLES).map(|(b, _)| *b).collect();
        Some(((*bins.first()? as f32 + 0.5) * BIN, (*bins.last()? as f32 + 0.5) * BIN))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Car {
    pub gears: Vec<Gear>,
}

impl Car {
    /// The best rpm to change up from `gear` (1..), once both it and the next gear are known.
    pub fn shift_rpm(&self, gear: i32) -> Option<f32> {
        let g = usize::try_from(gear).ok().filter(|g| *g >= 1)?;
        let (this, next) = (self.gears.get(g - 1)?, self.gears.get(g)?);
        let (r1, r2) = (this.ratio()?, next.ratio()?);
        if r2 <= r1 {
            return None;
        }
        let (lo, hi) = this.range()?;
        let (lo2, _) = next.range()?;
        // From the lowest rpm where the next gear would have been driven too: the first rpm
        // where the next gear pulls at least as hard (at the same speed, its lower rpm).
        let start = lo.max(lo2 * r2 / r1);
        let mut rpm = start;
        let mut seen = false;
        while rpm <= hi {
            if let (Some(a), Some(b)) = (this.pull_at(rpm), next.pull_at(rpm * r1 / r2)) {
                seen = true;
                if b >= a {
                    return Some((rpm / 10.0).round() * 10.0);
                }
            }
            rpm += BIN / 2.0;
        }
        // This gear pulls harder all the way: change at the top of what was driven (the limiter).
        seen.then_some((hi / 10.0).round() * 10.0)
    }
}

/// The learned cars, kept in a file.
#[derive(Debug, Default)]
pub struct ShiftPoints {
    file: Option<PathBuf>,
    cars: BTreeMap<String, Car>,
    car: String,
    /// The gear held since (session time), so a change's lurch is left out.
    held: (i32, f64),
    dirty: u32,
    /// The best change-up rpm of each gear of the car now (index 0: 1st), worked out again
    /// about once a second while learning.
    table: Vec<Option<f32>>,
    learned_at: u32,
}

impl ShiftPoints {
    pub fn load(file: Option<PathBuf>) -> Self {
        let cars = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { file, cars, car: String::new(), held: (0, 0.0), dirty: 0, table: vec![], learned_at: 0 }
    }

    fn save(&mut self) {
        self.dirty = 0;
        if let Some(f) = &self.file {
            if let Ok(s) = serde_json::to_vec(&self.cars) {
                let _ = std::fs::write(f, s);
            }
        }
    }

    /// The car learned for (its path, e.g. "mx5 mx52016"); "" for none.
    pub fn car(&self) -> Option<&Car> {
        self.cars.get(&self.car)
    }

    /// The best rpm to change up in `gear` for the car driven now, once learned.
    pub fn shift_rpm(&self, gear: i32) -> Option<f32> {
        self.car()?.shift_rpm(gear)
    }

    /// The best change-up rpm of each gear (index 0: 1st) for the car now, as last worked out.
    pub fn table(&self) -> &[Option<f32>] {
        &self.table
    }

    fn relearn(&mut self) {
        self.table = self.car().map(|c| (1..=c.gears.len() as i32).map(|g| c.shift_rpm(g)).collect()).unwrap_or_default();
        while self.table.last() == Some(&None) {
            self.table.pop();
        }
    }

    /// One telemetry update of the player's car (`car`: its path).
    pub fn update(&mut self, t: &Telemetry, car: &str) {
        if car != self.car {
            if self.dirty > 0 {
                self.save();
            }
            self.car = car.to_string();
            self.relearn();
        }
        if car.is_empty() {
            return;
        }
        let now = t.session_time;
        if t.gear != self.held.0 {
            self.held = (t.gear, now);
        }
        // Full throttle, clutch home, no brake, in a straight line, settled in a forward gear.
        let ok = t.is_on_track
            && !t.on_pit_road
            && !t.is_replay_playing
            && t.gear >= 1
            && (t.gear as usize) <= GEARS
            && t.throttle > 0.97
            && t.brake < 0.02
            && t.clutch < 0.05
            && t.speed > 8.0
            && t.rpm > 1000.0
            && t.lat_accel.abs() < 4.0
            && now - self.held.1 > 0.4;
        if !ok {
            return;
        }
        let g = t.gear as usize;
        let entry = self.cars.entry(car.to_string()).or_default();
        if entry.gears.len() < g {
            entry.gears.resize(g, Gear::default());
        }
        let gear = &mut entry.gears[g - 1];
        let ratio = t.speed / t.rpm;
        // Wheelspin (or a slipping clutch): the speed no longer follows the rpm; left out.
        if let Some(r) = gear.ratio() {
            if (ratio / r - 1.0).abs() > 0.03 {
                return;
            }
        }
        gear.ratios.push(ratio);
        if gear.ratios.len() > RATIOS {
            gear.ratios.remove(0);
        }
        let bin = (t.rpm / BIN) as u32;
        let e = gear.pull.entry(bin).or_insert((0.0, 0));
        // Capped, so a car learned over many laps still follows a change (an engine map).
        if e.1 >= 400 {
            e.0 *= 399.0 / 400.0;
            e.1 = 399;
        }
        e.0 += t.long_accel;
        e.1 += 1;
        self.dirty += 1;
        self.learned_at += 1;
        if self.learned_at >= 60 {
            self.learned_at = 0;
            self.relearn();
        }
        if self.dirty >= 600 {
            self.save();
        }
    }
}

impl Drop for ShiftPoints {
    fn drop(&mut self) {
        if self.dirty > 0 {
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car whose engine pulls hardest at 6000 rpm and falls away above it, with gears 1.5
    /// times apart: the best change is well above the peak (the next gear lands lower on the
    /// curve), where torque(r) = torque(r / 1.5) / 1.5: about 7630 rpm, short of the limiter.
    #[test]
    fn learns_where_the_next_gear_pulls_harder() {
        let mut sp = ShiftPoints::default();
        let torque = |rpm: f32| 1.0 - ((rpm - 6000.0) / 2500.0).powi(2);
        let ratio = |g: i32| 0.0035 * 1.5f32.powi(g - 1);
        let mut t = Telemetry { is_on_track: true, throttle: 1.0, ..Default::default() };
        let mut time = 0.0;
        for g in 1..=3 {
            for i in 0..3000 {
                let rpm = 3000.0 + (i % 500) as f32 * 10.0;
                time += 1.0 / 60.0;
                t.session_time = time;
                t.gear = g;
                t.rpm = rpm;
                t.speed = rpm * ratio(g);
                // The pull: the engine's torque through the gear (shorter gear, more pull).
                t.long_accel = 12.0 * torque(rpm) / ratio(g) * 0.0035;
                if i == 0 {
                    // Settle in the gear first.
                    sp.update(&t, "car");
                    time += 1.0;
                    t.session_time = time;
                }
                sp.update(&t, "car");
            }
        }
        let at = sp.shift_rpm(1).expect("learned");
        assert!((7500.0..7760.0).contains(&at), "{at}");
        assert!((7500.0..7760.0).contains(&sp.shift_rpm(2).unwrap()), "the same in every gear here");
        assert_eq!(sp.shift_rpm(3), None, "no gear above to compare with");
        // Not enough data on a gear: nothing.
        assert_eq!(ShiftPoints::default().shift_rpm(1), None);
    }

    #[test]
    fn leaves_out_wheelspin_and_part_throttle() {
        let mut sp = ShiftPoints::default();
        let mut t = Telemetry { is_on_track: true, throttle: 0.5, gear: 2, rpm: 5000.0, speed: 30.0, session_time: 10.0, ..Default::default() };
        sp.update(&t, "car");
        t.session_time = 11.0;
        sp.update(&t, "car");
        assert!(sp.car().is_none_or(|c| c.gears.iter().all(|g| g.pull.is_empty())));
    }
}
