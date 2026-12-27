//! A car's own time round the lap: when it reached each point of its last clean lap. The
//! relative's gaps come from it (how long the car takes to get from where it is to where
//! another car is), on the car's real pace round this track, whatever iRacing's lap-time
//! estimates for each class say. Those estimates are fine on most tracks; on a long track
//! with several classes (the Nürburgring 24h layout) a small error in them is many seconds.

use crate::model::CarTel;

/// Points round the lap: about every 25 m on the longest tracks.
pub const BINS: usize = 1000;

#[derive(Debug, Clone, Default)]
pub struct LapProfile {
    /// The last clean lap: seconds from the line to each point, and the lap's time.
    done: Option<(Vec<f32>, f32)>,
    /// The lap being driven: seconds to each point reached so far (NaN: not yet).
    cur: Vec<f32>,
    /// When this lap began (session seconds), and where and when the car was last seen.
    start: Option<f64>,
    last: Option<(f32, f64)>,
    /// Still a clean lap: no pit lane, no jump (reset, tow), not out of the world.
    clean: bool,
}

impl LapProfile {
    /// One telemetry tick for the car. `est`: roughly what its laps take (its pace or its
    /// class's estimate), to leave out a first lap that cannot be one.
    pub fn update(&mut self, c: &CarTel, now: f64, est: f32) {
        if !c.in_world() || !(0.0..=1.0).contains(&c.pct) {
            self.clean = false;
            self.last = None;
            return;
        }
        let p = c.pct.min(0.99999);
        let Some((lp, lt)) = self.last else {
            self.last = Some((p, now));
            self.clean = false;
            return;
        };
        self.last = Some((p, now));
        if c.on_pit_road {
            self.clean = false;
        }
        let dt = now - lt;
        if dt <= 0.0 {
            return;
        }
        // Across the line: the lap just driven is kept if it was clean and whole.
        if lp > 0.9 && p < 0.1 {
            // When it crossed, between the two ticks.
            let span = (1.0 - lp) + p;
            let at = if span > 0.0 { lt + dt * ((1.0 - lp) / span) as f64 } else { now };
            if let Some(start) = self.start {
                let time = (at - start) as f32;
                // Near the car's own last clean lap once it has one; until then only far from
                // anything a lap could be (the class's estimate can be well out: the reason for
                // all this).
                let plausible = match self.done.as_ref() {
                    Some((_, prev)) => (prev * 0.6..prev * 1.6).contains(&time),
                    None => time > 5.0 && (est <= 0.0 || (est * 0.25..est * 4.0).contains(&time)),
                };
                if self.clean && plausible && self.cur.len() == BINS && self.cur.iter().all(|t| t.is_finite()) {
                    self.done = Some((std::mem::take(&mut self.cur), time));
                }
            }
            self.start = Some(at);
            self.cur = vec![f32::NAN; BINS];
            self.clean = true;
            self.fill(0.0, at, p, now);
            return;
        }
        let Some(_) = self.start else { return };
        if p < lp || p - lp > 0.05 {
            // Backwards, or a jump forward too far for one tick: not driven, so not this lap.
            self.clean = false;
            return;
        }
        self.fill(lp, lt, p, now);
    }

    /// The points passed between (from, t0) and (to, t1), at times in between.
    fn fill(&mut self, from: f32, t0: f64, to: f32, t1: f64) {
        let (Some(start), true) = (self.start, self.cur.len() == BINS) else { return };
        let first = (from * BINS as f32).ceil() as usize;
        let last = ((to * BINS as f32).floor() as usize).min(BINS - 1);
        if first > last {
            return;
        }
        for (b, slot) in self.cur.iter_mut().enumerate().take(last + 1).skip(first) {
            let at = b as f32 / BINS as f32;
            let k = if to > from { ((at - from) / (to - from)).clamp(0.0, 1.0) } else { 1.0 };
            let t = t0 + (t1 - t0) * k as f64 - start;
            if slot.is_nan() {
                *slot = t.max(0.0) as f32;
            }
        }
    }

    /// Seconds from the line to a point of the lap (0..1), on the last clean lap.
    pub fn time_at(&self, pct: f32) -> Option<f32> {
        let (bins, total) = self.done.as_ref()?;
        let x = pct.clamp(0.0, 0.99999) * BINS as f32;
        let i = x.floor() as usize;
        let a = bins[i];
        let b = if i + 1 < BINS { bins[i + 1] } else { *total };
        Some(a + (b - a) * (x - i as f32))
    }

    /// The last clean lap's time.
    pub fn lap_time(&self) -> Option<f32> {
        self.done.as_ref().map(|(_, t)| *t)
    }

    /// How long this car takes to get from `from` to `to` (both 0..1), going forward round the
    /// lap: from nothing to just under a lap.
    pub fn time_to(&self, from: f32, to: f32) -> Option<f32> {
        let l = self.lap_time()?;
        Some((self.time_at(to)? - self.time_at(from)?).rem_euclid(l))
    }

    /// The time from a car at `from` to one at `to` (both 0..1), on this lap: positive when
    /// `to` is ahead, between minus and plus half a lap.
    pub fn gap(&self, from: f32, to: f32) -> Option<f32> {
        let l = self.lap_time()?;
        let mut g = self.time_at(to)? - self.time_at(from)?;
        if g > l / 2.0 {
            g -= l;
        } else if g < -l / 2.0 {
            g += l;
        }
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::surface;

    fn car(pct: f32, pit: bool) -> CarTel {
        CarTel { lap: 1, pct, surface: if pit { surface::IN_PIT_STALL } else { surface::ON_TRACK }, on_pit_road: pit, ..Default::default() }
    }

    /// Drives `laps` laps of 100 s, slow (half speed) over the first half of each lap and
    /// fast over the second, at 60 ticks a second.
    fn drive(p: &mut LapProfile, laps: usize, t0: f64) -> f64 {
        let mut t = t0;
        let dt = 1.0 / 60.0;
        for _ in 0..laps {
            // 2/3 of the lap's time over the first half, 1/3 over the second.
            let mut s = 0.0f64;
            while s < 100.0 {
                let pct = if s < 200.0 / 3.0 { s / (200.0 / 3.0) * 0.5 } else { 0.5 + (s - 200.0 / 3.0) / (100.0 / 3.0) * 0.5 };
                p.update(&car(pct as f32, false), t, 100.0);
                s += dt;
                t += dt;
            }
        }
        t
    }

    #[test]
    fn learns_the_cars_time_round_the_lap() {
        let mut p = LapProfile::default();
        assert!(p.gap(0.1, 0.2).is_none(), "nothing until a whole clean lap");
        drive(&mut p, 3, 0.0);
        let l = p.lap_time().unwrap();
        assert!((l - 100.0).abs() < 0.1, "lap {l}");
        // Half the lap's distance is two thirds of its time.
        assert!((p.time_at(0.5).unwrap() - 66.67).abs() < 0.2);
        // A car 0.1 of the lap ahead in the slow half is 13.3 s away; in the fast half 6.7 s.
        assert!((p.gap(0.1, 0.2).unwrap() - 13.33).abs() < 0.2, "{:?}", p.gap(0.1, 0.2));
        assert!((p.gap(0.6, 0.7).unwrap() - 6.67).abs() < 0.2);
        // Behind is negative; across the line it is the short way round.
        assert!((p.gap(0.2, 0.1).unwrap() + 13.33).abs() < 0.2);
        assert!((p.gap(0.95, 0.05).unwrap() - (3.33 + 6.67)).abs() < 0.3, "{:?}", p.gap(0.95, 0.05));
    }

    #[test]
    fn a_lap_through_the_pits_or_with_a_jump_is_not_kept() {
        let mut p = LapProfile::default();
        // A lap is kept as the car crosses the line to start the next: three laps, two kept.
        let t = drive(&mut p, 3, 0.0);
        let before = p.lap_time().unwrap();
        // A lap with a pit stop (10 s standing in the box at half way) is left out.
        let mut t2 = t;
        for k in 0..6000 {
            let pct = k as f32 / 6000.0;
            let pit = (0.45..0.55).contains(&pct);
            p.update(&car(pct, pit), t2, 100.0);
            t2 += if pit { 0.05 } else { 1.0 / 60.0 };
        }
        p.update(&car(0.001, false), t2, 100.0);
        assert_eq!(p.lap_time(), Some(before), "the pit lap was not kept");
    }
}
