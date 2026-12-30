//! The best rpm to change up in each gear, learned from driving, the player's and (shared)
//! everyone's in the same car.
//!
//! At full throttle in a straight line the car's pull (its acceleration) at each rpm in each
//! gear is measured, and each gear's ratio (speed per rpm). At any speed the car could be in
//! this gear or the next: the best change is where the next gear would pull harder. Two ways
//! to that:
//! - from the player's own laps, gear by gear (exact: both gears read at the same speeds);
//! - from the engine's pull curve: the pull times the gear's speed per rpm is the same in every
//!   gear (the engine's torque, give or take the air), so a curve shared by everyone driving
//!   the car, with this player's gear ratios, gives the change for any gearing before the
//!   player has driven every gear flat out.
//!
//! The own gear-by-gear answer is used where there is one, else the curve's. Cars are kept per
//! game ("iracing:mx5 mx52016", "lmu:…"): iRacing's and Le Mans Ultimate's never mix.

use crate::model::Telemetry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Rpm per bin of the pull measured.
const BIN: f32 = 100.0;
/// Readings a bin needs before it counts.
const MIN_SAMPLES: u32 = 6;
/// Readings of the shared curve a bin needs before it counts.
const MIN_SHARED: u32 = 20;
/// Ratio readings kept per gear (the middle one is used).
const RATIOS: usize = 240;
/// Gears learned (1..).
const GEARS: usize = 10;
/// The curve is read only below this speed (m/s), where the air takes little of the pull.
const CURVE_SPEED: f32 = 45.0;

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
}

/// A curve by rpm bin: (mean, readings) from (sum, readings) bins.
fn means(bins: &BTreeMap<u32, (f32, u32)>, min: u32) -> BTreeMap<u32, f32> {
    bins.iter().filter(|(_, (_, n))| *n >= min).map(|(b, (s, n))| (*b, s / *n as f32)).collect()
}

/// The value at `rpm` from the bins either side (none outside what was read).
fn at(curve: &BTreeMap<u32, f32>, rpm: f32) -> Option<f32> {
    let x = rpm / BIN - 0.5;
    let lo = x.floor().max(0.0) as u32;
    match (curve.get(&lo), curve.get(&(lo + 1))) {
        (Some(a), Some(b)) => Some(a + (b - a) * (x - lo as f32).clamp(0.0, 1.0)),
        (Some(a), None) | (None, Some(a)) => Some(*a),
        _ => None,
    }
}

fn range(curve: &BTreeMap<u32, f32>) -> Option<(f32, f32)> {
    Some(((*curve.keys().next()? as f32 + 0.5) * BIN, (*curve.keys().last()? as f32 + 0.5) * BIN))
}

/// Where to change up, given the pull of this gear and the next as functions of the rpm, the
/// rpm range of this gear and the lowest of the next, and the gears' speed per rpm.
///
/// Just above the highest rpm where this gear still clearly pulls harder than the next would
/// at the same speed. Not the first rpm where the next pulls as hard: in the low gears of a
/// car with a lot of power the tyres, not the engine, set the pull (traction control keeps the
/// wheelspin too small to be left out), so both gears read the same until well up the range,
/// and changing there would be thousands of rpm early. Where the two pull the same all the way
/// it makes no difference to the pull, and the gear is held to the top of what was read.
fn crossing(this: impl Fn(f32) -> Option<f32>, next: impl Fn(f32) -> Option<f32>, (lo, hi): (f32, f32), lo2: f32, r1: f32, r2: f32) -> Option<f32> {
    if r2 <= r1 {
        return None;
    }
    /// How much harder a gear must pull to count as clearly better (noise is a percent or so).
    const CLEAR: f32 = 1.02;
    // From the lowest rpm where the next gear would have been read too.
    let mut rpm = lo.max(lo2 * r2 / r1);
    let (mut this_better, mut next_better, mut seen) = (None::<f32>, None::<f32>, false);
    while rpm <= hi {
        if let (Some(a), Some(b)) = (this(rpm), next(rpm * r1 / r2)) {
            seen = true;
            if a > b * CLEAR {
                this_better = Some(rpm);
            } else if b > a * CLEAR && next_better.is_none() {
                next_better = Some(rpm);
            }
        }
        rpm += BIN / 2.0;
    }
    let at = match (this_better, next_better) {
        (Some(t), _) => (t + BIN / 2.0).min(hi),
        (None, Some(n)) => n,
        (None, None) => hi,
    };
    seen.then_some((at / 10.0).round() * 10.0)
}

/// A table of change-up rpms checked against an anchor: the game's own shift-light rpm for the
/// car (0 when it has none), else the middle of the table. A gear whose learned point is far
/// below it (a curve still thin there, or the tyres' grip read as the engine's) uses it instead.
pub fn checked(table: &[Option<f32>], game_shift: f32) -> Vec<Option<f32>> {
    let mut known: Vec<f32> = table.iter().flatten().copied().collect();
    known.sort_by(f32::total_cmp);
    let middle = known.get(known.len() / 2).copied();
    let anchor = if game_shift > 0.0 { Some(game_shift) } else { middle };
    table.iter().map(|v| v.map(|v| anchor.filter(|a| v < a * 0.85).unwrap_or(v))).collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Car {
    pub gears: Vec<Gear>,
    /// The engine's pull curve from the player's own laps: rpm bin → (sum, readings) of the
    /// pull times the gear's speed per rpm.
    #[serde(default)]
    pub curve: BTreeMap<u32, (f32, u32)>,
}

impl Car {
    /// The best rpm to change up from `gear` (1..) from the player's own laps in both gears.
    pub fn shift_rpm(&self, gear: i32) -> Option<f32> {
        let g = usize::try_from(gear).ok().filter(|g| *g >= 1)?;
        let (this, next) = (self.gears.get(g - 1)?, self.gears.get(g)?);
        let (r1, r2) = (this.ratio()?, next.ratio()?);
        let (a, b) = (means(&this.pull, MIN_SAMPLES), means(&next.pull, MIN_SAMPLES));
        crossing(|r| at(&a, r), |r| at(&b, r), range(&a)?, range(&b)?.0, r1, r2)
    }

    /// The best rpm to change up from `gear` from the engine's pull curve (`curve`: the
    /// player's own and the shared one together) and the player's gear ratios.
    pub fn shift_rpm_from_curve(&self, gear: i32, curve: &BTreeMap<u32, f32>) -> Option<f32> {
        let g = usize::try_from(gear).ok().filter(|g| *g >= 1)?;
        let (r1, r2) = (self.gears.get(g - 1)?.ratio()?, self.gears.get(g)?.ratio()?);
        let span = range(curve)?;
        // The pull in a gear: the engine's (the curve) over the gear's speed per rpm.
        crossing(|r| Some(at(curve, r)? / r1), |r| Some(at(curve, r)? / r2), span, span.0, r1, r2)
    }
}

/// The learned cars, kept in a file.
#[derive(Debug, Default)]
pub struct ShiftPoints {
    file: Option<PathBuf>,
    cars: BTreeMap<String, Car>,
    /// "game:car path" of the car now ("" for none).
    car: String,
    /// The gear held since (session time), so a change's lurch is left out.
    held: (i32, f64),
    dirty: u32,
    /// The best change-up rpm of each gear of the car now (index 0: 1st), worked out again
    /// about once a second while learning.
    table: Vec<Option<f32>>,
    learned_at: u32,
    /// The curve readings not yet shared: rpm bin → (sum, readings).
    unsent: BTreeMap<u32, (f32, u32)>,
    /// The shared curve of the car now: rpm bin → (mean, readings).
    shared: BTreeMap<u32, (f32, u32)>,
}

impl ShiftPoints {
    pub fn load(file: Option<PathBuf>) -> Self {
        let cars = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut sp = Self::empty();
        sp.file = file;
        sp.cars = cars;
        sp
    }

    fn empty() -> Self {
        Self {
            file: None,
            cars: BTreeMap::new(),
            car: String::new(),
            held: (0, 0.0),
            dirty: 0,
            table: vec![],
            learned_at: 0,
            unsent: BTreeMap::new(),
            shared: BTreeMap::new(),
        }
    }

    fn save(&mut self) {
        self.dirty = 0;
        if let Some(f) = &self.file {
            if let Ok(s) = serde_json::to_vec(&self.cars) {
                let _ = std::fs::write(f, s);
            }
        }
    }

    /// The car now, as learned ("game:car path").
    pub fn car(&self) -> Option<&Car> {
        self.cars.get(&self.car)
    }

    /// The car now: (game, car path), empty when none.
    pub fn car_now(&self) -> (&str, &str) {
        self.car.split_once(':').unwrap_or(("", ""))
    }

    /// The engine's pull curve for the car now: the player's own readings and the shared ones
    /// together, by how many readings each has.
    fn curve(&self) -> BTreeMap<u32, f32> {
        let mut all: BTreeMap<u32, (f32, u32)> = self.car().map(|c| c.curve.clone()).unwrap_or_default();
        for (b, (mean, n)) in &self.shared {
            if *n >= MIN_SHARED {
                let e = all.entry(*b).or_insert((0.0, 0));
                e.0 += mean * *n as f32;
                e.1 += n;
            }
        }
        means(&all, MIN_SAMPLES)
    }

    /// The best rpm to change up in `gear` for the car now: the player's own gear-by-gear
    /// answer, else the engine's curve's with the player's gearing.
    pub fn shift_rpm(&self, gear: i32) -> Option<f32> {
        let car = self.car()?;
        car.shift_rpm(gear).or_else(|| car.shift_rpm_from_curve(gear, &self.curve()))
    }

    /// The best change-up rpm of each gear (index 0: 1st) for the car now, as last worked out.
    pub fn table(&self) -> &[Option<f32>] {
        &self.table
    }

    fn relearn(&mut self) {
        let gears = self.car().map_or(0, |c| c.gears.len());
        self.table = (1..=gears as i32).map(|g| self.shift_rpm(g)).collect();
        while self.table.last() == Some(&None) {
            self.table.pop();
        }
    }

    /// The curve readings to share since last taken: rpm bin, sum, readings.
    pub fn take_unsent(&mut self) -> Vec<(u32, f32, u32)> {
        std::mem::take(&mut self.unsent).into_iter().map(|(b, (s, n))| (b, s, n)).collect()
    }

    /// Whether a shared curve is in use for the car now.
    pub fn has_shared(&self) -> bool {
        !self.shared.is_empty()
    }

    /// The shared curve for a car (as downloaded): used when it is the car now.
    pub fn set_shared(&mut self, game: &str, car: &str, bins: &[(u32, f32, u32)]) {
        if self.car_now() == (game, car) {
            self.shared = bins.iter().map(|(b, m, n)| (*b, (*m, *n))).collect();
            self.relearn();
        }
    }

    /// One telemetry update of the player's car (`game`: "iracing" or "lmu"; `car`: its path).
    pub fn update(&mut self, t: &Telemetry, game: &str, car: &str) {
        let key = if car.is_empty() { String::new() } else { format!("{game}:{car}") };
        if key != self.car {
            if self.dirty > 0 {
                self.save();
            }
            self.car = key;
            self.unsent.clear();
            self.shared.clear();
            self.relearn();
        }
        if car.is_empty() {
            return;
        }
        let now = t.session_time;
        if t.gear != self.held.0 {
            self.held = (t.gear, now);
        }
        // Settled in a forward gear, clutch home, on track, not braking hard.
        let settled = t.is_on_track
            && !t.on_pit_road
            && !t.is_replay_playing
            && t.gear >= 1
            && (t.gear as usize) <= GEARS
            && t.clutch < 0.05
            && t.brake < 0.05
            && t.speed > 8.0
            && t.rpm > 1000.0
            && t.lat_accel.abs() < 6.0
            && now - self.held.1 > 0.4;
        if !settled {
            return;
        }
        let g = t.gear as usize;
        let key = self.car.clone();
        let entry = self.cars.entry(key).or_default();
        if entry.gears.len() < g {
            entry.gears.resize(g, Gear::default());
        }
        let gear = &mut entry.gears[g - 1];
        let ratio = t.speed / t.rpm;
        // Wheelspin (or a slipping clutch): the speed no longer follows the rpm; left out.
        let known = gear.ratio();
        if known.is_some_and(|r| (ratio / r - 1.0).abs() > 0.03) {
            return;
        }
        // The gear's ratio: from any steady driving (off the throttle too), so it is known in a lap.
        gear.ratios.push(ratio);
        if gear.ratios.len() > RATIOS {
            gear.ratios.remove(0);
        }
        // The pull: full throttle, no brake, in a straight line.
        if t.throttle > 0.97 && t.brake < 0.02 && t.lat_accel.abs() < 4.0 {
            let bin = (t.rpm / BIN) as u32;
            let e = gear.pull.entry(bin).or_insert((0.0, 0));
            // Capped, so a car learned over many laps still follows a change (an engine map).
            if e.1 >= 400 {
                e.0 *= 399.0 / 400.0;
                e.1 = 399;
            }
            e.0 += t.long_accel;
            e.1 += 1;
            // The engine's curve: the pull times the gear's speed per rpm, where the air takes little.
            if let Some(r) = known.filter(|_| t.speed < CURVE_SPEED && t.long_accel > 0.0) {
                let v = t.long_accel * r;
                let c = entry.curve.entry(bin).or_insert((0.0, 0));
                if c.1 >= 1000 {
                    c.0 *= 999.0 / 1000.0;
                    c.1 = 999;
                }
                c.0 += v;
                c.1 += 1;
                let u = self.unsent.entry(bin).or_insert((0.0, 0));
                u.0 += v;
                u.1 += 1;
            }
            self.dirty += 1;
        }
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

    /// An engine that pulls hardest at 6000 rpm and falls away above it.
    fn torque(rpm: f32) -> f32 {
        1.0 - ((rpm - 6000.0) / 2500.0).powi(2)
    }
    /// Gears 1.5 times apart.
    fn ratio(g: i32) -> f32 {
        0.0035 * 1.5f32.powi(g - 1)
    }

    /// Drives `gears` flat out through the rev range.
    fn drive(sp: &mut ShiftPoints, game: &str, car: &str, gears: std::ops::RangeInclusive<i32>) {
        let mut t = Telemetry { is_on_track: true, throttle: 1.0, ..Default::default() };
        let mut time = 0.0;
        for g in gears {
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
                    sp.update(&t, game, car);
                    time += 1.0;
                    t.session_time = time;
                }
                sp.update(&t, game, car);
            }
        }
    }

    /// The best change is above the peak (the next gear lands lower on the curve), where
    /// torque(r) = torque(r / 1.5) / 1.5: about 7630 rpm, short of the limiter.
    #[test]
    fn learns_where_the_next_gear_pulls_harder() {
        let mut sp = ShiftPoints::empty();
        drive(&mut sp, "iracing", "car", 1..=3);
        let at = sp.shift_rpm(1).expect("learned");
        assert!((7500.0..7760.0).contains(&at), "{at}");
        assert!((7500.0..7760.0).contains(&sp.shift_rpm(2).unwrap()), "the same in every gear here");
        assert_eq!(sp.shift_rpm(3), None, "no gear above to compare with");
        assert_eq!(ShiftPoints::empty().shift_rpm(1), None);
    }

    /// The engine's curve from one driver (shared), with another's gearing, gives the change
    /// before the second has driven both gears flat out.
    #[test]
    fn the_shared_curve_gives_the_change_for_other_gearing() {
        let mut a = ShiftPoints::empty();
        drive(&mut a, "iracing", "car", 1..=3);
        let shared: Vec<(u32, f32, u32)> = a.take_unsent().into_iter().map(|(b, s, n)| (b, s / n as f32, n)).collect();
        assert!(shared.len() > 20, "the curve was read: {}", shared.len());
        // The second driver: gears known (from steady driving) but only 1st driven flat out.
        let mut b = ShiftPoints::empty();
        let mut t = Telemetry { is_on_track: true, throttle: 0.3, ..Default::default() };
        let mut time = 0.0;
        for g in 1..=3 {
            for i in 0..100 {
                time += 0.1;
                t.session_time = time + if i == 0 { 1.0 } else { 0.0 };
                t.gear = g;
                t.rpm = 5000.0;
                t.speed = 5000.0 * ratio(g);
                b.update(&t, "iracing", "car");
            }
        }
        assert_eq!(b.shift_rpm(1), None, "nothing to go on yet");
        b.set_shared("iracing", "car", &shared);
        let at = b.shift_rpm(1).expect("from the shared curve");
        assert!((7400.0..7800.0).contains(&at), "{at}");
        // Another game's car of the same name is not this one.
        let mut c = ShiftPoints::empty();
        c.update(&t, "lmu", "car");
        c.set_shared("iracing", "car", &shared);
        assert!(c.shared.is_empty());
    }

    #[test]
    fn a_gear_held_back_by_grip_is_not_changed_early() {
        // Both gears pull 9 m/s² (the tyres' limit) until the engine runs out of breath in this
        // gear at 7,200 rpm: the change is up there, not where the two first read the same.
        let grip = |rpm: f32| if rpm < 7200.0 { 9.0 } else { 9.0 - (rpm - 7200.0) / 100.0 };
        let next = |rpm: f32| if rpm < 6200.0 { 9.0 } else { 9.0 - (rpm - 6200.0) / 150.0 };
        let r1 = 0.010;
        let r2 = 0.0125;
        let at = crossing(|r| Some(grip(r)), |r| Some(next(r)), (3000.0, 8000.0), 3000.0, r1, r2).unwrap();
        assert!(at > 7000.0, "{at}");
        // Pulling the same all the way: held to the top.
        assert_eq!(crossing(|_| Some(9.0), |_| Some(9.0), (3000.0, 8000.0), 3000.0, r1, r2), Some(8000.0));
        // A point far below the car's own shift light: the light's rpm instead.
        assert_eq!(checked(&[Some(7600.0), Some(5000.0), Some(7550.0), None], 7700.0), vec![Some(7600.0), Some(7700.0), Some(7550.0), None]);
        assert_eq!(checked(&[Some(7600.0), Some(5000.0), Some(7550.0)], 0.0), vec![Some(7600.0), Some(7550.0), Some(7550.0)]);
    }

    #[test]
    fn leaves_out_wheelspin_and_part_throttle() {
        let mut sp = ShiftPoints::empty();
        let mut t = Telemetry { is_on_track: true, throttle: 0.5, gear: 2, rpm: 5000.0, speed: 30.0, session_time: 10.0, ..Default::default() };
        sp.update(&t, "iracing", "car");
        t.session_time = 11.0;
        sp.update(&t, "iracing", "car");
        assert!(sp.car().is_none_or(|c| c.gears.iter().all(|g| g.pull.is_empty())));
    }
}
