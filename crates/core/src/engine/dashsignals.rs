//! For the SimHub race dashboard: when each background signal (flags and more) came on, and
//! when each of the car's settings last changed (the dashboard animates a change).

use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::model::{flags, Telemetry};

/// The car's settings whose changes the dashboard shows: (setting id, name in the properties).
pub const WATCHED: [(&str, &str); 6] = [("tc", "TC"), ("tc2", "TC2"), ("abs", "ABS"), ("brakeBias", "BB"), ("throttleMap", "MAP"), ("fuelMix", "MIX")];

#[derive(Debug, Default)]
pub struct DashSignals {
    /// Signal id → when it came on (while it is on).
    since: HashMap<&'static str, Instant>,
    /// Setting id → (value, when it changed: Unix ms; 0 never seen to change).
    settings: HashMap<&'static str, (f32, u64)>,
    car: Option<String>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Whether signal `id` is happening.
pub fn active(id: &str, t: &Telemetry, laps_of_fuel: Option<f32>, low_fuel_laps: f32, race: bool) -> bool {
    let f = t.session_flags;
    match id {
        "checkered" => f & flags::CHECKERED != 0,
        "red" => f & flags::RED != 0,
        "black" => f & (flags::BLACK | flags::DISQUALIFY) != 0,
        "repair" => f & flags::REPAIR != 0,
        "yellow" => f & (flags::YELLOW | flags::YELLOW_WAVING | flags::CAUTION | flags::CAUTION_WAVING) != 0,
        "debris" => f & flags::DEBRIS != 0,
        "blue" => f & flags::BLUE != 0,
        "white" => f & flags::WHITE != 0,
        "green" => f & flags::GREEN != 0,
        "pitLimiter" => t.engine_warnings & 0x10 != 0,
        "lowFuel" => race && t.driving() && laps_of_fuel.is_some_and(|l| l > 0.0 && l < low_fuel_laps),
        _ => false,
    }
}

impl DashSignals {
    /// `on`: the signals happening now; `settings`: the car's settings now (id, value);
    /// `car`: the car driven.
    pub fn update(&mut self, on: &[&'static str], settings: &[(&'static str, f32)], car: &str) {
        self.since.retain(|id, _| on.contains(id));
        for id in on {
            self.since.entry(id).or_insert_with(Instant::now);
        }
        // A new car: its settings are not changes.
        if self.car.as_deref() != Some(car) {
            self.car = Some(car.to_string());
            self.settings.clear();
        }
        for (id, v) in settings {
            match self.settings.get_mut(id) {
                Some((old, at)) if (*old - v).abs() > 1e-4 => {
                    *old = *v;
                    *at = now_ms();
                }
                Some(_) => {}
                None => {
                    self.settings.insert(id, (*v, 0));
                }
            }
        }
    }

    /// Seconds signal `id` has been on, if it is.
    pub fn on_for(&self, id: &str) -> Option<f32> {
        self.since.get(id).map(|t| t.elapsed().as_secs_f32())
    }

    /// When setting `id` last changed (Unix ms), if it has.
    pub fn changed_at(&self, id: &str) -> Option<u64> {
        self.settings.get(id).map(|s| s.1).filter(|at| *at > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_are_timed_but_not_the_first_value_or_a_new_car() {
        let mut d = DashSignals::default();
        d.update(&[], &[("tc", 3.0)], "a");
        assert_eq!(d.changed_at("tc"), None);
        d.update(&[], &[("tc", 4.0)], "a");
        assert!(d.changed_at("tc").is_some());
        d.update(&[], &[("tc", 2.0)], "b");
        assert_eq!(d.changed_at("tc"), None);
        d.update(&["yellow"], &[], "b");
        assert!(d.on_for("yellow").is_some() && d.on_for("green").is_none());
        d.update(&[], &[], "b");
        assert!(d.on_for("yellow").is_none());
    }
}
