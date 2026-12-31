//! The stint planner: a race planned before it starts (drivers, stint lengths, fuel, tyres and
//! stops) and the same plan worked out again as the race goes, from the laps and fuel as they
//! really are. One piece of code does both, so the planner page and the live overlay always
//! agree on how a plan is laid out.
//!
//! Each stint keeps `reserve_laps` of fuel in the tank at its end (the last one too, to make
//! the flag), so a stint of n laps needs (n + reserve) laps of fuel at its start. Stints are
//! made as even as the tank allows; a stint's laps can be fixed by hand, and the rest share
//! what is left.

use serde::{Deserialize, Serialize};

/// A driver in the plan, and how long they must or may drive in all.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PlanDriver {
    pub name: String,
    /// Minutes they must drive at least (0: no rule).
    pub min_minutes: f32,
    /// Minutes they may drive at most (0: no rule).
    pub max_minutes: f32,
}

/// A stint changed by hand (by its place in the plan): who drives it, its laps, its tyres.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct StintEdit {
    pub driver: Option<usize>,
    pub laps: Option<u32>,
    pub tyres: Option<bool>,
}

/// A race plan as saved (Settings → Stint planner).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct RacePlan {
    pub id: String,
    pub name: String,
    /// The car and track it is for (empty / 0: any), so it is picked up by itself.
    pub car: String,
    pub track_id: i64,
    pub track: String,
    /// "time" (minutes) or "laps".
    pub length: String,
    pub minutes: f32,
    pub laps: u32,
    /// When the race starts, local time "HH:MM" ("" none): each stint's clock time.
    pub start: String,
    /// A timed race's finish, as the app's chequered flag has it: the overall leader's lap
    /// time (0: yours; in multiclass a faster class leads), and whether the leader's crossing
    /// after the clock runs out brings the white flag and one more lap (iRacing) or ends the
    /// race (Le Mans Ultimate). You finish at your first crossing after the leader's flag.
    pub leader_lap_time: f32,
    pub lap_after_time: bool,
    /// Seconds a lap, litres a lap, litres in a full tank, laps of fuel kept spare.
    pub lap_time: f32,
    pub fuel_per_lap: f32,
    pub tank: f32,
    pub reserve_laps: f32,
    /// A stop: seconds lost driving the pit lane, litres a second, seconds for four tyres,
    /// tyres done while the fuel goes in (else after it), seconds of the stop itself, and
    /// seconds more when the driver changes.
    pub lane_loss: f32,
    pub fuel_rate: f32,
    pub tyre_secs: f32,
    pub tyres_parallel: bool,
    pub stop_base: f32,
    pub driver_change_secs: f32,
    /// New tyres every this many stops (0: never; 1: every stop).
    pub tyre_every: u32,
    /// The longest a stint may be (minutes; 0: as long as the tank lasts).
    pub max_stint_minutes: f32,
    /// Stints each driver does in a row before the next takes over.
    pub stints_in_a_row: u32,
    /// Stints wanted (0: as few as the tank allows).
    pub stint_count: u32,
    pub drivers: Vec<PlanDriver>,
    pub edits: Vec<StintEdit>,
}

impl Default for RacePlan {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            car: String::new(),
            track_id: 0,
            track: String::new(),
            length: "time".into(),
            minutes: 60.0,
            laps: 0,
            start: String::new(),
            leader_lap_time: 0.0,
            lap_after_time: true,
            lap_time: 0.0,
            fuel_per_lap: 0.0,
            tank: 0.0,
            reserve_laps: 0.5,
            lane_loss: 25.0,
            fuel_rate: 2.5,
            tyre_secs: 20.0,
            tyres_parallel: true,
            stop_base: 2.0,
            driver_change_secs: 0.0,
            tyre_every: 1,
            max_stint_minutes: 0.0,
            stints_in_a_row: 1,
            stint_count: 0,
            drivers: Vec::new(),
            edits: Vec::new(),
        }
    }
}

/// One stint as laid out.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stint {
    /// Its place in the plan (0: the start).
    pub index: usize,
    pub driver: usize,
    pub driver_name: String,
    pub laps: u32,
    /// Laps fixed by hand.
    pub locked: bool,
    /// The race laps it runs: from `start_lap` + 1 to `end_lap`.
    pub start_lap: u32,
    pub end_lap: u32,
    /// Seconds into the race it starts and ends.
    pub start_secs: f32,
    pub end_secs: f32,
    /// Litres: in the tank at the start (the first stint) or put in at its stop.
    pub fuel: f32,
    pub tyres: bool,
    /// The stop before it (seconds; 0 for the first), and whether the driver changes there.
    pub stop_secs: f32,
    pub driver_change: bool,
    /// The stint under way (live).
    pub current: bool,
}

/// A driver's time in all, against the plan's rules.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DriverTotal {
    pub name: String,
    pub secs: f32,
    pub laps: u32,
    pub stints: u32,
    /// Share of the race's driving (0–1).
    pub share: f32,
    pub short: bool,
    pub over: bool,
}

/// A plan laid out: what the page shows, and what the live planner sends.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Built {
    /// Enough figures to lay it out (lap time, fuel a lap, tank).
    pub ok: bool,
    pub total_laps: u32,
    /// Seconds for the race as planned (laps and stops).
    pub race_secs: f32,
    /// The most laps a stint can be (fuel and the longest stint).
    pub max_laps: u32,
    pub stints: Vec<Stint>,
    pub drivers: Vec<DriverTotal>,
    pub pit_secs: f32,
    /// Litres for the race in all (the start's tank and every stop).
    pub fuel_total: f32,
    pub warnings: Vec<String>,
}

impl RacePlan {
    fn driver_name(&self, i: usize) -> String {
        self.drivers.get(i).map(|d| d.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Driver {}", i + 1))
    }

    /// Who drives stint `i` unless changed by hand: each driver `stints_in_a_row` in turn.
    fn default_driver(&self, i: usize) -> usize {
        let n = self.drivers.len().max(1);
        (i / self.stints_in_a_row.max(1) as usize) % n
    }

    fn driver_of(&self, i: usize) -> usize {
        let n = self.drivers.len().max(1);
        self.edits.get(i).and_then(|e| e.driver).filter(|d| *d < n).unwrap_or_else(|| self.default_driver(i))
    }

    /// New tyres at the stop before stint `i` (never before the start).
    fn tyres_at(&self, i: usize) -> bool {
        i > 0 && self.edits.get(i).and_then(|e| e.tyres).unwrap_or(self.tyre_every > 0 && (i as u32).is_multiple_of(self.tyre_every))
    }

    fn locked_laps(&self, i: usize) -> Option<u32> {
        self.edits.get(i).and_then(|e| e.laps).filter(|l| *l > 0)
    }

    /// Seconds a stop costs: the lane, the stop, the fuel and tyres (together or one after the
    /// other), and a driver change.
    pub fn stop_secs(&self, fuel: f32, tyres: bool, change: bool) -> f32 {
        let fuel_t = if self.fuel_rate > 0.0 { fuel.max(0.0) / self.fuel_rate } else { 0.0 };
        let tyre_t = if tyres { self.tyre_secs.max(0.0) } else { 0.0 };
        let service = if self.tyres_parallel { fuel_t.max(tyre_t) } else { fuel_t + tyre_t };
        self.lane_loss.max(0.0) + self.stop_base.max(0.0) + service + if change { self.driver_change_secs.max(0.0) } else { 0.0 }
    }

    /// The most laps a stint can be at this lap time and fuel use.
    fn cap(&self, lap: f32, fpl: f32) -> u32 {
        let by_fuel = if self.tank > 0.0 && fpl > 0.0 { (self.tank / fpl - self.reserve_laps.max(0.0)).floor().max(0.0) as u32 } else { 0 };
        let by_time = if self.max_stint_minutes > 0.0 && lap > 0.0 { (self.max_stint_minutes * 60.0 / lap).floor() as u32 } else { u32::MAX };
        by_fuel.min(by_time)
    }

    /// The plan before the race, from its own figures.
    pub fn build(&self) -> Built {
        let (lap, fpl) = (self.lap_time, self.fuel_per_lap);
        let mut out = Built::default();
        if lap <= 0.0 || fpl <= 0.0 || self.tank <= 0.0 {
            out.warnings.push("Enter a lap time, the fuel a lap and the tank to lay out the stints.".into());
            return out;
        }
        let cap = self.cap(lap, fpl);
        out.max_laps = cap;
        if cap == 0 {
            out.warnings.push("A full tank does not last a lap with the fuel kept spare.".into());
            return out;
        }
        // Laps: as set, or (a timed race) your laps to the flag (`finish_laps`), with the stops
        // they take.
        let laps = if self.length == "laps" {
            self.laps
        } else {
            let mut l = self.finish_laps(0.0, lap);
            for _ in 0..8 {
                let (stints, _) = self.lay(l, lap, fpl, 0, None, None, 0.0, None);
                let pit: f32 = stints.iter().map(|s| s.stop_secs).sum();
                let next = self.finish_laps(pit, lap);
                if next == l {
                    break;
                }
                l = next;
            }
            l
        };
        if laps == 0 {
            out.warnings.push("Enter how long the race is.".into());
            return out;
        }
        let (stints, warnings) = self.lay(laps, lap, fpl, 0, None, None, 0.0, Some(self.stint_count as usize));
        out.ok = true;
        out.total_laps = laps;
        out.warnings = warnings;
        self.finish(&mut out, stints, &[], &[]);
        out
    }

    /// Your laps in a timed race, as the app's chequered flag decides the finish: the leader
    /// (at its lap time, stopping as long as you do in all: `pit` seconds) crosses the line
    /// after the clock runs out, in iRacing runs one more lap (the white flag), and takes the
    /// flag; your race ends at your first crossing after that.
    fn finish_laps(&self, pit: f32, lap: f32) -> u32 {
        let t = self.minutes.max(0.0) as f64 * 60.0;
        let ll = if self.leader_lap_time > 0.0 { self.leader_lap_time } else { lap } as f64;
        let pit = pit as f64;
        // The leader's laps done when the clock runs out, and when it takes the flag.
        let at_zero = ((t - pit) / ll).max(0.0);
        let leader_laps = super::fuel::finish_lap(at_zero, self.lap_after_time).max(1.0);
        let flag_at = leader_laps * ll + pit;
        // Yours: the lap you are on when the flag falls, finished.
        (((flag_at - pit) / lap as f64) - 1e-3).ceil().max(1.0) as u32
    }

    /// The stints for `laps` laps from stint `offset` on: their lengths, drivers, fuel, tyres
    /// and times. `fuel_left`: litres in the tank before the first of them (None: the start of
    /// the race, filled for it); `prev_driver`: who drove before; `t0`: the race's seconds
    /// when the first starts; `count`: stints wanted (more if the tank needs them).
    #[allow(clippy::too_many_arguments)]
    fn lay(&self, laps: u32, lap: f32, fpl: f32, offset: usize, fuel_left: Option<f32>, prev_driver: Option<usize>, t0: f32, count: Option<usize>) -> (Vec<Stint>, Vec<String>) {
        let mut warnings = Vec::new();
        let cap = self.cap(lap, fpl).max(1);
        if laps == 0 {
            return (Vec::new(), warnings);
        }
        let need = laps.div_ceil(cap) as usize;
        let wanted = count.unwrap_or(0);
        if wanted > 0 && wanted < need {
            warnings.push(format!("{wanted} stint{} cannot cover {laps} laps: a tank lasts {cap} laps, so it takes {need}.", if wanted == 1 { "" } else { "s" }));
        }
        let mut n = need.max(wanted);
        // Laps per stint: fixed ones as set, the rest shared evenly (longer ones first), more
        // stints while a share would not fit in a tank.
        let lengths = loop {
            let fixed: Vec<Option<u32>> = (0..n).map(|k| self.locked_laps(offset + k)).collect();
            let fixed_sum: u32 = fixed.iter().flatten().sum();
            let free = fixed.iter().filter(|f| f.is_none()).count() as u32;
            let rest = laps.saturating_sub(fixed_sum);
            if free == 0 {
                if fixed_sum != laps {
                    warnings.push(format!("The stints set by hand add up to {fixed_sum} laps; the race is {laps}."));
                }
                break fixed.iter().map(|f| f.unwrap_or(0)).collect::<Vec<u32>>();
            }
            let (base, extra) = (rest / free, rest % free);
            if base + u32::from(extra > 0) > cap && n < 200 {
                n += 1;
                continue;
            }
            let mut k = 0;
            break fixed
                .iter()
                .map(|f| match f {
                    Some(l) => *l,
                    None => {
                        k += 1;
                        base + u32::from(k <= extra)
                    }
                })
                .collect();
        };
        if count.is_some_and(|c| c > 0 && n > c.max(need)) {
            warnings.push(format!("One stint more than planned: {n} to cover the {laps} laps left."));
        }
        let mut stints = Vec::with_capacity(n);
        let reserve = self.reserve_laps.max(0.0) * fpl;
        let mut fuel = fuel_left;
        let mut prev = prev_driver;
        let mut t = t0;
        let mut lap_no = 0u32;
        for (k, &len) in lengths.iter().enumerate() {
            let i = offset + k;
            let driver = self.driver_of(i);
            let need_l = len as f32 * fpl + reserve;
            if len > cap {
                warnings.push(format!("Stint {} is {len} laps: a tank lasts {cap}.", i + 1));
            }
            let (added, tyres, stop, change) = match fuel {
                // The start: the tank filled for the first stint.
                None => (need_l.min(self.tank), false, 0.0, false),
                Some(left) => {
                    let add = (need_l - left).clamp(0.0, (self.tank - left).max(0.0));
                    let tyres = self.tyres_at(i);
                    let change = prev.is_some_and(|p| p != driver);
                    (add, tyres, self.stop_secs(add, tyres, change), change)
                }
            };
            let in_tank = match fuel {
                None => added,
                Some(left) => left + added,
            };
            t += stop;
            let start = t;
            t += len as f32 * lap;
            stints.push(Stint {
                index: i,
                driver,
                driver_name: self.driver_name(driver),
                laps: len,
                locked: self.locked_laps(i).is_some(),
                start_lap: lap_no,
                end_lap: lap_no + len,
                start_secs: start,
                end_secs: t,
                fuel: round1(added),
                tyres,
                stop_secs: round1(stop),
                driver_change: change,
                current: false,
            });
            lap_no += len;
            fuel = Some(in_tank - len as f32 * fpl);
            prev = Some(driver);
        }
        (stints, warnings)
    }

    /// Totals, drivers' times and the rules' warnings. `driven`: time already driven by each
    /// plan driver (live), added to their planned stints; `past`: who drove the stints done.
    fn finish(&self, out: &mut Built, stints: Vec<Stint>, driven: &[(usize, f32, u32)], past: &[usize]) {
        out.pit_secs = round1(stints.iter().map(|s| s.stop_secs).sum());
        out.fuel_total = round1(stints.iter().map(|s| s.fuel).sum());
        out.race_secs = stints.last().map_or(0.0, |s| s.end_secs.round());
        let n = self.drivers.len().max(1);
        let mut totals: Vec<DriverTotal> = (0..n).map(|i| DriverTotal { name: self.driver_name(i), ..Default::default() }).collect();
        for &(d, secs, laps) in driven {
            if let Some(t) = totals.get_mut(d) {
                t.secs += secs;
                t.laps += laps;
            }
        }
        for &d in past {
            if let Some(t) = totals.get_mut(d) {
                t.stints += 1;
            }
        }
        for s in &stints {
            if let Some(t) = totals.get_mut(s.driver) {
                // The stint under way: its time from now (what is driven is in `driven`).
                t.stints += 1;
                t.secs += s.end_secs - s.start_secs;
                t.laps += s.laps;
            }
        }
        let all: f32 = totals.iter().map(|t| t.secs).sum::<f32>().max(1.0);
        for (i, t) in totals.iter_mut().enumerate() {
            t.share = t.secs / all;
            t.secs = t.secs.round();
            let rule = self.drivers.get(i);
            if let Some(r) = rule.filter(|r| r.min_minutes > 0.0 && t.secs < r.min_minutes * 60.0) {
                t.short = true;
                out.warnings.push(format!("{} drives {} min; they must drive at least {} min.", t.name, (t.secs / 60.0).round(), r.min_minutes));
            }
            if let Some(r) = rule.filter(|r| r.max_minutes > 0.0 && t.secs > r.max_minutes * 60.0) {
                t.over = true;
                out.warnings.push(format!("{} drives {} min; they may drive at most {} min.", t.name, (t.secs / 60.0).round(), r.max_minutes));
            }
        }
        out.drivers = totals;
        out.stints = stints;
    }

    /// The plan driver a game's driver name is (first or full name, any case), if any.
    pub fn driver_named(&self, name: &str) -> Option<usize> {
        let n = name.trim().to_lowercase();
        if n.is_empty() {
            return None;
        }
        self.drivers.iter().position(|d| d.name.trim().to_lowercase() == n).or_else(|| {
            self.drivers.iter().position(|d| {
                let d = d.name.trim().to_lowercase();
                !d.is_empty() && (n.split_whitespace().any(|w| w == d) || d.split_whitespace().any(|w| n.split_whitespace().any(|x| x == w)))
            })
        })
    }
}

/// The race as it is, for the plan worked out again.
#[derive(Debug, Clone, Default)]
pub struct Live {
    /// Laps you have done.
    pub laps_done: u32,
    /// Stops made so far (the stint under way is the plan's stint of that number).
    pub stops: u32,
    /// Litres in the tank now.
    pub fuel: f32,
    /// Your lap time and fuel a lap now (0: the plan's).
    pub lap: f32,
    pub fuel_per_lap: f32,
    /// Laps still to drive to the flag (the lap under way counted in), when known.
    pub laps_left: Option<f32>,
    /// Seconds into the race.
    pub race_secs: f32,
    /// In the pit lane now.
    pub in_pits: bool,
    /// Who is driving, and the time each driver has driven (name, seconds, laps).
    pub driver: String,
    pub driven: Vec<(String, f32, u32)>,
}

/// The plan as the race now stands.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LivePlan {
    pub built: Built,
    /// The stint under way (the plan's index) and how many the race now takes.
    pub stint: usize,
    pub stints_total: usize,
    pub stints_planned: usize,
    /// The next stop: the lap to box at the end of, laps to go, litres to add, tyres, who
    /// takes over (None: no more stops).
    pub box_lap: Option<u32>,
    pub box_in: Option<u32>,
    pub box_fuel: Option<f32>,
    pub box_tyres: bool,
    pub next_driver: Option<String>,
    /// The lap the plan before the race had that stop at (to compare).
    pub planned_box_lap: Option<u32>,
    /// In the pit lane now: the next stop is this one (its fuel: what is still to go in).
    pub stopping: bool,
    /// One stop fewer than the plan would do if you saved this much fuel a lap (0: no saving
    /// needed; None: out of reach, more than a tenth of your use).
    pub save_for_fewer: Option<f32>,
}

impl RacePlan {
    /// The plan worked out again from the race as it is: the stint under way ends when its
    /// plan says or the fuel runs out (whichever first), the stints after share the laps left
    /// with the plan's drivers, tyres and fixed laps, at your lap time and fuel use now.
    pub fn replan(&self, live: &Live) -> LivePlan {
        let planned = self.build();
        let mut out = LivePlan { stints_planned: planned.stints.len(), ..Default::default() };
        let lap = if live.lap > 0.0 { live.lap } else { self.lap_time };
        let fpl = if live.fuel_per_lap > 0.0 { live.fuel_per_lap } else { self.fuel_per_lap };
        if !planned.ok || lap <= 0.0 || fpl <= 0.0 {
            out.built = planned;
            return out;
        }
        let i = (live.stops as usize).min(planned.stints.len().saturating_sub(1));
        out.stint = i;
        // Laps to the flag: as the race says, else as the plan had it.
        let left = live.laps_left.map_or_else(|| planned.total_laps.saturating_sub(live.laps_done), |l| (l - 0.05).ceil().max(0.0) as u32);
        let reserve = self.reserve_laps.max(0.0);
        // This stint: to its planned end, no further than the fuel goes.
        let can = ((live.fuel / fpl) - reserve).floor().max(0.0) as u32;
        let plan_end = planned.stints.get(i).map_or(planned.total_laps, |s| s.end_lap);
        let last = i + 1 >= planned.stints.len();
        // In the pit lane during the race: this is the stop (the stint ends here; the stop's
        // fuel is what is still to go in). The count of stops moves on as you leave.
        let stopping = live.in_pits && live.laps_done > 0 && left > 0;
        let cur = if stopping {
            0
        } else if left <= can {
            // This tank makes the flag: no more stops.
            left
        } else if last {
            // The last stint as planned, but the fuel does not last: as far as it goes.
            can
        } else {
            plan_end.saturating_sub(live.laps_done).min(can)
        };
        let driver_now = self.driver_named(&live.driver).unwrap_or_else(|| self.driver_of(i));
        let now_stint = Stint {
            index: i,
            driver: driver_now,
            driver_name: self.driver_name(driver_now),
            laps: cur,
            locked: false,
            start_lap: live.laps_done,
            end_lap: live.laps_done + cur,
            start_secs: live.race_secs,
            end_secs: live.race_secs + cur as f32 * lap,
            fuel: round1(live.fuel),
            tyres: false,
            stop_secs: 0.0,
            driver_change: false,
            current: true,
        };
        let rest = left - cur;
        let remaining_planned = planned.stints.len().saturating_sub(i + 1);
        let fuel_after = live.fuel - cur as f32 * fpl;
        let (mut after, warnings) = self.lay(rest, lap, fpl, i + 1, Some(fuel_after), Some(driver_now), now_stint.end_secs, Some(remaining_planned));
        // Lap numbers from where the race is.
        for s in &mut after {
            s.start_lap += now_stint.end_lap;
            s.end_lap += now_stint.end_lap;
        }
        let mut built = Built { ok: true, total_laps: live.laps_done + left, max_laps: self.cap(lap, fpl), warnings, ..Default::default() };
        if after.len() > remaining_planned {
            let more = after.len() - remaining_planned;
            built.warnings.insert(0, if more == 1 { "One stop more than planned.".to_string() } else { format!("{more} stops more than planned.") });
        }
        if !stopping && cur < plan_end.saturating_sub(live.laps_done) && rest > 0 {
            built.warnings.insert(0, format!("Box {} lap{} earlier than planned: the fuel lasts to lap {}.", plan_end - live.laps_done - cur, if plan_end - live.laps_done - cur == 1 { "" } else { "s" }, now_stint.end_lap));
        }
        // One stop fewer: what a lap would have to save for the laps left to fit one stint less.
        if remaining_planned > 0 && !after.is_empty() {
            let fewer = after.len() - 1;
            let tank_laps = live.fuel + self.tank * fewer as f32;
            let need = left as f32 + reserve * (fewer as f32 + 1.0);
            let target = tank_laps / need;
            if target >= fpl {
                // No saving needed: the fuel already does it with one stop fewer.
                out.save_for_fewer = Some(0.0);
            } else if fpl - target <= fpl * 0.1 {
                out.save_for_fewer = Some(round3(fpl - target));
            }
        }
        out.stopping = stopping;
        out.box_lap = after.first().map(|_| now_stint.end_lap);
        out.box_in = after.first().map(|_| cur);
        out.box_fuel = after.first().map(|s| s.fuel);
        out.box_tyres = after.first().is_some_and(|s| s.tyres);
        out.next_driver = after.first().map(|s| s.driver_name.clone());
        out.planned_box_lap = planned.stints.get(i + 1).map(|s| s.start_lap);
        let mut stints = vec![now_stint];
        stints.append(&mut after);
        out.stints_total = stints.len() + i;
        let driven: Vec<(usize, f32, u32)> = live.driven.iter().filter_map(|(n, s, l)| self.driver_named(n).map(|d| (d, *s, *l))).collect();
        let past: Vec<usize> = (0..i).map(|k| self.driver_of(k)).collect();
        self.finish(&mut built, stints, &driven, &past);
        out.built = built;
        out
    }
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

fn round3(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> RacePlan {
        RacePlan {
            length: "laps".into(),
            laps: 100,
            lap_time: 100.0,
            fuel_per_lap: 3.0,
            tank: 100.0,
            reserve_laps: 0.5,
            lane_loss: 25.0,
            fuel_rate: 2.0,
            tyre_secs: 20.0,
            tyres_parallel: true,
            stop_base: 2.0,
            drivers: vec![PlanDriver { name: "Ana".into(), ..Default::default() }, PlanDriver { name: "Ben Ward".into(), ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn even_stints_that_fit_the_tank() {
        let b = plan().build();
        assert!(b.ok, "{:?}", b.warnings);
        // 100 L / 3 L a lap less half a lap spare: 32 laps a tank, so 4 stints of 25.
        assert_eq!(b.max_laps, 32);
        assert_eq!(b.stints.iter().map(|s| s.laps).collect::<Vec<_>>(), vec![25, 25, 25, 25]);
        assert_eq!(b.stints.iter().map(|s| s.driver_name.as_str()).collect::<Vec<_>>(), vec!["Ana", "Ben Ward", "Ana", "Ben Ward"]);
        // The start: 25.5 laps of fuel. Each stop: the 25 laps used put back.
        assert_eq!(b.stints[0].fuel, 76.5);
        assert!(b.stints[1..].iter().all(|s| s.fuel == 75.0 && s.tyres && s.driver_change));
        // A stop: 25 lane + 2 + max(75/2, 20) = 64.5 s.
        assert_eq!(b.stints[1].stop_secs, 64.5);
        assert_eq!(b.race_secs, (100.0 * 100.0 + 3.0 * 64.5_f32).round());
        assert_eq!(b.stints[3].end_lap, 100);
        assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    }

    #[test]
    fn a_timed_race_ends_as_the_chequered_flag_does() {
        // 60 minutes at 100 s a lap, one stop. Le Mans Ultimate: the race ends at the leader's
        // first crossing after the clock runs out (you leading: the lap you are on).
        let p = RacePlan { length: "time".into(), minutes: 60.0, lap_after_time: false, ..plan() };
        let b = p.build();
        let pit: f32 = b.stints.iter().map(|s| s.stop_secs).sum();
        assert_eq!(b.stints.len(), 2);
        assert_eq!(b.total_laps, ((3600.0 - pit) / 100.0).ceil() as u32);
        assert!(b.race_secs >= 3600.0 && b.race_secs < 3600.0 + 100.0 + 1.0);
        // iRacing: that crossing is the white flag, then one more lap.
        let ir = RacePlan { lap_after_time: true, ..p.clone() };
        let bi = ir.build();
        assert_eq!(bi.total_laps, b.total_laps + 1, "the white flag lap");
        assert!(bi.race_secs >= 3600.0 + 100.0 && bi.race_secs < 3600.0 + 200.0 + 1.0);
        // A faster leader (multiclass, 90 s laps): it finishes more laps, you finish the lap
        // you are on when it takes the flag. Leader: (3600 - pit) / 90 laps at zero, the white
        // flag at the next crossing, the flag one lap later.
        let mc = RacePlan { leader_lap_time: 90.0, ..ir.clone() };
        let bm = mc.build();
        let pit: f32 = bm.stints.iter().map(|s| s.stop_secs).sum();
        let leader = (((3600.0 - pit) / 90.0) as f64 - 1e-3).ceil() + 1.0;
        let flag = leader * 90.0;
        assert_eq!(bm.total_laps, ((flag / 100.0) - 1e-3).ceil() as u32);
        // The race over a set number of laps: as set, whatever the leader.
        let laps = RacePlan { leader_lap_time: 90.0, ..plan() };
        assert_eq!(laps.build().total_laps, 100);
    }

    #[test]
    fn stints_set_by_hand_and_rules() {
        let mut p = plan();
        p.edits = vec![StintEdit { laps: Some(30), ..Default::default() }, StintEdit { driver: Some(0), ..Default::default() }];
        p.drivers[1].min_minutes = 90.0;
        let b = p.build();
        assert_eq!(b.stints[0].laps, 30);
        assert!(b.stints[0].locked);
        assert_eq!(b.stints.iter().map(|s| s.laps).sum::<u32>(), 100);
        assert_eq!(b.stints[1].driver_name, "Ana");
        assert!(!b.stints[1].driver_change, "Ana stays in");
        // Ben drives one stint (about 23 laps): under the 90 minutes asked.
        assert!(b.drivers[1].short, "{:?}", b.drivers);
        assert!(b.warnings.iter().any(|w| w.contains("Ben Ward")));
        // A stint longer than a tank is flagged.
        let mut p = plan();
        p.edits = vec![StintEdit { laps: Some(40), ..Default::default() }];
        assert!(p.build().warnings.iter().any(|w| w.contains("a tank lasts 32")));
        // Too few stints asked for.
        let p = RacePlan { stint_count: 2, ..plan() };
        let b = p.build();
        assert_eq!(b.stints.len(), 4);
        assert!(b.warnings[0].contains("takes 4"));
        // More asked for than needed: shorter stints.
        let p = RacePlan { stint_count: 5, ..plan() };
        assert_eq!(p.build().stints.iter().map(|s| s.laps).collect::<Vec<_>>(), vec![20; 5]);
        // A longest stint shorter than the tank.
        let p = RacePlan { max_stint_minutes: 30.0, ..plan() };
        assert_eq!(p.build().max_laps, 18);
    }

    #[test]
    fn worked_out_again_live() {
        let p = plan();
        // On plan: 10 laps into stint 1, fuel as expected.
        let live = Live { laps_done: 10, stops: 0, fuel: 76.5 - 30.0, lap: 100.0, fuel_per_lap: 3.0, laps_left: Some(90.0), race_secs: 1000.0, driver: "Ana".into(), ..Default::default() };
        let l = p.replan(&live);
        assert_eq!(l.stint, 0);
        assert_eq!(l.box_lap, Some(25));
        assert_eq!(l.box_in, Some(15));
        assert_eq!(l.planned_box_lap, Some(25));
        assert_eq!(l.next_driver.as_deref(), Some("Ben Ward"));
        assert!(l.box_tyres);
        assert_eq!(l.stints_total, 4);
        assert!(l.built.stints[0].current);
        assert_eq!(l.built.stints.iter().map(|s| s.laps).sum::<u32>(), 90);
        assert_eq!(l.built.drivers.iter().map(|d| d.stints).collect::<Vec<_>>(), vec![2, 2], "Ana's stint under way counts");
        // Using more fuel than planned: the stint ends early, and the rest still fit.
        let thirsty = Live { fuel_per_lap: 3.4, fuel: 76.5 - 34.0, ..live.clone() };
        let l = p.replan(&thirsty);
        // 42.5 L / 3.4 = 12.5 laps, less half a lap spare: 12 more laps, box at lap 22.
        assert_eq!(l.box_lap, Some(22));
        assert!(l.built.warnings[0].contains("3 laps earlier"), "{:?}", l.built.warnings);
        // One stop fewer: 65 laps planned as 3 stints (a tank lasts 32).
        let p3 = RacePlan { laps: 65, ..plan() };
        assert_eq!(p3.build().stints.len(), 3);
        let at = |fuel: f32| p3.replan(&Live { laps_done: 1, stops: 0, fuel, lap: 100.0, fuel_per_lap: 3.0, laps_left: Some(64.0), ..Default::default() }).save_for_fewer;
        // Started full: (97 + 100) L for 64 laps and two reserves is 3.03 a lap: no saving needed.
        assert_eq!(at(97.0), Some(0.0));
        // 90 L now: 190 / 65 = 2.92 a lap, a saving of 0.077.
        assert!(at(90.0).is_some_and(|s| (s - 0.077).abs() < 0.002), "{:?}", at(90.0));
        // 64.5 L (the start filled for its stint only): 16% to save, out of reach.
        assert_eq!(at(64.5), None);
        // The last stint but short of fuel: one stop more, said so.
        let live2 = Live { laps_done: 80, stops: 3, fuel: 40.0, lap: 100.0, fuel_per_lap: 3.0, laps_left: Some(20.0), ..Default::default() };
        let l = p.replan(&live2);
        assert_eq!(l.box_lap, Some(92), "40 L / 3 less half a lap: 12 more laps");
        assert_eq!(l.built.stints.len(), 2);
        assert!(l.built.warnings.iter().any(|w| w == "One stop more than planned."), "{:?}", l.built.warnings);
        // In the box at the end of stint 1 (lap 25), the tank half filled: the stop is now, its
        // fuel what is still to go in, and the stints after keep their plan.
        let p4 = plan();
        let pit = Live { laps_done: 25, stops: 0, fuel: 40.0, lap: 100.0, fuel_per_lap: 3.0, laps_left: Some(75.0), in_pits: true, driver: "Ana".into(), ..Default::default() };
        let l = p4.replan(&pit);
        assert_eq!((l.box_lap, l.box_in), (Some(25), Some(0)));
        assert_eq!(l.box_fuel, Some(36.5), "25.5 laps of fuel (76.5 L) less the 40 L in");
        assert_eq!(l.next_driver.as_deref(), Some("Ben Ward"));
        assert_eq!(l.built.stints.iter().skip(1).map(|s| s.laps).collect::<Vec<_>>(), vec![25, 25, 25]);
        // Last stint: to the flag on this tank, no more stops.
        let live = Live { laps_done: 80, stops: 3, fuel: 70.0, lap: 100.0, fuel_per_lap: 3.0, laps_left: Some(20.0), ..Default::default() };
        let l = p.replan(&live);
        assert_eq!(l.box_lap, None);
        assert_eq!(l.built.stints.len(), 1);
        assert_eq!(l.built.stints[0].end_lap, 100);
    }

    #[test]
    fn random_plans_are_always_consistent() {
        // A small deterministic generator (no dependency): thousands of plans of every shape.
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = |n: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as u32
        };
        for case in 0..4000 {
            let drivers = rnd(4) as usize;
            let mut p = RacePlan {
                length: if rnd(2) == 0 { "laps".into() } else { "time".into() },
                laps: rnd(400),
                minutes: rnd(1500) as f32,
                lap_time: 30.0 + rnd(300) as f32,
                leader_lap_time: if rnd(3) == 0 { 25.0 + rnd(300) as f32 } else { 0.0 },
                lap_after_time: rnd(2) == 0,
                fuel_per_lap: 0.5 + rnd(60) as f32 / 10.0,
                tank: rnd(150) as f32,
                reserve_laps: rnd(30) as f32 / 10.0,
                lane_loss: rnd(60) as f32,
                fuel_rate: rnd(50) as f32 / 10.0,
                tyre_secs: rnd(40) as f32,
                tyres_parallel: rnd(2) == 0,
                tyre_every: rnd(4),
                max_stint_minutes: if rnd(3) == 0 { rnd(120) as f32 } else { 0.0 },
                stints_in_a_row: rnd(4),
                stint_count: if rnd(4) == 0 { rnd(12) } else { 0 },
                drivers: (0..drivers).map(|k| PlanDriver { name: format!("D{k}"), min_minutes: rnd(100) as f32, max_minutes: rnd(300) as f32 }).collect(),
                ..Default::default()
            };
            if rnd(3) == 0 {
                p.edits = (0..rnd(6)).map(|_| StintEdit { driver: (rnd(2) == 0).then(|| rnd(5) as usize), laps: (rnd(2) == 0).then(|| rnd(60)), tyres: (rnd(2) == 0).then(|| rnd(2) == 0) }).collect();
            }
            let b = p.build();
            if !b.ok {
                continue;
            }
            let locked = b.stints.iter().any(|s| s.locked);
            let sum: u32 = b.stints.iter().map(|s| s.laps).sum();
            if !locked {
                assert_eq!(sum, b.total_laps, "case {case}: {p:?}");
                assert!(b.stints.iter().all(|s| s.laps <= b.max_laps), "case {case}: a stint longer than a tank");
            }
            // Laps follow on, and the fuel never more than the tank holds.
            let mut lap = 0;
            let mut left: Option<f32> = None;
            for s in &b.stints {
                assert_eq!(s.start_lap, lap, "case {case}");
                lap = s.end_lap;
                let in_tank = left.map_or(s.fuel, |l| l + s.fuel);
                assert!(in_tank <= p.tank + 0.15, "case {case}: {in_tank} in a {} tank", p.tank);
                assert!(s.fuel >= -0.05, "case {case}");
                left = Some(in_tank - s.laps as f32 * p.fuel_per_lap);
                assert!(s.end_secs >= s.start_secs && s.stop_secs >= 0.0, "case {case}");
            }
            // Worked out again live from part way through: no panic, laps from there.
            let live = Live { laps_done: rnd(b.total_laps.max(1)), stops: rnd(b.stints.len() as u32 + 1), fuel: rnd(p.tank.max(1.0) as u32) as f32, lap: p.lap_time, fuel_per_lap: p.fuel_per_lap, laps_left: Some(rnd(200) as f32), in_pits: rnd(4) == 0, ..Default::default() };
            let l = p.replan(&live);
            if l.built.ok {
                let laps: u32 = l.built.stints.iter().map(|s| s.laps).sum();
                assert!(locked || l.built.stints.iter().any(|s| s.locked) || laps == l.built.total_laps - live.laps_done, "case {case}: live laps {laps}");
            }
        }
    }

    #[test]
    fn drivers_matched_by_name() {
        let p = plan();
        assert_eq!(p.driver_named("ben ward"), Some(1));
        assert_eq!(p.driver_named("Ana Silva"), Some(0));
        assert_eq!(p.driver_named("Ben"), Some(1));
        assert_eq!(p.driver_named("Someone Else"), None);
    }
}
