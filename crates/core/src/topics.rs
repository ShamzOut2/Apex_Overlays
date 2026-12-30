//! Topic payloads streamed to overlays. Every topic is serialised at most once
//! per tick and only while at least one client subscribes to it; unchanged
//! payloads are not re-sent.

use crate::engine::{battle, fuel, tyres, Engine, Row, Static, Stint};
use crate::model::{self, flags, surface};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    /// Each car's fixed details (name, team, car, class, licence...), sent only when they
    /// change; the timing rows carry just the car index and the client fills them in.
    Drivers,
    Session,
    Player,
    Cars,
    Relative,
    Standings,
    Fuel,
    Battle,
    Tyres,
    TrackMap,
    Car,
    Spotter,
    Incidents,
    Pit,
    Safety,
    Delta,
    Forecast,
    /// Your recent laps with their sector times (lap times overlay).
    Laptimes,
    /// Le Mans Ultimate's virtual energy: per lap, to the finish.
    Energy,
    /// Cars around you, in metres ahead and to the side.
    Radar,
    /// Settings changed from the wheel: brake bias, ABS, TC, engine map...
    CarSettings,
    /// Tyre temperatures, pressures and wear, and brake temperatures.
    TyreData,
    /// Where you would rejoin if you pitted now.
    PitRejoin,
    /// Your last lap, corner by corner, against your best.
    CornerTimes,
    /// Your next pit stop as set in iRacing's black box.
    PitPlan,
    /// Your rival, the cars ahead and behind in your class: gaps, gap history, sectors.
    Rival,
    /// Your stint and who has driven the car.
    Stint,
    /// Moments marked to watch again.
    Bookmarks,
    /// The pre-race check and your starts.
    Prep,
    /// Cars of other classes you will meet: where and when (multiclass traffic).
    Traffic,
    /// Practice goals for this car and track, and how they are going.
    Goals,
    /// The race engineer's figures: undercut, rejoin traffic, opponents, coaching, fuel saving,
    /// weather, stints, incident hot spots.
    Engineer,
    /// Your race plan (Stint planner) worked out again from the race as it is.
    StintPlan,
}

impl Topic {
    // Drivers first: when they change, they reach the clients before the rows that use them.
    pub const ALL: [Topic; 33] = [
        Topic::Drivers,
        Topic::Session,
        Topic::Player,
        Topic::Cars,
        Topic::Relative,
        Topic::Standings,
        Topic::Fuel,
        Topic::Battle,
        Topic::Tyres,
        Topic::TrackMap,
        Topic::Car,
        Topic::Spotter,
        Topic::Incidents,
        Topic::Pit,
        Topic::Safety,
        Topic::Delta,
        Topic::Forecast,
        Topic::Laptimes,
        Topic::Energy,
        Topic::Radar,
        Topic::CarSettings,
        Topic::TyreData,
        Topic::PitRejoin,
        Topic::CornerTimes,
        Topic::PitPlan,
        Topic::Rival,
        Topic::Stint,
        Topic::Bookmarks,
        Topic::Prep,
        Topic::Traffic,
        Topic::Goals,
        Topic::Engineer,
        Topic::StintPlan,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Topic::Drivers => "drivers",
            Topic::Session => "session",
            Topic::Player => "player",
            Topic::Cars => "cars",
            Topic::Relative => "relative",
            Topic::Standings => "standings",
            Topic::Fuel => "fuel",
            Topic::Battle => "battle",
            Topic::Tyres => "tyres",
            Topic::TrackMap => "trackmap",
            Topic::Car => "car",
            Topic::Spotter => "spotter",
            Topic::Incidents => "incidents",
            Topic::Pit => "pit",
            Topic::Safety => "safety",
            Topic::Delta => "delta",
            Topic::Forecast => "forecast",
            Topic::Laptimes => "laptimes",
            Topic::Energy => "energy",
            Topic::Radar => "radar",
            Topic::CarSettings => "carsettings",
            Topic::TyreData => "tyredata",
            Topic::PitRejoin => "pitrejoin",
            Topic::CornerTimes => "cornertimes",
            Topic::PitPlan => "pitplan",
            Topic::Rival => "rival",
            Topic::Stint => "stint",
            Topic::StintPlan => "stintplan",
            Topic::Bookmarks => "bookmarks",
            Topic::Prep => "prep",
            Topic::Traffic => "traffic",
            Topic::Goals => "goals",
            Topic::Engineer => "engineer",
        }
    }

    /// How often each topic is sent, as every n-th telemetry tick (iRacing sends 60 a second),
    /// for each Overlay update rate. Telemetry is always read 60 times a second, so nothing is
    /// missed: only shown less often. What each kind of overlay needs:
    /// - motion (input bars, the map's dots, radar): smooth from 20–30 a second;
    /// - live numbers (gaps, delta, distances): read at 5–10 a second;
    /// - tables (standings, battle): 2–5 a second;
    /// - slow figures (fuel, tyres, laps, the session clock): once or a few times a second.
    ///
    /// Every window is also sent no more often than it draws (its own rates and Smoothness,
    /// see `server::Rates`), and topics that only change now and then are sent when they do.
    ///
    /// Balanced (recommended): the car's data 60 a second for shift lights and inputs (other
    /// overlays take it at their own rate), spotter and radar 30, the map 20, relative 10,
    /// standings 5, slow figures 4.
    pub fn every(self) -> u64 {
        match self {
            Topic::Player => 1,
            Topic::Spotter | Topic::Radar => 2,
            Topic::Cars => 3,
            Topic::Pit => 4,
            Topic::Relative | Topic::Safety | Topic::CarSettings | Topic::PitPlan | Topic::Prep => 6,
            Topic::Standings | Topic::Battle => 12,
            Topic::Session
            | Topic::Fuel
            | Topic::Tyres
            | Topic::Incidents
            | Topic::Laptimes
            | Topic::Energy
            | Topic::TyreData
            | Topic::PitRejoin
            | Topic::Rival
            | Topic::Traffic
            | Topic::Goals
            | Topic::Engineer => 15,
            Topic::Stint | Topic::StintPlan => 30,
            Topic::Forecast => 60,
            // Only re-sent when they change (see `publish`).
            Topic::TrackMap | Topic::Car | Topic::Delta | Topic::Drivers | Topic::CornerTimes | Topic::Bookmarks => 1,
        }
    }

    /// Light (least CPU and frame-rate impact): the car's data 30 a second (driver inputs at
    /// 20 felt laggy), spotter and radar 20, the map 15, pit 10, relative and safety 5,
    /// standings 2, the session clock twice a second, slow figures once.
    pub fn every_fast(self) -> u64 {
        match self {
            Topic::Player => 2,
            Topic::Spotter | Topic::Radar => 3,
            Topic::Cars => 4,
            Topic::Pit => 6,
            Topic::Relative | Topic::Safety | Topic::CarSettings | Topic::PitPlan | Topic::Prep => 12,
            Topic::Standings | Topic::Battle | Topic::Session => 30,
            Topic::Fuel
            | Topic::Tyres
            | Topic::Incidents
            | Topic::Laptimes
            | Topic::Energy
            | Topic::TyreData
            | Topic::PitRejoin
            | Topic::Rival
            | Topic::Traffic
            | Topic::Goals
            | Topic::Engineer => 60,
            Topic::Stint | Topic::StintPlan | Topic::Forecast => 120,
            t => t.every(),
        }
    }

    /// Every tick (most CPU): the car's data, spotter, radar and the map 60 a second, pit,
    /// relative and safety 30, standings 20, slow figures 10. Faster than that shows nothing
    /// more: a table can't be read 60 times a second, and a fuel figure moves too slowly.
    pub fn every_full(self) -> u64 {
        match self {
            Topic::Player | Topic::Spotter | Topic::Radar | Topic::Cars => 1,
            Topic::Pit | Topic::Relative | Topic::Safety | Topic::CarSettings | Topic::PitPlan | Topic::Prep => 2,
            Topic::Standings | Topic::Battle => 3,
            Topic::Session
            | Topic::Fuel
            | Topic::Tyres
            | Topic::Incidents
            | Topic::Laptimes
            | Topic::Energy
            | Topic::TyreData
            | Topic::PitRejoin
            | Topic::Rival
            | Topic::Traffic
            | Topic::Goals
            | Topic::Engineer => 6,
            Topic::Stint | Topic::StintPlan => 15,
            Topic::Forecast => 30,
            t => t.every(),
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.name() == s)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap()
    }

    /// Wrap a JSON payload into the wire envelope `{"t":..,"d":..}`.
    pub fn envelope(name: &str, json: &str) -> String {
        format!("{{\"t\":\"{name}\",\"d\":{json}}}")
    }

    pub fn build(self, e: &Engine) -> String {
        let r = match self {
            Topic::Drivers => serde_json::to_string(&drivers(e)),
            Topic::Session => serde_json::to_string(&session(e)),
            Topic::Player => serde_json::to_string(&player(e)),
            Topic::Cars => serde_json::to_string(&cars(e)),
            Topic::Relative => serde_json::to_string(&relative(e)),
            Topic::Standings => serde_json::to_string(&standings(e)),
            Topic::Fuel => serde_json::to_string(&fuel_out(e)),
            Topic::Battle => serde_json::to_string(&battle_out(e)),
            Topic::Tyres => serde_json::to_string(&tyres::advise(e)),
            Topic::TrackMap => serde_json::to_string(&trackmap(e)),
            Topic::Car => serde_json::to_string(&car(e)),
            Topic::Spotter => serde_json::to_string(&spotter(e)),
            Topic::Prep => serde_json::to_string(&prep(e)),
            Topic::Traffic => serde_json::to_string(&traffic(e)),
            Topic::Goals => serde_json::to_string(&goals(e)),
            Topic::Engineer => serde_json::to_string(&engineer(e)),
            Topic::Incidents => serde_json::to_string(&incidents_out(e)),
            Topic::Pit => serde_json::to_string(&e.pit_out),
            Topic::Safety => serde_json::to_string(&crate::safety::build(e)),
            Topic::Delta => serde_json::to_string(&DeltaOut {
                session: e.laps.session.as_ref(),
                all_time: e.laps.all_time.as_ref(),
                iracing: e.iracing_laps.0.clone().or_else(|| iracing_reference(e)),
                iracing_optimal: e.iracing_laps.1.as_ref(),
                optimal_session: e.laps.optimal(false).map(|v| (v * 1000.0).round() / 1000.0),
                optimal_all_time: e.laps.optimal(true).map(|v| (v * 1000.0).round() / 1000.0),
                improved: e.laps.improved.map(|(n, kind, lap_time)| Improved { n, kind, lap_time }),
            }),
            Topic::Forecast => serde_json::to_string(&forecast(e)),
            Topic::Laptimes => serde_json::to_string(&laptimes(e)),
            Topic::Energy => serde_json::to_string(&energy_out(e)),
            Topic::Radar => serde_json::to_string(&crate::engine::radar::build(e)),
            Topic::CarSettings => serde_json::to_string(&car_settings(e)),
            Topic::TyreData => serde_json::to_string(&tyre_data(e)),
            Topic::PitRejoin => serde_json::to_string(&pit_rejoin(e)),
            Topic::CornerTimes => serde_json::to_string(&corner_times(e)),
            Topic::PitPlan => serde_json::to_string(&pit_plan(e)),
            Topic::Rival => serde_json::to_string(&rival(e)),
            Topic::Stint => serde_json::to_string(&stint(e)),
            Topic::StintPlan => serde_json::to_string(&stint_plan(e)),
            Topic::Bookmarks => serde_json::to_string(&BookmarksOut { list: &e.bookmarks.list }),
        };
        r.unwrap_or_else(|_| "null".into())
    }
}

/// The weather now and to come. Le Mans Ultimate publishes a forecast for each session;
/// iRacing shares only the conditions now with apps.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForecastOut {
    pub game: &'static str,
    /// Minutes left in the session (`None` when it runs on laps, with no clock to place the forecast on).
    pub minutes_left: Option<f32>,
    /// Time of day at the track, seconds since midnight (sun or moon icons).
    pub time_of_day: f32,
    pub now: WeatherNow,
    /// Forecast points, minutes from now (negative: already begun), in time order.
    pub points: Vec<ForecastPoint>,
    /// Why there is no forecast ("" when there is one).
    pub note: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNow {
    pub sky: &'static str,
    pub air: f32,
    pub track: f32,
    /// Rain falling now, 0-1.
    pub rain: f32,
    /// iRacing-style track wetness (1 dry ... 7 extremely wet).
    pub wetness: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForecastPoint {
    pub minutes: f32,
    pub sky: &'static str,
    pub temp: f32,
    /// Chance of rain, 0-1.
    pub rain: f32,
}

/// Sky words shared by both games: clear, light, partly, mostly, overcast (clouds), then
/// drizzle, lightRain, rain, heavyRain, storm.
pub fn lmu_sky(code: i32) -> &'static str {
    ["clear", "light", "partly", "mostly", "overcast", "drizzle", "lightRain", "lightRain", "rain", "heavyRain", "storm"][code.clamp(0, 10) as usize]
}

/// iRacing: Skies (0 clear, 1 partly, 2 mostly, 3 overcast) and how hard it is raining.
pub fn iracing_sky(skies: i32, precipitation: f32) -> &'static str {
    match precipitation {
        p if p >= 0.6 => "heavyRain",
        p if p >= 0.3 => "rain",
        p if p >= 0.1 => "lightRain",
        p if p > 0.01 => "drizzle",
        _ => ["clear", "partly", "mostly", "overcast"][skies.clamp(0, 3) as usize],
    }
}

pub fn forecast(e: &Engine) -> ForecastOut {
    let t = &e.tel;
    // The mock sim plays LMU here, so the overlay can be tried without a game.
    let lmu = e.source == "lmu" || (e.source == "mock" && e.lmu_forecast.is_some());
    let now = WeatherNow {
        sky: if t.sky_code >= 0 { lmu_sky(t.sky_code) } else { iracing_sky(t.skies, t.precipitation) },
        air: round(t.air_temp, 1),
        track: round(t.track_temp, 1),
        rain: round(t.precipitation, 2),
        wetness: t.track_wetness,
    };
    let length = (t.session_time + t.session_time_remain) as f32;
    let timed = t.session_time_remain > 0.0 && length > 0.0;
    let minutes_left = timed.then(|| round(t.session_time_remain as f32 / 60.0, 1));
    let nodes = if lmu { e.lmu_forecast.as_ref().map(|f| f.for_session(e.session_def().map_or("", |s| s.kind.as_str()))).unwrap_or(&[]) } else { &[] };
    let points: Vec<ForecastPoint> = if timed {
        nodes
            .iter()
            .map(|n| ForecastPoint {
                minutes: round((n.frac * length - t.session_time as f32) / 60.0, 1),
                sky: lmu_sky(n.sky),
                temp: round(n.temp, 1),
                rain: round(n.rain, 2),
            })
            .collect()
    } else {
        vec![]
    };
    let note = if !lmu {
        "iRacing does not share its forecast with apps: conditions now only"
    } else if nodes.is_empty() {
        "Waiting for Le Mans Ultimate's forecast"
    } else if !timed {
        "This session runs on laps: no clock to place the forecast on"
    } else {
        ""
    };
    ForecastOut { game: e.source, minutes_left, time_of_day: t.time_of_day, now, points, note }
}

/// Your own reference laps for the delta bar (Garage 61's come on the `garage61` topic).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaOut<'a> {
    pub session: Option<&'a crate::garage61::Reference>,
    pub all_time: Option<&'a crate::garage61::Reference>,
    /// Your fastest lap here from iRacing: from its lap file (exact), else its time from the
    /// Data API with the shape of your own best lap here (or an even pace).
    pub iracing: Option<crate::garage61::Reference>,
    /// Your optimal lap from iRacing's lap file (best sectors put together).
    pub iracing_optimal: Option<&'a crate::garage61::Reference>,
    /// Your optimal lap from clean laps (best sectors summed): this session, and ever.
    pub optimal_session: Option<f64>,
    pub optimal_all_time: Option<f64>,
    /// The last lap that beat a best you had (for the delta bar's flash).
    pub improved: Option<Improved>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Improved {
    /// Counts up with each one.
    pub n: u64,
    /// "session" or "allTime" (a personal best).
    pub kind: &'static str,
    pub lap_time: f64,
}

/// Your iRacing best as a reference lap for the delta (see `DeltaOut::iracing`).
fn iracing_reference(e: &Engine) -> Option<crate::garage61::Reference> {
    let (car, track, best) = e.iracing_best?;
    let me = usize::try_from(e.info.player_car_idx).ok()?;
    if e.info.driver(me).map(|d| d.car_id) != Some(car) || e.info.track_id != track || best <= 0.0 {
        return None;
    }
    let shape = e.laps.all_time.as_ref().or(e.laps.session.as_ref()).filter(|r| r.lap_time > 0.0 && r.times.len() > 10);
    let (times, source) = match shape {
        Some(r) => (r.times.iter().map(|t| t * best / r.lap_time as f32).collect(), "iracing"),
        None => {
            let n = crate::garage61::REF_STEPS;
            ((0..=n).map(|k| best * k as f32 / n as f32).collect(), "iracingEven")
        }
    };
    Some(crate::garage61::Reference { driver: "iRacing best".into(), lap_time: best as f64, source: source.into(), times, ..Default::default() })
}

fn round(v: f32, digits: i32) -> f32 {
    let m = 10f32.powi(digits);
    (v * m).round() / m
}
fn r3(v: f32) -> f32 {
    round(v, 3)
}
fn opt_time(v: f32) -> Option<f32> {
    (v > 0.0).then(|| r3(v))
}
pub fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0xffffff)
}

fn units(e: &Engine) -> &'static str {
    match e.cfg.units.as_str() {
        "metric" => "metric",
        "imperial" => "imperial",
        _ if e.tel.display_metric => "metric",
        _ => "imperial",
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassOut {
    pub id: String,
    pub name: String,
    pub color: String,
    pub count: usize,
    pub sof: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOut<'a> {
    pub connected: bool,
    /// Your car, its class as the game names it, and which of the app's car classes it is
    /// (for layouts set for a car or class).
    pub player_car: &'a str,
    pub player_class: &'a str,
    pub player_car_class: Option<&'static str>,
    pub source: &'a str,
    pub units: &'a str,
    pub track_id: i64,
    pub track_name: &'a str,
    pub track_config: &'a str,
    pub track_length_km: f32,
    pub track_city: &'a str,
    pub track_country: &'a str,
    pub session_type: &'a str,
    pub session_name: &'a str,
    pub session_state: &'a str,
    /// Rubber on the track (iRacing's words, e.g. "moderately high usage"; "" if unknown).
    pub track_state: &'a str,
    pub is_race: bool,
    pub time_remain: Option<f32>,
    pub time_total: Option<f32>,
    pub laps_remain: Option<i32>,
    /// What ends the session: "laps" (its lap count comes first), "time", or "" (neither).
    pub limited_by: &'static str,
    pub laps_total: Option<i32>,
    pub leader_lap: i32,
    /// Timed sessions: laps left at your pace (the time left over your lap time), and the
    /// laps the session will be (the leader's in a race; yours otherwise), lap-number style.
    pub est_laps_left: Option<f32>,
    pub est_laps_total: Option<i32>,
    /// The race's length in laps at the leader's pace (laps done plus the laps left by the
    /// clock): it counts up past the laps run, changing with the leader's pace.
    pub est_race_laps: Option<f32>,
    pub time_of_day: f32,
    pub track_temp: f32,
    pub track_temp_delta: f32,
    pub air_temp: f32,
    pub wetness: i32,
    pub wetness_label: &'a str,
    pub precipitation: f32,
    pub declared_wet: bool,
    pub weather_trend: &'a str,
    pub wind_speed: f32,
    pub wind_dir: f32,
    pub humidity: f32,
    pub fog: f32,
    pub skies: &'a str,
    pub air_pressure: f32,
    pub flags: Vec<&'static str>,
    pub sof: i32,
    pub classes: Vec<ClassOut>,
    pub incidents: i32,
    pub incident_limit: Option<i32>,
    /// Every incident count that brings a penalty or the disqualification, in order.
    pub incident_limits: Vec<i32>,
    pub num_cars: usize,
    pub league: Option<&'a str>,
    /// iRacing league of the current session (0 if not a league session).
    pub league_id: i64,
    pub official: bool,
    pub subsession_id: i64,
    /// Garage 61, for the car and track now: your best, your optimal lap and your teams' best.
    pub g61_best: Option<f32>,
    pub g61_optimal: Option<f32>,
    pub g61_team: Option<f32>,
}

/// Timed sessions: the laps left at your pace (time left over your lap time), and the lap the
/// session will end on (the leader's in a race, when the clock runs out and they finish the
/// lap they are on; the car you watch otherwise).
/// Estimated laps in a timed session: (laps left at your pace, the lap the leader finishes on,
/// the race's length in laps at the leader's pace: laps done plus the time left over their
/// lap time, e.g. 12.89).
fn estimated_laps(e: &Engine) -> Option<(f32, Option<i32>, Option<f32>)> {
    let t = &e.tel;
    let def = e.session_def()?;
    def.time?;
    let remain = t.session_time_remain;
    if !(0.0..1e6).contains(&remain) {
        return None;
    }
    let focus = t.focus_idx()?;
    let lap = race_clock(e, focus).player_lap;
    if lap <= 0.0 {
        return None;
    }
    let left = (remain / lap as f64) as f32;
    let car = if e.is_race() { e.order.first().map(|r| r.idx).unwrap_or(focus) } else { focus };
    let pace = if car == focus { lap } else { e.green_lap(car) };
    // Progress counts the lap the car is on (lap 12, halfway: 12.5), so the lap the clock runs
    // out on is the whole part of where it will be then; reaching the line just as it does
    // ends the session there. A race ends as the app's chequered flag has it: in iRacing the
    // leader's crossing after the clock runs out brings the white flag and one more lap (and
    // with the white flag out, the lap the leader is on is the last).
    let race = e.is_race();
    let total = (pace > 0.0 && t.cars[car].lap > 0).then(|| {
        if race && e.white_flag_out() {
            return t.cars[car].lap;
        }
        let extra = i32::from(race && e.lap_after_time());
        ((((e.progress(car) + remain / pace as f64) - 1e-3).ceil() as i32 - 1) + extra).max(t.cars[car].lap)
    });
    // Laps done (lap 12, halfway: 11.5) plus the laps the time left allows at their pace.
    let length = (pace > 0.0 && t.cars[car].lap > 0).then(|| ((e.progress(car) - 1.0).max(0.0) + remain / pace as f64) as f32);
    Some((left, total, length))
}

/// What ends the session: its laps or its time. With both set (a lap race with a time cap,
/// as iRacing gives most), whichever the leader reaches first at racing pace.
pub fn limited_by(e: &Engine) -> &'static str {
    let t = &e.tel;
    let Some(def) = e.session_def() else { return "" };
    let laps = def.laps.filter(|&l| l > 0);
    let time = def.time.filter(|&v| v > 0.0 && v < 1e6);
    match (laps, time) {
        (Some(_), None) => "laps",
        (None, Some(_)) => "time",
        (None, None) => "",
        (Some(total), Some(secs)) => {
            let car = e.order.first().map(|r| r.idx).or(t.focus_idx()).unwrap_or(0);
            let pace = e.green_lap(car) as f64;
            // Under way: the laps left against the clock; before it: the whole race.
            let racing =
                t.session_state >= crate::engine::STATE_RACING && (0..30000).contains(&t.session_laps_remain) && (0.0..1e6).contains(&t.session_time_remain);
            let (laps_left, time_left) = if racing { (t.session_laps_remain as f64, t.session_time_remain) } else { (total as f64, secs) };
            if laps_left * pace <= time_left {
                "laps"
            } else {
                "time"
            }
        }
    }
}

pub fn session(e: &Engine) -> SessionOut<'_> {
    let t = &e.tel;
    let def = e.session_def();
    let irs: Vec<i32> = e.order.iter().filter_map(|r| e.static_of(r.idx)).map(|s| s.irating).collect();
    let time_total = def.and_then(|d| d.time).map(|v| v as f32);
    let est = estimated_laps(e);
    let me = usize::try_from(e.info.player_car_idx).ok().and_then(|i| e.info.driver(i));
    let (player_car, player_class) = me.map(|d| (d.car_name.as_str(), d.class_name.as_str())).unwrap_or(("", ""));
    SessionOut {
        connected: e.connected,
        player_car,
        player_class,
        player_car_class: crate::config::car_class_of(player_class, player_car),
        source: e.source,
        units: units(e),
        track_id: e.info.track_id,
        track_name: &e.info.track_display_name,
        track_config: &e.info.track_config,
        track_length_km: e.info.track_length_km,
        track_city: &e.info.track_city,
        track_country: &e.info.track_country,
        session_type: def.map(|d| d.kind.as_str()).unwrap_or(""),
        session_name: def.map(|d| d.name.as_str()).unwrap_or(""),
        track_state: e.info.rubber_state(t.session_num),
        session_state: model::session_state_label(t.session_state),
        is_race: e.is_race(),
        time_remain: (time_total.is_some() && t.session_time_remain >= 0.0 && t.session_time_remain < 1e6).then(|| round(t.session_time_remain as f32, 1)),
        time_total,
        laps_remain: (def.and_then(|d| d.laps).is_some() && t.session_laps_remain >= 0 && t.session_laps_remain < 30000).then_some(t.session_laps_remain),
        laps_total: def.and_then(|d| d.laps),
        limited_by: limited_by(e),
        // Cars in the garage are on lap -1: no lap then.
        leader_lap: e.order.first().map(|r| t.cars[r.idx].lap.max(0)).unwrap_or(0),
        est_laps_left: est.map(|(left, _, _)| round(left, 2)),
        est_laps_total: est.and_then(|(_, total, _)| total),
        est_race_laps: est.and_then(|(_, _, length)| length).map(|v| round(v, 2)),
        time_of_day: t.time_of_day.round(),
        track_temp: round(t.track_temp, 1),
        track_temp_delta: round(e.weather.track_temp_delta(), 1),
        air_temp: round(t.air_temp, 1),
        wetness: t.track_wetness,
        wetness_label: model::wetness_label(t.track_wetness),
        precipitation: round(t.precipitation, 2),
        declared_wet: t.declared_wet,
        weather_trend: e.weather.trend().as_str(),
        wind_speed: round(t.wind_vel, 1),
        wind_dir: round(t.wind_dir.to_degrees().rem_euclid(360.0), 0),
        humidity: round(t.humidity, 2),
        fog: round(t.fog, 2),
        skies: model::skies_label(t.skies),
        air_pressure: round(t.air_pressure, 1),
        flags: flags::names(t.session_flags),
        sof: crate::engine::sof(&irs),
        classes: e
            .classes
            .iter()
            .map(|c| ClassOut { id: c.key.id.clone(), name: c.key.name.clone(), color: hex(c.key.color), count: c.count, sof: c.sof })
            .collect(),
        incidents: t.incidents,
        incident_limit: e.info.incident_limit,
        incident_limits: e.info.incident_limits(),
        num_cars: e.order.len(),
        league: e.resolver.league_name(),
        league_id: e.info.league_id,
        official: e.info.official,
        subsession_id: e.info.subsession_id,
        g61_best: e.g61().and_then(|g| g.personal_best).map(|v| r3(v as f32)),
        g61_optimal: e.g61().and_then(|g| g.optimal).map(|v| r3(v as f32)),
        g61_team: e.g61().and_then(|g| g.team_best).map(|v| r3(v as f32)),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOut {
    pub on_track: bool,
    pub speed: f32,
    pub rpm: f32,
    pub gear: i32,
    pub throttle: f32,
    pub brake: f32,
    pub clutch: f32,
    pub steering: f32,
    pub steering_max: f32,
    pub abs: bool,
    pub shift_rpm: f32,
    /// The best rpm to change up in this gear, learned from your driving (None until it is).
    pub shift_learned: Option<f32>,
    pub redline: f32,
    pub lap: i32,
    pub lap_pct: f32,
    pub lap_time: f32,
    /// Seconds into this lap counted from when you crossed the line, as your reference laps
    /// are recorded (the delta bar's clock). None on an out lap.
    pub lap_clock: Option<f32>,
    pub last_lap: Option<f32>,
    pub best_lap: Option<f32>,
    pub delta_best: Option<f32>,
    pub fuel: f32,
    pub on_pit_road: bool,
    pub position: i32,
    pub class_position: i32,
    pub incidents: i32,
    pub lat_g: f32,
    pub long_g: f32,
    /// Compass heading in degrees of the car being followed (the player, or the camera car
    /// when spectating / in a replay). None when it cannot be known yet.
    pub heading: Option<f32>,
    /// Start lights: "ready" (red), "set", "go" (green) or "" (not showing). Sent with the
    /// player at 60 Hz so the lights go out on the frame they do in the sim.
    pub start: &'static str,
    /// Seconds until a race session's get-in-car / warm-up countdown ends (the grid forms
    /// next); None outside it.
    pub race_start_in: Option<f32>,
    /// A race session is forming up / on its parade laps (the start comes next).
    pub gridding: bool,
    /// Rolling start: "pacing", "oneToGreen", "green" or "" (see `model::rolling_start`).
    pub rolling: &'static str,
}

pub fn player(e: &Engine) -> PlayerOut {
    let t = &e.tel;
    let row = usize::try_from(t.player_idx).ok().and_then(|i| e.row(i));
    PlayerOut {
        on_track: t.is_on_track,
        speed: round(t.speed, 2),
        rpm: t.rpm.round(),
        gear: t.gear,
        throttle: r3(t.throttle),
        brake: r3(t.brake),
        clutch: r3(t.clutch),
        steering: r3(t.steering),
        steering_max: r3(t.steering_max),
        abs: t.abs_active,
        shift_rpm: e.info.shift_rpm,
        shift_learned: usize::try_from(t.gear - 1).ok().and_then(|g| crate::engine::shiftpoints::checked(e.shift.table(), e.info.shift_rpm).get(g).copied().flatten()),
        redline: e.info.redline_rpm,
        lap: t.lap,
        lap_pct: round(t.lap_dist_pct, 4),
        lap_time: r3(t.lap_current_time),
        lap_clock: e.laps.lap_clock(t).map(r3),
        last_lap: opt_time(t.lap_last_time),
        best_lap: opt_time(t.lap_best_time),
        delta_best: t.delta_best_ok.then(|| r3(t.delta_best)),
        fuel: r3(t.fuel_level),
        on_pit_road: t.on_pit_road,
        position: row.map(|r| r.pos).unwrap_or(0),
        class_position: row.map(|r| r.class_pos).unwrap_or(0),
        incidents: t.incidents,
        lat_g: round(t.lat_accel / 9.81, 2),
        long_g: round(t.long_accel / 9.81, 2),
        heading: e.focus_heading().map(|h| round(h, 1)),
        start: model::start_lights(t.session_flags),
        // iRacing counts down to the start in these states; other games' timers mean the race length.
        race_start_in: (e.source != "lmu" && e.is_race() && matches!(t.session_state, 1 | 2) && t.session_time_remain > 0.0 && t.session_time_remain < 3600.0)
            .then(|| round(t.session_time_remain as f32, 1)),
        gridding: e.is_race() && t.session_state == 3,
        // Standing starts have formation laps too: only a rolling start's pace laps count.
        rolling: if e.is_race() && e.info.standing_start == Some(false) { model::rolling_start(t.session_state, t.session_flags) } else { "" },
    }
}

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct SpotterOut {
    /// "left", "right", "both", "left2" (two cars left), "right2", or "" when clear.
    pub state: &'static str,
    /// How far each car alongside is ahead of you (metres, negative = behind), when iRacing's
    /// report says which side it is on. Empty for "both" or an unknown track length.
    pub left: Vec<f32>,
    pub right: Vec<f32>,
    /// The car behind closing too fast as you brake (the dive-bomb alert).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dive: Option<crate::engine::divebomb::DiveAlert>,
}

pub fn spotter(e: &Engine) -> SpotterOut {
    let t = &e.tel;
    let state = match t.car_left_right {
        2 => "left",
        3 => "right",
        4 => "both",
        5 => "left2",
        6 => "right2",
        _ => "",
    };
    // LMU private qualifying: nobody is really beside you (their cars are in other sessions).
    let dive = e.dive.alert.clone();
    if state.is_empty() || !t.driving() || e.alone_on_track() {
        return SpotterOut { dive, ..Default::default() };
    }
    let near = crate::engine::incidents::near_player(t, e.info.track_length_km * 1000.0, 12.0);
    let take = |n: usize| near.iter().take(n).map(|n| round(n.1, 1)).collect::<Vec<_>>();
    let (left, right) = match state {
        "left" => (take(1), vec![]),
        "right" => (vec![], take(1)),
        "left2" => (take(2), vec![]),
        "right2" => (vec![], take(2)),
        _ => (vec![], vec![]),
    };
    SpotterOut { state, left, right, dive }
}

/// One line of the pre-race check.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PrepCheck {
    pub id: String,
    pub label: String,
    pub value: String,
    pub note: String,
    /// "ok", "warn" or "info".
    pub level: &'static str,
}

/// Your starts in this car (start practice).
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartsOut<'a> {
    /// Standing still on track, ready for a practice launch; a start being timed ("race",
    /// "practice").
    pub armed: bool,
    pub live: Option<&'a str>,
    /// Newest first, at most 10.
    pub recent: Vec<&'a crate::engine::raceprep::Start>,
    pub count: usize,
    pub best_to100: Option<f32>,
    pub avg_to100: Option<f32>,
    pub best_reaction: Option<f32>,
    pub avg_reaction: Option<f32>,
    /// The average 0–100 of your last 5 starts against the 5 before (negative: quicker).
    pub trend_to100: Option<f32>,
    pub places_gained: Option<i32>,
}

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrepOut<'a> {
    /// A race that has not started yet (the pre-race check shows).
    pub before_race: bool,
    pub checks: Vec<PrepCheck>,
    pub starts: StartsOut<'a>,
}

/// A car setting's name for the pre-race check, and how far it may be from your last race's
/// before it is pointed out.
fn setting_name(id: &str) -> (&'static str, f32) {
    match id {
        "brakeBias" => ("Brake bias", 0.25),
        "peakBias" => ("Peak brake bias", 0.25),
        "tc" => ("Traction control", 0.5),
        "tc2" => ("Traction control 2", 0.5),
        "abs" => ("ABS", 0.5),
        "throttleMap" => ("Throttle map", 0.5),
        "fuelMix" => ("Fuel mix", 0.5),
        "engineMap" => ("Engine map", 0.5),
        "arbFront" => ("Front anti-roll bar", 0.5),
        "arbRear" => ("Rear anti-roll bar", 0.5),
        _ => ("", 0.5),
    }
}

/// The pre-race check (before a race starts: your fuel for the race, and the car's settings
/// against your last race start in it) and your starts.
pub fn prep(e: &Engine) -> PrepOut<'_> {
    let t = &e.tel;
    let me = usize::try_from(t.player_idx).ok();
    let car_id = me.and_then(|i| e.info.driver(i)).map(|d| d.car_id).unwrap_or(0);
    let key = if car_id > 0 { format!("{}:{car_id}", e.source) } else { String::new() };
    let before_race = e.is_race() && (1..=3).contains(&t.session_state);
    let mut checks = vec![];
    if t.driving() || before_race {
        let fuel = fuel_out(e);
        let units = |l: f32| format!("{l:.1} L");
        if let Some(r) = fuel.race.as_ref().filter(|r| r.fuel.is_some()) {
            let need = r.fuel.unwrap_or(0.0);
            let per = fuel.per_lap_avg.filter(|p| *p > 0.0);
            let laps = per.map(|p| t.fuel_level / p);
            let short = need > t.fuel_level + 0.1;
            checks.push(PrepCheck {
                id: "fuel".into(),
                label: "Fuel".into(),
                value: units(t.fuel_level),
                note: match (short, laps) {
                    (true, Some(l)) => format!("enough for about {l:.0} laps: the race needs {} ({:.0} laps)", units(need), r.laps),
                    (true, None) => format!("the race needs {}", units(need)),
                    (false, _) => format!("enough for the race ({} with your margin)", units(need)),
                },
                level: if short { "warn" } else { "ok" },
            });
        }
        let now = car_settings(e).items;
        match e.prep.last_setup(&key) {
            Some(last) => {
                for (id, was) in &last.settings {
                    let (name, tol) = setting_name(id);
                    let Some(cur) = now.iter().find(|s| s.id == id.as_str()) else { continue };
                    if name.is_empty() {
                        continue;
                    }
                    let fmt = |v: f32| if id.contains("ias") { format!("{v:.1}%") } else { format!("{}", round(v, 1)) };
                    let differs = (cur.value - was).abs() > tol;
                    checks.push(PrepCheck {
                        id: id.clone(),
                        label: name.into(),
                        value: fmt(cur.value),
                        note: if differs {
                            format!(
                                "{} at your last race in this car{}",
                                fmt(*was),
                                if last.track.is_empty() { String::new() } else { format!(" ({})", last.track) }
                            )
                        } else {
                            "as at your last race in this car".into()
                        },
                        level: if differs { "warn" } else { "ok" },
                    });
                }
            }
            None if !key.is_empty() => checks.push(PrepCheck {
                id: "noRace".into(),
                label: "Car settings".into(),
                value: String::new(),
                note: "no earlier race start in this car to compare with: kept from this race on".into(),
                level: "info",
            }),
            None => {}
        }
    }
    // Your starts.
    let all = e.prep.starts(&key);
    let recent: Vec<&crate::engine::raceprep::Start> = all.iter().rev().take(10).collect();
    let to100: Vec<f32> = all.iter().filter_map(|s| s.to100).collect();
    let reactions: Vec<f32> = all.iter().filter_map(|s| s.reaction).collect();
    let avg = |v: &[f32]| (!v.is_empty()).then(|| round(v.iter().sum::<f32>() / v.len() as f32, 3));
    let last10 = |v: &[f32]| v[v.len().saturating_sub(10)..].to_vec();
    let trend = (to100.len() >= 6).then(|| {
        let n = to100.len();
        let a = &to100[n - 5..];
        let b = &to100[n.saturating_sub(10)..n - 5];
        round(a.iter().sum::<f32>() / a.len() as f32 - b.iter().sum::<f32>() / b.len() as f32, 3)
    });
    let gained: Vec<i32> = all.iter().filter_map(|s| Some(s.grid? - s.first_corner?)).collect();
    PrepOut {
        before_race,
        checks,
        starts: StartsOut {
            armed: e.prep.armed(t),
            live: e.prep.live_kind(),
            count: all.len(),
            best_to100: to100.iter().copied().min_by(f32::total_cmp),
            avg_to100: avg(&last10(&to100)),
            best_reaction: reactions.iter().copied().min_by(f32::total_cmp),
            avg_reaction: avg(&last10(&reactions)),
            trend_to100: trend,
            places_gained: (!gained.is_empty()).then(|| gained.iter().sum()),
            recent,
        },
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentsOut<'a> {
    pub total: i32,
    pub limit: Option<i32>,
    /// A replay is playing, so the replay buttons can jump to an incident.
    pub can_replay: bool,
    pub session_num: i32,
    pub list: &'a [crate::engine::incidents::Incident],
}

pub fn incidents_out(e: &Engine) -> IncidentsOut<'_> {
    IncidentsOut {
        total: e.tel.incidents,
        limit: e.info.incident_limit,
        can_replay: e.tel.is_replay_playing,
        session_num: e.tel.session_num,
        // Only the newest: the overlay shows up to 30, however many are kept.
        list: &e.incidents.list[e.incidents.list.len().saturating_sub(crate::engine::incidents::SENT)..],
    }
}

#[derive(Serialize)]
pub struct CarDot<'a> {
    pub i: usize,
    pub p: f32,
    pub n: &'a str,
    pub c: String,
    pub cls: &'a str,
    pub pos: i32,
    pub cpos: i32,
    pub pit: bool,
    pub off: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarsOut<'a> {
    pub focus: Option<usize>,
    pub player: Option<usize>,
    pub sectors: &'a [f32],
    pub cars: Vec<CarDot<'a>>,
    /// Sector times of the focus car for the track map's sector colours.
    pub sector_times: SectorTimesOut<'a>,
    /// Where a car has caused a yellow, or was given the meatball, until it clears.
    pub flags: Vec<FlagMark>,
    /// Where the Garage 61 reference lap is at your lap's time (the ghost car), lap fraction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ghost: Option<f32>,
    /// How much each stretch of your lap varies between your recent clean laps (seconds,
    /// equal stretches from the line), and from how many laps; empty under 3.
    #[serde(skip_serializing_if = "<[f32]>::is_empty")]
    pub consistency: &'a [f32],
    pub consistency_laps: usize,
}

/// A flag on the track map: the car (`i`), where it happened (`p`, lap fraction), and
/// `k`: "yellow" or "repair" (meatball).
#[derive(Serialize)]
pub struct FlagMark {
    pub i: usize,
    pub p: f32,
    pub k: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorTimesOut<'a> {
    pub starts: &'a [f32],
    pub last: &'a [Option<crate::engine::sectors::SectorTime>],
    pub lap: u32,
    /// Seconds since the focus car last crossed the line.
    pub lap_end_ago: Option<f64>,
    /// What a sector can be coloured against, per sector: your best this session, your best
    /// ever (this car and track), and the fastest anyone in the focus car's class has driven it
    /// this session.
    pub session_best: Vec<Option<f64>>,
    pub all_time_best: Vec<Option<f64>>,
    pub fastest: Vec<Option<f32>>,
    /// The Garage 61 reference lap's time in each sector (so the map can colour sectors
    /// before you have set a lap).
    pub garage61: Vec<Option<f32>>,
}

pub fn cars(e: &Engine) -> CarsOut<'_> {
    let t = &e.tel;
    // LMU private qualifying: the others drive in sessions of their own, so the map shows you.
    let alone = e.alone_on_track();
    let me = t.focus_idx().or(usize::try_from(t.player_idx).ok());
    CarsOut {
        focus: t.focus_idx(),
        player: usize::try_from(t.player_idx).ok(),
        sectors: &e.info.sectors,
        sector_times: SectorTimesOut {
            starts: &e.sectors.starts,
            last: &e.sectors.last,
            lap: e.sectors.lap,
            lap_end_ago: e.sectors.lap_end_at.map(|at| round((t.session_time - at) as f32, 1) as f64),
            session_best: e.laps.best_sectors.iter().map(|v| v.map(|x| round(x as f32, 3) as f64)).collect(),
            all_time_best: e.laps.best_sectors_ever.iter().map(|v| v.map(|x| round(x as f32, 3) as f64)).collect(),
            fastest: {
                // The class of the car the map follows.
                let class = me.and_then(|i| e.static_of(i)).map(|s| s.class.id.as_str());
                let n = e.sectors.starts.len();
                (0..n)
                    .map(|k| {
                        e.sector_times
                            .cars
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| class.is_none_or(|c| e.static_of(*i).is_some_and(|s| s.class.id == c)))
                            .filter_map(|(_, c)| c.best.get(k).copied().flatten())
                            .min_by(f32::total_cmp)
                            .map(r3)
                    })
                    .collect()
            },
            garage61: {
                let r = e.g61().and_then(|g| g.reference.as_ref()).filter(|r| r.times.len() > 2 && me == usize::try_from(t.player_idx).ok());
                let st = &e.sectors.starts;
                r.map(|r| {
                    (0..st.len())
                        .map(|k| {
                            let end = st.get(k + 1).copied().unwrap_or(1.0);
                            Some(r3(ref_time(&r.times, end) - ref_time(&r.times, st[k])))
                        })
                        .collect()
                })
                .unwrap_or_default()
            },
        },
        cars: e
            .order
            .iter()
            .filter(|r| t.cars[r.idx].in_world() && (!alone || Some(r.idx) == me))
            .filter_map(|r| {
                let s = e.static_of(r.idx)?;
                let c = &t.cars[r.idx];
                Some(CarDot {
                    i: r.idx,
                    p: round(c.pct, 4),
                    n: &s.number,
                    c: hex(s.class.color),
                    cls: &s.class.id,
                    pos: r.pos,
                    cpos: r.class_pos,
                    pit: c.on_pit_road,
                    off: c.surface == surface::OFF_TRACK,
                })
            })
            .collect(),
        flags: e
            .order
            .iter()
            .filter(|r| t.cars[r.idx].in_world() && (!alone || Some(r.idx) == me))
            .flat_map(|r| {
                let h = &e.hist[r.idx];
                let y = h.yellow_at.map(|p| FlagMark { i: r.idx, p: round(p, 4), k: "yellow" });
                let m = h.repair_at.map(|p| FlagMark { i: r.idx, p: round(p, 4), k: "repair" });
                y.into_iter().chain(m)
            })
            .collect(),
        ghost: e
            .g61()
            .and_then(|g| g.reference.as_ref())
            .filter(|r| r.times.len() > 2 && me == usize::try_from(t.player_idx).ok())
            .zip(e.laps.lap_clock(t).filter(|c| *c > 0.0))
            .map(|(r, clock)| round(ref_pct(&r.times, clock), 4)),
        consistency: if me == usize::try_from(t.player_idx).ok() { &e.laps.consistency } else { &[] },
        consistency_laps: e.laps.consistency_laps,
    }
}

/// Fields shared by relative, standings, safety and battle rows: which car, and whether it
/// is yours or the one being watched. Its fixed details come on the `drivers` topic (see
/// `DriverInfo`): the rows are sent many times a second, those only when they change.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverOut {
    pub idx: usize,
    pub is_player: bool,
    pub is_focus: bool,
}

pub fn driver(e: &Engine, s: &Static) -> DriverOut {
    DriverOut { idx: s.idx, is_player: s.idx as i32 == e.tel.player_idx, is_focus: Some(s.idx) == e.tel.focus_idx() }
}

/// A car's fixed details, merged into its rows by the client (ui/src/lib/client.ts).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverInfo<'a> {
    pub idx: usize,
    pub number: &'a str,
    pub name: &'a str,
    pub abbrev: &'a str,
    pub team: &'a str,
    pub car: &'a str,
    pub class_id: &'a str,
    pub class_name: &'a str,
    pub class_color: String,
    /// Secondary class (League builder): "" when the driver has none.
    pub class2_id: &'a str,
    pub class2_name: &'a str,
    pub class2_color: String,
    pub user_id: i64,
    pub car_id: i64,
    pub irating: i32,
    pub license: &'a str,
    pub license_color: String,
    pub club: &'a str,
    /// The flair iRacing sent (country flag choice), raw.
    pub flair: &'a str,
    /// ISO country code for the flag ("" if unknown).
    pub country: &'a str,
    pub make: &'a str,
    /// League team (Team builder): colour ("" for none), short name, logo URLs ("" for none).
    pub team_color: String,
    pub team_short: &'a str,
    pub team_logo: String,
    pub team_logo_small: String,
}

#[derive(Serialize)]
pub struct DriversOut<'a> {
    pub cars: Vec<DriverInfo<'a>>,
}

pub fn drivers(e: &Engine) -> DriversOut<'_> {
    DriversOut { cars: e.statics.iter().flatten().map(driver_info).collect() }
}

pub fn driver_info(s: &Static) -> DriverInfo<'_> {
    DriverInfo {
        idx: s.idx,
        number: &s.number,
        name: &s.name,
        abbrev: &s.abbrev,
        team: &s.team,
        car: &s.car,
        class_id: &s.class.id,
        class_name: &s.class.name,
        class_color: hex(s.class.color),
        class2_id: s.class2.as_ref().map_or("", |c| c.id.as_str()),
        class2_name: s.class2.as_ref().map_or("", |c| c.name.as_str()),
        class2_color: s.class2.as_ref().map(|c| hex(c.color)).unwrap_or_default(),
        user_id: s.user_id,
        car_id: s.car_id,
        irating: s.irating,
        license: &s.lic,
        license_color: hex(s.lic_color),
        club: &s.club,
        flair: &s.flair,
        country: &s.country,
        make: &s.make,
        team_color: s.team_color.map(hex).unwrap_or_default(),
        team_short: &s.team_short,
        team_logo: team_logo_url(&s.team_logo),
        team_logo_small: team_logo_url(&s.team_logo_small),
    }
}

/// Where the overlays load a team logo from ("" for none).
fn team_logo_url(file: &str) -> String {
    if file.is_empty() {
        String::new()
    } else {
        format!("/team-logos/{file}")
    }
}

/// Per-car extras shared by relative and standings rows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extras {
    /// Current race lap.
    pub lap: i32,
    /// "pit" | "out" | "lap"
    pub stint_state: &'static str,
    pub stint_lap: Option<i32>,
    pub best_lap: Option<f32>,
    pub last_lap: Option<f32>,
    /// Best lap is the fastest of the class.
    pub class_best: bool,
    /// Last lap was this driver's best so far (personal best).
    pub last_is_pb: bool,
    /// Has taken the chequered flag.
    pub finished: bool,
    pub laps_led: i32,
    /// Flags for this car: "yellow" (caused one), "black", "disqualify", "repair", "slow"
    /// (slow-down penalty, iRacing's furled black flag), "blue".
    pub flags: Vec<&'static str>,
    /// "DT", "S&G 40s", "+5s" ... and whether it has just been served.
    pub penalty: Option<String>,
    pub penalty_served: bool,
    pub incidents: Option<i32>,
    /// Estimated iRating change if the race finished now (official races).
    pub ir_delta: Option<i32>,
    /// Rough estimated safety-rating change this session.
    pub sr_delta: Option<f32>,
    /// League points for the current position and the projected championship total.
    pub points: Option<f32>,
    pub season_points: Option<f32>,
    /// Serving a slow-down penalty: for how long, and the time given up so far (estimated).
    pub slowdown: Option<SlowdownOut>,
    /// Fuel put in at pit stops, where the game tells it for this car (LMU: every car;
    /// iRacing: only the player).
    pub fuel_added: Option<FuelAddedOut>,
    /// Seconds stood in the pit box at the last stop (or this one, live).
    pub pit_time: Option<PitTimeOut>,
    /// The lap the car last came into the pits on (none before its first stop).
    pub pit_lap: Option<i32>,
    /// Fuel or virtual energy left, where the game tells it for this car (LMU: every car;
    /// iRacing: only the player).
    pub fuel_left: Option<FuelLeftOut>,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct FuelLeftOut {
    pub value: f32,
    /// "L" (litres) or "%" (of a full tank, or of the virtual energy allowance).
    pub unit: &'static str,
    /// Virtual energy (LMU's Hypercar, LMGT3...) rather than fuel.
    pub energy: bool,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct PitTimeOut {
    /// Being serviced (fuel, tyres, repairs).
    pub service: f32,
    /// Serving a penalty (stop-and-go).
    pub penalty: f32,
    /// The stop is still going on (in the box, or not yet out of the pit lane).
    pub live: bool,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct FuelAddedOut {
    /// At the last stop, or so far at the stop under way.
    pub last: f32,
    /// Over the session.
    pub total: f32,
    /// "L" (litres) or "%" (of a full tank).
    pub unit: &'static str,
    /// Filling up now.
    pub filling: bool,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct SlowdownOut {
    pub seconds: f32,
    pub lost: f32,
}

pub fn extras(e: &Engine, idx: usize) -> Extras {
    let c = &e.tel.cars[idx];
    let (stint_state, stint_lap) = match e.stint(idx) {
        Stint::Pit => ("pit", None),
        Stint::OutLap => ("out", None),
        Stint::Lap(n) => ("lap", Some(n)),
    };
    let (points, season_points) = e.points(idx);
    let penalty = e.penalty(idx);
    let best = e.best_lap(idx);
    let last = e.last_lap(idx);
    let class_id = e.static_of(idx).map(|s| s.class.id.as_str());
    let class_best = e.classes.iter().find(|k| Some(k.key.id.as_str()) == class_id).and_then(|k| k.best_lap).map(|b| b.1);
    let ir_ok = e.info.official || !e.cfg.ratings_official_only;
    Extras {
        lap: c.lap.max(0),
        stint_state,
        stint_lap,
        best_lap: best.map(r3),
        last_lap: last.map(r3),
        class_best: best.is_some() && class_best == best,
        last_is_pb: matches!((last, best), (Some(l), Some(b)) if (l - b).abs() < 1e-3),
        finished: e.hist[idx].finished,
        laps_led: e.hist[idx].laps_led_overall,
        flags: e.car_flags(idx),
        penalty: penalty.as_ref().map(|p| p.0.clone()),
        penalty_served: penalty.is_some_and(|p| p.1),
        incidents: e.incidents_visible(idx).then(|| e.incidents(idx)),
        ir_delta: if ir_ok { e.ir_delta(idx).map(|v| v.round() as i32) } else { None },
        sr_delta: if ir_ok { e.sr_delta(idx).map(|v| round(v, 2)) } else { None },
        points,
        season_points,
        slowdown: e.hist[idx]
            .slowdown_since
            .map(|since| SlowdownOut { seconds: round((e.tel.session_time - since) as f32, 1), lost: round(e.hist[idx].slowdown_lost, 1) }),
        fuel_added: e.hist[idx].fuel_added().map(|(last, total)| FuelAddedOut {
            last: round(last, 1),
            total: round(total, 1),
            unit: if e.hist[idx].fuel_litres { "L" } else { "%" },
            filling: e.hist[idx].fuel_filling,
        }),
        fuel_left: fuel_left(e, idx),
        pit_time: e.hist[idx].pit_time().map(|(p, live)| PitTimeOut { service: round(p.service, 1), penalty: round(p.penalty, 1), live }),
        pit_lap: (e.hist[idx].pit_stops > 0 && e.hist[idx].last_pit_lap > 0).then_some(e.hist[idx].last_pit_lap),
    }
}

fn fuel_left(e: &Engine, idx: usize) -> Option<FuelLeftOut> {
    let c = &e.tel.cars[idx];
    let player = usize::try_from(e.tel.player_idx).ok() == Some(idx);
    // The player's own energy from telemetry when the per-car figure is missing.
    let energy = c.energy.or(if player { e.tel.virtual_energy } else { None });
    if let Some(v) = energy {
        return Some(FuelLeftOut { value: round(v, 0), unit: "%", energy: true });
    }
    if let Some(f) = c.fuel {
        return Some(FuelLeftOut { value: round(f * 100.0, 0), unit: "%", energy: false });
    }
    (player && e.tel.fuel_level > 0.0).then(|| FuelLeftOut { value: round(e.tel.fuel_level, 1), unit: "L", energy: false })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelRow {
    #[serde(flatten)]
    pub d: DriverOut,
    #[serde(flatten)]
    pub x: Extras,
    /// On-track gap to the focus car (positive = ahead).
    pub gap: f32,
    /// Race gap to the class leader and to the car ahead in class.
    pub gap_leader: Option<f32>,
    pub gap_leader_laps: i32,
    pub interval: Option<f32>,
    pub interval_laps: i32,
    pub position: i32,
    pub class_position: i32,
    /// +1 = lapping you (a lap ahead), -1 = you are lapping them.
    pub lap_diff: i32,
    pub on_pit_road: bool,
    pub off_track: bool,
    pub tire_wet: Option<bool>,
}

#[derive(Serialize)]
pub struct RelativeOut {
    pub rows: Vec<RelRow>,
    /// A team event: the name column can show team names.
    pub team_racing: bool,
}

/// How many cars either side of you the relative needs: as many as the relative overlay showing
/// the most does (any relative overlay, as a disabled one may still be used in OBS), at most 10.
pub fn relative_side(cfg: &crate::config::Config) -> usize {
    const MAX: usize = 10;
    let wanted = |o: &crate::config::OverlayInstance, key: &str| o.settings.get(key).and_then(|v| v.as_f64()).map_or(4, |v| v.max(0.0).ceil() as usize);
    cfg.overlays.iter().filter(|o| o.kind == "relative").map(|o| wanted(o, "carsAhead").max(wanted(o, "carsBehind"))).max().unwrap_or(MAX).min(MAX)
}

pub fn relative(e: &Engine) -> RelativeOut {
    relative_with(e, relative_side(&e.cfg))
}

/// The relative with `side` cars either side of you.
pub fn relative_with(e: &Engine, side: usize) -> RelativeOut {
    let t = &e.tel;
    let Some(focus) = t.focus_idx() else { return RelativeOut { rows: vec![], team_racing: e.info.team_racing } };
    let race = e.is_race();
    let fprog = e.progress(focus);
    let alone = e.alone_on_track();
    let mut rows: Vec<RelRow> = e
        .order
        .iter()
        .filter(|r| t.cars[r.idx].in_world() && (!alone || r.idx == focus))
        .filter_map(|r: &Row| {
            let s = e.static_of(r.idx)?;
            let c = &t.cars[r.idx];
            let gap = if r.idx == focus { 0.0 } else { e.relative_gap(focus, r.idx) };
            let mut dp = c.pct - t.cars[focus].pct;
            if dp > 0.5 {
                dp -= 1.0;
            } else if dp < -0.5 {
                dp += 1.0;
            }
            let lap_diff = if race { (e.progress(r.idx) - fprog - dp as f64).round() as i32 } else { 0 };
            Some(RelRow {
                d: driver(e, s),
                x: extras(e, r.idx),
                gap: r3(gap),
                gap_leader: r.gap.map(r3),
                gap_leader_laps: r.gap_laps,
                interval: r.interval.map(r3),
                interval_laps: r.interval_laps,
                position: r.pos,
                class_position: r.class_pos,
                lap_diff,
                on_pit_road: c.on_pit_road,
                off_track: c.surface == surface::OFF_TRACK,
                tire_wet: e.info.tire_shown(c),
            })
        })
        .collect();
    rows.sort_by(|a, b| b.gap.total_cmp(&a.gap));
    let me = rows.iter().position(|r| r.d.idx == focus).unwrap_or(0);
    let start = me.saturating_sub(side);
    let end = (me + side + 1).min(rows.len());
    RelativeOut { rows: rows.drain(start..end).collect(), team_racing: e.info.team_racing }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandRow {
    #[serde(flatten)]
    pub d: DriverOut,
    #[serde(flatten)]
    pub x: Extras,
    pub position: i32,
    pub class_position: i32,
    pub gap: Option<f32>,
    pub gap_laps: i32,
    pub interval: Option<f32>,
    pub interval_laps: i32,
    /// Gap and interval overall (to P1 and the car ahead), for a single overall list.
    pub gap_overall: Option<f32>,
    pub gap_overall_laps: i32,
    pub interval_overall: Option<f32>,
    pub interval_overall_laps: i32,
    pub is_class_best: bool,
    pub laps: i32,
    pub on_pit_road: bool,
    pub in_world: bool,
    pub pit_stops: i32,
    pub stint_laps: i32,
    pub positions_gained: Option<i32>,
    pub tire_wet: Option<bool>,
    pub progress: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandClass {
    #[serde(flatten)]
    pub class: ClassOut,
    pub best_lap: Option<f32>,
    pub rows: Vec<StandRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandingsOut<'a> {
    pub is_race: bool,
    /// A team event: the name column can show team names.
    pub team_racing: bool,
    pub focus_class: Option<&'a str>,
    pub classes: Vec<StandClass>,
}

pub fn standings(e: &Engine) -> StandingsOut<'_> {
    let t = &e.tel;
    let mut classes: Vec<StandClass> = e
        .classes
        .iter()
        .map(|c| StandClass {
            class: ClassOut { id: c.key.id.clone(), name: c.key.name.clone(), color: hex(c.key.color), count: c.count, sof: c.sof },
            best_lap: c.best_lap.map(|b| r3(b.1)),
            rows: vec![],
        })
        .collect();
    for r in &e.order {
        let Some(s) = e.static_of(r.idx) else { continue };
        let Some(ci) = e.classes.iter().position(|c| c.key.id == s.class.id) else { continue };
        let c = &t.cars[r.idx];
        let h = &e.hist[r.idx];
        classes[ci].rows.push(StandRow {
            d: driver(e, s),
            x: extras(e, r.idx),
            position: r.pos,
            class_position: r.class_pos,
            gap: r.gap.map(r3),
            gap_laps: r.gap_laps,
            interval: r.interval.map(r3),
            interval_laps: r.interval_laps,
            gap_overall: r.gap_overall.map(r3),
            gap_overall_laps: r.gap_overall_laps,
            interval_overall: r.interval_overall.map(r3),
            interval_overall_laps: r.interval_overall_laps,
            is_class_best: e.classes[ci].best_lap.is_some_and(|b| b.0 == r.idx),
            laps: c.lap_completed.max(0),
            on_pit_road: c.on_pit_road,
            in_world: c.in_world(),
            pit_stops: h.pit_stops,
            stint_laps: (c.lap - h.stint_start_lap).max(0),
            positions_gained: (h.start_class_pos > 0 && e.is_race()).then(|| h.start_class_pos - r.class_pos),
            tire_wet: e.info.tire_shown(c),
            progress: round(e.progress(r.idx) as f32, 3),
        });
    }
    // The class of the car followed; in the garage or the menus (no car on track) your own
    // class, so "my class only" still shows it.
    let player = usize::try_from(t.player_idx).ok();
    let focus_class = t.focus_idx().or(player).and_then(|f| e.static_of(f)).map(|s| s.class.id.as_str());
    StandingsOut { is_race: e.is_race(), team_racing: e.info.team_racing, focus_class, classes }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FuelOut<'a> {
    pub level: f32,
    pub capacity: f32,
    pub pct: f32,
    pub per_lap_avg: Option<f32>,
    pub per_lap_last: Option<f32>,
    pub per_lap_max: Option<f32>,
    pub laps_sampled: usize,
    /// Every lap is averaged, not only clean ones.
    pub any_laps: bool,
    /// How many of the last clean laps the average is over (Strategy → Fuel).
    pub avg_laps: usize,
    pub laps_in_tank: Option<f32>,
    pub use_per_hour: f32,
    pub laps_remaining: Option<f32>,
    pub lap_time: Option<f32>,
    pub fuel_to_finish: Option<f32>,
    pub fuel_to_add: Option<f32>,
    pub stops: Option<i32>,
    pub laps_per_tank: Option<f32>,
    pub target_per_lap: Option<f32>,
    pub save_per_lap: Option<f32>,
    pub window_opens_lap: Option<i32>,
    pub window_closes_lap: Option<i32>,
    pub margin_laps: f32,
    pub history: Vec<f32>,
    /// What this car used here in earlier sessions.
    pub expected: Option<&'a fuel::ComboRecord>,
    /// "session" (laps driven now), "history" (earlier sessions, until enough laps now) or
    /// "garage61" (your laps here on Garage 61, before the app has seen any).
    pub estimate_from: &'static str,
    /// The race ahead, before it starts (practice, qualifying, the grid).
    pub race: Option<RaceEstimateOut>,
    /// This lap against the fuel per lap you can use (fuel save coach).
    pub coach: Option<FuelCoachOut>,
}

/// The lap in progress against a fuel per lap: what this point of the lap should have used
/// (by the shape of your last clean lap) and what it has.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FuelCoachOut {
    /// "save" (the per lap that makes the finish on fewer stops) or "average" (your average).
    pub against: &'static str,
    pub per_lap: f32,
    pub used: f32,
    pub expected: f32,
    /// expected - used: above 0, under it (saving); below 0, over it.
    pub delta: f32,
    /// This lap's use if the rest goes like the part driven (from a tenth of the lap on).
    pub projected: Option<f32>,
}

/// How long the race will be and what it takes, worked out before the start.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceEstimateOut {
    pub laps: f32,
    /// Set by laps (else estimated from the race's time and your lap time).
    pub exact: bool,
    /// The race's time limit, minutes.
    pub minutes: Option<f32>,
    /// The lap time the estimate uses.
    pub lap_time: f32,
    /// Fuel for the whole race with your margin; the stops it takes starting full; what to
    /// start with (no more than a full tank).
    pub fuel: Option<f32>,
    pub stops: Option<i32>,
    pub start_fuel: Option<f32>,
    /// "session" (from the game) or "settings" (the race length you set).
    pub from: &'static str,
}

/// The race ahead and its length (laps, seconds), before it starts: the race session itself
/// before the green, else the next race of the event, else the length set in the settings.
fn race_ahead(e: &Engine) -> Option<(Option<i32>, Option<f64>, &'static str)> {
    let cur = e.session_def();
    if let Some(d) = cur.filter(|d| d.is_race()) {
        return (e.tel.session_state < crate::engine::STATE_RACING).then_some((d.laps, d.time, "session"));
    }
    let num = e.tel.session_num;
    if let Some(d) = e.info.sessions.iter().find(|s| s.is_race() && s.num > num) {
        return Some((d.laps, d.time, "session"));
    }
    let c = &e.cfg.fuel;
    (c.race_minutes > 0.0 || c.race_laps > 0)
        .then(|| ((c.race_laps > 0).then_some(c.race_laps), (c.race_minutes > 0.0).then_some(c.race_minutes as f64 * 60.0), "settings"))
}

pub fn race_clock(e: &Engine, focus: usize) -> fuel::RaceClock {
    let t = &e.tel;
    let def = e.session_def();
    let leader = e.order.first().map(|r| r.idx).unwrap_or(focus);
    let n = e.cfg.fuel.avg_laps;
    let earlier = e.fuel_history.get(&e.fuel_key()).map(|x| x.lap_time).filter(|t| *t > 0.0);
    // Racing pace, never laps behind the safety car: the race is planned as if it went green
    // now (a caution still out only leaves fuel spare).
    let player_lap = e.fuel.lap_time(n).or(earlier).unwrap_or_else(|| e.green_lap(focus));
    let race = e.is_race();
    fuel::RaceClock {
        laps_total: def.and_then(|d| d.laps).filter(|_| race),
        time_remaining: def.and_then(|d| d.time).map(|_| t.session_time_remain),
        // Laps done: the lap a car is on counts from 1 (lap 11 a quarter round is 10.25 done).
        leader_progress: if race { e.progress(leader) } else { e.progress(focus) } - 1.0,
        leader_lap: if race && leader != focus { e.green_lap(leader) } else { player_lap },
        player_progress: e.progress(focus) - 1.0,
        player_lap,
        lap_after_time: race && e.lap_after_time(),
        white_flag: race && e.white_flag_out(),
        leader_finished: race && e.leader_finished(),
    }
}

pub fn fuel_out(e: &Engine) -> FuelOut<'_> {
    let t = &e.tel;
    let cfg = &e.cfg.fuel;
    let n = cfg.avg_laps;
    let expected = e.fuel_history.get(&e.fuel_key());
    // Until a lap has been timed this session, plan with what the car used here before.
    let session_avg = e.fuel.average(n);
    // Not driven here with the app yet: your laps on Garage 61 (iRacing's fuel, in litres).
    let g61_fuel = if e.source == "iracing" { e.g61().and_then(|g| g.fuel_per_lap).filter(|v| *v > 0.0) } else { None };
    let avg = session_avg.or(expected.map(|x| x.per_lap)).or(g61_fuel);
    let capacity = e.info.fuel_capacity();
    let focus = usize::try_from(t.player_idx).ok().filter(|&i| i < t.cars.len());
    let mut laps_left = focus.and_then(|f| fuel::laps_remaining(&race_clock(e, f))).map(|v| v as f32);
    // Before the race: its length from its laps or time and your lap time.
    let race = race_ahead(e).and_then(|(laps, secs, from)| {
        let lap_time = focus.map(|f| race_clock(e, f).player_lap).filter(|l| *l > 0.0)?;
        let (n, exact) = fuel::race_laps(laps, secs, lap_time, e.lap_after_time())?;
        let need = avg.filter(|a| *a > 0.0).map(|a| (n + cfg.margin_laps) * a);
        Some(RaceEstimateOut {
            laps: n,
            exact,
            minutes: secs.map(|t| round((t / 60.0) as f32, 1)),
            lap_time: r3(lap_time),
            fuel: need.map(|v| round(v, 2)),
            stops: need.filter(|_| capacity > 0.0).map(|v| ((v - capacity) / capacity).ceil().max(0.0) as i32),
            start_fuel: need.map(|v| round(if capacity > 0.0 { v.min(capacity) } else { v }, 2)),
            from,
        })
    });
    // On the grid the calculator plans the race now, not what is left of the session.
    if e.is_race() && t.session_state < crate::engine::STATE_RACING {
        if let Some(r) = &race {
            laps_left = Some(r.laps);
        }
    }
    let plan = match (avg, laps_left) {
        (Some(a), Some(l)) => Some(fuel::plan(t.fuel_level, capacity, a, l, cfg.margin_laps)),
        _ => None,
    };
    let lap = t.lap.max(0);
    FuelOut {
        level: r3(t.fuel_level),
        capacity: r3(capacity),
        pct: r3(t.fuel_level_pct),
        per_lap_avg: avg.map(r3),
        per_lap_last: e.fuel.laps.back().map(|l| r3(l.used)),
        per_lap_max: e.fuel.max(n).map(r3),
        laps_sampled: e.fuel.laps.iter().filter(|l| e.fuel.counts(l)).count(),
        any_laps: cfg.any_laps,
        avg_laps: n,
        laps_in_tank: avg.filter(|a| *a > 0.0).map(|a| round(t.fuel_level / a, 2)),
        use_per_hour: round(t.fuel_use_per_hour, 2),
        laps_remaining: laps_left.map(|v| round(v, 2)),
        lap_time: e.fuel.lap_time(n).map(r3),
        fuel_to_finish: plan.as_ref().map(|p| round(p.fuel_to_finish, 2)),
        fuel_to_add: plan.as_ref().map(|p| round(p.fuel_to_add, 2)),
        stops: plan.as_ref().map(|p| p.stops),
        laps_per_tank: plan.as_ref().filter(|p| p.laps_per_tank > 0.0).map(|p| round(p.laps_per_tank, 1)),
        target_per_lap: plan.as_ref().filter(|p| p.target_per_lap > 0.0).map(|p| r3(p.target_per_lap)),
        save_per_lap: match (&plan, avg) {
            (Some(p), Some(a)) if p.stops >= 1 && p.target_per_lap > 0.0 => {
                // How much to save per lap to skip the last stop: fuel available over the
                // remaining stints vs. what is needed.
                let tank_after_stops = t.fuel_level + capacity * (p.stops - 1) as f32;
                let target = tank_after_stops / (laps_left.unwrap_or(0.0) + cfg.margin_laps);
                // Only worth showing when the saving is realistic (<= 12% of current use).
                let save = a - target;
                (save > 0.0 && save <= a * 0.12).then(|| r3(save))
            }
            _ => None,
        },
        coach: {
            let save = match (&plan, avg) {
                (Some(p), Some(a)) if p.stops >= 1 && p.target_per_lap > 0.0 => {
                    let tank_after_stops = t.fuel_level + capacity * (p.stops - 1) as f32;
                    let target = tank_after_stops / (laps_left.unwrap_or(0.0) + cfg.margin_laps);
                    let s = a - target;
                    (s > 0.0 && s <= a * 0.12).then_some(target)
                }
                _ => None,
            };
            let reference = save.map(|v| ("save", v)).or(avg.map(|a| ("average", a)));
            match (reference, e.fuel.lap_used()) {
                (Some((against, per_lap)), Some(used)) if t.is_on_track && !t.on_pit_road && per_lap > 0.0 && (0.02..1.0).contains(&t.lap_dist_pct) => {
                    let share = e.fuel.share_at(t.lap_dist_pct);
                    let expected = per_lap * share;
                    Some(FuelCoachOut {
                        against,
                        per_lap: r3(per_lap),
                        used: r3(used),
                        expected: r3(expected),
                        delta: r3(expected - used),
                        projected: (share > 0.1).then(|| r3(used / share)),
                    })
                }
                _ => None,
            }
        },
        window_opens_lap: plan.as_ref().filter(|p| p.stops > 0).map(|p| lap + p.window_opens_in.ceil() as i32),
        window_closes_lap: plan.as_ref().filter(|p| p.stops > 0).map(|p| lap + p.window_closes_in.floor() as i32),
        margin_laps: cfg.margin_laps,
        history: e.fuel.laps.iter().rev().filter(|l| e.fuel.counts(l)).take(10).map(|l| r3(l.used)).collect(),
        expected,
        estimate_from: if session_avg.is_some() {
            "session"
        } else if expected.is_some() {
            "history"
        } else if g61_fuel.is_some() {
            "garage61"
        } else {
            "none"
        },
        race,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleCar {
    #[serde(flatten)]
    pub d: DriverOut,
    pub position: i32,
    pub class_position: i32,
    pub gap: Option<f32>,
    pub gap_laps: i32,
    /// Seconds per lap the gap is changing (+ growing, - shrinking).
    pub trend: Option<f32>,
    /// Laps until the gap closes at the current rate.
    pub laps_to_catch: Option<f32>,
    pub last_lap: Option<f32>,
    pub best_lap: Option<f32>,
    pub on_pit_road: bool,
    pub tire_wet: Option<bool>,
    pub in_battle: bool,
}

#[derive(Serialize, Default)]
pub struct BattlePair {
    pub ahead: Option<BattleCar>,
    pub behind: Option<BattleCar>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleOut {
    /// Same class (position battle), overall order, and nearest on track.
    pub class: BattlePair,
    pub overall: BattlePair,
    pub track: BattlePair,
    pub my_last_lap: Option<f32>,
    pub my_best_lap: Option<f32>,
    pub max_gap: f32,
    /// A team event (drivers share cars).
    pub team_racing: bool,
}

pub fn battle_out(e: &Engine) -> BattleOut {
    let t = &e.tel;
    let mut out = BattleOut {
        class: Default::default(),
        overall: Default::default(),
        track: Default::default(),
        my_last_lap: None,
        my_best_lap: None,
        max_gap: e.cfg.battle.max_gap,
        team_racing: e.info.team_racing,
    };
    let Some(focus) = t.focus_idx() else { return out };
    out.my_last_lap = e.last_lap(focus).map(r3);
    out.my_best_lap = e.best_lap(focus).map(r3);
    let lap = e.ref_lap(focus);
    let mk = |idx: usize, is_ahead: bool, mode: battle::Mode| -> Option<BattleCar> {
        let s = e.static_of(idx)?;
        let r = e.row(idx)?;
        let c = &t.cars[idx];
        let (gap, gap_laps) = battle::gap(e, focus, idx, is_ahead, mode);
        let hist = e.battle.get(mode, is_ahead);
        let trend = (hist.idx == Some(idx)).then(|| hist.slope()).flatten().map(|s| r3(s * lap));
        Some(BattleCar {
            d: driver(e, s),
            position: r.pos,
            class_position: r.class_pos,
            gap: gap.map(r3),
            gap_laps,
            trend,
            laps_to_catch: match (gap, trend) {
                (Some(g), Some(tr)) if tr < -0.01 && gap_laps == 0 => Some(round(g / -tr, 1)),
                _ => None,
            },
            last_lap: e.last_lap(idx).map(r3),
            best_lap: e.best_lap(idx).map(r3),
            on_pit_road: c.on_pit_road,
            tire_wet: e.info.tire_shown(c),
            in_battle: gap_laps == 0 && gap.is_some_and(|g| g <= e.cfg.battle.max_gap),
        })
    };
    let pair = |mode| {
        let (a, b) = battle::neighbours(e, focus, mode);
        BattlePair { ahead: a.and_then(|a| mk(a, true, mode)), behind: b.and_then(|b| mk(b, false, mode)) }
    };
    out.class = pair(battle::Mode::Class);
    out.overall = pair(battle::Mode::Overall);
    out.track = pair(battle::Mode::Track);
    out
}

/// The player's car: its shift-light points, as iRacing gives them for the car.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarOut<'a> {
    pub car_path: &'a str,
    pub car_name: &'a str,
    pub source: &'a str,
    pub sl_first: f32,
    pub sl_shift: f32,
    pub sl_last: f32,
    pub sl_blink: f32,
    pub redline: f32,
}

pub fn car(e: &Engine) -> CarOut<'_> {
    let me = e.info.driver(e.info.player_car_idx.max(0) as usize);
    let path = me.map(|d| d.car_path.as_str()).unwrap_or("");
    CarOut {
        car_path: path,
        car_name: me.map(|d| d.car_name.as_str()).unwrap_or(""),
        source: "iracing",
        sl_first: e.info.sl_first_rpm,
        sl_shift: e.info.shift_rpm,
        sl_last: e.info.sl_last_rpm,
        sl_blink: e.info.sl_blink_rpm,
        redline: e.info.redline_rpm,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackMapOut<'a> {
    pub track_id: i64,
    pub track_name: &'a str,
    /// Fitted to the real corners where the official drawing is out of scale (see `LapWarp`).
    pub points: Option<std::borrow::Cow<'a, [[f32; 2]]>>,
    /// The pit lane as dashes (official maps), in the same unit box as `points`.
    pub pit: &'a [[[f32; 2]; 2]],
    /// The road on from the pit exit to the blue line (official maps).
    #[serde(skip_serializing_if = "<[[[f32; 2]; 2]]>::is_empty")]
    pub merge: &'a [[[f32; 2]; 2]],
    pub source: Option<&'a str>,
    pub recording: bool,
    /// The outline is being built from the cars on track (Le Mans Ultimate), not recorded
    /// from the player's lap.
    pub building: bool,
    pub progress: f32,
    pub sectors: &'a [f32],
    /// Numbered as iRacing's own map numbers the turns, when the official map is known.
    pub corners: std::borrow::Cow<'a, [crate::config::Corner]>,
    /// The official map's turns that no corner covers (number only).
    pub turns: Vec<crate::config::Corner>,
    /// "custom" (your own list) | "iracing" (iRacing's map turns, named by the app) | "mock" | "none"
    pub corners_source: &'a str,
    pub straights: &'a [crate::config::Corner],
    pub pit_entry: Option<f32>,
    pub pit_exit: Option<f32>,
}

/// The official map's drawing against the real lap, where it is out of scale.
fn lap_warp(e: &Engine) -> Option<crate::corners::LapWarp> {
    let m = e.map.official.as_ref().filter(|m| m.track_id == e.info.track_id && !m.turns.is_empty())?;
    // From a recorded lap of the track; else from your own corner list, where you made one.
    e.lap_warp.clone().or_else(|| (e.corners_source == "custom").then(|| crate::corners::LapWarp::from(&e.corners, &m.turns)).flatten())
}

/// The corners numbered as iRacing's own map numbers them (when known; the player's own
/// corners stay as they made them), and the map's turns no corner covers (at their real place
/// on the lap).
fn numbered_corners(e: &Engine) -> (std::borrow::Cow<'_, [crate::config::Corner]>, Vec<crate::config::Corner>) {
    // The app's corners are iRacing's turns already; your own list is numbered from them.
    let official =
        e.map.official.as_ref().filter(|m| m.track_id == e.info.track_id && !m.turns.is_empty() && !matches!(e.corners_source, "custom" | "iracing"));
    match official {
        Some(m) => {
            let warp = lap_warp(e);
            let turns: Vec<[f32; 2]> = m.turns.iter().map(|t| [t[0], warp.as_ref().map_or(t[1], |w| w.to_real(t[1]))]).collect();
            let (c, t) = crate::corners::number_from_map(&e.corners, &turns);
            (std::borrow::Cow::Owned(c), t)
        }
        None => (std::borrow::Cow::Borrowed(e.corners.as_slice()), vec![]),
    }
}

/// An outline (points by lap fraction) redrawn so each point sits where the real lap puts it.
fn warped(points: &[[f32; 2]], w: &crate::corners::LapWarp) -> Vec<[f32; 2]> {
    let n = points.len();
    (0..n)
        .map(|i| {
            let x = w.to_drawing(i as f32 / n as f32) * n as f32;
            let k = (x.floor() as usize) % n;
            let (a, b) = (points[k], points[(k + 1) % n]);
            let t = x - x.floor();
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        })
        .collect()
}

pub fn trackmap(e: &Engine) -> TrackMapOut<'_> {
    let (corners, turns) = numbered_corners(e);
    TrackMapOut {
        track_id: e.info.track_id,
        track_name: &e.info.track_display_name,
        points: e.map.shown(e.cfg.track_outline != "recorded").map(|m| match lap_warp(e).filter(|_| m.source == "iracing") {
            Some(w) => std::borrow::Cow::Owned(warped(&m.points, &w)),
            None => std::borrow::Cow::Borrowed(m.points.as_slice()),
        }),
        pit: e.map.shown(e.cfg.track_outline != "recorded").map(|m| m.pit.as_slice()).unwrap_or(&[]),
        merge: e.map.shown(e.cfg.track_outline != "recorded").map(|m| m.merge.as_slice()).unwrap_or(&[]),
        source: e.map.shown(e.cfg.track_outline != "recorded").map(|m| m.source.as_str()),
        recording: e.map.recording(),
        building: e.map.building.is_some() && e.map.map.is_none(),
        progress: round(e.map.progress(), 2),
        sectors: &e.info.sectors,
        corners,
        turns,
        corners_source: e.corners_source,
        straights: &e.straights,
        pit_entry: e.pit_lines().0,
        pit_exit: e.pit_lines().1,
    }
}

/// A car of another class you will meet: a faster one catching you, or a slower one you are
/// catching, with when and where on the lap.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficCar {
    pub idx: usize,
    pub number: String,
    pub name: String,
    pub car: String,
    pub class_name: String,
    pub class_color: String,
    /// True: it is behind and faster, catching you. False: ahead and slower, you catching it.
    pub behind: bool,
    /// Seconds between you on track now.
    pub gap: f32,
    /// Seconds until you meet.
    pub meet_in: f32,
    /// Where round the lap (0..1) and the corner there ("T7 Fuchsröhre", or "" off a corner).
    pub at: f32,
    pub corner: String,
    /// Seconds a lap quicker (behind) or slower (ahead) than you.
    pub pace: f32,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrafficOut {
    pub cars: Vec<TrafficCar>,
}

/// The corner at a point of the lap, or the next one after it: "T7 Fuchsröhre".
pub fn traffic_corner(e: &Engine, pct: f32) -> String {
    if e.corners.is_empty() {
        return String::new();
    }
    let label = |c: &crate::config::Corner| {
        let n = if !c.label.is_empty() { c.label.clone() } else if c.last > 0 { format!("{}-{}", c.number, c.last) } else { c.number.to_string() };
        if c.name.is_empty() { format!("T{n}") } else { format!("T{n} {}", c.name) }
    };
    if let Some(c) = e.corners.iter().find(|c| c.start <= pct && pct <= c.end) {
        return label(c);
    }
    let next = e.corners.iter().filter(|c| c.start > pct).min_by(|a, b| a.start.total_cmp(&b.start)).or_else(|| e.corners.iter().min_by(|a, b| a.start.total_cmp(&b.start)));
    next.map(label).unwrap_or_default()
}

/// Multiclass traffic: the cars of other classes you will meet in the next few minutes. A
/// faster car behind catches you at its own pace less yours; you catch a slower one ahead at
/// yours less its. Each at its gap to you on track (its own time round the lap to reach you,
/// or yours to reach it), and the point of the lap where that happens.
pub fn traffic(e: &Engine) -> TrafficOut {
    let Some(me) = usize::try_from(e.tel.player_idx).ok().filter(|&i| i < e.tel.cars.len()) else { return TrafficOut::default() };
    let my_class = e.static_of(me).map(|s| s.class.id.clone()).unwrap_or_default();
    let mc = &e.tel.cars[me];
    if !mc.in_world() || mc.on_pit_road || my_class.is_empty() {
        return TrafficOut::default();
    }
    let mine = e.ref_lap(me);
    let mut out = Vec::new();
    for idx in 0..e.tel.cars.len() {
        let c = &e.tel.cars[idx];
        let Some(s) = e.static_of(idx) else { continue };
        if idx == me || s.class.id == my_class || !c.in_world() || c.on_pit_road || s.hidden {
            continue;
        }
        let theirs = e.ref_lap(idx);
        if mine <= 0.0 || theirs <= 0.0 || (mine - theirs).abs() < mine * 0.004 {
            continue;
        }
        let behind = theirs < mine;
        // The gap on track: its time round the lap to reach you, or yours to reach it.
        let gap = if behind {
            e.hist[idx].profile.time_to(c.pct, mc.pct).unwrap_or_else(|| (mc.pct - c.pct).rem_euclid(1.0) * theirs)
        } else {
            e.hist[me].profile.time_to(mc.pct, c.pct).unwrap_or_else(|| (c.pct - mc.pct).rem_euclid(1.0) * mine)
        };
        let meet_in = if behind { gap * mine / (mine - theirs) } else { gap * theirs / (theirs - mine) };
        if !(meet_in.is_finite() && meet_in > 0.0 && meet_in <= 600.0) {
            continue;
        }
        let at = (mc.pct + meet_in / mine).rem_euclid(1.0);
        out.push(TrafficCar {
            idx,
            number: s.number.clone(),
            name: s.name.clone(),
            car: s.car.clone(),
            class_name: s.class.name.clone(),
            class_color: format!("#{:06x}", s.class.color & 0xFF_FFFF),
            behind,
            gap: round(gap, 1),
            meet_in: round(meet_in, 1),
            at: round(at, 3),
            corner: traffic_corner(e, at),
            pace: round((mine - theirs).abs(), 2),
        });
    }
    out.sort_by(|a, b| a.meet_in.total_cmp(&b.meet_in));
    out.truncate(8);
    TrafficOut { cars: out }
}

/// A car the engineer talks about.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EngCar {
    pub idx: usize,
    pub number: String,
    pub name: String,
    pub class_name: String,
    pub class_color: String,
    /// Seconds from you (positive: ahead).
    pub gap: f32,
    /// Things remembered about the driver (opponent profile).
    pub notes: Vec<String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Undercut {
    /// "undercut" (pit before the car ahead and come out in front) or "cover" (the car behind
    /// could do that to you).
    pub kind: &'static str,
    pub car: Option<EngCar>,
    /// Seconds you would come out ahead (positive) or behind.
    pub margin: f32,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Rejoin {
    /// Seconds a stop costs now.
    pub loss: f32,
    /// Where you would rejoin (lap fraction) and the corner after it.
    pub at: Option<f32>,
    pub corner: String,
    /// Cars within a few seconds of where you would come out, as you come out (positive: ahead).
    pub around: Vec<EngCar>,
    /// A faster class car reaching you on your out-lap: it and when (s after you rejoin).
    pub faster: Option<(EngCar, f32)>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Coach {
    /// The lap the coaching is about (your last lap's time) and its worst corner against your
    /// best: name and seconds lost.
    pub lap_time: Option<f32>,
    pub corner: String,
    pub loss: f32,
    pub vs: &'static str,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FuelSave {
    /// Litres a lap to save to finish with the margin, the lift and coast it takes a lap, and
    /// the braking zones best for it (longest straights before them).
    pub save_per_lap: f32,
    pub lift_per_lap: f32,
    pub corners: Vec<String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeatherCall {
    /// "wets", "slicks" (box for them), "wetsSoon", "slicksSoon", "" (nothing to do).
    pub call: &'static str,
    pub laps: Option<f32>,
    pub wetness: i32,
    pub trend: &'static str,
    pub on_wets: Option<bool>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StintPlan {
    pub available: bool,
    /// Stops still to make, laps a stint, the lap of the next stop.
    pub stops: Option<i32>,
    pub laps_per_stint: Option<f32>,
    pub next_stop_lap: Option<i32>,
    /// Team events: the driver who should take over next (fair share of the time), and
    /// whether the change is due within two laps.
    pub next_driver: String,
    pub change_due: bool,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EngineerOut {
    pub connected: bool,
    pub race: bool,
    pub lap: i32,
    pub undercut: Vec<Undercut>,
    pub rejoin: Rejoin,
    /// The cars next to you on track with something worth knowing about their driver.
    pub opponents: Vec<EngCar>,
    pub coach: Coach,
    pub fuel_save: Option<FuelSave>,
    pub weather: WeatherCall,
    pub stint: StintPlan,
    /// Where it goes wrong most at this track: corner and how often.
    pub risk: Vec<(String, u32)>,
    /// For questions: your positions and how many in your class, the cars either side in your
    /// class, your laps, incidents and fuel, and what is left of the race.
    pub facts: Facts,
    pub incident: Option<IncidentOut>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    pub position: i32,
    pub class_position: i32,
    pub class_cars: i32,
    pub ahead: Option<EngCar>,
    pub behind: Option<EngCar>,
    /// Seconds a lap the car ahead / behind is catching (+) or losing (−) on you, recent laps.
    pub ahead_trend: Option<f32>,
    pub behind_trend: Option<f32>,
    pub last_lap: Option<f32>,
    pub best_lap: Option<f32>,
    pub incidents: i32,
    pub incident_limit: Option<i32>,
    pub laps_left: Option<f32>,
    pub time_left: Option<f32>,
    pub fuel_laps: Option<f32>,
    pub fuel_to_add: Option<f32>,
    pub fuel_at_finish: Option<f32>,
    /// Litres a lap (your average) and the tank's litres, for the strategy in the briefing.
    pub fuel_per_lap: Option<f32>,
    pub tank: f32,
}

/// Your last incident, for the engineer to tell: points, total after it, what it most likely
/// was (4x with a car close: contact; 2x: loss of control; 1x off track: off track; 0x is
/// never counted by the game), the car closest and the corner.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IncidentOut {
    pub n: u32,
    pub points: i32,
    pub total: i32,
    pub kind: &'static str,
    pub with: Option<EngCar>,
    pub corner: String,
}

fn eng_car(e: &Engine, idx: usize, gap: f32) -> Option<EngCar> {
    let s = e.static_of(idx)?;
    Some(EngCar {
        idx,
        number: s.number.clone(),
        name: s.name.clone(),
        class_name: s.class.name.clone(),
        class_color: format!("#{:06x}", s.class.color & 0xFF_FFFF),
        gap: round(gap, 1),
        notes: e.memory.profile(s.user_id).map(|p| p.notes()).unwrap_or_default(),
    })
}

/// Everything the race engineer works out (see `EngineerOut`).
pub fn engineer(e: &Engine) -> EngineerOut {
    let mut out = EngineerOut { connected: e.connected, race: e.is_race(), ..Default::default() };
    let Some(me) = usize::try_from(e.tel.player_idx).ok().filter(|&i| i < e.tel.cars.len()) else { return out };
    let Some(my) = e.static_of(me) else { return out };
    let mc = &e.tel.cars[me];
    out.lap = mc.lap_completed;
    let mine = e.ref_lap(me);

    // Undercut on the car ahead in your class, and the car behind that could undercut you: only
    // while a stop is still to come and its window is open (fuel enough to make the end after
    // stopping now), else there is no stop to play with.
    let r = rival(e);
    let f = fuel_out(e);
    let gain = e.cfg.tyre_gain.max(0.0);
    let window_open = f.stops.is_some_and(|n| n > 0) && f.window_opens_lap.is_none_or(|w| mc.lap_completed + 1 >= w);
    if out.race && gain > 0.0 && window_open && !mc.on_pit_road {
        // Pit first: your out-lap on new tyres against their in-lap on old ones gains about the
        // tyre gain; come out ahead if that beats the gap.
        if let Some(a) = r.ahead.as_ref().filter(|a| a.gap > 0.0 && a.gap < gain) {
            out.undercut.push(Undercut { kind: "undercut", car: eng_car(e, a.idx, a.gap), margin: round(gain - a.gap, 1) });
        }
        if let Some(b) = r.behind.as_ref().filter(|b| b.gap < 0.0 && -b.gap < gain) {
            out.undercut.push(Undercut { kind: "cover", car: eng_car(e, b.idx, b.gap), margin: round(-b.gap - gain, 1) });
        }
    }

    // Rejoin traffic: where you would come out if you stopped now, and who is there then.
    let pr = pit_rejoin(e);
    out.rejoin.loss = round(pr.loss, 1);
    if let Some(at) = pr.ghost_pct.filter(|_| pr.loss > 0.0 && mine > 0.0) {
        out.rejoin.at = Some(round(at, 3));
        out.rejoin.corner = traffic_corner(e, at);
        let mut around = Vec::new();
        let mut faster: Option<(EngCar, f32)> = None;
        for idx in 0..e.tel.cars.len() {
            let c = &e.tel.cars[idx];
            if idx == me || !c.in_world() || c.on_pit_road {
                continue;
            }
            let Some(s) = e.static_of(idx) else { continue };
            let theirs = e.ref_lap(idx);
            if theirs <= 0.0 {
                continue;
            }
            // Everyone drives on while you stop: who is near you as you come out is who is near
            // the point you rejoin at (your position less the stop's time) now.
            let mut d = c.pct - at;
            if d > 0.5 {
                d -= 1.0;
            } else if d < -0.5 {
                d += 1.0;
            }
            let gap = d * theirs;
            if gap.abs() <= 3.0 {
                if let Some(ec) = eng_car(e, idx, gap) {
                    around.push(ec);
                }
            }
            // A faster class car just behind: when it reaches you on your out-lap.
            if s.class.id != my.class.id && gap < 0.0 && theirs < mine {
                let meet = -gap * mine / (mine - theirs);
                if meet <= 20.0 && faster.as_ref().is_none_or(|(_, m)| meet < *m) {
                    if let Some(ec) = eng_car(e, idx, gap) {
                        faster = Some((ec, round(meet, 1)));
                    }
                }
            }
        }
        around.sort_by(|a, b| a.gap.abs().total_cmp(&b.gap.abs()));
        around.truncate(4);
        out.rejoin.around = around;
        out.rejoin.faster = faster;
    }

    // Opponents next to you with something worth knowing.
    for idx in 0..e.tel.cars.len() {
        if idx == me || !e.tel.cars[idx].in_world() {
            continue;
        }
        let gap = e.relative_gap(me, idx);
        if gap.abs() <= 2.5 {
            if let Some(c) = eng_car(e, idx, gap).filter(|c| !c.notes.is_empty()) {
                out.opponents.push(c);
            }
        }
    }
    out.opponents.sort_by(|a, b| a.gap.abs().total_cmp(&b.gap.abs()));

    // Coaching: the corner your last lap lost most in against your best.
    let ct = corner_times(e);
    // Not a lap that was cut short or invalid: no lesson in that.
    if let Some(vs) = ct.vs.iter().find(|v| v.source == "allTime").or_else(|| ct.vs.iter().find(|v| v.source == "session")).filter(|_| ct.valid) {
        if let Some((i, loss)) = vs.deltas.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1)) {
            if loss > 0.05 {
                let seg = ct.segments.get(i);
                let corner = seg.map(|g| {
                    let n = if !g.label.is_empty() { g.label.clone() } else if g.last > 0 { format!("{}-{}", g.number, g.last) } else { g.number.to_string() };
                    if g.name.is_empty() { format!("T{n}") } else { format!("T{n} {}", g.name) }
                });
                out.coach = Coach { lap_time: ct.lap_time, corner: corner.unwrap_or_default(), loss: round(loss, 2), vs: vs.source };
            }
        }
    }

    // Fuel saving: lift and coast before the braking zones after the longest straights.
    if let Some(save) = f.save_per_lap.filter(|v| *v > 0.005) {
        let flow = if e.fuel_flow_full > 0.0 { e.fuel_flow_full } else { f.per_lap_avg.zip(f.lap_time).map(|(l, t)| l / t * 1.6).unwrap_or(0.0) };
        if flow > 0.0 {
            let mut zones: Vec<(f32, String)> = Vec::new();
            let n = e.corners.len();
            for (k, c) in e.corners.iter().enumerate() {
                let prev = &e.corners[(k + n - 1) % n];
                let straight = (c.start - prev.end).rem_euclid(1.0);
                let n_ = if !c.label.is_empty() { c.label.clone() } else { c.number.to_string() };
                zones.push((straight, if c.name.is_empty() { format!("T{n_}") } else { format!("T{n_} {}", c.name) }));
            }
            zones.sort_by(|a, b| b.0.total_cmp(&a.0));
            out.fuel_save = Some(FuelSave { save_per_lap: round(save, 3), lift_per_lap: round(save / flow, 1), corners: zones.into_iter().take(3).map(|z| z.1).collect() });
        }
    }

    // Weather: when to change tyres, from the track's wetness and where it is heading.
    let wet = e.tel.track_wetness;
    let trend = e.weather.trend();
    let trend_s = match trend {
        crate::engine::weather::Trend::Drying => "drying",
        crate::engine::weather::Trend::Stable => "stable",
        _ => "wetting",
    };
    let on_wets = e.info.tire_is_wet(mc.tire_compound);
    let call = match (on_wets, trend_s) {
        (Some(false), _) if wet >= 5 => "wets",
        (Some(false), "wetting") if wet >= 4 => "wets",
        (Some(false), "wetting") if wet == 3 => "wetsSoon",
        (Some(true), _) if wet <= 2 && wet > 0 => "slicks",
        (Some(true), "drying") if wet == 3 => "slicksSoon",
        _ => "",
    };
    out.weather = WeatherCall { call, laps: None, wetness: wet, trend: trend_s, on_wets };

    // Stints: stops left and when; in team events, who drives next on a fair share.
    let st = stint(e);
    let laps_left = f.laps_remaining;
    let per_tank = f.laps_per_tank;
    if let (Some(left), Some(tank)) = (laps_left, per_tank.filter(|t| *t >= 1.0)) {
        let in_tank = f.laps_in_tank.unwrap_or(0.0);
        let stops = ((left - in_tank) / tank).ceil().max(0.0) as i32;
        out.stint = StintPlan {
            available: true,
            stops: Some(stops),
            laps_per_stint: Some(round(tank, 1)),
            next_stop_lap: (stops > 0).then(|| mc.lap_completed + in_tank.floor() as i32),
            ..Default::default()
        };
        if st.team_racing && st.drivers.len() > 1 {
            // The driver with the least time in the car, other than the one driving now.
            if let Some(d) = st.drivers.iter().filter(|d| d.user_id != st.current_driver).min_by(|a, b| a.secs.total_cmp(&b.secs)) {
                out.stint.next_driver = d.name.clone();
            }
            out.stint.change_due = stops > 0 && in_tank <= 2.0;
        }
    }

    // Facts for questions.
    // Positions from the live running order (as the standings and "who is ahead" have them),
    // not the game's, which changes only at the line; the game's until there is an order.
    let row = e.order.iter().find(|r| r.idx == me);
    out.facts = Facts {
        position: row.map_or(mc.position, |r| r.pos),
        class_position: row.map_or(mc.class_position, |r| r.class_pos),
        class_cars: e.statics.iter().flatten().filter(|x| x.class.id == my.class.id && !x.hidden).count() as i32,
        ahead: r.ahead.as_ref().and_then(|a| eng_car(e, a.idx, a.gap)),
        behind: r.behind.as_ref().and_then(|b| eng_car(e, b.idx, b.gap)),
        ahead_trend: r.ahead.as_ref().and_then(|a| a.trend),
        behind_trend: r.behind.as_ref().and_then(|b| b.trend),
        last_lap: (mc.last_lap > 0.0).then(|| round(mc.last_lap, 3)),
        best_lap: (mc.best_lap > 0.0).then(|| round(mc.best_lap, 3)),
        incidents: e.tel.incidents,
        incident_limit: e.info.incident_limit.filter(|v| *v > 0),
        laps_left: f.laps_remaining.map(|v| round(v, 1)),
        time_left: session(e).time_remain,
        fuel_laps: f.laps_in_tank.map(|v| round(v, 1)),
        fuel_to_add: f.fuel_to_add.map(|v| round(v, 1)),
        fuel_at_finish: f.per_lap_avg.zip(f.laps_remaining).map(|(p, l)| round(f.level - p * l, 1)),
        fuel_per_lap: f.per_lap_avg.map(|v| round(v, 2)),
        tank: round(f.capacity, 1),
    };

    // Your last incident.
    out.incident = e.memory.last_incident.map(|i| {
        let with = i.with.and_then(|idx| eng_car(e, idx, e.relative_gap(me, idx)));
        let kind = match i.points {
            p if p >= 4 && with.is_some() => "contact",
            p if p >= 4 => "contactOrControl",
            2 => if with.is_some() { "controlNear" } else { "control" },
            1 => "offTrack",
            _ => "other",
        };
        IncidentOut { n: i.n, points: i.points, total: i.total, kind, with, corner: traffic_corner(e, i.pct) }
    });

    // Incident hot spots at this track.
    // Two hot slices in one corner count as that corner once (their counts together).
    for (at, n) in e.memory.risk.hot(6) {
        let c = traffic_corner(e, at);
        match out.risk.iter_mut().find(|r| r.0 == c) {
            Some(r) => r.1 += n,
            None => out.risk.push((c, n)),
        }
    }
    out.risk.sort_by_key(|r| std::cmp::Reverse(r.1));
    out.risk.truncate(3);
    out
}

/// Practice goals for this car and track, and how this session is going against them.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoalsOut {
    pub set: bool,
    pub car: String,
    pub track: String,
    pub track_id: i64,
    pub lap: Option<f32>,
    pub best: Option<f32>,
    pub consistency: Option<f32>,
    pub spread: Option<f32>,
    pub clean_laps: Option<u32>,
    pub streak: u32,
    pub best_streak: u32,
    pub lap_met: bool,
    pub consistency_met: bool,
    pub clean_met: bool,
}

pub fn goals(e: &Engine) -> GoalsOut {
    let me = usize::try_from(e.tel.player_idx).ok().and_then(|i| e.info.driver(i));
    let car = me.map(|d| d.car_name.clone()).unwrap_or_default();
    let track = format!("{} {}", e.info.track_display_name, e.info.track_config).trim().to_string();
    let mut out = GoalsOut { car, track, track_id: e.info.track_id, ..Default::default() };
    let Some(g) = e.goal() else { return out };
    let empty = crate::engine::debrief::Report::default();
    let r = e.debrief.cur.as_ref().unwrap_or(&empty);
    let res = g.result(r);
    let (streak, best_streak) = r.clean_streak();
    out.set = true;
    out.lap = g.lap;
    out.best = r.best_clean_lap().map(|v| round(v, 3));
    out.consistency = g.consistency;
    out.spread = r.consistency(5).map(|v| round(v, 3));
    out.clean_laps = g.clean_laps;
    out.streak = streak;
    out.best_streak = best_streak;
    out.lap_met = res.lap_met;
    out.consistency_met = res.consistency_met;
    out.clean_met = res.clean_met;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::{engine, place};

    #[test]
    fn pit_plan_from_the_black_box() {
        let mut e = engine(1, true);
        e.source = "iracing";
        e.connected = true;
        e.info.fast_repairs_limit = Some(2);
        e.tel.fuel_level = 70.0;
        // Fuel (asked 50 L), LF and RR, tear-off, fast repair; one fast repair used.
        e.tel.pit_sv_flags = 0x10 | 0x01 | 0x08 | 0x20 | 0x40;
        e.tel.pit_sv_fuel = 50.0;
        e.tel.fast_repairs_used = 1;
        let p = pit_plan(&e);
        assert!(p.available && p.fuel && p.tearoff && p.fast_repair);
        assert_eq!(p.tyres, [true, false, false, true]);
        assert_eq!((p.fast_repairs_used, p.fast_repairs_limit), (1, Some(2)));
        assert_eq!(p.fuel_add, 50.0);
        assert!(p.fuel_fits <= 50.0);
        // Not iRacing: nothing.
        e.source = "lmu";
        assert!(!pit_plan(&e).available);
    }

    #[test]
    fn pit_rejoin_positions_and_neighbours() {
        let mut e = engine(5, true);
        // You (class 1) mid-lap; laps of 100 s, so 0.1 of a lap is 10 s.
        for (i, pct) in [(0, 0.5), (1, 0.45), (2, 0.30), (3, 0.20), (4, 0.70)] {
            place(&mut e, i, 5, pct);
        }
        e.tick();
        e.cfg.pit_rejoin.lane_seconds = 22.0;
        e.cfg.pit_rejoin.stop_seconds = 3.0;
        let r = pit_rejoin(&e);
        assert_eq!((r.loss, r.lane, r.stop, r.stop_from, r.lane_measured), (25.0, 22.0, 3.0, "set", 0));
        // P2 now; 25 s down you come out behind cars 1 and 2 as well: P4 (class: P2 to P3).
        assert_eq!(r.position, Some([2, 4]));
        assert_eq!(r.class_position, Some([2, 3]));
        let (a, b) = (r.ahead.unwrap(), r.behind.unwrap());
        assert_eq!((a.idx, a.gap, a.same_class), (2, 5.0, true));
        assert_eq!((b.idx, b.gap), (3, -5.0));
        assert!((r.ghost_pct.unwrap() - 0.25).abs() < 1e-4);
        // The stop from your class's stops when none is set and you have not stopped.
        e.cfg.pit_rejoin.stop_seconds = 0.0;
        assert_eq!(pit_rejoin(&e).stop_from, "none");
    }

    #[test]
    fn corner_times_add_up_to_the_lap() {
        let mut e = engine(1, false);
        let n = crate::garage61::REF_STEPS;
        let mine: Vec<f32> = (0..=n).map(|k| k as f32 / n as f32 * 100.0).collect();
        // The best lap a second quicker between 0.2 and 0.5 of the lap.
        let best: Vec<f32> = (0..=n)
            .map(|k| {
                let x = k as f32 / n as f32;
                x * 100.0 - ((x - 0.2) / 0.3).clamp(0.0, 1.0)
            })
            .collect();
        let r = |times: Vec<f32>, lap: f64| crate::garage61::Reference {
            driver: "Me".into(),
            lap_time: lap,
            source: "session".into(),
            times,
            ..Default::default()
        };
        e.laps.last = Some(crate::engine::laps::LastLap { lap_time: 100.0, valid: true, times: mine, session: Some(r(best, 99.0)), all_time: None });
        e.corners = vec![
            crate::config::Corner { name: "Turn one".into(), number: 1, last: 0, start: 0.2, end: 0.25, ..Default::default() },
            crate::config::Corner { name: "".into(), number: 2, last: 3, start: 0.5, end: 0.55, ..Default::default() },
        ];
        let c = corner_times(&e);
        assert_eq!(c.by, "corners");
        assert_eq!(c.segments.len(), 2);
        assert_eq!((c.segments[1].number, c.segments[1].last), (2, 3));
        let vs = &c.vs[0];
        assert_eq!(vs.source, "session");
        assert!((vs.deltas[0] - 1.0).abs() < 0.01 && vs.deltas[1].abs() < 0.01, "{:?}", vs.deltas);
        assert!((vs.deltas.iter().sum::<f32>() - vs.delta).abs() < 0.01);
    }

    #[test]
    fn official_map_survives_a_disconnect_and_a_new_session() {
        // The built-in map for track 1 arrives once (the downloader sends it once per track).
        let mut e = engine(2, false);
        let outline = crate::engine::trackmap::TrackMap {
            track_id: 1,
            name: "Test".into(),
            points: vec![[0.5, 0.5]; crate::engine::trackmap::BINS],
            source: "iracing".into(),
            version: crate::engine::trackmap::MAP_VERSION,
            pit: vec![],
            merge: vec![],
            turns: vec![],
        };
        e.map.set_official(outline);
        assert_eq!(trackmap(&e).source, Some("iracing"));
        // iRacing disconnects (leaving the session), then a test session at the same track.
        e.reset();
        assert!(trackmap(&e).points.is_none());
        e.set_session(model::SessionInfo::parse(&crate::engine::tests::session_yaml(2, false)));
        e.connected = true;
        assert_eq!(trackmap(&e).source, Some("iracing"), "the map must still be there");
        // Another track: not drawn there.
        let other = crate::engine::tests::session_yaml(2, false).replace("TrackID: 1\n", "TrackID: 2\n");
        e.set_session(model::SessionInfo::parse(&other));
        assert!(trackmap(&e).points.is_none());
    }

    #[test]
    fn brake_bias_read_against_the_setup() {
        // A percentage, a fraction, hundredths of a %: the one near the setup's bias.
        assert_eq!(bias_pct(54.5, Some(55.0)), Some(54.5));
        assert_eq!(bias_pct(0.545, Some(55.0)), Some(54.5));
        assert_eq!(bias_pct(5450.0, Some(55.0)), Some(54.5));
        // An adjustment from the setup's bias follows each click in the car.
        assert_eq!(bias_pct(0.0, Some(55.0)), Some(55.0));
        assert_eq!(bias_pct(1.5, Some(55.0)), Some(56.5));
        assert_eq!(bias_pct(-2.0, Some(55.0)), Some(53.0));
        // 0.5 next to a 55% setup is half a percent more, not 50%.
        assert_eq!(bias_pct(0.5, Some(55.0)), Some(55.5));
        // Far from the setup's bias: still the reading itself, not the setup's bias.
        assert_eq!(bias_pct(39.9, Some(48.3)), Some(39.9));
        assert_eq!(bias_pct(40.3, Some(48.3)), Some(40.3));
        assert_eq!(bias_pct(3990.0, Some(48.3)), Some(39.9));
        // No setup known: only a plain percentage.
        assert_eq!(bias_pct(56.0, None), Some(56.0));
        assert_eq!(bias_pct(1.5, None), None);
    }

    #[test]
    fn estimated_laps_in_timed_sessions() {
        // A 40-minute race, 10 minutes (600 s) left, laps of 100 s (the class estimate).
        let yaml = crate::engine::tests::session_yaml(2, true).replace("   SessionLaps: 20\n", "   SessionLaps: unlimited\n   SessionTime: 2400.0000 sec\n");
        let mut e = engine(2, true);
        e.set_session(model::SessionInfo::parse(&yaml));
        e.tel.session_time_remain = 600.0;
        place(&mut e, 0, 12, 0.5);
        place(&mut e, 1, 12, 0.3);
        e.tick();
        let s = session(&e);
        assert_eq!(s.est_laps_left, Some(6.0));
        // The leader (on lap 12, halfway) covers 6 more laps: the clock runs out halfway round
        // lap 18, which they finish (Le Mans Ultimate; the test engine's game ends it there).
        assert_eq!(s.est_laps_total, Some(18));
        // The race's length at the leader's pace: 11.5 laps done and 6 more by the clock.
        assert_eq!(s.est_race_laps, Some(17.5));
        drop(s);
        // iRacing: crossing the line after lap 18 brings the white flag, one more lap: 19.
        e.source = "iracing";
        assert_eq!(session(&e).est_laps_total, Some(19));
        // The white flag out, the leader on lap 19: that is the last.
        place(&mut e, 0, 19, 0.2);
        e.tel.session_time_remain = 0.0;
        e.tel.session_flags = crate::model::flags::WHITE;
        e.tick();
        assert!(e.white_flag_out());
        assert_eq!(session(&e).est_laps_total, Some(19));
        e.source = "";
        // A race set by laps: no estimate.
        let mut e = engine(2, true);
        e.tel.session_time_remain = 600.0;
        place(&mut e, 0, 12, 0.5);
        e.tick();
        assert_eq!(session(&e).est_laps_left, None);
        // In the garage (lap -1) there is no leader lap to show.
        e.tel.cars[0].lap = -1;
        e.tick();
        assert!(session(&e).leader_lap >= 0);
    }

    #[test]
    fn lap_races_count_laps_even_with_a_time_cap() {
        // 20 laps of about 100 s.
        let mut e = engine(2, true);
        place(&mut e, 0, 3, 0.5);
        place(&mut e, 1, 3, 0.4);
        e.tick();
        assert_eq!(limited_by(&e), "laps");
        // A time cap the laps fit in (iRacing gives most lap races one): still laps.
        e.info.sessions[0].time = Some(3600.0);
        e.tel.session_laps_remain = 15;
        e.tel.session_time_remain = 2400.0;
        assert_eq!(limited_by(&e), "laps");
        assert_eq!(session(&e).limited_by, "laps");
        // The clock runs out first (15 laps of 100 s need 1500 s, 1000 left): time.
        e.tel.session_time_remain = 1000.0;
        assert_eq!(limited_by(&e), "time");
        // Timed only.
        e.info.sessions[0].laps = None;
        assert_eq!(limited_by(&e), "time");
    }

    #[test]
    fn race_length_estimated_before_the_start() {
        // An iRacing event: 30 minutes of practice, then a 40-minute race.
        let yaml = crate::engine::tests::session_yaml(2, false).replace(
            "   SessionType: Practice\n   SessionLaps: 20\n",
            "   SessionType: Practice\n   SessionLaps: unlimited\n   SessionTime: 1800.0000 sec\n - SessionNum: 1\n   SessionType: Race\n   SessionLaps: unlimited\n   SessionTime: 2400.0000 sec\n",
        );
        let mut e = engine(2, false);
        e.set_session(model::SessionInfo::parse(&yaml));
        e.info.fuel_max_ltr = 50.0;
        e.tel.session_num = 0;
        e.tel.session_time_remain = 1200.0;
        e.tel.fuel_level = 20.0;
        place(&mut e, 0, 3, 0.5);
        place(&mut e, 1, 3, 0.2);
        e.tick();
        // No lap yet: the class's estimated lap (100 s) gives the laps; no fuel use known yet.
        let r = fuel_out(&e).race.unwrap();
        assert_eq!((r.laps, r.exact, r.minutes, r.from), (24.0, false, Some(40.0), "session"));
        assert!(r.fuel.is_none());
        // Laps of 1:36 using 2.5 L: 25 laps, (25 + 1 margin) x 2.5 = 65 L, one stop from a 50 L tank.
        for _ in 0..3 {
            e.fuel.laps.push_back(fuel::FuelLap { used: 2.5, time: 96.0, valid: true, start: 0.0, end: 0.0, why: "", caution: false, pit: false, session: 0 });
        }
        let r = fuel_out(&e).race.unwrap();
        assert_eq!((r.laps, r.fuel, r.stops, r.start_fuel), (25.0, Some(65.0), Some(1), Some(50.0)));
        // On the grid the calculator plans the race itself.
        e.tel.session_num = 1;
        e.tel.session_state = 3;
        e.tick();
        let f = fuel_out(&e);
        let laps = f.race.as_ref().map(|r| r.laps);
        assert!(laps.is_some_and(|l| l == 24.0 || l == 25.0), "{laps:?}");
        assert_eq!(f.laps_remaining, laps);
        // Once racing, no estimate: the race is under way.
        e.tel.session_state = crate::engine::STATE_RACING;
        e.tick();
        assert!(fuel_out(&e).race.is_none());
        // Le Mans Ultimate in practice (no race listed): the race length from the settings.
        let mut e = engine(2, false);
        e.tel.session_num = 0;
        place(&mut e, 0, 3, 0.5);
        e.tick();
        assert!(fuel_out(&e).race.is_none());
        let mut cfg = e.cfg.clone();
        cfg.fuel.race_laps = 30;
        e.set_config(cfg);
        let r = fuel_out(&e).race.unwrap();
        assert_eq!((r.laps, r.exact, r.from), (30.0, true, "settings"));
    }

    #[test]
    fn update_rates_go_from_most_to_least() {
        // Every tick sends each topic at least as often as Balanced, Balanced at least as often
        // as Light; and the car's data stays at 60 a second in Balanced (shift lights).
        for t in Topic::ALL {
            assert!(t.every_full() <= t.every() && t.every() <= t.every_fast(), "{}: {} {} {}", t.name(), t.every_full(), t.every(), t.every_fast());
        }
        assert_eq!(Topic::Player.every(), 1);
        assert_eq!(Topic::Standings.every_fast(), 30);
    }

    #[test]
    fn every_topic_serialises() {
        let mut e = engine(6, true);
        for i in 0..6 {
            place(&mut e, i, 2, 0.1 * i as f32);
        }
        e.tick();
        for t in Topic::ALL {
            let s = t.build(&e);
            assert!(s.starts_with('{'), "{}: {s}", t.name());
        }
        // A relative overlay with its default 4 cars either side: 5 of these 6 (the focus car is first).
        e.cfg.overlays = crate::config::catalogue();
        assert_eq!(relative(&e).rows.len(), 5);
        // With no relative overlay to size it, every car (as before).
        e.cfg.overlays.clear();
        let rel = relative(&e);
        assert_eq!(rel.rows.len(), 6);
        assert!(rel.rows.windows(2).all(|w| w[0].gap >= w[1].gap));
        let st = standings(&e);
        assert_eq!(st.classes.len(), 2);
        assert_eq!(st.classes.iter().map(|c| c.rows.len()).sum::<usize>(), 6);
    }

    #[test]
    fn forecast_for_lmu_and_conditions_now_for_iracing() {
        use crate::source::lmu::extras::{Forecast, Node};
        let mut e = engine(4, true);
        e.tel.session_time = 600.0;
        e.tel.session_time_remain = 3000.0;
        e.tel.air_temp = 21.0;
        e.tel.skies = 2;
        // iRacing: the weather now, no forecast.
        e.source = "iracing";
        let f = forecast(&e);
        assert!(f.points.is_empty() && f.note.contains("iRacing"));
        assert_eq!(f.now.sky, "mostly");
        assert_eq!(f.minutes_left, Some(50.0));
        // LMU: its forecast points placed on the session clock (60 min session, 10 min in).
        e.source = "lmu";
        e.tel.sky_code = 6;
        let node = |frac: f32, sky: i32| Node { frac, sky, temp: 20.0, rain: 0.3 };
        e.lmu_forecast = Some(Forecast { race: (0..5).map(|i| node(i as f32 * 0.2, i * 2)).collect(), ..Default::default() });
        let f = forecast(&e);
        assert_eq!(f.note, "");
        assert_eq!(f.now.sky, "lightRain");
        assert_eq!(f.points.iter().map(|p| p.minutes).collect::<Vec<_>>(), vec![-10.0, 2.0, 14.0, 26.0, 38.0]);
        assert_eq!(f.points[4].sky, "rain");
        // A lap race: no clock to place it on.
        e.tel.session_time_remain = 0.0;
        let f = forecast(&e);
        assert!(f.points.is_empty() && f.minutes_left.is_none() && f.note.contains("laps"));
    }

    #[test]
    fn relative_sends_only_the_cars_its_overlays_show() {
        use crate::config::{Config, OverlayInstance};
        let rel = |settings: serde_json::Value| OverlayInstance { kind: "relative".into(), settings, ..Default::default() };
        // Default settings: 4 ahead and 4 behind.
        assert_eq!(relative_side(&Config { overlays: vec![rel(serde_json::json!({}))], ..Default::default() }), 4);
        // The relative showing the most decides; never more than 10.
        let two = Config {
            overlays: vec![rel(serde_json::json!({"carsAhead": 2, "carsBehind": 6})), rel(serde_json::json!({"carsAhead": 3}))],
            ..Default::default()
        };
        assert_eq!(relative_side(&two), 6);
        assert_eq!(relative_side(&Config { overlays: vec![rel(serde_json::json!({"carsBehind": 40}))], ..Default::default() }), 10);
        // No relative overlay (another app reading the topic): everything, as before.
        assert_eq!(relative_side(&Config { overlays: vec![], ..Default::default() }), 10);
    }

    #[test]
    fn spotter_reports_side_and_overlap() {
        let mut e = engine(4, true);
        e.info.track_length_km = 5.0;
        place(&mut e, 0, 2, 0.5);
        place(&mut e, 1, 2, 0.5006); // 3 m ahead
        place(&mut e, 2, 2, 0.4996); // 2 m behind
        place(&mut e, 3, 2, 0.6);
        e.tel.lap_dist_pct = 0.5;
        e.tel.is_on_track = true;
        e.tick();
        assert_eq!(spotter(&e), SpotterOut::default());
        e.tel.car_left_right = 2;
        assert_eq!(spotter(&e), SpotterOut { state: "left", left: vec![-2.0], right: vec![], dive: None });
        e.tel.car_left_right = 6;
        assert_eq!(spotter(&e), SpotterOut { state: "right2", left: vec![], right: vec![-2.0, 3.0], dive: None });
        e.tel.car_left_right = 4;
        assert_eq!(spotter(&e).state, "both");
        // Across the line.
        e.tel.lap_dist_pct = 0.9999;
        place(&mut e, 1, 3, 0.0005);
        place(&mut e, 2, 2, 0.2);
        e.tel.car_left_right = 3;
        assert_eq!(spotter(&e).right, vec![3.0]);
        // Spectating / replay: nothing.
        e.tel.is_replay_playing = true;
        assert_eq!(spotter(&e).state, "");
    }
}

/// One lap in the lap times overlay.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LapRow {
    pub lap: i32,
    /// The game's lap time (or the sectors added up when it has none).
    pub time: Option<f32>,
    pub sectors: Vec<Option<f32>>,
    pub pit: bool,
    /// Taken away for track limits (Le Mans Ultimate).
    pub invalid: bool,
    /// The driver's best lap of the session, and the fastest in the class.
    pub pb: bool,
    pub class_best: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LapTimesOut {
    /// The car shown (yours, or the one you are watching).
    pub car: Option<usize>,
    /// Lap in progress: its time so far and the sectors done.
    pub current_lap: i32,
    pub current_time: Option<f32>,
    pub current_sectors: Vec<Option<f32>>,
    pub current_invalid: bool,
    /// Newest first.
    pub laps: Vec<LapRow>,
    pub best_lap: Option<f32>,
    /// Best time in each sector this session, and their sum (best possible lap).
    pub best_sectors: Vec<Option<f32>>,
    pub theoretical: Option<f32>,
    pub class_best: Option<f32>,
}

pub fn laptimes(e: &Engine) -> LapTimesOut {
    let s = &e.sectors;
    let car = e.tel.focus_idx();
    let best = car.and_then(|i| e.best_lap(i));
    let class_best = car.and_then(|i| {
        let cid = e.static_of(i).map(|s| s.class.id.clone())?;
        e.classes.iter().find(|k| k.key.id == cid).and_then(|k| k.best_lap).map(|b| b.1)
    });
    let hist = car.map(|i| &e.hist[i].laps);
    let now = e.tel.session_time;
    let laps = s
        .laps
        .iter()
        .rev()
        .map(|l| {
            // The game's own time for the lap: the one that came in just after the line.
            let official = hist.and_then(|h| h.iter().rev().find(|r| r.at >= l.end_at - 0.5 && r.at <= l.end_at + 6.0)).map(|r| r.time);
            let summed = l.sectors.iter().all(|x| x.is_some()).then(|| l.sectors.iter().flatten().sum::<f64>() as f32);
            let time = official.or(summed).filter(|t| *t > 0.0);
            let same = |a: Option<f32>, b: Option<f32>| matches!((a, b), (Some(a), Some(b)) if (a - b).abs() < 1e-3);
            LapRow {
                lap: l.lap,
                time: time.map(r3),
                sectors: l.sectors.iter().map(|x| x.map(|v| r3(v as f32))).collect(),
                pit: l.pit,
                invalid: l.invalid,
                pb: !l.invalid && same(time, best),
                class_best: !l.invalid && same(time, class_best),
            }
        })
        .collect();
    let best_sectors: Vec<Option<f32>> = s.best.iter().map(|b| b.map(|v| r3(v as f32))).collect();
    let theoretical = (!best_sectors.is_empty() && best_sectors.iter().all(|b| b.is_some())).then(|| r3(best_sectors.iter().flatten().sum()));
    LapTimesOut {
        car,
        current_lap: car.map(|i| e.tel.cars[i].lap).unwrap_or(0),
        // Your own lap: the game's timer; another car's: since it crossed the line.
        current_time: if car.is_some() && car == usize::try_from(e.tel.player_idx).ok() && e.tel.lap_current_time > 0.0 {
            Some(round(e.tel.lap_current_time, 1))
        } else {
            s.lap_end_at.map(|at| round((now - at).max(0.0) as f32, 1))
        },
        current_sectors: s.current.iter().map(|x| x.map(|v| r3(v as f32))).collect(),
        current_invalid: e.tel.lap_invalid,
        laps,
        best_lap: best.map(r3),
        best_sectors,
        theoretical,
        class_best: class_best.map(r3),
    }
}

/// The player's settings changed from the wheel.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarSettingsOut {
    pub game: &'static str,
    /// In the car (settings are only shown for your own car).
    pub driving: bool,
    pub items: Vec<model::CarSetting>,
}

pub fn car_settings(e: &Engine) -> CarSettingsOut {
    let t = &e.tel;
    let driving = t.driving();
    let mut items = if driving { t.car_settings.clone() } else { vec![] };
    // iRacing: the live brake bias, in front %, read against the setup's bias (see
    // `bias_pct`), so it follows changes made in the car whatever scale the car uses.
    if e.source == "iracing" {
        let setup = e.info.setup_brake_bias;
        items.retain_mut(|s| {
            if !matches!(s.id, "brakeBias" | "peakBias") {
                return true;
            }
            match bias_pct(s.value, if s.id == "brakeBias" { setup } else { None }) {
                Some(v) => {
                    s.value = round(v, 2);
                    true
                }
                None => false,
            }
        });
    }
    // No live bias at all: the bias the setup states.
    if driving && e.source == "iracing" && !items.iter().any(|s| s.id == "brakeBias") {
        if let Some(b) = e.info.setup_brake_bias {
            items.insert(0, model::CarSetting { id: "brakeBias", value: b, max: None });
        }
    }
    CarSettingsOut { game: e.source, driving, items }
}

/// A brake bias in front %, from what the car gives: a percentage (54.5), a fraction (0.545),
/// hundredths of a % (5450), or an adjustment from the setup's bias (+1.5). With the setup's
/// bias known, the reading closest to it is used where a value could be read more than one way
/// (0.5: 50%, or half a percent more); a value that can only be a % is used however far the
/// driver has moved the bias from the setup's. Without the setup's bias, only a plain %.
pub fn bias_pct(raw: f32, setup: Option<f32>) -> Option<f32> {
    let as_pct = [(raw > 0.0 && raw <= 1.0).then_some(raw * 100.0), (raw > 100.0 && raw <= 10_000.0).then_some(raw / 100.0), Some(raw)];
    let pct = as_pct.into_iter().flatten().filter(|p| (20.0..=90.0).contains(p));
    match setup {
        // Whichever reading lands nearest the setup's bias: the right scale is the one that
        // puts it closest. No limit on how far: the bias in the car can be 8% or more from the
        // setup's (Audi RS 3 LMS TCR: 48.3% in the setup, 39.9% in the car).
        Some(base) => pct
            .chain((raw.abs() <= 10.0).then_some(base + raw))
            .filter(|p| (20.0..=90.0).contains(p))
            .min_by(|a, b| (a - base).abs().total_cmp(&(b - base).abs())),
        None => crate::source::iracing::brake_bias_pct(raw),
    }
}

/// The player's tyres and brakes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TyreDataOut {
    pub game: &'static str,
    pub driving: bool,
    /// Read as you drive (Le Mans Ultimate), or as measured at the last stop (iRacing).
    pub live: bool,
    /// The tyre's ideal temperature where the game says (°C).
    pub optimal: Option<f32>,
    /// Front-left, front-right, rear-left, rear-right.
    pub wheels: Option<[model::WheelTel; 4]>,
}

pub fn tyre_data(e: &Engine) -> TyreDataOut {
    let t = &e.tel;
    // Rounded to what is shown, so small wobbles are not re-sent.
    let wheels = t.wheels.map(|ws| {
        ws.map(|w| model::WheelTel {
            temps: w.temps.map(|a| a.map(|v| v.round())),
            carcass: w.carcass.map(f32::round),
            pressure: w.pressure.map(|v| round(v, 1)),
            wear: w.wear.map(|v| round(v, 1)),
            brake: w.brake.map(|v| (v / 5.0).round() * 5.0),
            flat: w.flat,
        })
    });
    TyreDataOut { game: e.source, driving: t.driving(), live: t.tyres_live, optimal: t.tyre_optimal.map(f32::round), wheels }
}

/// Le Mans Ultimate's virtual energy, planned like fuel (in % of the allowance).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnergyOut {
    /// The car races on virtual energy (Le Mans Ultimate's Hypercars, LMGT3...).
    pub available: bool,
    pub game: &'static str,
    pub level: Option<f32>,
    pub battery: Option<f32>,
    pub per_lap_avg: Option<f32>,
    pub per_lap_last: Option<f32>,
    pub laps_in_tank: Option<f32>,
    pub laps_remaining: Option<f32>,
    /// Energy needed to the flag, to add at the stop, stops, and what per lap would make it.
    pub to_finish: Option<f32>,
    pub to_add: Option<f32>,
    pub stops: Option<i32>,
    pub target_per_lap: Option<f32>,
    pub window_opens_lap: Option<i32>,
    pub window_closes_lap: Option<i32>,
    pub margin_laps: f32,
    pub history: Vec<f32>,
}

pub fn energy_out(e: &Engine) -> EnergyOut {
    let t = &e.tel;
    let cfg = &e.cfg.fuel;
    let avg = e.energy.average(cfg.avg_laps);
    let focus = usize::try_from(t.player_idx).ok().filter(|&i| i < t.cars.len());
    let laps_left = focus.and_then(|f| fuel::laps_remaining(&race_clock(e, f))).map(|v| v as f32);
    let level = t.virtual_energy;
    let plan = match (level, avg, laps_left) {
        (Some(l), Some(a), Some(left)) => Some(fuel::plan(l, 100.0, a, left, cfg.margin_laps)),
        _ => None,
    };
    let lap = t.lap.max(0);
    EnergyOut {
        available: level.is_some(),
        game: e.source,
        level: level.map(|v| round(v, 1)),
        battery: t.battery.map(|v| round(v, 0)),
        per_lap_avg: avg.map(|v| round(v, 2)),
        per_lap_last: e.energy.laps.back().map(|l| round(l.used, 2)),
        laps_in_tank: match (level, avg) {
            (Some(l), Some(a)) if a > 0.0 => Some(round(l / a, 1)),
            _ => None,
        },
        laps_remaining: laps_left.map(|v| round(v, 1)),
        to_finish: plan.as_ref().map(|p| round(p.fuel_to_finish, 1)),
        to_add: plan.as_ref().map(|p| round(p.fuel_to_add, 1)),
        stops: plan.as_ref().map(|p| p.stops),
        target_per_lap: plan.as_ref().filter(|p| p.target_per_lap > 0.0).map(|p| round(p.target_per_lap, 2)),
        window_opens_lap: plan.as_ref().filter(|p| p.stops > 0).map(|p| lap + p.window_opens_in.ceil() as i32),
        window_closes_lap: plan.as_ref().filter(|p| p.stops > 0).map(|p| lap + p.window_closes_in.floor() as i32),
        margin_laps: cfg.margin_laps,
        history: e.energy.laps.iter().rev().filter(|l| l.valid).take(10).map(|l| round(l.used, 2)).collect(),
    }
}

/// A car you would come out near after a stop.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RejoinCar {
    pub idx: usize,
    pub number: String,
    pub name: String,
    /// Its team (team events), and the team's short name (Team builder), "" for none.
    pub team: String,
    pub team_short: String,
    pub class_color: String,
    pub same_class: bool,
    /// Seconds from you on track after the stop (ahead positive).
    pub gap: f32,
    /// Laps it would be ahead of you (+1) or behind (-1) in the race; 0 the same lap.
    pub laps: i32,
}

/// Where you would rejoin if you came in now: positions before and after, the cars you would
/// come out between, and the spot on the map.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PitRejoinOut {
    pub ready: bool,
    pub in_pits: bool,
    pub race: bool,
    /// Seconds a stop costs: the pit lane plus standing in the box.
    pub loss: f32,
    pub lane: f32,
    /// Stops the lane time was measured from (0: the time set in the settings).
    pub lane_measured: usize,
    pub stop: f32,
    /// "plan" (what you set in the black box, timed from the car's measured stops), "set"
    /// (the settings), "you" (your last stop), "class" (your class's stops), "none".
    pub stop_from: &'static str,
    /// The black box stop worked out: fuel and tyres and how long each takes.
    pub plan: Option<crate::engine::pitservice::StopPlan>,
    /// Where the timings come from: "you" (your stops in this car) or "community" (shared).
    pub plan_from: Option<&'static str>,
    /// Mandatory repairs still to do (s), included in the stop.
    pub repair: f32,
    /// [now, after], in the race.
    pub position: Option<[i32; 2]>,
    pub class_position: Option<[i32; 2]>,
    pub ahead: Option<RejoinCar>,
    pub behind: Option<RejoinCar>,
    /// Lap fraction you would rejoin at (where you will be when the stop is done).
    pub ghost_pct: Option<f32>,
    /// A team event (drivers share cars).
    pub team_racing: bool,
}

/// Seconds into the lap at lap fraction `x` on a reference lap.
fn ref_time(times: &[f32], x: f32) -> f32 {
    let n = times.len() - 1;
    let f = x.clamp(0.0, 1.0) * n as f32;
    let k = (f as usize).min(n - 1);
    times[k] + (times[k + 1] - times[k]) * (f - k as f32)
}

/// The lap fraction a reference lap reaches at `secs` into it.
fn ref_pct(times: &[f32], secs: f32) -> f32 {
    let n = times.len() - 1;
    let k = times.partition_point(|&t| t < secs).clamp(1, n);
    let (a, b) = (times[k - 1], times[k]);
    let f = if b > a { (secs - a) / (b - a) } else { 0.0 };
    ((k - 1) as f32 + f.clamp(0.0, 1.0)) / n as f32
}

pub fn pit_rejoin(e: &Engine) -> PitRejoinOut {
    let Some(me) = e.tel.focus_idx() else { return PitRejoinOut::default() };
    let Some(my) = e.static_of(me) else { return PitRejoinOut::default() };
    let cfg = &e.cfg.pit_rejoin;
    let (lane, lane_measured) = e.pit.lane_loss().unwrap_or((cfg.lane_seconds, 0));
    // The stop: as set, else your last one, else the middle of your class's.
    let served = |i: usize| e.hist[i].pit_last.map(|p| p.service).filter(|s| *s >= 3.0);
    // Your own car in iRacing: what the black box is set to do, timed per car.
    let player = usize::try_from(e.tel.player_idx).ok() == Some(me) && matches!(e.source, "iracing" | "mock");
    let plan = player.then(|| e.pit_service.model(my.car_id)).flatten().and_then(|(m, from)| {
        let (fuel, tyres) = crate::engine::pitservice::planned(&e.tel, e.info.fuel_capacity());
        m.predict(fuel, tyres).map(|p| (p, from))
    });
    let repair = if player { e.tel.pit_repair_left.max(0.0) } else { 0.0 };
    let (stop, stop_from) = if cfg.stop_seconds > 0.0 {
        (cfg.stop_seconds, "set")
    } else if let Some((p, _)) = plan {
        (p.stood + repair, "plan")
    } else if let Some(s) = served(me) {
        (s, "you")
    } else {
        let mut v: Vec<f32> =
            (0..crate::model::MAX_CARS).filter(|&i| i != me && e.static_of(i).is_some_and(|s| s.class.id == my.class.id)).filter_map(served).collect();
        v.sort_by(f32::total_cmp);
        match v.get(v.len() / 2) {
            Some(&s) => (s, "class"),
            None => (0.0, "none"),
        }
    };
    let loss = lane + stop;
    let reference = e.ref_lap(me).max(1.0);
    let shift = (loss / reference) as f64;
    let now = e.progress(me);
    let after = now - shift;
    let race = e.is_race();
    let mut out = PitRejoinOut {
        team_racing: e.info.team_racing,
        ready: true,
        in_pits: e.tel.cars[me].on_pit_road,
        race,
        loss: round(loss, 1),
        lane: round(lane, 1),
        lane_measured,
        stop: round(stop, 1),
        stop_from,
        plan: plan.map(|(p, _)| crate::engine::pitservice::StopPlan {
            fuel_l: round(p.fuel_l, 1),
            fuel_secs: round(p.fuel_secs, 1),
            tyre_secs: round(p.tyre_secs, 1),
            base: round(p.base, 1),
            stood: round(p.stood, 1),
            ..p
        }),
        plan_from: plan.map(|(_, f)| f),
        repair: round(repair, 1),
        ..Default::default()
    };
    let others: Vec<usize> =
        (0..crate::model::MAX_CARS).filter(|&i| i != me && e.static_of(i).is_some_and(|s| !s.hidden) && (e.tel.cars[i].in_world() || e.hist[i].seen)).collect();
    if race {
        if let Some(r) = e.order.iter().find(|r| r.idx == me) {
            let ahead_of = |class: bool| {
                others.iter().filter(|&&i| (!class || e.static_of(i).is_some_and(|s| s.class.id == my.class.id)) && e.progress(i) > after).count() as i32 + 1
            };
            out.position = Some([r.pos, ahead_of(false)]);
            out.class_position = Some([r.class_pos, ahead_of(true)]);
        }
    }
    // The cars just ahead and behind on track when you come out (any lap), out on track.
    let mut best_ahead: Option<(f64, usize, f64)> = None;
    let mut best_behind: Option<(f64, usize, f64)> = None;
    for &i in &others {
        if !e.tel.cars[i].in_world() {
            continue;
        }
        let d = e.progress(i) - after;
        let w = d - d.round();
        if w >= 0.0 {
            if best_ahead.is_none_or(|b| w < b.0) {
                best_ahead = Some((w, i, d));
            }
        } else if best_behind.is_none_or(|b| w > b.0) {
            best_behind = Some((w, i, d));
        }
    }
    let car = |(w, i, d): (f64, usize, f64)| {
        let s = e.static_of(i)?;
        Some(RejoinCar {
            idx: i,
            number: s.number.clone(),
            name: s.abbrev.clone(),
            team: s.team.clone(),
            team_short: s.team_short.clone(),
            class_color: hex(s.class.color),
            same_class: s.class.id == my.class.id,
            gap: round((w * reference as f64) as f32, 1),
            laps: if race { d.round() as i32 } else { 0 },
        })
    };
    out.ahead = best_ahead.and_then(car);
    out.behind = best_behind.and_then(car);
    // Where on track: back along your best lap by the time the stop costs.
    let pct = e.tel.cars[me].pct;
    let lap_ref = e.laps.session.as_ref().or(e.laps.all_time.as_ref()).filter(|r| r.times.len() > 10);
    out.ghost_pct = Some(match lap_ref {
        Some(r) => {
            let lap = r.lap_time as f32;
            ref_pct(&r.times, (ref_time(&r.times, pct) - loss).rem_euclid(lap))
        }
        None => (pct - shift as f32).rem_euclid(1.0),
    });
    out
}

/// One stretch of the lap in the corner times: a corner and the straight after it.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CornerSeg {
    pub number: i32,
    pub last: i32,
    pub name: String,
    /// The turn number as iRacing writes it when it has a letter ("10a-10b").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// Your last lap against a best lap, stretch by stretch.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CornerVs {
    /// "session" or "allTime".
    pub source: &'static str,
    pub lap_time: f32,
    pub delta: f32,
    pub deltas: Vec<f32>,
}

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CornerTimesOut {
    pub lap_time: Option<f32>,
    pub valid: bool,
    /// "corners", "sectors" (no corner data for the track) or "lap".
    pub by: &'static str,
    pub segments: Vec<CornerSeg>,
    pub vs: Vec<CornerVs>,
    /// The Garage 61 reference lap through each segment: its lowest speed (m/s) and the gear
    /// there (empty without a reference lap with its driving).
    pub reference: Vec<CornerRef>,
}

#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CornerRef {
    pub min_speed: Option<f32>,
    pub gear: Option<i8>,
}

/// Your last full lap, corner by corner (each corner with the straight after it, so the times
/// add up to the lap), against your best this session and your all-time best.
pub fn corner_times(e: &Engine) -> CornerTimesOut {
    let Some(last) = &e.laps.last else { return CornerTimesOut::default() };
    let (corners, turns) = numbered_corners(e);
    let mut cs: Vec<crate::config::Corner> = corners.iter().chain(turns.iter()).cloned().collect();
    cs.sort_by(|a, b| a.start.total_cmp(&b.start));
    cs.dedup_by(|b, a| (b.start - a.start).abs() < 0.002);
    let (by, segs): (&'static str, Vec<(f32, CornerSeg)>) = if !cs.is_empty() {
        ("corners", cs.into_iter().map(|c| (c.start, CornerSeg { number: c.number, last: c.last, name: c.name, label: c.label })).collect())
    } else if e.info.sectors.len() > 1 {
        (
            "sectors",
            e.info.sectors.iter().enumerate().map(|(i, &s)| (s, CornerSeg { number: 0, last: 0, name: format!("S{}", i + 1), label: String::new() })).collect(),
        )
    } else {
        ("lap", vec![(0.0, CornerSeg { number: 0, last: 0, name: "Lap".into(), label: String::new() })])
    };
    let starts: Vec<f32> = segs.iter().map(|s| s.0).collect();
    // Time from one start to the next on a lap (the last stretch runs over the line).
    let spans = |times: &[f32], lap: f32| -> Vec<f32> {
        (0..starts.len())
            .map(|k| {
                let a = ref_time(times, starts[k]);
                if k + 1 < starts.len() {
                    ref_time(times, starts[k + 1]) - a
                } else {
                    lap - a + ref_time(times, starts[0])
                }
            })
            .collect()
    };
    let mine = spans(&last.times, last.lap_time);
    let g61 = e.g61().and_then(|g| g.reference.clone());
    let vs: Vec<CornerVs> = [("session", &last.session), ("allTime", &last.all_time), ("garage61", &g61)]
        .into_iter()
        .filter_map(|(source, r)| {
            let r = r.as_ref().filter(|r| r.times.len() == last.times.len())?;
            let theirs = spans(&r.times, r.lap_time as f32);
            Some(CornerVs {
                source,
                lap_time: round(r.lap_time as f32, 3),
                delta: round(last.lap_time - r.lap_time as f32, 3),
                deltas: mine.iter().zip(&theirs).map(|(m, t)| round(m - t, 3)).collect(),
            })
        })
        .collect();
    let reference = g61.as_ref().and_then(|r| r.trace.as_ref()).map(|tr| corner_refs(tr, &starts)).unwrap_or_default();
    CornerTimesOut { lap_time: Some(round(last.lap_time, 3)), valid: last.valid, by, segments: segs.into_iter().map(|s| s.1).collect(), vs, reference }
}

/// A reference lap's lowest speed through each stretch (from one start to the next, the last over
/// the line) and its gear there.
pub fn corner_refs(tr: &crate::garage61::Trace, starts: &[f32]) -> Vec<CornerRef> {
    let n = tr.speed.len();
    if n < 3 || starts.is_empty() {
        return vec![];
    }
    let at = |x: f32| ((x.clamp(0.0, 1.0) * (n - 1) as f32).round() as usize).min(n - 1);
    (0..starts.len())
        .map(|k| {
            let (a, b) = (at(starts[k]), starts.get(k + 1).map_or(n - 1, |s| at(*s)));
            let mut idx: Vec<usize> = (a..=b.max(a)).collect();
            if k + 1 == starts.len() {
                idx.extend(0..=at(starts[0]));
            }
            let low = idx.into_iter().filter(|&i| tr.speed[i] > 1.0).min_by(|&i, &j| tr.speed[i].total_cmp(&tr.speed[j]));
            CornerRef { min_speed: low.map(|i| round(tr.speed[i], 1)), gear: low.and_then(|i| tr.gear.get(i).copied()).filter(|g| *g > 0) }
        })
        .collect()
}

/// Your next pit stop as set in iRacing's black box (Pit strategy overlay).
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PitPlanOut {
    /// iRacing, in your car (the black box only exists there).
    pub available: bool,
    pub fuel: bool,
    /// Litres asked for, and what will go in (no more than the tank takes).
    pub fuel_add: f32,
    pub fuel_fits: f32,
    pub level: f32,
    pub capacity: f32,
    /// LF, RF, LR, RR: to be changed.
    pub tyres: [bool; 4],
    /// Pressures set for the new tyres (kPa), where the car has them.
    pub pressures: [Option<f32>; 4],
    /// The compound to fit, when the car has more than one.
    pub compound: Option<String>,
    pub compound_wet: bool,
    pub tearoff: bool,
    pub fast_repair: bool,
    pub fast_repairs_used: i32,
    /// Fast repairs allowed: -1 unlimited, None not stated.
    pub fast_repairs_limit: Option<i32>,
    /// Repairs still to do (s).
    pub repair: f32,
    pub opt_repair: f32,
}

/// The numbers other apps (SimHub, Stream Deck) read from `/api/external`: one flat object,
/// fuel in litres, pressures in kPa, times in seconds. Names are the SimHub property names.
pub fn external(e: &Engine) -> serde_json::Value {
    use serde_json::json;
    let f = fuel_out(e);
    let p = pit_plan(e);
    let me = usize::try_from(e.tel.player_idx).ok();
    let row = me.and_then(|i| e.order.iter().find(|r| r.idx == i));
    let r1 = |v: Option<f32>| v.map(|x| round(x, 1));
    let mut out = json!({
        "Connected": e.connected,
        "Game": e.source,
        "Imperial": units(e) == "imperial",
        "Position": row.map(|r| r.pos),
        "ClassPosition": row.map(|r| r.class_pos),
        "Lap": e.tel.lap,
        "Fuel.Level": round(f.level, 1),
        "Fuel.Capacity": round(f.capacity, 1),
        "Fuel.PerLap": r1(f.per_lap_avg),
        "Fuel.LastLap": r1(f.per_lap_last),
        "Fuel.LapsInTank": r1(f.laps_in_tank),
        "Fuel.LapsToGo": r1(f.laps_remaining),
        "Fuel.ToFinish": r1(f.fuel_to_finish),
        "Fuel.ToAdd": r1(f.fuel_to_add),
        "Fuel.Stops": f.stops,
        "Fuel.SavePerLap": r1(f.save_per_lap),
        "Fuel.WindowOpensLap": f.window_opens_lap,
        "Pit.Available": p.available,
        "Pit.FuelOn": p.fuel,
        "Pit.FuelAdd": p.fuel_add,
        "Pit.FuelAfterStop": round(p.level + p.fuel_fits, 1),
        "Pit.TyreLF": p.tyres[0],
        "Pit.TyreRF": p.tyres[1],
        "Pit.TyreLR": p.tyres[2],
        "Pit.TyreRR": p.tyres[3],
        "Pit.PressureLF": p.pressures[0],
        "Pit.PressureRF": p.pressures[1],
        "Pit.PressureLR": p.pressures[2],
        "Pit.PressureRR": p.pressures[3],
        "Pit.Compound": p.compound,
        "Pit.TearOff": p.tearoff,
        "Pit.FastRepair": p.fast_repair,
        "Pit.AutoFuel": e.tel.auto_fuel,
        "Pit.RepairTime": p.repair,
    });
    // Gaps, delta, laps and the session; the car, its tyres and where it is on the lap.
    for more in [external_more(e), external_car(e), external_tables(e), external_race(e)] {
        if let (serde_json::Value::Object(m), serde_json::Value::Object(more)) = (&mut out, more) {
            m.extend(more);
        }
    }
    out
}

/// Rows of the standings for other apps (`Std.1` to `Std.9`): your class, the top of it when
/// you are near the top, else the leaders and the cars round you.
pub const EXTERNAL_STANDINGS: usize = 7;
/// Cars in the relative for other apps: this many ahead and behind you (`Rel.-3` to `Rel.3`).
pub const EXTERNAL_RELATIVE: i32 = 3;
/// Points of the track outline for other apps (`Map.X0`..), and cars on it (`Map.C0`..).
pub const EXTERNAL_MAP_POINTS: usize = 100;
pub const EXTERNAL_MAP_CARS: usize = 40;
/// Pointers on the map for other apps (`Map.Mark0`..): class leaders, then flags.
pub const EXTERNAL_MAP_MARKS: usize = 10;

/// The standings, the relative and the track map for other apps: fixed slots of flat numbers
/// (a slot with no car is all null), so a dashboard can lay them out row by row.
fn external_tables(e: &Engine) -> serde_json::Value {
    use serde_json::{json, Map, Value};
    let t = &e.tel;
    let mut m = Map::new();
    let me = t.focus_idx();
    let gap_text = |g: Option<f32>, laps: i32| -> Value {
        if laps > 0 {
            json!(format!("+{laps}L"))
        } else {
            json!(g.map(r3))
        }
    };

    // iRating gained or lost if the race finished now (official races, unless set otherwise).
    let ir_ok = e.info.official || !e.cfg.ratings_official_only;
    let ir_delta = |idx: usize| if ir_ok { e.ir_delta(idx).map(|v| v.round() as i32) } else { None };

    // Standings: your class.
    let st = standings(e);
    let class = st.focus_class.and_then(|id| st.classes.iter().find(|c| c.class.id == id)).or(st.classes.first());
    let rows: Vec<&StandRow> = class.map(|c| c.rows.iter().collect()).unwrap_or_default();
    let mine = rows.iter().position(|r| Some(r.d.idx) == me);
    let n = EXTERNAL_STANDINGS;
    // Near the top: the top n; else the top 3 and the cars round you.
    let picked: Vec<&StandRow> = match mine {
        Some(i) if i >= n - 2 => {
            let rest = n - 3;
            let start = (i + 1).saturating_sub(rest / 2 + 1).max(3).min(rows.len().saturating_sub(rest));
            rows.iter().take(3).chain(rows.iter().skip(start).take(rest)).copied().collect()
        }
        _ => rows.iter().take(n).copied().collect(),
    };
    m.insert("Std.Class".into(), json!(class.map(|c| c.class.name.clone())));
    m.insert("Std.ClassColor".into(), json!(class.map(|c| c.class.color.clone())));
    m.insert("Std.Cars".into(), json!(class.map(|c| c.rows.len())));
    m.insert("Std.Sof".into(), json!(class.map(|c| c.class.sof)));
    m.insert("Std.ClassBest".into(), json!(class.and_then(|c| c.best_lap)));
    for k in 0..n {
        let r = picked.get(k);
        let s = r.and_then(|r| e.static_of(r.d.idx));
        let p = format!("Std.{}", k + 1);
        m.insert(format!("{p}.Pos"), json!(r.map(|r| r.class_position)));
        m.insert(format!("{p}.Number"), json!(s.map(|s| s.number.clone())));
        m.insert(format!("{p}.Name"), json!(s.map(|s| s.name.clone())));
        m.insert(format!("{p}.Gap"), r.map_or(Value::Null, |r| if r.class_position == 1 { json!("LEADER") } else { gap_text(r.gap, r.gap_laps) }));
        m.insert(format!("{p}.Interval"), r.map_or(Value::Null, |r| if r.class_position == 1 { Value::Null } else { gap_text(r.interval, r.interval_laps) }));
        m.insert(format!("{p}.Last"), json!(r.and_then(|r| r.x.last_lap)));
        m.insert(format!("{p}.Best"), json!(r.and_then(|r| r.x.best_lap)));
        m.insert(format!("{p}.ClassBest"), json!(r.map(|r| r.is_class_best)));
        m.insert(format!("{p}.Stops"), json!(r.map(|r| r.pit_stops)));
        m.insert(format!("{p}.InPit"), json!(r.map(|r| r.on_pit_road)));
        m.insert(format!("{p}.Gained"), json!(r.and_then(|r| r.positions_gained)));
        m.insert(format!("{p}.Me"), json!(r.map(|r| Some(r.d.idx) == me)));
        // The class colours (the league's where it sets them): the car's class, and its
        // secondary class (a Rookie Cup, a Pro-Am trophy) if it has one.
        m.insert(format!("{p}.ClassColor"), json!(s.map(|s| hex(s.class.color))));
        m.insert(format!("{p}.Class2Color"), json!(s.and_then(|s| s.class2.as_ref()).map(|c| hex(c.color))));
        m.insert(format!("{p}.IrDelta"), json!(r.and_then(|r| ir_delta(r.d.idx))));
    }

    // Relative: the cars round you on track, nearest first either side.
    let rel = relative_with(e, EXTERNAL_RELATIVE as usize);
    let at = rel.rows.iter().position(|r| Some(r.d.idx) == me);
    // Rel.1 is the car just ahead, Rel.-1 the one just behind (rows run ahead to behind).
    for k in -EXTERNAL_RELATIVE..=EXTERNAL_RELATIVE {
        let r = at.and_then(|i| usize::try_from(i as i32 - k).ok()).and_then(|i| rel.rows.get(i));
        let s = r.and_then(|r| e.static_of(r.d.idx));
        let p = format!("Rel.{k}");
        m.insert(format!("{p}.Pos"), json!(r.map(|r| r.class_position)));
        m.insert(format!("{p}.Number"), json!(s.map(|s| s.number.clone())));
        m.insert(format!("{p}.Name"), json!(s.map(|s| s.name.clone())));
        m.insert(format!("{p}.Gap"), json!(r.map(|r| round(r.gap, 1))));
        m.insert(format!("{p}.LapDiff"), json!(r.map(|r| r.lap_diff)));
        m.insert(format!("{p}.IRating"), json!(s.map(|s| s.irating).filter(|v| *v > 0)));
        m.insert(format!("{p}.License"), json!(s.map(|s| s.lic.clone()).filter(|v| !v.is_empty())));
        m.insert(format!("{p}.ClassColor"), json!(s.map(|s| hex(s.class.color))));
        m.insert(format!("{p}.LicColor"), json!(s.filter(|s| !s.lic.is_empty()).map(|s| hex(s.lic_color))));
        m.insert(format!("{p}.IrDelta"), json!(r.and_then(|r| ir_delta(r.d.idx))));
        m.insert(format!("{p}.Class2Color"), json!(s.and_then(|s| s.class2.as_ref()).map(|c| hex(c.color))));
        m.insert(format!("{p}.InPit"), json!(r.map(|r| r.on_pit_road)));
        m.insert(format!("{p}.Me"), json!(r.map(|r| Some(r.d.idx) == me)));
    }

    // The track map: the outline in its own box (x and y each 0..1 across it; `Map.Aspect` is
    // its width over its height, to draw it in any box without stretching), and the cars on it.
    let tm = trackmap(e);
    let pts: Vec<[f32; 2]> = tm.points.as_deref().map(|p| p.to_vec()).unwrap_or_default();
    let fit = (pts.len() >= 10).then(|| {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in &pts {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        let (w, h) = ((x1 - x0).max(1e-6), (y1 - y0).max(1e-6));
        (w / h, move |p: [f32; 2]| [(p[0] - x0) / w, (p[1] - y0) / h])
    });
    m.insert("Map.Aspect".into(), json!(fit.as_ref().map(|f| round(f.0, 3))));
    let fit = fit.map(|f| f.1);
    let at_pct = |pct: f32| -> Option<[f32; 2]> {
        let f = fit.as_ref()?;
        let n = pts.len();
        let x = pct.rem_euclid(1.0) * n as f32;
        let k = (x.floor() as usize) % n;
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let u = x - x.floor();
        Some(f([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]))
    };
    m.insert("Map.Ready".into(), json!(fit.is_some()));
    // The SimHub race dashboard's two boxes either side of the main page: what each shows.
    m.insert("Dash.Left".into(), json!(e.cfg.simhub_dash.left));
    m.insert("Dash.Right".into(), json!(e.cfg.simhub_dash.right));
    for i in 0..EXTERNAL_MAP_POINTS {
        let p = at_pct(i as f32 / EXTERNAL_MAP_POINTS as f32);
        m.insert(format!("Map.X{i}"), json!(p.map(|p| round(p[0], 4))));
        m.insert(format!("Map.Y{i}"), json!(p.map(|p| round(p[1], 4))));
    }
    // The picture of the outline the dashboard shows (drawn by the engine), and where in it the
    // outline is.
    let pic = e.dash_map.path.as_ref().filter(|_| fit.is_some());
    m.insert("Map.Image".into(), json!(pic.map(|p| p.to_string_lossy().to_string())));
    m.insert("Map.ImgAspect".into(), json!(pic.map(|_| round(e.dash_map.aspect, 4))));
    m.insert("Map.ImgPadX".into(), json!(pic.map(|_| round(e.dash_map.pad[0], 4))));
    m.insert("Map.ImgPadY".into(), json!(pic.map(|_| round(e.dash_map.pad[1], 4))));
    // Pointers on the map: each class's leader, and the flags (a yellow where a car caused one,
    // the meatball, a black flag), each with the way to the inside of the track (on screen: x
    // right, y down) for the pointer to stand off on.
    let aspect = m.get("Map.Aspect").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    let real = |p: [f32; 2]| [p[0] * aspect, p[1]];
    let inside_at = |q: [f32; 2]| {
        // Inside the outline (even-odd), in its real proportions.
        let n = EXTERNAL_MAP_POINTS;
        let mut inside = false;
        let mut j = n - 1;
        for i in 0..n {
            if let (Some(a), Some(b)) = (at_pct(i as f32 / n as f32), at_pct(j as f32 / n as f32)) {
                let (a, b) = (real(a), real(b));
                if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]) + a[0] {
                    inside = !inside;
                }
            }
            j = i;
        }
        inside
    };
    let normal = |pct: f32| -> Option<[f32; 2]> {
        let (a, b, p) = (real(at_pct(pct - 0.004)?), real(at_pct(pct + 0.004)?), real(at_pct(pct)?));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-6 {
            return None;
        }
        let n = [-dy / l, dx / l];
        let probe = [p[0] + n[0] * 0.02, p[1] + n[1] * 0.02];
        Some(if inside_at(probe) { n } else { [-n[0], -n[1]] })
    };
    let mut marks: Vec<(f32, &str, String, String)> = vec![];
    let mut leaders: Vec<(&str, usize)> = vec![];
    for r in &e.order {
        let Some(s) = e.static_of(r.idx) else { continue };
        if t.cars[r.idx].in_world() && !leaders.iter().any(|(c, _)| *c == s.class.id.as_str()) {
            leaders.push((s.class.id.as_str(), r.idx));
            marks.push((t.cars[r.idx].pct, "leader", hex(s.class.color), "P1".into()));
        }
    }
    let flagged = cars(e).flags;
    for f in &flagged {
        marks.push((f.p, f.k, String::new(), String::new()));
    }
    for r in &e.order {
        if t.cars[r.idx].in_world() && e.car_flags(r.idx).iter().any(|f| matches!(*f, "black" | "disqualify")) {
            marks.push((t.cars[r.idx].pct, "black", String::new(), String::new()));
        }
    }
    for k in 0..EXTERNAL_MAP_MARKS {
        let mk = marks.get(k).filter(|_| fit.is_some());
        let at = mk.and_then(|m| at_pct(m.0));
        let n = mk.and_then(|m| normal(m.0));
        let p = format!("Map.Mark{k}");
        m.insert(format!("{p}.X"), json!(at.map(|v| round(v[0], 4))));
        m.insert(format!("{p}.Y"), json!(at.map(|v| round(v[1], 4))));
        m.insert(format!("{p}.NX"), json!(n.map(|v| round(v[0], 3))));
        m.insert(format!("{p}.NY"), json!(n.map(|v| round(v[1], 3))));
        m.insert(format!("{p}.Kind"), json!(mk.map(|m| m.1)));
        m.insert(format!("{p}.Color"), json!(mk.map(|m| m.2.clone()).filter(|c| !c.is_empty())));
        m.insert(format!("{p}.Label"), json!(mk.map(|m| m.3.clone()).filter(|c| !c.is_empty())));
    }
    let mine = me.and_then(|i| at_pct(t.cars[i].pct));
    m.insert("Map.Me.X".into(), json!(mine.map(|p| round(p[0], 4))));
    m.insert("Map.Me.Y".into(), json!(mine.map(|p| round(p[1], 4))));
    let cars: Vec<usize> = e.order.iter().map(|r| r.idx).filter(|&i| t.cars[i].in_world()).take(EXTERNAL_MAP_CARS).collect();
    for k in 0..EXTERNAL_MAP_CARS {
        let idx = cars.get(k).copied();
        let p = idx.and_then(|i| at_pct(t.cars[i].pct));
        let s = idx.and_then(|i| e.static_of(i));
        let c = format!("Map.C{k}");
        m.insert(format!("{c}.X"), json!(p.map(|p| round(p[0], 4))));
        m.insert(format!("{c}.Y"), json!(p.map(|p| round(p[1], 4))));
        m.insert(format!("{c}.Color"), json!(s.map(|s| hex(s.class.color))));
        m.insert(format!("{c}.Me"), json!(idx.map(|i| Some(i) == me)));
        m.insert(format!("{c}.InPit"), json!(idx.map(|i| t.cars[i].on_pit_road)));
    }
    Value::Object(m)
}

/// The corner (or straight) at a point of the lap: its name, else "T5" / "T8-10".
fn corner_at(e: &Engine, pct: f32) -> Option<String> {
    let (corners, turns) = numbered_corners(e);
    let inside = |c: &crate::config::Corner| if c.start <= c.end { (c.start..=c.end).contains(&pct) } else { pct >= c.start || pct <= c.end };
    corners.iter().chain(turns.iter()).find(|c| inside(c)).map(|c| {
        if !c.name.is_empty() {
            c.name.clone()
        } else if !c.label.is_empty() {
            format!("T{}", c.label)
        } else if c.last > c.number {
            format!("T{}-{}", c.number, c.last)
        } else {
            format!("T{}", c.number)
        }
    })
}

/// The car for other apps: speed, revs, pedals, its settings (brake bias, TC, ABS, maps...),
/// the engine, each tyre, where it is on the lap, and more fuel numbers.
fn external_car(e: &Engine) -> serde_json::Value {
    use serde_json::json;
    let t = &e.tel;
    let settings = car_settings(e);
    let set = |id: &str| settings.items.iter().find(|s| s.id == id).map(|s| round(s.value, 2));
    let w = t.engine_warnings;
    let wheels = tyre_data(e).wheels;
    let mut out = json!({
        "Car.SpeedKmh": round(t.speed * 3.6, 1),
        "Car.SpeedMph": round(t.speed * 2.236_94, 1),
        "Car.Gear": t.gear,
        "Car.Rpm": t.rpm.round(),
        // The best change-up point for the gear: learned from your driving where it is (the
        // dashboards' shift lights flash at it), else the car's own.
        "Car.ShiftRpm": usize::try_from(t.gear - 1).ok().and_then(|g| crate::engine::shiftpoints::checked(e.shift.table(), e.info.shift_rpm).get(g).copied().flatten()).unwrap_or(e.info.shift_rpm).round(),
        "Car.ShiftRpmGame": e.info.shift_rpm.round(),
        "Car.RedlineRpm": e.info.redline_rpm.round(),
        "Car.Throttle": r3(t.throttle),
        "Car.Brake": r3(t.brake),
        "Car.Clutch": r3(t.clutch),
        "Car.Steering": r3(t.steering),
        "Car.LatG": round(t.lat_accel / 9.81, 2),
        "Car.LongG": round(t.long_accel / 9.81, 2),
        "Car.Abs": t.abs_active,
        "Car.BrakeBias": set("brakeBias"),
        "Car.PeakBias": set("peakBias"),
        "Car.TC": set("tc"),
        "Car.TC2": set("tc2"),
        "Car.ABS": set("abs"),
        "Car.ThrottleMap": set("throttleMap"),
        "Car.FuelMix": set("fuelMix"),
        "Car.EngineBraking": set("engineBraking"),
        "Car.EnginePower": set("enginePower"),
        "Car.ARBFront": set("arbFront"),
        "Car.ARBRear": set("arbRear"),
        "Car.DiffEntry": set("diffEntry"),
        "Car.DiffMiddle": set("diffMiddle"),
        "Car.DiffExit": set("diffExit"),
        "Car.Deploy": set("deployMode"),
        "Car.Regen": set("regenGain"),
        "Car.Boost": set("boost"),
        "Car.WeightJacker": set("weightJacker"),
    });
    let more = json!({
        // The engine: running (revs), stalled, the pit limiter and the warning lights.
        "Engine.Running": t.rpm > 300.0,
        "Engine.Stalled": w & 0x08 != 0,
        "Engine.PitLimiter": w & 0x10 != 0,
        "Engine.RevLimiter": w & 0x20 != 0,
        "Engine.WaterTempWarning": w & 0x01 != 0,
        "Engine.FuelPressureWarning": w & 0x02 != 0,
        "Engine.OilPressureWarning": w & 0x04 != 0,
        "Engine.OilTempWarning": w & 0x40 != 0,
        "Engine.InCar": t.driving(),
        "Engine.OnPitRoad": t.on_pit_road,
        "Weather.TrackTemp": round(t.track_temp, 1),
        "Weather.AirTemp": round(t.air_temp, 1),
        "Weather.Wetness": t.track_wetness,
        "Weather.Rain": round(t.precipitation * 100.0, 0),
        "Track.Name": e.info.track_display_name,
        "Track.LengthKm": round(e.info.track_length_km, 3),
        "Track.LapPct": round(t.lap_dist_pct, 4),
        "Track.Corner": corner_at(e, t.lap_dist_pct),
        "Tyre.Live": t.tyres_live,
        "Tyre.Optimal": t.tyre_optimal.map(f32::round),
        "Fuel.Pct": round(t.fuel_level_pct * 100.0, 1),
        "Fuel.UsePerHour": round(t.fuel_use_per_hour, 2),
    });
    let m = out.as_object_mut().unwrap();
    if let serde_json::Value::Object(more) = more {
        m.extend(more);
    }
    // Where the cars ahead and behind in your class are on the lap.
    let b = battle_out(e);
    for (side, c) in [("Ahead", &b.class.ahead), ("Behind", &b.class.behind)] {
        m.insert(format!("Track.{side}Pct"), json!(c.as_ref().map(|c| round(t.cars[c.d.idx].pct, 4))));
    }
    // Each tyre: tread across it (outside, middle, inside), pressure, wear, brake.
    for (i, c) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
        let wh = wheels.map(|ws| ws[i]);
        let temps = wh.and_then(|w| w.temps);
        let avg = temps.map(|a| round((a[0] + a[1] + a[2]) / 3.0, 0));
        m.insert(format!("Tyre.{c}.Temp"), json!(avg));
        for (k, z) in ["L", "M", "R"].iter().enumerate() {
            m.insert(format!("Tyre.{c}.Temp{z}"), json!(temps.map(|a| a[k])));
        }
        m.insert(format!("Tyre.{c}.Pressure"), json!(wh.and_then(|w| w.pressure)));
        m.insert(format!("Tyre.{c}.Wear"), json!(wh.and_then(|w| w.wear)));
        m.insert(format!("Tyre.{c}.Brake"), json!(wh.and_then(|w| w.brake)));
        m.insert(format!("Tyre.{c}.Carcass"), json!(wh.and_then(|w| w.carcass)));
    }
    // Fuel: at the finish (minus: short), the per lap that makes it, this lap against it.
    let f = fuel_out(e);
    let at_finish = f.per_lap_avg.zip(f.laps_remaining).map(|(a, l)| round(t.fuel_level - a * l, 1));
    m.insert("Fuel.AtFinish".into(), json!(at_finish));
    m.insert("Fuel.TargetPerLap".into(), json!(f.target_per_lap));
    m.insert("Fuel.MaxPerLap".into(), json!(f.per_lap_max));
    m.insert("Fuel.LapsPerTank".into(), json!(f.laps_per_tank));
    m.insert("Fuel.WindowClosesLap".into(), json!(f.window_closes_lap));
    m.insert("Fuel.MarginLaps".into(), json!(f.margin_laps));
    m.insert("Fuel.ThisLapUsed".into(), json!(f.coach.as_ref().map(|c| c.used)));
    m.insert("Fuel.ThisLapDelta".into(), json!(f.coach.as_ref().map(|c| c.delta)));
    m.insert("Fuel.ThisLapProjected".into(), json!(f.coach.as_ref().and_then(|c| c.projected)));
    out
}

/// Time against a reference lap at this point of the lap (negative: ahead of it).
fn delta_to(r: &crate::garage61::Reference, clock: f32, pct: f32) -> Option<f32> {
    let n = r.times.len();
    if n < 2 || !(0.0..1.0).contains(&pct) {
        return None;
    }
    let x = pct * (n - 1) as f32;
    let k = (x as usize).min(n - 2);
    let at = r.times[k] + (r.times[k + 1] - r.times[k]) * (x - k as f32);
    Some(clock - at)
}

/// The rest of the numbers for other apps: the cars around you, your delta and laps, the session.
fn external_more(e: &Engine) -> serde_json::Value {
    use serde_json::json;
    let t = &e.tel;
    let r1 = |v: Option<f32>| v.map(|x| round(x, 1));
    let b = battle_out(e);
    let car = |c: &Option<BattleCar>| {
        let c = c.as_ref();
        let s = c.and_then(|c| e.static_of(c.d.idx));
        (
            c.and_then(|c| c.gap.map(|g| r3(g.abs()))),
            c.and_then(|c| c.trend.map(r3)),
            c.and_then(|c| c.laps_to_catch.map(|v| round(v, 1))),
            c.and_then(|c| c.last_lap.map(r3)),
            s.map(|s| s.name.clone()),
            s.map(|s| s.number.clone()),
            c.map(|c| c.class_position),
        )
    };
    let (ag, at, al, alap, an, anum, apos) = car(&b.class.ahead);
    let (bg, bt, bl, blap, bn, bnum, bpos) = car(&b.class.behind);
    let me = usize::try_from(t.player_idx).ok();
    let row = me.and_then(|i| e.order.iter().find(|r| r.idx == i));
    // Delta: against your best laps (the app's), as the delta bar does, and iRacing's own.
    let clock = e.laps.lap_clock(t);
    let pct = t.lap_dist_pct;
    let delta = |r: Option<&crate::garage61::Reference>| clock.zip(r).and_then(|(c, r)| delta_to(r, c, pct)).map(r3);
    let d_session = delta(e.laps.session.as_ref());
    let g61 = e.g61();
    let d_all = delta(e.laps.all_time.as_ref());
    let predicted = |r: Option<&crate::garage61::Reference>, d: Option<f32>| r.zip(d).map(|(r, d)| r3(r.lap_time as f32 + d));
    let s = session(e);
    let stint = me.map(|i| match e.stint(i) {
        crate::engine::Stint::Lap(n) => n,
        _ => 0,
    });
    json!({
        "Gap.Ahead": ag,
        "Gap.AheadTrend": at,
        "Gap.AheadLapsToCatch": al,
        "Gap.AheadLastLap": alap,
        "Gap.AheadName": an,
        "Gap.AheadNumber": anum,
        "Gap.AheadPosition": apos,
        "Gap.Behind": bg,
        "Gap.BehindTrend": bt,
        "Gap.BehindLapsToCatch": bl,
        "Gap.BehindLastLap": blap,
        "Gap.BehindName": bn,
        "Gap.BehindNumber": bnum,
        "Gap.BehindPosition": bpos,
        "Gap.ToClassLeader": row.and_then(|r| r.gap).map(r3),
        "Gap.ToClassLeaderLaps": row.map(|r| r.gap_laps),
        "Gap.ToLeader": row.and_then(|r| r.gap_overall).map(r3),
        "Delta.SessionBest": d_session,
        "Delta.AllTimeBest": d_all,
        "Delta.Game": t.delta_best_ok.then(|| r3(t.delta_best)),
        "Delta.PredictedLap": predicted(e.laps.session.as_ref(), d_session),
        "Lap.Last": opt_time(t.lap_last_time),
        "Lap.Best": opt_time(t.lap_best_time),
        "Lap.SessionBestRef": e.laps.session.as_ref().map(|r| r3(r.lap_time as f32)),
        "Lap.AllTimeBest": e.laps.all_time.as_ref().map(|r| r3(r.lap_time as f32)),
        "Garage61.Delta": delta(g61.and_then(|g| g.reference.as_ref())),
        "Garage61.Reference": g61.and_then(|g| g.reference.as_ref()).map(|r| r3(r.lap_time as f32)),
        "Garage61.PersonalBest": g61.and_then(|g| g.personal_best).map(|v| r3(v as f32)),
        "Garage61.Optimal": g61.and_then(|g| g.optimal).map(|v| r3(v as f32)),
        "Garage61.TeamBest": g61.and_then(|g| g.team_best).map(|v| r3(v as f32)),
        "Garage61.HereLaps": g61.and_then(|g| g.here_laps),
        "Lap.Current": r3(t.lap_current_time),
        "Lap.Stint": stint,
        "Session.Type": s.session_type,
        "Session.TimeLeft": s.time_remain.map(|v| round(v, 0)),
        "Session.LapsLeft": s.laps_remain,
        "Session.EstLapsLeft": r1(s.est_laps_left),
        "Session.Cars": e.order.len(),
        "Incidents": t.incidents,
    })
}

/// The outline's width over height, its points fitted in their box, the colour at each.
pub type DashMapInput = (f32, Vec<[f32; 2]>, Vec<[u8; 3]>);

/// The SimHub race dashboard's track map picture: the outline fitted in its box, and the
/// colour along it (each sector: your best purple, the lap under way green, else grey).
pub fn dash_map_input(e: &Engine) -> Option<DashMapInput> {
    let tm = trackmap(e);
    let pts = tm.points?;
    let (aspect, fitted) = crate::engine::dashmap::fit(&pts)?;
    let s = &e.sectors;
    let n = fitted.len();
    let colors = (0..n)
        .map(|i| {
            let pct = i as f32 / n as f32;
            let k = s.starts.iter().rposition(|st| pct >= *st);
            let Some(k) = k else { return [58, 63, 74] };
            let now = s.current.get(k).copied().flatten();
            let time = now.or(s.last.get(k).and_then(|x| x.as_ref()).map(|x| x.time));
            let best = s.best.get(k).copied().flatten();
            if time.zip(best).is_some_and(|(a, b)| a <= b + 1e-6) {
                [192, 132, 252]
            } else if now.is_some() {
                [52, 211, 153]
            } else {
                [58, 63, 74]
            }
        })
        .collect();
    Some((aspect, fitted, colors))
}

/// "#rrggbb" as SimHub's "#FFRRGGBB".
fn argb(c: &str) -> Option<String> {
    let h = c.trim().trim_start_matches('#');
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit())).then(|| format!("#FF{}", h.to_ascii_uppercase()))
}

/// The chips along the SimHub race dashboard's bottom (`Dash.Chip0`..).
pub struct SimhubDashChips;
impl SimhubDashChips {
    pub const N: usize = 8;
}

/// Sectors of the lap for other apps (`Sector.1` to `Sector.8`).
pub const EXTERNAL_SECTORS: usize = 8;
/// Your newest incidents for other apps (`Inc.1` newest to `Inc.3`).
pub const EXTERNAL_INCIDENTS: usize = 3;

/// For the race dashboard's views: incidents (limit, clean laps, the newest few with the lap
/// and corner), sectors (this lap's so far, else the last lap's, and your best), the pit stop
/// (the lap to box, what it costs, where you rejoin, the pit lane's speed limit), and the fuel
/// average's laps.
fn external_race(e: &Engine) -> serde_json::Value {
    use serde_json::{json, Map, Value};
    let t = &e.tel;
    let mut m = Map::new();
    // Incidents.
    let list: Vec<&crate::engine::incidents::Incident> = e.incidents.list.iter().filter(|i| i.session_num == t.session_num).collect();
    m.insert("Incidents.Limit".into(), json!(e.info.incident_limit));
    let clean = match list.last() {
        Some(i) => (t.lap - i.lap).max(0),
        None => (t.lap - 1).max(0),
    };
    m.insert("Incidents.CleanLaps".into(), json!(clean));
    for k in 0..EXTERNAL_INCIDENTS {
        let i = list.len().checked_sub(k + 1).map(|at| list[at]);
        let p = format!("Inc.{}", k + 1);
        m.insert(format!("{p}.Lap"), json!(i.map(|i| i.lap)));
        m.insert(format!("{p}.Points"), json!(i.map(|i| i.points)));
        m.insert(format!("{p}.Label"), json!(i.map(|i| i.label.clone())));
        m.insert(format!("{p}.Corner"), json!(i.and_then(|i| corner_at(e, i.pct))));
    }
    // Sectors: the lap in progress where done, else the last lap's.
    let s = &e.sectors;
    let n = s.starts.len().min(EXTERNAL_SECTORS);
    let cur = s.current_sector();
    m.insert("Sector.Count".into(), json!((n > 0).then_some(n)));
    m.insert("Sector.Current".into(), json!(cur.map(|c| c + 1)));
    for k in 0..EXTERNAL_SECTORS {
        let p = format!("Sector.{}", k + 1);
        let now = s.current.get(k).copied().flatten();
        let last = s.last.get(k).and_then(|x| x.as_ref()).map(|x| x.time);
        let time = now.or(last);
        let best = s.best.get(k).copied().flatten();
        m.insert(format!("{p}.Start"), json!(s.starts.get(k).filter(|_| k < n).map(|v| round(*v, 4))));
        m.insert(format!("{p}.Time"), json!(time.filter(|_| k < n).map(|v| r3(v as f32))));
        m.insert(format!("{p}.Live"), json!(now.is_some() && k < n));
        m.insert(format!("{p}.Best"), json!(k < n && time.zip(best).is_some_and(|(a, b)| a <= b + 1e-6)));
    }
    // The pit stop.
    let f = fuel_out(e);
    let sess = session(e);
    let total = sess.laps_total.or(sess.est_laps_total);
    let box_lap = match (f.stops, f.window_opens_lap, f.window_closes_lap, total) {
        (Some(stops), Some(a), Some(b), Some(total)) if stops > 0 => Some(((total as f32 / (stops + 1) as f32).round() as i32).clamp(a, b.max(a))),
        (Some(stops), Some(a), _, _) if stops > 0 => Some(a),
        _ => None,
    };
    m.insert("Fuel.AvgLaps".into(), json!(f.avg_laps));
    m.insert("Session.TotalLaps".into(), json!(total));
    m.insert("Pit.BoxLap".into(), json!(box_lap));
    let r = pit_rejoin(e);
    m.insert("Pit.Loss".into(), json!(r.ready.then(|| round(r.loss, 1))));
    m.insert("Pit.RejoinPos".into(), json!(r.class_position.map(|p| p[1])));
    m.insert("Pit.RejoinGap".into(), json!(r.ahead.as_ref().map(|a| round(a.gap.abs(), 1))));
    // The dashboard's accent, and the background signal showing (the first on and happening).
    let d = &e.cfg.simhub_dash;
    m.insert("Dash.Accent".into(), json!(argb(&d.accent).unwrap_or_else(|| "#FFA855F7".into())));
    let sig = d
        .background
        .enabled
        .then(|| d.background.signals().into_iter().find(|s| s.on && e.dash.on_for(&s.id).is_some_and(|t| s.hold <= 0.0 || t < s.hold)))
        .flatten();
    // Your row's highlight pictures (`dashmap::me_rows`): the folder, ending in its separator.
    m.insert(
        "Dash.MeRowDir".into(),
        json!(e.dash_me_rows.as_ref().and(e.dash_map.dir()).map(|d| format!("{}{}", d.to_string_lossy(), std::path::MAIN_SEPARATOR))),
    );
    // The rest of what is set for the dashboard (Settings → App → SimHub race dashboard).
    for k in 0..SimhubDashChips::N {
        let c = d.chips.get(k).cloned().unwrap_or_else(|| crate::config::SimhubDash::CHIPS[k].to_string());
        m.insert(format!("Dash.Chip{k}"), json!(c));
    }
    m.insert("Dash.RevStart".into(), json!(d.rev_start.min(90)));
    m.insert("Dash.EvoView".into(), json!(d.evo_view));
    m.insert("Dash.Which".into(), json!(d.which));
    m.insert("Dash.StandingsGap".into(), json!(d.standings_gap));
    m.insert("Dash.StandingsTime".into(), json!(d.standings_time));
    m.insert("Dash.ShowLicence".into(), json!(d.show_licence));
    m.insert("Dash.ShowIrChange".into(), json!(d.show_ir_change));
    m.insert("Dash.DeltaTo".into(), json!(d.delta_to));
    // The key a tap on the gear box presses: its Windows key code (A-Z, 0-9), 0 for none.
    let key = d.ignition_key.trim().chars().next().filter(|c| c.is_ascii_alphanumeric()).map_or(0, |c| c.to_ascii_uppercase() as u32);
    m.insert("Dash.IgnitionKey".into(), json!(key));
    m.insert("Dash.NameMaxStandings".into(), json!(d.name_max_standings.clamp(4, 40)));
    m.insert("Dash.NameMaxRelative".into(), json!(d.name_max_relative.clamp(4, 40)));
    m.insert("Dash.Bg.Signal".into(), json!(sig.as_ref().map(|s| s.id.clone())));
    m.insert("Dash.Bg.Color".into(), json!(sig.as_ref().and_then(|s| argb(&s.color))));
    m.insert("Dash.Bg.Style".into(), json!(sig.as_ref().map(|s| s.style.clone())));
    m.insert("Dash.Bg.Effect".into(), json!(sig.as_ref().map(|s| s.effect.clone())));
    m.insert("Dash.Bg.Intensity".into(), json!(sig.as_ref().map(|s| s.intensity.min(100))));
    // When each setting last changed (Unix ms), for the dashboard to show the change.
    for (id, name) in crate::engine::dashsignals::WATCHED {
        m.insert(format!("Car.Changed.{name}"), json!(e.dash.changed_at(id)));
    }
    // The car's shift lights: the first lights up, the last, and all blinking (iRacing's own
    // points for the car where it has them).
    // Set by you instead (per cent of the redline): the first light, and the shift point where
    // they are all lit and blink.
    let pos = |v: f32| (v > 0.0).then(|| v.round());
    let red = e.info.redline_rpm;
    let (first, last, blink) = if d.shift_lights == "percent" && red > 0.0 {
        let at = d.shift_at.clamp(50, 100) as f32 / 100.0 * red;
        let first = (d.shift_first.clamp(30, 99) as f32 / 100.0 * red).min(at - 1.0);
        (first, at, at)
    } else {
        (e.info.sl_first_rpm, e.info.sl_last_rpm, e.info.sl_blink_rpm)
    };
    m.insert("Car.ShiftFirstRpm".into(), json!(pos(first)));
    m.insert("Car.ShiftLastRpm".into(), json!(pos(last)));
    m.insert("Car.ShiftBlinkRpm".into(), json!(pos(blink)));
    let limit = e.info.pit_speed_limit_kph;
    m.insert("Pit.SpeedLimitKmh".into(), json!((limit > 0.0).then(|| round(limit, 0))));
    m.insert("Pit.SpeedLimitMph".into(), json!((limit > 0.0).then(|| round(limit / 1.609_344, 0))));
    Value::Object(m)
}

/// The black box as it is now, with the fuel calculator's amount: for the pit stop controls.
pub fn pit_state(e: &Engine) -> crate::engine::pitcontrol::PitState {
    let t = &e.tel;
    let f = fuel_out(e);
    crate::engine::pitcontrol::PitState {
        flags: t.pit_sv_flags,
        fuel: t.pit_sv_fuel.max(0.0),
        level: t.fuel_level,
        capacity: e.info.fuel_capacity(),
        pressures: t.pit_sv_pressures,
        compound: t.pit_sv_compound,
        compounds: e.info.tires.iter().map(|c| (c.index, c.kind.clone())).collect(),
        plan: f.fuel_to_add,
        per_lap: f.per_lap_avg,
        imperial: units(e) == "imperial",
        auto_fuel: t.auto_fuel,
        plan_stop: {
            let sp = stint_plan(e);
            sp.plan.box_fuel.filter(|_| sp.active && sp.live).map(|f| (f, sp.plan.box_tyres))
        },
    }
}

pub fn pit_plan(e: &Engine) -> PitPlanOut {
    let t = &e.tel;
    if !matches!(e.source, "iracing" | "mock") || !e.connected {
        return PitPlanOut::default();
    }
    let f = t.pit_sv_flags;
    let capacity = e.info.fuel_capacity();
    let fuel = f & crate::engine::pitservice::FUEL_FILL != 0;
    let compound = (e.info.tires.len() > 1).then(|| e.info.tires.iter().find(|c| c.index == t.pit_sv_compound)).flatten();
    PitPlanOut {
        available: true,
        fuel,
        fuel_add: round(t.pit_sv_fuel.max(0.0), 1),
        fuel_fits: round(if fuel { t.pit_sv_fuel.max(0.0).min((capacity - t.fuel_level).max(0.0)) } else { 0.0 }, 1),
        level: round(t.fuel_level, 1),
        capacity: round(capacity, 1),
        tyres: [f & 0x01 != 0, f & 0x02 != 0, f & 0x04 != 0, f & 0x08 != 0],
        pressures: t.pit_sv_pressures.map(|p| (p > 0.0).then(|| round(p, 1))),
        compound: compound.map(|c| c.kind.clone()),
        compound_wet: compound.is_some_and(|c| c.is_wet()),
        tearoff: f & 0x20 != 0,
        fast_repair: f & 0x40 != 0,
        fast_repairs_used: t.fast_repairs_used.max(0),
        fast_repairs_limit: e.info.fast_repairs_limit,
        repair: round(t.pit_repair_left.max(0.0), 0),
        opt_repair: round(t.pit_opt_repair_left.max(0.0), 0),
    }
}

/// A car you are racing: where it is against you, its gaps lap by lap, its sector times.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct RivalCar {
    pub idx: usize,
    pub number: String,
    pub name: String,
    /// Its team (team events), and the team's short name (Team builder), "" for none.
    pub team: String,
    pub team_short: String,
    pub class_color: String,
    pub pos: i32,
    pub class_pos: i32,
    /// Seconds ahead of you on the road now (behind: negative).
    pub gap: f32,
    /// Change in `gap` per lap over the last few laps (ahead positive): with the car ahead,
    /// below 0 you are catching it; with the car behind, above 0 it is catching you.
    pub trend: Option<f32>,
    pub last_lap: Option<f32>,
    pub best_lap: Option<f32>,
    pub sectors_last: Vec<Option<f32>>,
    pub sectors_now: Vec<Option<f32>>,
    /// (your lap, gap) at each of your laps: the last 40.
    pub history: Vec<[f32; 2]>,
}

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct RivalOut {
    pub sectors: usize,
    pub me: Option<RivalCar>,
    pub ahead: Option<RivalCar>,
    pub behind: Option<RivalCar>,
    /// The rival you picked, when in the session.
    pub rival: Option<RivalCar>,
    /// A team event (drivers share cars).
    pub team_racing: bool,
}

pub fn rival(e: &Engine) -> RivalOut {
    let Some(me) = e.tel.focus_idx() else { return RivalOut::default() };
    let reference = e.ref_lap(me) as f64;
    let mine = e.progress(me);
    let car = |i: usize| -> Option<RivalCar> {
        let s = e.static_of(i)?;
        let c = &e.tel.cars[i];
        let row = e.order.iter().find(|r| r.idx == i);
        let history = e.gap_history.of(i, 40);
        let trend = (history.len() >= 3).then(|| {
            let n = history.len().min(5);
            let h = &history[history.len() - n..];
            (h[n - 1][1] - h[0][1]) / (h[n - 1][0] - h[0][0]).max(1.0)
        });
        let sec = e.sector_times.cars.get(i);
        Some(RivalCar {
            idx: i,
            number: s.number.clone(),
            name: s.abbrev.clone(),
            team: s.team.clone(),
            team_short: s.team_short.clone(),
            class_color: hex(s.class.color),
            pos: row.map_or(0, |r| r.pos),
            class_pos: row.map_or(0, |r| r.class_pos),
            gap: round(((e.progress(i) - mine) * reference) as f32, 2),
            trend: trend.map(|t| round(t, 2)),
            last_lap: (c.last_lap > 0.0).then(|| round(c.last_lap, 3)),
            best_lap: (c.best_lap > 0.0).then(|| round(c.best_lap, 3)),
            sectors_last: sec.map(|x| x.last.iter().map(|v| v.map(|t| round(t, 3))).collect()).unwrap_or_default(),
            sectors_now: sec.map(|x| x.current.iter().map(|v| v.map(|t| round(t, 3))).collect()).unwrap_or_default(),
            history,
        })
    };
    let pinned = e.rival.and_then(|id| (0..crate::model::MAX_CARS).find(|&i| e.static_of(i).is_some_and(|s| s.user_id == id)));
    RivalOut {
        sectors: e.info.sectors.len().max(1),
        me: car(me),
        ahead: e.class_neighbour(-1).and_then(car),
        behind: e.class_neighbour(1).and_then(car),
        rival: pinned.filter(|&i| i != me).and_then(car),
        team_racing: e.info.team_racing,
    }
}

/// Your stint, who has driven the car, and the stints left.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct StintOut {
    pub available: bool,
    pub team_racing: bool,
    pub stint: i32,
    pub stint_secs: Option<f32>,
    pub stint_laps: i32,
    pub stint_avg: Option<f32>,
    pub on_pit: bool,
    /// Who drove your car, and for how long (team races: the fair share).
    pub drivers: Vec<crate::engine::race::DriverTime>,
    pub current_driver: i64,
    /// The race left: laps, time, laps on a full tank, stops for fuel, and a stop's cost.
    pub laps_left: Option<f32>,
    pub time_left: Option<f32>,
    pub laps_per_tank: Option<f32>,
    pub stops: Option<i32>,
    pub stop_loss: Option<f32>,
}

pub fn stint(e: &Engine) -> StintOut {
    let Some(me) = usize::try_from(e.tel.player_idx).ok().filter(|_| e.connected) else { return StintOut::default() };
    let f = fuel_out(e);
    let st = &e.stints;
    let remain = e.tel.session_time_remain;
    StintOut {
        available: true,
        team_racing: e.info.team_racing,
        stint: st.stint_number,
        stint_secs: st.stint_start.filter(|_| e.tel.is_on_track).map(|s| round((e.tel.session_time - s) as f32, 0)),
        stint_laps: st.stint_laps,
        stint_avg: st.stint_avg().map(|v| round(v, 3)),
        on_pit: e.tel.on_pit_road,
        drivers: st.drivers.iter().map(|d| crate::engine::race::DriverTime { secs: round(d.secs, 0), ..d.clone() }).collect(),
        current_driver: e.static_of(me).map_or(0, |s| s.user_id),
        laps_left: f.laps_remaining,
        time_left: (remain > 0.0 && remain < 1e6).then(|| round(remain as f32, 0)),
        laps_per_tank: f.laps_per_tank,
        stops: f.stops,
        stop_loss: Some(pit_rejoin(e)).filter(|r| r.ready).map(|r| r.loss),
    }
}

/// Your race plan as the race now stands (see `engine::stintplan`).
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StintPlanOut {
    /// A plan is in use: the one chosen, else the one for this car and track.
    pub active: bool,
    pub id: String,
    pub name: String,
    /// Worked out from the race (a race under way); else the plan as made.
    pub live: bool,
    pub plan: crate::engine::stintplan::LivePlan,
    /// This car and track's figures, to fill in a plan (the planner's "From this session").
    pub here: Option<PlanFigures>,
}

/// What a plan can take from the session you are in: the car, track and race, your lap time
/// and fuel use, the tank, the pit lane, and this car's stops as measured.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanFigures {
    pub car: String,
    pub track_id: i64,
    pub track: String,
    /// The race session's length: minutes or laps (whichever it has).
    pub race_minutes: Option<f32>,
    /// The game's timed-race finish (see `RacePlan::lap_after_time`), and the overall leader's
    /// likely lap time: the fastest class's average green lap here, when another class is
    /// faster than yours.
    pub lap_after_time: bool,
    pub leader_lap_time: Option<f32>,
    pub race_laps: Option<u32>,
    pub lap_time: Option<f32>,
    pub fuel_per_lap: Option<f32>,
    pub tank: Option<f32>,
    pub reserve_laps: f32,
    pub lane_loss: f32,
    /// Pit lane passes it was measured from (0: the set figure).
    pub lane_measured: usize,
    /// This car's stops, as measured: litres a second, seconds for four tyres, tyres while
    /// fuelling, the stop itself, and stops measured (0: none).
    pub fuel_rate: Option<f32>,
    pub tyre_secs: Option<f32>,
    pub tyres_parallel: Option<bool>,
    pub stop_base: Option<f32>,
    pub stops_measured: u32,
    /// Drivers seen in the car this session.
    pub drivers: Vec<String>,
}

fn plan_figures(e: &Engine) -> Option<PlanFigures> {
    let me = usize::try_from(e.tel.player_idx).ok().filter(|_| e.connected)?;
    let st = e.static_of(me)?;
    let d = e.info.driver(me);
    let f = fuel_out(e);
    let race = e.info.sessions.iter().rev().find(|s| s.is_race());
    let (lane, lane_measured) = e.pit.lane_loss().unwrap_or((e.cfg.pit_rejoin.lane_seconds, 0));
    let model = e.pit_service.model(st.car_id).map(|(m, _)| m);
    let mut drivers: Vec<String> = e.stints.drivers.iter().map(|d| d.name.clone()).collect();
    if !st.name.is_empty() && !drivers.contains(&st.name) {
        drivers.push(st.name.clone());
    }
    Some(PlanFigures {
        car: d.map(|d| d.car_name.clone()).unwrap_or_default(),
        track_id: e.info.track_id,
        track: format!("{} {}", e.info.track_display_name, e.info.track_config).trim().to_string(),
        race_minutes: race.and_then(|r| r.time).filter(|t| *t > 0.0 && *t < 1e6).map(|t| round((t / 60.0) as f32, 0)),
        lap_after_time: e.lap_after_time(),
        leader_lap_time: {
            // The quickest class's laps (each car's green lap, the class's middle one), when
            // quicker than yours by more than a few tenths: that class will lead.
            let mut by_class: std::collections::BTreeMap<String, Vec<f32>> = Default::default();
            for i in 0..e.tel.cars.len() {
                if let Some(s) = e.static_of(i).filter(|s| !s.hidden) {
                    let g = e.green_lap(i);
                    if g > 0.0 {
                        by_class.entry(s.class.id.clone()).or_default().push(g);
                    }
                }
            }
            let mid = |v: &mut Vec<f32>| {
                v.sort_by(f32::total_cmp);
                v[v.len() / 2]
            };
            let mine = by_class.get_mut(&st.class.id).map(mid);
            let fastest = by_class.values_mut().map(mid).fold(f32::MAX, f32::min);
            mine.filter(|m| fastest < *m - 0.3).map(|_| round(fastest, 3))
        },
        race_laps: race.and_then(|r| r.laps).filter(|l| *l > 0 && *l < 10_000).map(|l| l as u32),
        lap_time: f.lap_time.map(|v| round(v, 3)),
        fuel_per_lap: f.per_lap_avg.map(|v| round(v, 3)),
        tank: Some(round(f.capacity, 1)).filter(|c| *c > 0.0),
        reserve_laps: f.margin_laps,
        lane_loss: round(lane, 1),
        lane_measured,
        fuel_rate: model.as_ref().and_then(|m| m.rate).map(|v| round(v, 2)),
        tyre_secs: model.as_ref().and_then(|m| m.tyre_secs(4)).map(|v| round(v, 1)),
        tyres_parallel: model.as_ref().and_then(|m| m.parallel),
        stop_base: model.as_ref().map(|m| round(m.base, 1)).filter(|_| model.as_ref().is_some_and(|m| m.stops > 0)),
        stops_measured: model.as_ref().map_or(0, |m| m.stops),
        drivers,
    })
}

/// The plan in use: the one chosen in the planner, else one made for this car and track (the
/// closest match: car and track, then track, then car), else none.
pub fn active_plan(e: &Engine) -> Option<&crate::engine::stintplan::RacePlan> {
    let plans = &e.cfg.stint_plans;
    if !e.cfg.active_stint_plan.is_empty() {
        return plans.iter().find(|p| p.id == e.cfg.active_stint_plan);
    }
    let me = usize::try_from(e.tel.player_idx).ok().and_then(|i| e.info.driver(i));
    let car = me.map(|d| d.car_name.to_lowercase()).unwrap_or_default();
    let track = e.info.track_id;
    let car_ok = |p: &crate::engine::stintplan::RacePlan| !p.car.trim().is_empty() && p.car.trim().to_lowercase() == car;
    let track_ok = |p: &crate::engine::stintplan::RacePlan| p.track_id > 0 && p.track_id == track;
    plans
        .iter()
        .find(|p| car_ok(p) && track_ok(p))
        .or_else(|| plans.iter().find(|p| track_ok(p) && p.car.trim().is_empty()))
        .or_else(|| plans.iter().find(|p| car_ok(p) && p.track_id == 0))
}

pub fn stint_plan(e: &Engine) -> StintPlanOut {
    let here = plan_figures(e);
    let Some(p) = active_plan(e) else { return StintPlanOut { here, ..Default::default() } };
    let mut out = StintPlanOut { active: true, id: p.id.clone(), name: p.name.clone(), here, ..Default::default() };
    let me = usize::try_from(e.tel.player_idx).ok().filter(|&i| e.connected && i < e.tel.cars.len());
    let racing = e.is_race() && e.tel.session_state >= 4;
    match me.filter(|_| racing) {
        Some(me) => {
            let f = fuel_out(e);
            let mc = &e.tel.cars[me];
            let driver = e.static_of(me).map(|s| s.name.clone()).unwrap_or_default();
            let live = crate::engine::stintplan::Live {
                laps_done: mc.lap_completed.max(0) as u32,
                stops: e.hist.get(me).map_or(0, |h| h.service_stops.max(0) as u32),
                fuel: e.tel.fuel_level,
                lap: f.lap_time.unwrap_or(0.0),
                fuel_per_lap: f.per_lap_avg.unwrap_or(0.0),
                laps_left: f.laps_remaining,
                // Seconds into the race: its clock (a timed race), else the laps at your pace.
                race_secs: match e.session_def().and_then(|d| d.time) {
                    Some(t) if (0.0..1e6).contains(&e.tel.session_time_remain) => (t - e.tel.session_time_remain).max(0.0) as f32,
                    _ => mc.lap_completed.max(0) as f32 * f.lap_time.unwrap_or(p.lap_time),
                },
                in_pits: mc.on_pit_road,
                driver,
                driven: e.stints.drivers.iter().map(|d| (d.name.clone(), d.secs, d.laps.max(0) as u32)).collect(),
            };
            out.live = true;
            out.plan = p.replan(&live);
        }
        None => {
            let built = p.build();
            out.plan = crate::engine::stintplan::LivePlan { stints_planned: built.stints.len(), stints_total: built.stints.len(), built, ..Default::default() };
        }
    }
    out
}

#[derive(Serialize)]
pub struct BookmarksOut<'a> {
    pub list: &'a [crate::engine::race::Bookmark],
}
