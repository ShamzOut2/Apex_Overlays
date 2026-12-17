//! Garage 61 integration (https://garage61.net/developer). For the current
//! car/track combination it fetches your personal best and your teams' best
//! laps, downloads the telemetry of a reference lap (your best or the team's)
//! for a live delta, and publishes it all on the `garage61` topic.
//!
//! Also from Garage 61: the reference lap's driving (speed, pedals, gear, where it brakes and
//! gets back on the throttle) for the ghost car, the map's markers and the input graph; your
//! optimal lap and fuel per lap from your laps here; your driving statistics; and your
//! analyses.
//!
//! Auth is the "Connect Garage 61" sign-in (see `g61auth`) or a personal access token, sent as
//! `Authorization: Bearer <token>`.

use crate::config::{Config, ConfigStore, Garage61Config};
use crate::hub::Hub;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const API: &str = "https://garage61.net/api/v1";
/// Garage 61's answer when the sign-in (or token) lacks the permission a call needs.
const NOT_ALLOWED: &str = "Not allowed — check the token has the driving data permission";
/// Reference lap time is sampled at this many equal steps of lap distance.
pub const REF_STEPS: usize = 500;
/// Reference laps kept on disk (each is a few kB).
const CACHE_KEEP: usize = 60;

/// The car/track currently driven, published by the telemetry thread.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Combo {
    pub car_id: i64,
    pub car_name: String,
    pub track_id: i64,
    pub track_name: String,
    pub track_config: String,
    /// Track temperature (°C, whole degrees) and whether the track is wet, for the
    /// "similar conditions" filter.
    pub track_temp: i32,
    pub wet: bool,
    /// How rubbered in the track is, as Garage 61 has it (per cent), from the game's rubber state.
    pub track_usage: Option<f32>,
    /// iRacing's folder name for the car.
    pub car_path: String,
    /// iRacing's name for the track (its lap files folder).
    pub track_folder: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LapInfo {
    /// Garage 61's lap id (to pick an analysis lap by).
    pub id: String,
    /// Its telemetry may be downloaded (only such a lap can be compared with).
    pub telemetry: bool,
    /// Garage 61 has its iRacing ghost lap file.
    #[serde(skip)]
    pub ghost: bool,
    pub driver: String,
    pub lap_time: f64,
    pub date: String,
    pub is_me: bool,
}

/// A reference lap: its time at each step of lap distance.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub driver: String,
    pub lap_time: f64,
    /// "personal" or "team".
    pub source: String,
    /// Seconds into the lap at lap distance k / REF_STEPS, k = 0..=REF_STEPS.
    pub times: Vec<f32>,
    /// Garage 61 laps: what the driver did at the same steps (None: not a Garage 61 lap).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<Trace>,
    /// Where the driver of a Garage 61 lap braked and got back on the throttle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
}

/// What the driver of a reference lap did, at the same steps of lap distance as its times. A
/// list is empty when the lap's telemetry had no such column.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Trace {
    /// m/s.
    pub speed: Vec<f32>,
    /// 0..1.
    pub throttle: Vec<f32>,
    pub brake: Vec<f32>,
    /// -1 reverse, 0 neutral.
    pub gear: Vec<i8>,
}

impl Trace {
    pub fn is_empty(&self) -> bool {
        self.speed.is_empty() && self.throttle.is_empty() && self.brake.is_empty() && self.gear.is_empty()
    }
}

/// A braking point ("brake") or the point back on the throttle ("throttle") of a reference lap.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Marker {
    pub pct: f32,
    pub kind: String,
}

/// Your driving on Garage 61 over the last 12 months, all of it and in this car here.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub laps: u64,
    pub clean_laps: u64,
    pub hours: f64,
    pub events: u64,
    pub days: u32,
    pub here_laps: u64,
    pub here_clean_laps: u64,
    pub here_hours: f64,
}

/// One of your Garage 61 analyses with laps in this car here.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisOut {
    pub id: String,
    pub laps: Vec<LapInfo>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct G61State {
    /// "disabled" | "noToken" | "waiting" | "loading" | "ok" | "unmapped" | "error"
    pub status: String,
    pub message: String,
    pub user: String,
    pub car: String,
    pub track: String,
    /// Which laps were searched, e.g. "Current season · 26–38 °C · dry".
    pub filters: String,
    pub personal_best: Option<LapInfo>,
    pub team_best: Option<LapInfo>,
    pub leaderboard: Vec<LapInfo>,
    pub reference: Option<Reference>,
    /// Why there is no reference lap (or why a fallback was used).
    pub reference_note: String,
    /// Your Garage 61 teams.
    pub teams: Vec<TeamOut>,
    /// Reference laps the delta bars asked for: "personal", "teams" (fastest in all your
    /// teams), "team:<slug>" and "world" (fastest you can see on Garage 61).
    pub references: BTreeMap<String, Reference>,
    /// Why one of those has no reference lap.
    pub reference_notes: BTreeMap<String, String>,
    /// The conditions the "like now" lap was found in, e.g. "26–38 °C · dry · moderate rubber".
    pub conditions: String,
    /// Fastest lap you can see on Garage 61, telemetry or not.
    pub world_best: Option<LapInfo>,
    /// Your optimal lap here on Garage 61: your best sectors (from your laps) put together.
    pub optimal: Option<f64>,
    /// Those best sectors (Garage 61's sectors, which may differ from the game's).
    pub best_sectors: Vec<f64>,
    /// Fuel per lap on your clean laps here (the median), and how many laps that is from.
    pub fuel_per_lap: Option<f64>,
    pub fuel_laps: u32,
    pub stats: Option<Stats>,
    /// Your analyses with laps in this car here, newest first (needs the analyses permission).
    pub analyses: Vec<AnalysisOut>,
    /// Why there are no analyses: the permission is missing, or an error.
    pub analyses_note: String,
    /// What the token may do (Garage 61's permission names).
    pub permissions: Vec<String>,
    /// The reference lap on Garage 61 (for its ghost file).
    #[serde(skip)]
    pub reference_lap: Option<LapInfo>,
    /// The reference lap in iRacing's lap files: where it went, or why not.
    pub ghost_note: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct TeamOut {
    pub slug: String,
    pub name: String,
}

/// The Garage 61 reference laps the enabled delta bars use (see [`G61State::references`]).
pub fn wanted_refs(c: &Config) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for o in c.overlays.iter().filter(|o| o.kind == "delta" && o.enabled) {
        let get = |k: &str| o.settings.get(k).and_then(|v| v.as_str()).unwrap_or("");
        // Both lines of the bar (the main one and the second).
        for key in ["reference", "reference2"] {
            match get(key) {
                "g61Personal" => out.insert("personal".to_string()),
                "g61Teams" => out.insert("teams".to_string()),
                "g61Team" if !get("team").is_empty() => out.insert(format!("team:{}", get("team"))),
                "g61World" => out.insert("world".to_string()),
                "g61Conditions" => out.insert("conditions".to_string()),
                "g61Analysis" => out.insert("analysis".to_string()),
                _ => false,
            };
        }
    }
    out
}

/// Garage 61's limits (https://garage61.net/developer/rate-limits): a small burst of requests,
/// then capacity refills at a steady rate, shared by every token of the app and user. When it
/// says to wait (429 with Retry-After, or Retry-After with no requests left), no request is sent
/// until then; answers to searches are kept and reused for the refresh interval.
struct Client {
    agent: ureq::Agent,
    token: String,
    cars: Option<Vec<Value>>,
    tracks: Option<Vec<Value>>,
    me: Option<Value>,
    /// Driving statistics (once in a while: they change slowly).
    stats: Option<(Instant, Vec<Value>)>,
    /// Lap ids of an analysis, and a lap's details, by id (they do not change).
    analysis_laps: HashMap<String, Vec<String>>,
    lap_meta: HashMap<String, Value>,
    /// No request before this: Garage 61 asked to wait.
    pause: std::cell::Cell<Option<Instant>>,
    /// Answers by request, with when they came: reused while fresh (see `get`).
    cache: std::cell::RefCell<HashMap<String, (Instant, Value)>>,
    /// How long a search's answer is reused: the refresh interval.
    fresh: std::cell::Cell<Duration>,
}

/// The start of every "wait" error (see [`Client::is_busy`]).
const BUSY: &str = "Garage 61 asked to slow down";

impl Client {
    fn new(token: &str) -> Self {
        let agent = crate::net::agent();
        Self {
            agent,
            token: token.to_string(),
            cars: None,
            tracks: None,
            me: None,
            stats: None,
            analysis_laps: HashMap::new(),
            lap_meta: HashMap::new(),
            pause: std::cell::Cell::new(None),
            cache: std::cell::RefCell::new(HashMap::new()),
            fresh: std::cell::Cell::new(Duration::from_secs(300)),
        }
    }

    /// Whether an error is Garage 61 asking to wait.
    fn is_busy(e: &str) -> bool {
        e.starts_with(BUSY)
    }

    /// When requests may start again (None: now).
    fn paused_until(&self) -> Option<Instant> {
        self.pause.get().filter(|t| *t > Instant::now())
    }

    fn busy_error(&self) -> String {
        let secs = self.paused_until().map(|t| t.saturating_duration_since(Instant::now()).as_secs() + 1).unwrap_or(1);
        format!("{BUSY}: trying again in {secs} s")
    }

    /// Wait `secs` (as Garage 61 asked) and a moment more, so retries do not all land at once.
    fn pause_for(&self, secs: u64) {
        let mut b = [0u8; 1];
        let _ = getrandom::getrandom(&mut b);
        let jitter = Duration::from_millis(500 + (b[0] as u64 * 2500) / 255);
        let until = Instant::now() + Duration::from_secs(secs.clamp(1, 900)) + jitter;
        if self.pause.get().is_none_or(|t| t < until) {
            self.pause.set(Some(until));
        }
        log::info!("Garage 61: asked to wait {secs} s before the next request");
    }

    fn call(&self, path: &str, query: &[(&str, String)]) -> Result<ureq::Response, String> {
        if self.paused_until().is_some() {
            return Err(self.busy_error());
        }
        let mut req = self.agent.get(&format!("{API}{path}")).set("Authorization", &format!("Bearer {}", self.token));
        for (k, v) in query {
            req = req.query(k, v);
        }
        let secs = |r: &ureq::Response| r.header("Retry-After").and_then(|v| v.trim().parse::<u64>().ok());
        match req.call() {
            Ok(r) => {
                // The last request a limit allows: wait before the next, rather than be refused.
                let none_left = ["X-Ratelimit-Bucket-Remaining", "X-Ratelimit-Global-Remaining"]
                    .iter()
                    .filter_map(|h| r.header(h)?.trim().parse::<i64>().ok())
                    .any(|n| n <= 0);
                if let Some(s) = secs(&r).filter(|_| none_left) {
                    self.pause_for(s);
                }
                Ok(r)
            }
            Err(ureq::Error::Status(429, r)) => {
                let wait = secs(&r).or_else(|| r.into_json::<Value>().ok()?.get("details")?.get("retryAfterSeconds")?.as_u64()).unwrap_or(60);
                self.pause_for(wait);
                Err(self.busy_error())
            }
            Err(ureq::Error::Status(401, _)) => Err("Token rejected — connect Garage 61 again (or check the token)".into()),
            Err(ureq::Error::Status(403, _)) => Err(NOT_ALLOWED.into()),
            Err(ureq::Error::Status(404, _)) => Err("Not found on Garage 61".into()),
            Err(ureq::Error::Status(code, _)) => Err(format!("Garage 61 answered {code}: try again later")),
            Err(ureq::Error::Transport(t)) => Err(format!("Could not reach Garage 61 ({})", t.kind())),
        }
    }

    /// A JSON answer: reused while fresh (the refresh interval), so a search is not sent
    /// again whenever something else changes.
    fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Value, String> {
        let key = format!("{path}?{}", query.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&"));
        if let Some((at, v)) = self.cache.borrow().get(&key) {
            if at.elapsed() < self.fresh.get() {
                return Ok(v.clone());
            }
        }
        let v: Value = self.call(path, query)?.into_json::<Value>().map_err(|e| e.to_string())?;
        let mut c = self.cache.borrow_mut();
        // Old answers go, so the cache stays small.
        let keep = self.fresh.get() * 3;
        c.retain(|_, (at, _)| at.elapsed() < keep);
        c.insert(key, (Instant::now(), v.clone()));
        Ok(v)
    }

    fn text(&self, path: &str) -> Result<String, String> {
        self.call(path, &[])?.into_string().map_err(|e| e.to_string())
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        use std::io::Read;
        let mut out = vec![];
        self.call(path, &[])?.into_reader().take(16 << 20).read_to_end(&mut out).map_err(|e| e.to_string())?;
        Ok(out)
    }

    fn items(v: Value) -> Vec<Value> {
        match v.get("items") {
            Some(Value::Array(a)) => a.clone(),
            _ => vec![],
        }
    }
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn platform_id(v: &Value) -> Option<i64> {
    ["platform_id", "platformId"].iter().find_map(|k| match v.get(*k)? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    })
}

fn is_iracing(v: &Value) -> bool {
    v.get("platform").and_then(|p| p.as_str()).is_none_or(|p| p.eq_ignore_ascii_case("iracing"))
}

/// Find the Garage 61 car matching an iRacing car (by platform id, then by name).
pub fn match_car(cars: &[Value], car_id: i64, car_name: &str) -> Option<i64> {
    let ir: Vec<&Value> = cars.iter().filter(|c| is_iracing(c)).collect();
    if let Some(c) = ir.iter().find(|c| platform_id(c) == Some(car_id)) {
        return c.get("id")?.as_i64();
    }
    let n = norm(car_name);
    ir.iter().find(|c| c.get("name").and_then(|v| v.as_str()).is_some_and(|s| norm(s) == n)).and_then(|c| c.get("id")?.as_i64())
}

/// Find the Garage 61 track layout matching an iRacing track.
pub fn match_track(tracks: &[Value], track_id: i64, name: &str, config: &str) -> Option<i64> {
    let ir: Vec<&Value> = tracks.iter().filter(|t| is_iracing(t)).collect();
    if let Some(t) = ir.iter().find(|t| platform_id(t) == Some(track_id)) {
        return t.get("id")?.as_i64();
    }
    let (n, c) = (norm(name), norm(config));
    let field = |t: &Value, k: &str| norm(t.get(k).and_then(|v| v.as_str()).unwrap_or(""));
    ir.iter()
        .filter(|t| field(t, "name") == n || n.starts_with(&field(t, "name")) && !field(t, "name").is_empty())
        .max_by_key(|t| (field(t, "variant") == c) as i32 * 2 + (field(t, "name") == n) as i32)
        .and_then(|t| t.get("id")?.as_i64())
}

fn id_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn lap_info(v: &Value, me_slug: &str) -> Option<LapInfo> {
    let d = v.get("driver");
    let first = d.and_then(|d| d.get("firstName")).and_then(|v| v.as_str()).unwrap_or("");
    let last = d.and_then(|d| d.get("lastName")).and_then(|v| v.as_str()).unwrap_or("");
    let slug = d.and_then(|d| d.get("slug")).and_then(|v| v.as_str()).unwrap_or("");
    Some(LapInfo {
        id: id_str(v.get("id")),
        telemetry: v.get("canViewTelemetry").and_then(|b| b.as_bool()).unwrap_or(true),
        ghost: v.get("ghostAvailable").and_then(|b| b.as_bool()).unwrap_or(false),
        driver: format!("{first} {last}").trim().to_string(),
        lap_time: v.get("lapTime")?.as_f64()?,
        date: v.get("startTime").and_then(|v| v.as_str()).unwrap_or("").chars().take(10).collect(),
        is_me: !slug.is_empty() && slug == me_slug,
    })
}

/// Lap search filters for the configured period and conditions, plus a short description.
pub fn lap_filters(cfg: &Garage61Config, combo: &Combo) -> (Vec<(&'static str, String)>, String) {
    let mut q: Vec<(&'static str, String)> = vec![];
    let mut desc = vec![];
    match cfg.period.as_str() {
        "season" => {
            q.push(("age", "-1".into()));
            desc.push("Current season".to_string());
        }
        "seasons2" => {
            q.push(("age", "-2".into()));
            desc.push("This and last season".to_string());
        }
        p if p.parse::<u32>().is_ok_and(|d| d > 0) => {
            q.push(("age", p.to_string()));
            desc.push(format!("Last {p} days"));
        }
        // Without a date filter Garage 61 may only search recent laps.
        _ => {
            q.push(("after", "2008-01-01T00:00:00Z".into()));
            desc.push("All time".to_string());
        }
    }
    if cfg.match_conditions {
        let r = cfg.temp_range.max(0.5);
        let (lo, hi) = (combo.track_temp as f32 - r, combo.track_temp as f32 + r);
        q.push(("minConditionsTrackTemp", format!("{lo}")));
        q.push(("maxConditionsTrackTemp", format!("{hi}")));
        // iRacing's TrackWetness: 1 dry, 2 mostly dry, 3+ wet.
        if combo.wet {
            q.push(("minConditionsTrackWetness", "3".into()));
        } else {
            q.push(("maxConditionsTrackWetness", "2".into()));
        }
        desc.push(format!("{lo:.0}–{hi:.0} °C"));
        desc.push(if combo.wet { "wet" } else { "dry" }.to_string());
    }
    (q, desc.join(" · "))
}

/// Find a column by any of its names (case-insensitive).
fn column(header: &[&str], names: &[&str]) -> Option<usize> {
    names.iter().find_map(|n| header.iter().position(|h| h.trim().trim_matches('"').eq_ignore_ascii_case(n)))
}

fn cell(cells: &[&str], i: usize) -> Option<f64> {
    cells.get(i)?.trim().trim_matches('"').parse().ok().filter(|v: &f64| v.is_finite())
}

/// One lap's rows of a telemetry CSV, in order of lap distance (samples from before the line and
/// past the next crossing left out): the header, and each row's lap distance and cells.
type Rows<'a> = Vec<(f64, Vec<&'a str>)>;

fn lap_rows(csv: &str) -> Option<(Vec<&str>, Rows<'_>)> {
    let mut lines = csv.lines().filter(|l| !l.trim().is_empty());
    let header: Vec<&str> = lines.next()?.split(',').collect();
    let pct_col = column(&header, &["LapDistPct"])?;
    let mut rows: Vec<(f64, Vec<&str>)> = vec![];
    for line in lines {
        let cells: Vec<&str> = line.split(',').collect();
        let Some(p) = cell(&cells, pct_col) else { continue };
        match rows.last() {
            // Samples from before the line at the start of the lap.
            None if p > 0.5 => continue,
            // Across the line at the end of the lap.
            Some((last, _)) if p < last - 0.5 => break,
            Some((last, _)) if p <= *last => continue,
            _ => rows.push((p, cells)),
        }
    }
    (rows.len() >= 20 && rows.last()?.0 >= 0.9).then_some((header, rows))
}

/// Values at each step of lap distance (k / REF_STEPS) from (lap distance, value) points in
/// order: in between, interpolated or (`nearest`) the closer point's.
fn resample(pts: &[(f64, f64)], nearest: bool) -> Vec<f32> {
    let mut out = Vec::with_capacity(REF_STEPS + 1);
    let mut j = 0;
    for k in 0..=REF_STEPS {
        let p = k as f64 / REF_STEPS as f64;
        while j + 1 < pts.len() && pts[j + 1].0 < p {
            j += 1;
        }
        let v = if p <= pts[0].0 || j + 1 >= pts.len() {
            pts[j].1
        } else {
            let (a, b) = (pts[j], pts[j + 1]);
            let f = ((p - a.0) / (b.0 - a.0).max(1e-9)).clamp(0.0, 1.0);
            if nearest {
                if f < 0.5 {
                    a.1
                } else {
                    b.1
                }
            } else {
                a.1 + (b.1 - a.1) * f
            }
        };
        out.push(v as f32);
    }
    out
}

/// Speed, pedals and gear at each step of lap distance, from a Garage 61 telemetry CSV.
pub fn reference_trace(csv: &str) -> Option<Trace> {
    let (header, rows) = lap_rows(csv)?;
    let series = |names: &[&str], nearest: bool| -> Vec<f32> {
        let Some(i) = column(&header, names) else { return vec![] };
        let pts: Vec<(f64, f64)> = rows.iter().filter_map(|(p, c)| Some((*p, cell(c, i)?))).collect();
        if pts.len() < 20 {
            return vec![];
        }
        resample(&pts, nearest)
    };
    // Pedals as 0..1 (some exports give per cent), two decimals.
    let pedal = |mut v: Vec<f32>| {
        if v.iter().any(|x| *x > 1.5) {
            v.iter_mut().for_each(|x| *x /= 100.0);
        }
        v.iter_mut().for_each(|x| *x = (x.clamp(0.0, 1.0) * 100.0).round() / 100.0);
        v
    };
    let t = Trace {
        speed: series(&["Speed"], false).into_iter().map(|v| (v * 10.0).round() / 10.0).collect(),
        throttle: pedal(series(&["Throttle", "ThrottleRaw"], false)),
        brake: pedal(series(&["Brake", "BrakeRaw"], false)),
        gear: series(&["Gear"], true).into_iter().map(|g| g.round().clamp(-1.0, 12.0) as i8).collect(),
    };
    (!t.is_empty()).then_some(t)
}

/// A lap time as m:ss.mmm.
pub fn lap_text(secs: f64) -> String {
    let ms = (secs * 1000.0).round().max(0.0) as u64;
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

/// Where a lap brakes for each corner, and where it gets back on the throttle after.
pub fn markers(t: &Trace) -> Vec<Marker> {
    let n = t.brake.len();
    if n < 10 || t.throttle.len() != n {
        return vec![];
    }
    let at = |k: usize| k as f32 / (n - 1) as f32;
    let mut out: Vec<Marker> = vec![];
    let mut braking = false;
    for k in 1..n {
        // Not while crawling (pit lane, a spin).
        let moving = t.speed.get(k).is_none_or(|v| *v > 12.0);
        if !braking && moving && t.brake[k] >= 0.15 && t.brake[k - 1] < 0.15 {
            braking = true;
            out.push(Marker { pct: at(k), kind: "brake".into() });
        } else if braking && t.throttle[k] >= 0.9 && t.brake[k] < 0.05 {
            braking = false;
            out.push(Marker { pct: at(k), kind: "throttle".into() });
        }
    }
    out
}

/// Time into the lap at each step of lap distance, from a Garage 61 telemetry CSV.
/// Uses the CSV's lap time column when it has one, otherwise integrates distance over
/// speed; either way the result is scaled to the official `lap_time`.
pub fn reference_times(csv: &str, lap_time: f64) -> Option<Vec<f32>> {
    let (header, raw) = lap_rows(csv)?;
    let speed_col = column(&header, &["Speed"]);
    let time_col = column(&header, &["LapCurrentLapTime", "LapTime", "Time", "SessionTime"]);
    if speed_col.is_none() && time_col.is_none() {
        return None;
    }
    // (lap distance, seconds or None, speed)
    let rows: Vec<(f64, Option<f64>, f64)> =
        raw.iter().map(|(p, c)| (*p, time_col.and_then(|i| cell(c, i)), speed_col.and_then(|i| cell(c, i)).unwrap_or(0.0))).collect();
    let use_time = time_col.is_some() && rows.iter().all(|r| r.1.is_some());
    let edge = |p: f64, v: f64| p / v.max(1.0);
    // Cumulative time at each sample, from p = 0.
    let mut cum = Vec::with_capacity(rows.len());
    let first = rows[0];
    let mut acc = if use_time { 0.0 } else { edge(first.0, first.2) };
    cum.push(acc);
    for w in rows.windows(2) {
        let (a, b) = (w[0], w[1]);
        acc += if use_time { (b.1.unwrap() - a.1.unwrap()).max(0.0) } else { (b.0 - a.0) / ((a.2 + b.2) / 2.0).max(1.0) };
        cum.push(acc);
    }
    if use_time {
        // Seconds from the line to the first sample, at the pace of the first stretch.
        let k = rows.len().min(10) - 1;
        let rate = cum[k] / (rows[k].0 - first.0).max(1e-6);
        let lead = first.0 * rate;
        cum.iter_mut().for_each(|c| *c += lead);
    }
    let last = *rows.last()?;
    let total = acc
        + if use_time {
            let k = rows.len() - rows.len().min(10);
            let rate = (acc - cum[k] + cum[0]) / (last.0 - rows[k].0).max(1e-6);
            (1.0 - last.0) * rate
        } else {
            edge(1.0 - last.0, last.2)
        };
    let scale = lap_time / total;
    let mut out = Vec::with_capacity(REF_STEPS + 1);
    let mut j = 0;
    for k in 0..=REF_STEPS {
        let p = k as f64 / REF_STEPS as f64;
        let t = if p <= rows[0].0 {
            cum[0] * p / rows[0].0.max(1e-9)
        } else if p >= last.0 {
            let c = *cum.last()?;
            c + (total - c) * (p - last.0) / (1.0 - last.0).max(1e-9)
        } else {
            while j + 1 < rows.len() && rows[j + 1].0 < p {
                j += 1;
            }
            let (a, b) = (rows[j], rows[j + 1]);
            cum[j] + (cum[j + 1] - cum[j]) * (p - a.0) / (b.0 - a.0)
        };
        out.push((t * scale) as f32);
    }
    Some(out)
}

fn cache_path(dir: &Path, lap_id: &str) -> PathBuf {
    let safe: String = lap_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    dir.join(format!("{safe}.json"))
}

/// Keep only the most recently used reference laps.
fn prune(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = rd
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|(_, p)| p.extension().is_some_and(|x| x == "json"))
        .collect();
    if files.len() <= CACHE_KEEP {
        return;
    }
    files.sort();
    for (_, p) in &files[..files.len() - CACHE_KEEP] {
        let _ = std::fs::remove_file(p);
    }
}

/// The reference lap's timing: from the cache, else downloaded from Garage 61.
fn reference_lap(client: &Client, lap: &LapInfo, source: &str, cache: &Path) -> Result<Reference, String> {
    if lap.id.is_empty() {
        return Err("Garage 61 gave no lap id".into());
    }
    let file = cache_path(cache, &lap.id);
    // Cached laps from before the driving was kept (no trace) are downloaded again.
    let shown = |r: Reference| {
        let trace = r.trace.filter(|t| !t.is_empty());
        let markers = trace.as_ref().map(markers).unwrap_or_default();
        Reference { driver: lap.driver.clone(), source: source.into(), trace, markers, ..r }
    };
    if let Some(r) = std::fs::read_to_string(&file).ok().and_then(|s| serde_json::from_str::<Reference>(&s).ok()).filter(|r| r.trace.is_some()) {
        // Touch it so pruning keeps laps in use.
        let _ = std::fs::write(&file, serde_json::to_string(&r).unwrap_or_default());
        return Ok(shown(r));
    }
    let csv = client.text(&format!("/laps/{}/csv", lap.id))?;
    let times = reference_times(&csv, lap.lap_time).ok_or("this lap has no usable telemetry on Garage 61")?;
    // An empty trace when the telemetry has none of it, so it is not downloaded again.
    let trace = Some(reference_trace(&csv).unwrap_or_default());
    let r = Reference { driver: lap.driver.clone(), lap_time: lap.lap_time, source: source.into(), times, trace, markers: vec![] };
    let _ = std::fs::create_dir_all(cache);
    let _ = std::fs::write(&file, serde_json::to_string(&r).unwrap_or_default());
    prune(cache);
    Ok(shown(r))
}

/// Your optimal lap (your best sectors put together) and fuel per lap (the median of your clean
/// laps without a refuel) from your laps here: (optimal, best sectors, fuel per lap, fuel laps).
pub fn my_laps_summary(laps: &[Value]) -> (Option<f64>, Vec<f64>, Option<f64>, u32) {
    let flag = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    let clean: Vec<&Value> = laps
        .iter()
        .filter(|l| l.get("clean").and_then(|x| x.as_bool()).unwrap_or(true))
        .filter(|l| !["pitIn", "pitOut", "pitlane", "incomplete", "missing", "offtrack"].iter().any(|k| flag(l, k)))
        .collect();
    let sectors = |l: &Value| -> Option<Vec<f64>> {
        l.get("sectors")?.as_array()?.iter().map(|s| if flag(s, "incomplete") { None } else { s.get("sectorTime")?.as_f64().filter(|t| *t > 0.0) }).collect()
    };
    let all: Vec<Vec<f64>> = clean.iter().filter_map(|l| sectors(l)).filter(|v| !v.is_empty()).collect();
    // The usual number of sectors (a lap can have one missing).
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    all.iter().for_each(|v| *counts.entry(v.len()).or_default() += 1);
    let n = counts.iter().max_by_key(|(_, c)| **c).map(|(n, _)| *n).unwrap_or(0);
    let mut best = vec![f64::INFINITY; n];
    for v in all.iter().filter(|v| v.len() == n) {
        best.iter_mut().zip(v).for_each(|(b, t)| *b = b.min(*t));
    }
    let r3 = |v: f64| (v * 1000.0).round() / 1000.0;
    let (optimal, best) =
        if n > 0 && best.iter().all(|t| t.is_finite()) { (Some(r3(best.iter().sum())), best.into_iter().map(r3).collect()) } else { (None, vec![]) };
    let mut fuel: Vec<f64> = clean
        .iter()
        .filter(|l| l.get("fuelAdded").and_then(|v| v.as_f64()).unwrap_or(0.0) <= 0.0)
        .filter_map(|l| l.get("fuelUsed")?.as_f64())
        .filter(|v| *v > 0.05)
        .collect();
    fuel.sort_by(f64::total_cmp);
    let per_lap = (!fuel.is_empty()).then(|| r3(fuel[fuel.len() / 2]));
    (optimal, best, per_lap, fuel.len() as u32)
}

/// Days since 1970-01-01 to (year, month, day).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

/// The date `days` ago, as Garage 61 takes it.
fn date_ago(days: i64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (y, m, d) = civil(now.div_euclid(86_400) - days);
    format!("{y:04}-{m:02}-{d:02}T00:00:00Z")
}

/// Your driving statistics added up, all of it and in the car (`car`) at the track (`track`).
pub fn stats_of(rows: &[Value], car: i64, track: i64) -> Stats {
    let num = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let mut s = Stats::default();
    let mut days = BTreeSet::new();
    for r in rows {
        s.laps += num(r, "lapsDriven") as u64;
        s.clean_laps += num(r, "cleanLapsDriven") as u64;
        s.hours += num(r, "timeOnTrack") / 3600.0;
        s.events += num(r, "events") as u64;
        if let Some(d) = r.get("day").and_then(|d| d.as_str()) {
            days.insert(d.chars().take(10).collect::<String>());
        }
        if r.get("car").and_then(|v| v.as_i64()) == Some(car) && r.get("track").and_then(|v| v.as_i64()) == Some(track) {
            s.here_laps += num(r, "lapsDriven") as u64;
            s.here_clean_laps += num(r, "cleanLapsDriven") as u64;
            s.here_hours += num(r, "timeOnTrack") / 3600.0;
        }
    }
    s.days = days.len() as u32;
    s.hours = (s.hours * 10.0).round() / 10.0;
    s.here_hours = (s.here_hours * 10.0).round() / 10.0;
    s
}

fn is_here(lap: &Value, car: i64, track: i64) -> bool {
    let id = |k: &str| lap.get(k).and_then(|o| o.get("id").or(Some(o))).and_then(|v| v.as_i64());
    id("car") == Some(car) && id("track") == Some(track)
}

/// Garage 61's track usage (per cent rubbered in) for the game's rubber state ("moderate
/// usage"…); None when it does not say.
pub fn usage_pct(state: &str) -> Option<f32> {
    let s = state.to_lowercase();
    let pct = if s.contains("clean") {
        0.0
    } else if s.contains("slight") {
        12.0
    } else if s.contains("moderately low") {
        37.0
    } else if s.contains("moderately high") {
        62.0
    } else if s.contains("low") {
        25.0
    } else if s.contains("moderate") {
        50.0
    } else if s.contains("extensive") || s.contains("maximum") {
        95.0
    } else if s.contains("high") {
        75.0
    } else {
        return None;
    };
    Some(pct)
}

/// The searches for a lap in conditions like now, closest first: the track temperature within
/// the range set, the same dry / wet track and about as much rubber; then without the rubber;
/// then twice the temperature range. Each with its description.
pub fn condition_steps(cfg: &Garage61Config, combo: &Combo) -> Vec<(Vec<(&'static str, String)>, String)> {
    let r = cfg.temp_range.max(0.5);
    let wet: (&'static str, String) = if combo.wet { ("minConditionsTrackWetness", "3".into()) } else { ("maxConditionsTrackWetness", "2".into()) };
    let surface = if combo.wet { "wet" } else { "dry" };
    let temps = |r: f32| {
        let (lo, hi) = (combo.track_temp as f32 - r, combo.track_temp as f32 + r);
        (vec![("minConditionsTrackTemp", format!("{lo}")), ("maxConditionsTrackTemp", format!("{hi}"))], format!("{lo:.0}–{hi:.0} °C"))
    };
    let mut out = vec![];
    let (t, td) = temps(r);
    if let Some(u) = combo.track_usage {
        let (lo, hi) = ((u - 15.0).max(0.0), (u + 15.0).min(100.0));
        let q = [t.clone(), vec![wet.clone(), ("minConditionsTrackUsage", format!("{lo}")), ("maxConditionsTrackUsage", format!("{hi}"))]].concat();
        out.push((q, format!("{td} · {surface} · {lo:.0}–{hi:.0} % rubber")));
    }
    out.push(([t, vec![wet.clone()]].concat(), format!("{td} · {surface}")));
    let (t2, td2) = temps(r * 2.0);
    out.push(([t2, vec![wet]].concat(), format!("{td2} · {surface}")));
    out
}

/// The fastest lap you may compare with in conditions like now: yours and, with the team
/// leaderboard on, your teams', from the laps your period covers. With what was searched.
fn conditions_lap(
    client: &Client,
    base: &[(&'static str, String)],
    cfg: &Garage61Config,
    combo: &Combo,
    teams: &[String],
    slug: &str,
) -> Result<Option<(LapInfo, String)>, String> {
    let who: Vec<(&'static str, String)> =
        if cfg.include_team && !teams.is_empty() { vec![("drivers", "me".into()), ("teams", teams.join(","))] } else { vec![("drivers", "me".into())] };
    for (cond, desc) in condition_steps(cfg, combo) {
        let q = [base, &who, &cond, &[("limit", "10".into())]].concat();
        let laps = Client::items(client.get("/laps", &q)?);
        let mut found: Vec<LapInfo> = laps.iter().filter_map(|l| lap_info(l, slug)).filter(|l| l.telemetry).collect();
        found.sort_by(|a, b| a.lap_time.total_cmp(&b.lap_time));
        if let Some(l) = found.into_iter().next() {
            return Ok(Some((l, desc)));
        }
    }
    Ok(None)
}

/// Your newest analyses that have laps in this car here (each with those laps, fastest first).
fn analyses(client: &mut Client, car: i64, track: i64, slug: &str) -> Result<Vec<AnalysisOut>, String> {
    let list = Client::items(client.get("/analyses", &[("types", "laps".into()), ("limit", "10".into())])?);
    let mut out = vec![];
    // Laps looked up per refresh, at most: the rest on the next ones (each is kept for good),
    // so a first look at many analyses does not run into Garage 61's limits.
    let mut budget = 12;
    for a in list.iter().take(6) {
        let id = id_str(a.get("id"));
        if id.is_empty() || a.get("type").and_then(|t| t.as_str()).is_some_and(|t| t != "laps") {
            continue;
        }
        if !client.analysis_laps.contains_key(&id) {
            if budget == 0 {
                continue;
            }
            budget -= 1;
            let d = client.get(&format!("/analyses/{id}"), &[])?;
            let laps =
                d.get("laps").and_then(|l| l.as_array()).map(|a| a.iter().map(|v| id_str(Some(v))).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            client.analysis_laps.insert(id.clone(), laps);
        }
        let mut laps = vec![];
        for lap in client.analysis_laps.get(&id).cloned().unwrap_or_default().iter().take(8) {
            if !client.lap_meta.contains_key(lap) {
                if budget == 0 {
                    continue;
                }
                budget -= 1;
                match client.get(&format!("/laps/{lap}"), &[]) {
                    Ok(v) => {
                        client.lap_meta.insert(lap.clone(), v);
                    }
                    Err(e) => {
                        log::warn!("Garage 61: lap {lap} of analysis {id}: {e}");
                        continue;
                    }
                }
            }
            let m = &client.lap_meta[lap];
            if is_here(m, car, track) {
                laps.extend(lap_info(m, slug));
            }
        }
        if !laps.is_empty() {
            laps.sort_by(|a, b| a.lap_time.total_cmp(&b.lap_time));
            out.push(AnalysisOut { id, laps });
        }
    }
    Ok(out)
}

fn fetch(client: &mut Client, combo: &Combo, cfg: &Garage61Config, refs: &BTreeSet<String>, cache: &Path) -> Result<G61State, String> {
    if client.me.is_none() {
        client.me = Some(client.get("/me", &[])?);
    }
    if client.cars.is_none() {
        client.cars = Some(Client::items(client.get("/cars", &[])?));
    }
    if client.tracks.is_none() {
        client.tracks = Some(Client::items(client.get("/tracks", &[])?));
    }
    let me = client.me.clone().unwrap_or_default();
    let perms: Vec<String> =
        me.get("apiPermissions").and_then(|p| p.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    // A token without a permission list (older ones) is let try everything.
    let may = |p: &str| perms.is_empty() || perms.iter().any(|x| x == p);
    if !perms.is_empty() && !perms.iter().any(|p| p.contains("driving")) {
        return Err("This token has no “driving data” permission — create one that has it on garage61.net".into());
    }
    let slug = me.get("slug").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let user = format!("{} {}", me.get("firstName").and_then(|v| v.as_str()).unwrap_or(""), me.get("lastName").and_then(|v| v.as_str()).unwrap_or(""))
        .trim()
        .to_string();
    let (filters, desc) = lap_filters(cfg, combo);
    let mut st = G61State {
        status: "ok".into(),
        user,
        car: combo.car_name.clone(),
        track: combo.track_name.clone(),
        filters: desc,
        permissions: perms.clone(),
        ..Default::default()
    };
    let car = match_car(client.cars.as_deref().unwrap_or(&[]), combo.car_id, &combo.car_name);
    let track = match_track(client.tracks.as_deref().unwrap_or(&[]), combo.track_id, &combo.track_name, &combo.track_config);
    let (Some(car), Some(track)) = (car, track) else {
        st.status = "unmapped".into();
        st.message = "This car/track combination was not found on Garage 61".into();
        return Ok(st);
    };
    let base = [vec![("cars", car.to_string()), ("tracks", track.to_string()), ("group", "driver".to_string())], filters.clone()].concat();
    let mine = client.get("/laps", &[base.as_slice(), &[("drivers", "me".into()), ("limit", "1".into())]].concat())?;
    st.personal_best = Client::items(mine).first().and_then(|l| lap_info(l, &slug)).map(|mut l| {
        l.is_me = true;
        l
    });
    st.teams = me
        .get("teams")
        .and_then(|t| t.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let slug = t.get("slug").and_then(|s| s.as_str())?.to_string();
                    let name = t.get("name").and_then(|s| s.as_str()).unwrap_or(&slug).to_string();
                    Some(TeamOut { slug, name })
                })
                .collect()
        })
        .unwrap_or_default();
    let teams: Vec<String> = st.teams.iter().map(|t| t.slug.clone()).collect();
    if cfg.include_team && !teams.is_empty() {
        // Everyone's best in your teams (for their times in the standings and relative too).
        let team = client.get("/laps", &[base.as_slice(), &[("teams", teams.join(",")), ("limit", "100".into())]].concat())?;
        st.leaderboard = Client::items(team).iter().filter_map(|l| lap_info(l, &slug)).collect();
        if let Some(pb) = &st.personal_best {
            if !st.leaderboard.iter().any(|l| l.is_me) {
                st.leaderboard.push(pb.clone());
            }
        }
        st.leaderboard.sort_by(|a, b| a.lap_time.total_cmp(&b.lap_time));
        st.team_best = st.leaderboard.first().cloned();
    } else if let Some(pb) = &st.personal_best {
        st.leaderboard = vec![pb.clone()];
    }

    // Your analyses (before the reference lap: it can be one of their laps).
    if may("analyses") {
        match analyses(client, car, track, &slug) {
            Ok(a) => st.analyses = a,
            Err(e) if e == NOT_ALLOWED => st.analyses_note = "Apex Overlays may not read your analyses: connect Garage 61 again to allow it".into(),
            Err(e) => st.analyses_note = e,
        }
    } else {
        st.analyses_note = "Apex Overlays may not read your analyses: connect Garage 61 again to allow it".into();
    }

    // Reference lap for the live delta: the team's best (or an analysis lap) falls back to
    // yours when its telemetry is not shared.
    // The analysis lap picked in Settings → Garage 61, else the fastest in your latest analysis.
    let picked = (!cfg.analysis_lap.is_empty())
        .then(|| st.analyses.iter().flat_map(|a| a.laps.iter()).find(|l| l.id == cfg.analysis_lap && l.telemetry))
        .flatten()
        .cloned();
    let picked_note = (cfg.reference == "analysis" && !cfg.analysis_lap.is_empty() && picked.is_none()).then(|| {
        "the analysis lap you picked is not for this car and track (or its telemetry is not shared): using the fastest in your latest analysis".to_string()
    });
    let analysis_lap = picked.or_else(|| st.analyses.first().and_then(|a| a.laps.iter().find(|l| l.telemetry)).cloned());
    let wanted: Vec<(&LapInfo, &str)> = match cfg.reference.as_str() {
        "off" => vec![],
        "analysis" => analysis_lap.iter().map(|l| (l, "analysis")).chain(st.personal_best.iter().map(|l| (l, "personal"))).collect(),
        "team" => st.team_best.iter().map(|l| (l, "team")).chain(st.personal_best.iter().map(|l| (l, "personal"))).collect(),
        _ => st.personal_best.iter().map(|l| (l, "personal")).collect(),
    };
    let mut notes: Vec<String> = picked_note.into_iter().collect();
    let mut tried = vec![];
    for (lap, source) in wanted {
        if tried.contains(&lap.id) {
            continue;
        }
        tried.push(lap.id.clone());
        match reference_lap(client, lap, source, cache) {
            Ok(r) => {
                st.reference = Some(r);
                st.reference_lap = Some(lap.clone());
                break;
            }
            Err(e) => notes.push(format!("{}’s lap: {e}", lap.driver)),
        }
    }
    if cfg.reference == "analysis" && analysis_lap.is_none() {
        notes.push(if st.analyses_note.is_empty() { "none of your Garage 61 analyses has a lap in this car here".into() } else { st.analyses_note.clone() });
    }
    if cfg.reference != "off" && st.reference.is_none() && notes.is_empty() {
        notes.push("No lap to compare with yet".into());
    }
    st.reference_note = notes.join("; ");

    // Your laps here: optimal lap and fuel per lap.
    let all_mine = [vec![("cars", car.to_string()), ("tracks", track.to_string()), ("group", "none".to_string())], filters].concat();
    match client.get("/laps", &[all_mine.as_slice(), &[("drivers", "me".into()), ("limit", "300".into())]].concat()) {
        Ok(v) => {
            (st.optimal, st.best_sectors, st.fuel_per_lap, st.fuel_laps) = my_laps_summary(&Client::items(v));
        }
        Err(e) => log::warn!("Garage 61: your laps: {e}"),
    }

    // Driving statistics, every half hour.
    if client.stats.as_ref().is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(1800)) {
        match client.get("/me/statistics", &[("start", date_ago(365))]) {
            Ok(v) => {
                let rows = v.get("drivingStatistics").and_then(|r| r.as_array()).cloned().unwrap_or_default();
                client.stats = Some((Instant::now(), rows));
            }
            Err(e) => log::warn!("Garage 61: statistics: {e}"),
        }
    }
    st.stats = client.stats.as_ref().map(|(_, rows)| stats_of(rows, car, track));

    // References for the delta bars. Only laps whose telemetry you may see can be compared
    // with, so the searches ask for those.
    let fastest = |client: &Client, extra: &[(&'static str, String)]| -> Result<Option<LapInfo>, String> {
        let q = [base.as_slice(), extra, &[("limit", "1".into())]].concat();
        Ok(Client::items(client.get("/laps", &q)?).first().and_then(|l| lap_info(l, &slug)))
    };
    let telemetry = ("seeTelemetry", "true".to_string());
    for key in refs {
        let lap = match key.as_str() {
            "personal" => Ok(st.personal_best.clone()),
            "teams" if teams.is_empty() => Err("you are not in a Garage 61 team".to_string()),
            "teams" => fastest(client, &[("teams", teams.join(",")), telemetry.clone()]),
            "world" => {
                st.world_best = fastest(client, &[]).ok().flatten();
                fastest(client, std::slice::from_ref(&telemetry))
            }
            "analysis" if st.analyses.is_empty() => Err(if st.analyses_note.is_empty() {
                "none of your Garage 61 analyses has a lap in this car here".to_string()
            } else {
                st.analyses_note.clone()
            }),
            "analysis" => Ok(analysis_lap.clone()),
            "conditions" => {
                // The period chosen (the conditions are searched here, whatever the filter).
                let period = lap_filters(&Garage61Config { match_conditions: false, ..cfg.clone() }, combo).0;
                let b = [vec![("cars", car.to_string()), ("tracks", track.to_string()), ("group", "driver".to_string())], period].concat();
                match conditions_lap(client, &b, cfg, combo, &teams, &slug) {
                    Ok(Some((l, desc))) => {
                        st.conditions = desc;
                        Ok(Some(l))
                    }
                    Ok(None) => Err("no lap with telemetry in conditions like now (even with twice the temperature range)".to_string()),
                    Err(e) => Err(e),
                }
            }
            k => match k.strip_prefix("team:") {
                Some(t) if teams.iter().any(|x| x == t) => fastest(client, &[("teams", t.to_string()), telemetry.clone()]),
                Some(_) => Err("you are no longer in that team".to_string()),
                None => continue,
            },
        };
        let result = match lap {
            Ok(Some(l)) => reference_lap(client, &l, key, cache),
            Ok(None) => Err("no lap with shared telemetry for this car and track yet".to_string()),
            Err(e) => Err(e),
        };
        match result {
            Ok(r) => {
                st.references.insert(key.clone(), r);
            }
            Err(e) => {
                log::warn!("Garage 61 reference lap ({key}): {e}");
                st.reference_notes.insert(key.clone(), e);
            }
        }
    }
    Ok(st)
}

/// Background worker: refetches when the combo, settings or refresh interval change.
/// The name of the account a token belongs to (for "Connected as …"), from GET /me.
pub fn account_name(token: &str) -> Option<String> {
    let me: Value = Client::new(token).get("/me", &[]).ok()?;
    let pick = |k: &str| me.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    match (pick("firstName"), pick("lastName")) {
        (Some(f), Some(l)) => Some(format!("{f} {l}")),
        (Some(f), None) => Some(f),
        _ => pick("nickName").or_else(|| pick("name")).or_else(|| pick("slug")),
    }
}

/// The token to call Garage 61 with: the sign-in's (renewed when it runs out, the renewal kept
/// in the settings), else the personal access token; "" for none. Err: the sign-in could not
/// be renewed (connect again).
fn token_now(config: &ConfigStore, cfg: &Garage61Config) -> Result<String, String> {
    if cfg.oauth_refresh.is_empty() && cfg.oauth_access.is_empty() {
        return Ok(cfg.token.trim().to_string());
    }
    if !crate::g61auth::due(cfg.oauth_expires) || cfg.oauth_refresh.is_empty() {
        return Ok(cfg.oauth_access.clone());
    }
    match crate::g61auth::refresh(&cfg.oauth_refresh) {
        Ok(t) => {
            config.update(|c| {
                let g = &mut c.garage61;
                g.oauth_access = t.access.clone();
                if !t.refresh.is_empty() {
                    g.oauth_refresh = t.refresh.clone();
                }
                g.oauth_expires = t.expires_at;
            });
            Ok(t.access)
        }
        Err(e) => {
            log::warn!("Garage 61: could not renew the sign-in ({e})");
            Err("Garage 61 sign-in has run out: connect again in Settings → Garage 61".into())
        }
    }
}

/// Puts the reference lap's ghost file into iRacing's lap files (for iRacing's own delta).
fn install_ghost(client: &Client, lap: &LapInfo, combo: &Combo) -> Result<PathBuf, String> {
    if !lap.ghost {
        return Err(format!("Garage 61 has no ghost lap file for {}’s lap", lap.driver));
    }
    let file = crate::lapfiles::ghost_file(&combo.car_path, &combo.track_folder, &lap.driver).ok_or("iRacing’s lap files folder was not found")?;
    let data = client.bytes(&format!("/laps/{}/ghost.bin", lap.id))?;
    if data.len() < 4 || (&data[..4] != b"BLAP" && &data[..4] != b"OLAP") {
        return Err("Garage 61 sent something that is not an iRacing lap file".into());
    }
    // An optimal lap file keeps iRacing's extension for it.
    let file = if &data[..4] == b"OLAP" { file.with_extension("olap") } else { file };
    std::fs::create_dir_all(file.parent().ok_or("bad lap file path")?).map_err(|e| e.to_string())?;
    std::fs::write(&file, data).map_err(|e| e.to_string())?;
    Ok(file)
}

/// What the engine uses from Garage 61 for the car and track it was fetched for: corner times
/// and the map's sectors against the reference lap, fuel per lap before a lap is driven, and
/// the times for other apps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Live {
    pub car_id: i64,
    pub track_id: i64,
    pub reference: Option<Reference>,
    pub fuel_per_lap: Option<f32>,
    pub personal_best: Option<f64>,
    pub optimal: Option<f64>,
    pub team_best: Option<f64>,
    /// Your laps in this car here on Garage 61 (last 12 months).
    pub here_laps: Option<u64>,
}

impl Live {
    fn of(st: &G61State, combo: &Combo) -> Self {
        Live {
            car_id: combo.car_id,
            track_id: combo.track_id,
            reference: st.reference.clone(),
            fuel_per_lap: st.fuel_per_lap.map(|v| v as f32),
            personal_best: st.personal_best.as_ref().map(|l| l.lap_time),
            optimal: st.optimal,
            team_best: st.team_best.as_ref().map(|l| l.lap_time),
            here_laps: st.stats.as_ref().map(|s| s.here_laps),
        }
    }
}

pub fn spawn(hub: Arc<Hub>, config: ConfigStore, combo: Arc<Mutex<Combo>>, data_dir: PathBuf) {
    std::thread::Builder::new()
        .name("garage61".into())
        .spawn(move || {
            let cache = data_dir.join("garage61");
            let mut last: Option<(Combo, Garage61Config, BTreeSet<String>)> = None;
            // Not `now - 1 h`: on Windows an Instant before the PC started panics (the first
            // fetch comes from `changed` anyway).
            let mut last_fetch = Instant::now().checked_sub(Duration::from_secs(3600)).unwrap_or_else(Instant::now);
            // When to try again after a failure, or once Garage 61's wait is over.
            let mut retry_at: Option<Instant> = None;
            let mut client: Option<Client> = None;
            let publish = |s: &G61State| {
                hub.publish("garage61", &serde_json::to_string(s).unwrap_or_default());
            };
            // The last fetch and what the engine was last sent.
            let mut state: Option<(G61State, Combo)> = None;
            let mut sent = Live::default();
            // The ghost lap put into iRacing's lap files: (lap id, what it says).
            let mut ghost: Option<(String, String)> = None;
            loop {
                let (cfg, wanted) = config.read(|c| (c.garage61.clone(), wanted_refs(c)));
                // The sign-in's token (renewed as needed) or the personal access token.
                let token = if cfg.enabled { token_now(&config, &cfg) } else { Ok(String::new()) };
                let cfg = Garage61Config { token: token.clone().unwrap_or_default(), ..cfg };
                let cur = combo.lock().unwrap().clone();
                // What changes the search. Conditions only count when filtering on them, and a
                // small drift in temperature is not worth a new search.
                let changed = last.as_ref().is_none_or(|(c, k, w)| {
                    *w != wanted
                        || c.car_id != cur.car_id
                        || c.track_id != cur.track_id
                        || k.token != cfg.token
                        || k.include_team != cfg.include_team
                        || k.period != cfg.period
                        || k.reference != cfg.reference
                        || k.match_conditions != cfg.match_conditions
                        || k.temp_range != cfg.temp_range
                        || k.analysis_lap != cfg.analysis_lap
                        || c.car_path != cur.car_path
                        || (cfg.match_conditions || wanted.contains("conditions"))
                            && (c.wet != cur.wet
                                || (c.track_temp - cur.track_temp).abs() as f32 > cfg.temp_range / 2.0
                                || wanted.contains("conditions") && c.track_usage != cur.track_usage)
                });
                if !cfg.enabled {
                    publish(&G61State { status: "disabled".into(), message: "Enable Garage 61 in Settings → Garage 61".into(), ..Default::default() });
                    last = None;
                } else if let Err(e) = token {
                    publish(&G61State { status: "noToken".into(), message: e, ..Default::default() });
                    last = None;
                    std::thread::sleep(Duration::from_secs(30));
                } else if cfg.token.trim().is_empty() {
                    publish(&G61State {
                        status: "noToken".into(),
                        message: "Connect Garage 61 (or add a token) in Settings → Garage 61".into(),
                        ..Default::default()
                    });
                    last = None;
                } else if cur.car_id == 0 || cur.track_id == 0 {
                    publish(&G61State { status: "waiting".into(), message: "Waiting for a car and track".into(), ..Default::default() });
                } else if (changed || last_fetch.elapsed() > Duration::from_secs(cfg.refresh_minutes.max(1) as u64 * 60) || retry_at.is_some())
                    // After a failure (or Garage 61 asking to wait): not before the time set.
                    && retry_at.is_none_or(|t| Instant::now() >= t)
                {
                    if client.as_ref().is_none_or(|c| c.token != cfg.token) {
                        client = Some(Client::new(&cfg.token));
                    }
                    if let Some(c) = client.as_ref() {
                        c.fresh.set(Duration::from_secs((cfg.refresh_minutes.max(1) as u64 * 60).saturating_sub(10).max(50)));
                    }
                    // A refresh for the same car and track keeps what is shown until the new
                    // data is in (the delta bars keep their reference lap meanwhile); a failed
                    // refresh keeps it too.
                    let same = state.as_ref().filter(|(st, c)| st.status == "ok" && c.car_id == cur.car_id && c.track_id == cur.track_id).is_some();
                    if !same {
                        publish(&G61State { status: "loading".into(), car: cur.car_name.clone(), track: cur.track_name.clone(), ..Default::default() });
                    }
                    let result = fetch(client.as_mut().unwrap(), &cur, &cfg, &wanted, &cache);
                    // Garage 61 asked to wait part way (some answers missing): once the wait is
                    // over, ask again for what is missing (the rest comes from the kept answers).
                    let paused = client.as_ref().and_then(|c| c.paused_until());
                    match result {
                        Ok(st) => {
                            publish(&st);
                            state = Some((st, cur.clone()));
                            retry_at = paused;
                        }
                        Err(e) => {
                            // Not before Garage 61's wait is over, else in a minute.
                            retry_at = Some(paused.unwrap_or_else(|| Instant::now() + Duration::from_secs(60)));
                            if same {
                                log::warn!("Garage 61 ({} at {}): refresh failed, keeping the last data: {e}", cur.car_name, cur.track_name);
                            } else {
                                log::warn!("Garage 61 ({} at {}): {e}", cur.car_name, cur.track_name);
                                let message = if Client::is_busy(&e) { format!("{e} (Garage 61 limits how often the app may ask)") } else { e };
                                let st = G61State {
                                    status: "error".into(),
                                    message,
                                    car: cur.car_name.clone(),
                                    track: cur.track_name.clone(),
                                    ..Default::default()
                                };
                                publish(&st);
                                state = Some((st, cur.clone()));
                            }
                        }
                    }
                    last = Some((cur, cfg.clone(), wanted));
                    last_fetch = Instant::now();
                }
                if last.is_none() {
                    state = None;
                }
                // The reference lap's ghost file into iRacing's lap files, once per lap.
                if let (Some(c), Some((st, at)), true) = (client.as_ref(), state.as_mut(), cfg.ghost_to_iracing) {
                    if let Some(lap) = st.reference_lap.clone() {
                        if ghost.as_ref().is_none_or(|(id, _)| *id != lap.id) {
                            let note = match install_ghost(c, &lap, at) {
                                Ok(f) => {
                                    log::info!("Garage 61: ghost lap in iRacing's lap files: {}", f.display());
                                    format!(
                                        "{}’s lap {} is in iRacing’s lap files ({})",
                                        lap.driver,
                                        crate::garage61::lap_text(lap.lap_time),
                                        f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
                                    )
                                }
                                Err(e) => {
                                    log::warn!("Garage 61: ghost lap: {e}");
                                    e
                                }
                            };
                            ghost = Some((lap.id.clone(), note));
                        }
                    }
                }
                if let Some((st, _)) = state.as_mut() {
                    let note = if cfg.ghost_to_iracing { ghost.as_ref().map(|g| g.1.clone()).unwrap_or_default() } else { String::new() };
                    if st.status == "ok" && st.ghost_note != note {
                        st.ghost_note = note;
                        publish(st);
                    }
                }
                // The engine: the reference lap and numbers for this car here.
                let live = state.as_ref().map(|(st, c)| Live::of(st, c)).unwrap_or_default();
                if live != sent {
                    hub.command(crate::hub::Command::SetGarage61(Box::new(live.clone())));
                    sent = live;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        })
        .expect("spawn garage61 thread");
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn delta_bars_ask_for_their_reference_laps() {
        use crate::config::OverlayInstance;
        let bar = |enabled: bool, settings: Value| OverlayInstance { kind: "delta".into(), enabled, settings, ..Default::default() };
        let c = Config {
            overlays: vec![
                bar(true, json!({})),
                bar(true, json!({ "reference": "allTime", "reference2": "g61Personal" })),
                bar(true, json!({ "reference": "g61Team", "team": "fast-crew" })),
                bar(true, json!({ "reference": "g61World" })),
                bar(true, json!({ "reference": "session" })),
                bar(false, json!({ "reference": "g61Teams" })),
            ],
            ..Default::default()
        };
        let w: Vec<String> = wanted_refs(&c).into_iter().collect();
        assert_eq!(w, vec!["personal", "team:fast-crew", "world"]);
    }

    #[test]
    fn matches_cars_and_tracks() {
        let cars = vec![
            json!({"id": 10, "name": "Porsche 911 GT3 R (992)", "platform": "iracing", "platform_id": "169"}),
            json!({"id": 11, "name": "BMW M4 GT3", "platform": "iracing"}),
        ];
        assert_eq!(match_car(&cars, 169, "whatever"), Some(10));
        assert_eq!(match_car(&cars, 1, "BMW M4 GT3"), Some(11));
        assert_eq!(match_car(&cars, 1, "Nope"), None);
        let tracks = vec![
            json!({"id": 1, "name": "Spa-Francorchamps", "variant": "Grand Prix Pits", "platform": "iracing"}),
            json!({"id": 2, "name": "Spa-Francorchamps", "variant": "Endurance", "platform": "iracing"}),
        ];
        assert_eq!(match_track(&tracks, 0, "Spa-Francorchamps", "Endurance"), Some(2));
        assert_eq!(match_track(&tracks, 0, "Circuit de Spa-Francorchamps", "x"), None);
    }

    #[test]
    fn parses_laps() {
        let l = json!({"id": "abc", "lapTime": 137.512, "startTime": "2026-05-01T10:00:00Z", "driver": {"firstName": "Max", "lastName": "V", "slug": "max-v"}});
        let i = lap_info(&l, "max-v").unwrap();
        assert_eq!(i.driver, "Max V");
        assert_eq!(i.date, "2026-05-01");
        assert_eq!(i.id, "abc");
        assert!(i.is_me);
    }

    #[test]
    fn builds_filters() {
        let mut cfg = Garage61Config::default();
        let combo = Combo { track_temp: 30, wet: false, ..Default::default() };
        let (q, d) = lap_filters(&cfg, &combo);
        assert_eq!(q, vec![("after", "2008-01-01T00:00:00Z".to_string())]);
        assert_eq!(d, "All time");
        cfg.period = "season".into();
        cfg.match_conditions = true;
        cfg.temp_range = 5.0;
        let (q, d) = lap_filters(&cfg, &combo);
        assert!(
            q.contains(&("age", "-1".into())) && q.contains(&("minConditionsTrackTemp", "25".into())) && q.contains(&("maxConditionsTrackWetness", "2".into()))
        );
        assert_eq!(d, "Current season · 25–35 °C · dry");
        cfg.period = "30".into();
        let (q, _) = lap_filters(&cfg, &Combo { wet: true, ..combo });
        assert!(q.contains(&("age", "30".into())) && q.contains(&("minConditionsTrackWetness", "3".into())));
    }

    /// A lap at 50 m/s for the first half and 25 m/s for the second, sampled at 60 Hz.
    fn csv(with_time: bool) -> (String, f64) {
        let len = 3000.0;
        let lap = 1500.0 / 50.0 + 1500.0 / 25.0;
        let mut s = String::from(if with_time { "Speed,Throttle,LapDistPct,LapCurrentLapTime\n" } else { "Speed,Throttle,LapDistPct\n" });
        // A couple of samples before the line, then the lap, then past the line.
        s += "50,1,0.9995,89.9\n";
        let mut t = 0.004;
        loop {
            let d = if t < 30.0 { t * 50.0 } else { 1500.0 + (t - 30.0) * 25.0 };
            let p = d / len;
            if p >= 1.0 {
                s += &format!("25,1,{:.6},0.01\n", p - 1.0);
                break;
            }
            let v = if t < 30.0 { 50 } else { 25 };
            if with_time {
                s += &format!("{v},1,{p:.6},{t:.4}\n");
            } else {
                s += &format!("{v},1,{p:.6}\n");
            }
            t += 1.0 / 60.0;
        }
        (s, lap)
    }

    #[test]
    fn reference_from_csv() {
        for with_time in [false, true] {
            let (s, lap) = csv(with_time);
            let r = reference_times(&s, lap).unwrap();
            assert_eq!(r.len(), REF_STEPS + 1);
            assert!(r[0].abs() < 0.05, "{with_time}: {}", r[0]);
            assert!((r[REF_STEPS / 2] - 30.0).abs() < 0.1, "{with_time}: {}", r[REF_STEPS / 2]);
            assert!((r[REF_STEPS] as f64 - lap).abs() < 0.01);
            assert!(r.windows(2).all(|w| w[1] >= w[0]));
        }
        assert!(reference_times("Throttle,Brake\n1,0\n", 90.0).is_none());
    }

    /// A lap with one corner: full throttle to 40 %, braking to 50 %, back on the throttle at 60 %.
    fn corner_csv() -> String {
        let mut s = String::from("LapDistPct,Speed,Throttle,Brake,Gear\n0.999,60,1,0,5\n");
        for k in 0..1000 {
            let p = k as f64 / 1000.0;
            let (v, th, br, g) = if p < 0.4 {
                (60.0, 1.0, 0.0, 5)
            } else if p < 0.5 {
                (60.0 - (p - 0.4) * 400.0, 0.0, 0.8, 3)
            } else if p < 0.6 {
                (20.0, 0.3, 0.0, 2)
            } else {
                (20.0 + (p - 0.6) * 100.0, 1.0, 0.0, 4)
            };
            s += &format!("{p:.4},{v:.2},{th},{br},{g}\n");
        }
        s + "0.0005,60,1,0,5\n"
    }

    #[test]
    fn driving_trace_and_markers() {
        let t = reference_trace(&corner_csv()).unwrap();
        assert_eq!((t.speed.len(), t.throttle.len(), t.brake.len(), t.gear.len()), (REF_STEPS + 1, REF_STEPS + 1, REF_STEPS + 1, REF_STEPS + 1));
        assert_eq!(t.gear[REF_STEPS / 4], 5);
        assert_eq!(t.gear[REF_STEPS * 55 / 100], 2);
        assert!((t.speed[REF_STEPS / 4] - 60.0).abs() < 0.2);
        let m = markers(&t);
        assert_eq!(m.len(), 2, "{m:?}");
        assert_eq!(m[0].kind, "brake");
        assert!((m[0].pct - 0.4).abs() < 0.005);
        assert_eq!(m[1].kind, "throttle");
        assert!((m[1].pct - 0.6).abs() < 0.005);
        // Pedals in per cent come out as 0..1.
        let pc = corner_csv().replace(",0.8,", ",80,");
        assert!(reference_trace(&pc).unwrap().brake.iter().all(|b| *b <= 1.0));
        assert!(reference_trace("LapDistPct,Foo\n0,1\n").is_none());
    }

    #[test]
    fn optimal_and_fuel_from_your_laps() {
        let lap = |s: &[f64], fuel: f64, clean: bool, pit: bool| {
            json!({ "clean": clean, "pitIn": pit, "fuelUsed": fuel, "fuelAdded": 0,
                "sectors": s.iter().map(|t| json!({"sectorTime": t, "incomplete": false})).collect::<Vec<_>>() })
        };
        let laps = vec![
            lap(&[30.0, 41.0, 29.0], 2.5, true, false),
            lap(&[30.5, 40.2, 29.4], 2.6, true, false),
            lap(&[29.0, 39.0, 28.0], 3.5, false, false),
            lap(&[29.0, 39.0, 28.0], 1.0, true, true),
            lap(&[30.2, 40.9, 28.8], 2.4, true, false),
        ];
        let (opt, best, fuel, n) = my_laps_summary(&laps);
        assert_eq!(best, vec![30.0, 40.2, 28.8]);
        assert_eq!(opt, Some(99.0));
        assert_eq!((fuel, n), (Some(2.5), 3));
        assert_eq!(my_laps_summary(&[]), (None, vec![], None, 0));
    }

    #[test]
    fn statistics_and_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_454), (2026, 1, 1));
        assert_eq!(civil(11_016), (2000, 2, 29));
        let rows = vec![
            json!({"day": "2026-05-01", "car": 1, "track": 2, "lapsDriven": 10, "cleanLapsDriven": 8, "timeOnTrack": 1800, "events": 1}),
            json!({"day": "2026-05-01", "car": 3, "track": 2, "lapsDriven": 5, "cleanLapsDriven": 5, "timeOnTrack": 1800, "events": 1}),
            json!({"day": "2026-05-02", "car": 1, "track": 2, "lapsDriven": 4, "cleanLapsDriven": 2, "timeOnTrack": 3600, "events": 2}),
        ];
        let s = stats_of(&rows, 1, 2);
        assert_eq!((s.laps, s.clean_laps, s.hours, s.events, s.days), (19, 15, 2.0, 4, 2));
        assert_eq!((s.here_laps, s.here_clean_laps, s.here_hours), (14, 10, 1.5));
    }

    #[test]
    fn searches_conditions_like_now_then_wider() {
        let cfg = Garage61Config { temp_range: 5.0, ..Default::default() };
        let combo = Combo { track_temp: 30, wet: false, track_usage: usage_pct("Moderately High Usage"), ..Default::default() };
        assert_eq!(combo.track_usage, Some(62.0));
        let steps = condition_steps(&cfg, &combo);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].1, "25–35 °C · dry · 47–77 % rubber");
        assert!(steps[0].0.contains(&("minConditionsTrackUsage", "47".into())) && steps[0].0.contains(&("maxConditionsTrackWetness", "2".into())));
        assert_eq!(steps[1].1, "25–35 °C · dry");
        assert_eq!(steps[2].1, "20–40 °C · dry");
        // Without a rubber state: the temperature and surface, then wider.
        let steps = condition_steps(&cfg, &Combo { wet: true, track_usage: None, ..combo });
        assert_eq!(steps.iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), vec!["25–35 °C · wet", "20–40 °C · wet"]);
        assert_eq!(usage_pct("clean"), Some(0.0));
        assert_eq!(usage_pct("moderately low usage"), Some(37.0));
        assert_eq!(usage_pct("low usage"), Some(25.0));
        assert_eq!(usage_pct("carry over"), None);
        let c = Config {
            overlays: vec![crate::config::OverlayInstance {
                kind: "delta".into(),
                enabled: true,
                settings: json!({ "reference": "session", "reference2": "g61Conditions" }),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(wanted_refs(&c).contains("conditions"));
    }

    #[test]
    fn waits_when_garage61_asks() {
        let c = Client::new("token");
        assert!(c.paused_until().is_none());
        c.pause_for(30);
        // No request goes out while waiting: the answer comes straight back, saying when.
        let e = c.get("/me", &[]).unwrap_err();
        assert!(Client::is_busy(&e), "{e}");
        assert!(e.contains("trying again in 3"), "{e}");
        let left = c.paused_until().unwrap().saturating_duration_since(Instant::now());
        assert!(left > Duration::from_secs(30) && left < Duration::from_secs(34), "{left:?}");
        // A shorter wait asked later does not shorten it.
        c.pause_for(5);
        assert!(c.paused_until().unwrap().saturating_duration_since(Instant::now()) > Duration::from_secs(29));
    }

    #[test]
    fn answers_are_reused_while_fresh() {
        let c = Client::new("token");
        c.cache.borrow_mut().insert("/cars?".into(), (Instant::now(), json!({"items": [1]})));
        // Kept: no request (it would fail here, with no network to Garage 61 in tests).
        c.pause_for(60);
        assert_eq!(c.get("/cars", &[]).unwrap(), json!({"items": [1]}));
    }

    #[test]
    fn lap_times_as_text() {
        assert_eq!(lap_text(137.9), "2:17.900");
        assert_eq!(lap_text(59.9996), "1:00.000");
        assert_eq!(lap_text(83.05), "1:23.050");
    }

    #[test]
    fn laps_are_matched_to_the_car_and_track() {
        assert!(is_here(&json!({"car": {"id": 4}, "track": {"id": 9}}), 4, 9));
        assert!(!is_here(&json!({"car": {"id": 4}, "track": {"id": 8}}), 4, 9));
    }
}
