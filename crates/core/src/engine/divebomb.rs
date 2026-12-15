//! The dive-bomb alert: while you brake for a corner, the car close behind you is closing so
//! fast that it cannot stop behind you. Warned before you turn in, so you can leave room or
//! defend instead of being hit.
//!
//! From how far round the lap each car is (all iRacing gives about the others): the gap to the
//! car behind in metres along the track, and how fast it shrinks.

use crate::model::{surface, Telemetry};
use serde::Serialize;

/// Only cars this close behind (metres) count.
const RANGE: f32 = 35.0;
/// Closer than this the car is alongside: the spotter's business.
const ALONGSIDE: f32 = 4.0;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiveAlert {
    pub idx: usize,
    /// Metres behind you, how fast it closes (m/s) and the time to reach you at that (s).
    pub gap: f32,
    pub closing: f32,
    pub time_to_contact: f32,
    /// "warn" (it will be close) or "danger" (it cannot stop behind you).
    pub level: &'static str,
}

#[derive(Debug, Default)]
pub struct DiveBomb {
    /// The car behind last tick: its index, gap (m), session time; and the smoothed closing speed.
    last: Option<(usize, f32, f64)>,
    closing: f32,
    /// Shown until (session time), so it does not flicker.
    hold_until: f64,
    pub alert: Option<DiveAlert>,
}

impl DiveBomb {
    /// One tick: `track_m` is the lap's length in metres, `min_closing` and `max_ttc` how quick
    /// and how soon it must be to warn.
    pub fn update(&mut self, t: &Telemetry, track_m: f32, min_closing: f32, max_ttc: f32) {
        let me = usize::try_from(t.player_idx).ok().filter(|&i| i < t.cars.len());
        let Some(me) = me.filter(|_| t.driving() && !t.on_pit_road && track_m > 100.0) else {
            self.reset();
            return;
        };
        let mine = &t.cars[me];
        // The nearest car behind on track (by distance round the lap).
        let behind = t
            .cars
            .iter()
            .enumerate()
            .filter(|(i, c)| *i != me && c.surface == surface::ON_TRACK && !c.on_pit_road && c.pct >= 0.0)
            .map(|(i, c)| {
                let mut d = mine.pct - c.pct;
                if d < -0.5 {
                    d += 1.0;
                } else if d > 0.5 {
                    d -= 1.0;
                }
                (i, d * track_m)
            })
            .filter(|(_, m)| *m > 0.0 && *m <= RANGE)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((idx, gap)) = behind else {
            self.last = None;
            self.closing = 0.0;
            self.expire(t.session_time);
            return;
        };
        // How fast the gap shrinks, smoothed (the positions come in small steps).
        if let Some((li, lg, lt)) = self.last {
            let dt = (t.session_time - lt) as f32;
            if li == idx && dt > 0.0 && dt < 0.5 {
                let c = (lg - gap) / dt;
                self.closing = self.closing * 0.8 + c * 0.2;
            } else {
                self.closing = 0.0;
            }
        }
        self.last = Some((idx, gap, t.session_time));
        let braking = t.brake > 0.3 && t.speed > 15.0;
        let ttc = if self.closing > 0.1 { gap / self.closing } else { f32::INFINITY };
        if braking && gap > ALONGSIDE && self.closing >= min_closing && ttc <= max_ttc {
            let level = if ttc <= max_ttc * 0.6 || self.closing >= min_closing * 2.0 { "danger" } else { "warn" };
            let r1 = |v: f32| (v * 10.0).round() / 10.0;
            self.alert = Some(DiveAlert { idx, gap: r1(gap), closing: r1(self.closing), time_to_contact: r1(ttc), level });
            self.hold_until = t.session_time + 0.8;
        } else {
            self.expire(t.session_time);
        }
    }

    fn expire(&mut self, now: f64) {
        if now > self.hold_until {
            self.alert = None;
        }
    }

    fn reset(&mut self) {
        self.last = None;
        self.closing = 0.0;
        self.alert = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CarTel;

    fn tel(time: f64, me: f32, them: f32, brake: f32) -> Telemetry {
        let car = |pct| CarTel { pct, surface: surface::ON_TRACK, ..Default::default() };
        Telemetry { session_time: time, player_idx: 0, is_on_track: true, speed: 50.0, brake, cars: vec![car(me), car(them)], ..Default::default() }
    }

    #[test]
    fn warns_when_the_car_behind_cannot_stop() {
        let mut d = DiveBomb::default();
        let len = 5000.0;
        // You brake at 0.5; the car behind 30 m back, closing at 15 m/s.
        let mut gap = 30.0f32;
        let mut time = 0.0;
        let mut seen = None;
        for _ in 0..60 {
            let me = 0.5;
            d.update(&tel(time, me, me - gap / len, 0.9), len, 6.0, 1.5);
            if d.alert.is_some() && seen.is_none() {
                seen = Some(gap);
            }
            gap -= 15.0 / 60.0;
            time += 1.0 / 60.0;
        }
        assert!(seen.is_some_and(|g| g > 10.0), "warned at {seen:?}");
        assert!(d.alert.as_ref().is_some_and(|a| a.level == "danger"));
        // Off the brakes: no warning (a car close behind on a straight is not a dive).
        let mut d = DiveBomb::default();
        let mut gap = 30.0f32;
        for k in 0..60 {
            d.update(&tel(k as f64 / 60.0, 0.5, 0.5 - gap / len, 0.0), len, 6.0, 1.5);
            gap -= 15.0 / 60.0;
        }
        assert!(d.alert.is_none());
    }

    #[test]
    fn a_car_following_at_the_same_speed_is_fine() {
        let mut d = DiveBomb::default();
        for k in 0..120 {
            d.update(&tel(k as f64 / 60.0, 0.5, 0.5 - 12.0 / 5000.0, 0.9), 5000.0, 6.0, 1.5);
        }
        assert!(d.alert.is_none());
    }
}
