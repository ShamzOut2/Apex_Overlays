//! Persistent user configuration. Overlay `settings` are free-form JSON owned by
//! the UI (each overlay declares its own schema and defaults), so new overlay
//! options never need a backend change. Settings that drive server-side
//! calculations (fuel, tyres, leagues, ...) are typed here.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tokio::sync::watch;

/// Overlay kinds held back (never opened as windows, whatever a config or layout says; their
/// code and settings stay). None now: Garage 61 is back.
pub const HIDDEN_KINDS: &[&str] = &[];

/// Bumped when [`Config::migrate`] has something new to do.
pub const CONFIG_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub version: u32,
    pub server: ServerConfig,
    /// "auto" follows the simulator's display units.
    pub units: String,
    pub theme: serde_json::Value,
    pub overlays: Vec<OverlayInstance>,
    /// Overlay types already offered: one added in a later version joins the list (switched
    /// off) once, and one the user deleted is not brought back. Empty in configs from before
    /// this was kept (not the default, which lists everything for a fresh install).
    #[serde(default)]
    pub known_kinds: Vec<String>,
    /// Saved layouts, and the one in use ("" = none).
    pub layouts: Vec<Layout>,
    pub active_layout: String,
    /// The game the overlays and layouts above belong to ("" until a game has been read).
    /// Each game keeps its own: the other games' are kept in `game_sets` (see `switch_game`).
    pub layout_game: String,
    pub game_sets: std::collections::BTreeMap<String, GameSet>,
    pub hotkeys: Hotkeys,
    /// Pit stop controls (hotkeys and wheel buttons): how much each press changes.
    pub pit_controls: crate::engine::pitcontrol::PitControls,
    /// The SimHub race dashboard: what its two boxes either side of the main page show.
    pub simhub_dash: SimhubDash,
    pub vr: VrConfig,
    pub fuel: FuelConfig,
    /// The pit rejoin overlay's stop time and pit lane loss (until one is measured).
    pub pit_rejoin: PitRejoinConfig,
    /// The shared engine pull curves for the best change-up point (shiftshare).
    pub shift_points: ShiftPointsConfig,
    pub tyres: TyreConfig,
    pub battle: BattleConfig,
    pub leagues: Vec<League>,
    pub active_league: Option<String>,
    /// "auto": use the league whose iRacing league ID matches the session (none otherwise);
    /// "always": always use `active_league`, whatever the session.
    pub league_mode: String,
    pub garage61: Garage61Config,
    /// Colour themes the user saved (name + theme values), shared by overlays and the settings window.
    pub saved_themes: Vec<serde_json::Value>,
    /// User-edited corner names per iRacing TrackID; overrides downloaded corner data.
    pub track_corners: std::collections::BTreeMap<String, Vec<Corner>>,
    pub iracing_api: IracingApiConfig,
    /// Only show iRating / SR estimates in official (ranked) sessions.
    pub ratings_official_only: bool,
    /// Desktop app: look for a new version on start-up.
    pub auto_check_updates: bool,
    /// Penalties handed out by race control (shown next to the driver's name).
    pub penalties: Vec<Penalty>,
    /// Edit mode: dragging any overlay moves all of them.
    pub move_all_together: bool,
    /// Short class names (GT3, TCR, LMP2...), by the app's own rules.
    pub short_class_names: bool,
    /// Track map outline: "iracing" (iRacing's official map when available) or "recorded".
    pub track_outline: String,
    /// How often live data is sent to overlays: "fast" (nothing above 30/s, least CPU),
    /// "balanced" (timing tables a few times a second, driving aids every tick) or "full"
    /// (everything every tick, as before 0.5.6).
    pub update_rate: String,
    /// Which game to read: "auto" (whichever is running), "iracing" or "lmu" (Le Mans Ultimate).
    pub game: String,
    /// Le Mans Ultimate's qualifying is private (each driver alone on track, the default in
    /// its online races): other cars are left off the relative and the radar then.
    pub lmu_private_qualifying: bool,
    /// Closing the settings window: "ask", "quit" (overlays close too) or "keep" (overlays
    /// keep running, the app stays in the tray).
    pub close_action: String,
    /// Close the settings window to the tray when you drive out of the pits (it frees the
    /// CPU and memory its window uses; the overlays keep running).
    pub tray_on_pit_exit: bool,
    /// No longer used (GPU drawing was a setting in 2.0.8–2.1.0, always on in 2.1.1, off since).
    /// Kept so settings saved then still read.
    pub gpu_drawing: bool,
    /// The overlays on screen (desktop app): "single", one window on each monitor holding all
    /// its overlays (one surface to draw, one browser process), or "separate", a window for
    /// each overlay (as before 2.2). In VR they are separate whatever this says: the headset
    /// takes each overlay's window on its own.
    pub overlay_windows: String,
    /// Practice goals, per car and track.
    pub goals: Vec<Goal>,
    /// Race plans (Stint planner), and the one in use ("": the one for the car and track).
    pub stint_plans: Vec<crate::engine::stintplan::RacePlan>,
    pub active_stint_plan: String,
    /// Seconds a lap on new tyres is quicker than on worn ones, for the undercut (Race engineer).
    pub tyre_gain: f32,
    /// Animations in the settings window (the lights at connecting, pages settling in...).
    pub ui_animations: bool,
    /// The Apex Overlays start-up screen, when the app starts from closed (not when the window
    /// is opened again from the tray).
    pub startup_splash: bool,
    /// "Remind me later" / "skip this version" for the update pop-up.
    pub update_postpone: Option<UpdatePostpone>,
    /// The "What's new" screen: the version it was last shown for, and the version before it
    /// (what is new since, for the NEW marks).
    pub whats_new: WhatsNew,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WhatsNew {
    pub seen: String,
    pub from: String,
}

/// A penalty given by hand (iRacing does not say which penalty a black flag means).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Penalty {
    pub id: String,
    pub customer_id: i64,
    pub name: String,
    /// "dt" drive-through, "sg" stop & go, "time" added time, "other".
    pub kind: String,
    pub seconds: f32,
    pub note: String,
}

impl Penalty {
    pub fn label(&self) -> String {
        let s = self.seconds.round() as i32;
        match self.kind.as_str() {
            "dt" => "DT".into(),
            "sg" if s > 0 => format!("S&G {s}s"),
            "sg" => "S&G".into(),
            "time" => format!("+{s}s"),
            _ => {
                if self.note.is_empty() {
                    "PEN".into()
                } else {
                    self.note.clone()
                }
            }
        }
    }
}

/// Every overlay kind with its default place and size: where a newly added overlay starts,
/// and what overlay types added in later versions are offered from (see `add_new_kinds`).
pub fn catalogue() -> Vec<OverlayInstance> {
    let o = |id: &str, kind: &str, x, y, w, h| OverlayInstance {
        id: id.into(),
        kind: kind.into(),
        name: String::new(),
        enabled: true,
        x,
        y,
        width: w,
        height: h,
        settings: serde_json::json!({}),
        vr_rect: None,
    };
    vec![
        o("relative", "relative", 40, 380, 460, 300),
        o("standings", "standings", 40, 40, 560, 320),
        o("trackmap", "trackmap", 1500, 40, 340, 340),
        o("inputs", "inputs", 760, 860, 420, 120),
        OverlayInstance { enabled: false, ..o("shiftlights", "shiftlights", 760, 790, 420, 70) },
        OverlayInstance { enabled: false, ..o("inputGraph", "inputGraph", 760, 740, 360, 110) },
        o("fuel", "fuel", 1540, 420, 300, 230),
        o("battle", "battle", 1200, 860, 360, 150),
        o("session", "session", 510, 10, 900, 52),
        o("tyres", "tyres", 1540, 680, 300, 150),
        o("flags", "flags", 860, 70, 220, 110),
        o("startLights", "startLights", 760, 190, 400, 110),
        OverlayInstance { enabled: false, ..o("forecast", "forecast", 1240, 520, 460, 150) },
        OverlayInstance { enabled: false, ..o("laptimes", "laptimes", 40, 700, 420, 260) },
        OverlayInstance { enabled: false, ..o("energy", "energy", 1540, 420, 330, 230) },
        OverlayInstance { enabled: false, ..o("radar", "radar", 1220, 420, 220, 260) },
        OverlayInstance { enabled: false, ..o("carsettings", "carsettings", 760, 770, 420, 72) },
        OverlayInstance { enabled: false, ..o("tyredata", "tyredata", 1200, 600, 470, 280) },
        OverlayInstance { enabled: false, ..o("pitRejoin", "pitRejoin", 1540, 300, 300, 150) },
        OverlayInstance { enabled: false, ..o("cornerTimes", "cornerTimes", 560, 880, 800, 70) },
        OverlayInstance { enabled: false, ..o("pitStrategy", "pitStrategy", 1540, 480, 360, 190) },
        OverlayInstance { enabled: false, ..o("rival", "rival", 1540, 160, 340, 230) },
        OverlayInstance { enabled: false, ..o("sectorCompare", "sectorCompare", 40, 520, 360, 150) },
        OverlayInstance { enabled: false, ..o("stint", "stint", 1540, 700, 320, 210) },
        o("spotter", "spotter", 850, 520, 220, 200),
        o("pit", "pit", 845, 300, 230, 200),
        o("safety", "safety", 760, 160, 400, 230),
        o("delta", "delta", 760, 400, 420, 96),
        OverlayInstance { enabled: false, ..o("incidents", "incidents", 40, 700, 340, 230) },
        OverlayInstance { enabled: false, ..o("weather", "weather", 1240, 680, 300, 170) },
        OverlayInstance { enabled: false, ..o("garage61", "garage61", 1540, 850, 300, 170) },
    ]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            server: ServerConfig::default(),
            units: "auto".into(),
            theme: serde_json::json!({}),
            // A fresh install starts with no overlays: the user adds the ones they want.
            overlays: vec![],
            known_kinds: catalogue().into_iter().map(|o| o.kind).collect(),
            layouts: vec![],
            active_layout: String::new(),
            layout_game: String::new(),
            game_sets: Default::default(),
            hotkeys: Hotkeys::default(),
            pit_controls: Default::default(),
            simhub_dash: Default::default(),
            vr: VrConfig::default(),
            fuel: FuelConfig::default(),
            pit_rejoin: PitRejoinConfig::default(),
            shift_points: ShiftPointsConfig::default(),
            tyres: TyreConfig::default(),
            battle: BattleConfig::default(),
            leagues: vec![],
            active_league: None,
            league_mode: "auto".into(),
            garage61: Garage61Config::default(),
            saved_themes: vec![],
            track_corners: Default::default(),
            iracing_api: IracingApiConfig::default(),
            ratings_official_only: true,
            auto_check_updates: true,
            penalties: vec![],
            move_all_together: false,
            short_class_names: true,
            update_postpone: None,
            whats_new: WhatsNew::default(),
            track_outline: "iracing".into(),
            update_rate: "balanced".into(),
            game: "auto".into(),
            close_action: "ask".into(),
            tray_on_pit_exit: true,
            gpu_drawing: false,
            overlay_windows: "single".into(),
            goals: Vec::new(),
            stint_plans: Vec::new(),
            active_stint_plan: String::new(),
            tyre_gain: 1.5,
            ui_animations: true,
            startup_splash: true,
            lmu_private_qualifying: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerConfig {
    pub port: u16,
    /// Listen on all interfaces so a second (streaming) PC can load the overlays.
    pub lan_access: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self { port: 8182, lan_access: false }
    }
}

/// An overlay window's position and size (logical pixels).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayInstance {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub settings: serde_json::Value,
    /// Where the overlay goes while the overlays show in VR, once it has been moved or resized
    /// there; until then (None) VR uses the screen position. Moving it in VR changes only this,
    /// so the screen layout is just as it was after VR.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vr_rect: Option<Rect>,
}

impl OverlayInstance {
    /// The screen position and size, or (`vr`) the VR one when it has its own.
    pub fn geometry(&self, vr: bool) -> Rect {
        let screen = Rect { x: self.x, y: self.y, width: self.width, height: self.height };
        if vr {
            self.vr_rect.unwrap_or(screen)
        } else {
            screen
        }
    }
}

impl Default for OverlayInstance {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: String::new(),
            name: String::new(),
            enabled: true,
            x: 100,
            y: 100,
            width: 400,
            height: 200,
            settings: serde_json::json!({}),
            vr_rect: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hotkeys {
    pub toggle_edit: String,
    pub toggle_visibility: String,
    /// Switch to the next saved layout ("" = no hotkey).
    pub next_layout: String,
    /// Saved layout id → hotkey that switches to it.
    pub layouts: std::collections::BTreeMap<String, String>,
    /// Overlay id → hotkey that shows / hides that overlay.
    pub overlays: std::collections::BTreeMap<String, String>,
    /// Recentre VR (the seated position the overlays fixed in the car are placed from).
    pub vr_recenter: String,
    /// Mark this moment to watch again (bookmarks, under Race control).
    pub bookmark: String,
    /// The car ahead in your class becomes your rival (pressed again: no rival).
    pub rival: String,
    /// Pit stop action (see `engine::pitcontrol::ACTIONS`) → hotkey.
    pub pit: std::collections::BTreeMap<String, String>,
    /// Action (see `actions`) → wheel or button box button ("joy:<device>:b<n>").
    pub buttons: std::collections::BTreeMap<String, String>,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            toggle_edit: "CmdOrCtrl+Shift+E".into(),
            toggle_visibility: "CmdOrCtrl+Shift+H".into(),
            next_layout: String::new(),
            layouts: Default::default(),
            overlays: Default::default(),
            vr_recenter: String::new(),
            bookmark: String::new(),
            rival: String::new(),
            pit: Default::default(),
            buttons: Default::default(),
        }
    }
}

/// The SimHub race dashboard's two boxes either side of the main page: each shows one of
/// `simhubdash::WIDGETS` ("STANDINGS", "RELATIVE"...).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SimhubDash {
    pub left: String,
    pub right: String,
    /// The dashboard's accent colour ("#rrggbb"): lines, icons, your row, the conditions.
    pub accent: String,
    /// The background lighting up for what happens in the game (flags and more).
    pub background: DashBackground,
    /// Names longer than this many letters are cut short ("A. Papadopo…"): in the standings box
    /// and in the relative box.
    pub name_max_standings: u32,
    pub name_max_relative: u32,
    /// The views a tap (or a hotkey) steps through, in order; empty: all of them.
    pub views: Vec<String>,
    /// What each chip along the bottom shows, left to right (`simhubdash::CHIPS`).
    pub chips: Vec<String>,
    /// Shift lights: "car" (the car's own points, iRacing's) or "percent" (`shift_first` and
    /// `shift_at`, per cent of the redline).
    pub shift_lights: String,
    pub shift_first: u32,
    pub shift_at: u32,
    /// The rev bar starts at this per cent of the redline (0: from nothing).
    pub rev_start: u32,
    /// Standings: the gap column ("leader": to the leader, "ahead": to the car ahead) and the
    /// time column ("last" lap or "best").
    pub standings_gap: String,
    pub standings_time: String,
    /// Relative: the licence badge, and the iRating change (in it, or in the standings' column).
    pub show_licence: bool,
    pub show_ir_change: bool,
    /// Timing view: the delta to "session" (your best this session), "alltime" or "game"
    /// (the game's own).
    pub delta_to: String,
    /// The key a tap on the gear box presses (the ignition): a letter, or "" for none.
    pub ignition_key: String,
    /// The Evo dashboard's view: "TIMING" or "CAR".
    pub evo_view: String,
    /// The all-in-one dashboard's dashboard: "PIT", "RACE" or "EVO".
    pub which: String,
}

impl SimhubDash {
    /// The chips along the bottom at first.
    pub const CHIPS: [&'static str; 8] = ["TC", "TC2", "ABS", "BB", "MAP", "AIR", "TRACK", "SESSION"];
}

impl Default for SimhubDash {
    fn default() -> Self {
        Self {
            left: "STANDINGS".into(),
            right: "RELATIVE".into(),
            accent: "#a855f7".into(),
            background: Default::default(),
            name_max_standings: 12,
            name_max_relative: 17,
            views: vec![],
            chips: Self::CHIPS.iter().map(|c| c.to_string()).collect(),
            shift_lights: "car".into(),
            shift_first: 80,
            shift_at: 96,
            rev_start: 0,
            standings_gap: "leader".into(),
            standings_time: "last".into(),
            show_licence: true,
            show_ir_change: true,
            delta_to: "session".into(),
            ignition_key: "I".into(),
            evo_view: "TIMING".into(),
            which: "RACE".into(),
        }
    }
}

/// The race dashboard's background signals, highest priority first: the first one on and
/// happening shows.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct DashBackground {
    pub enabled: bool,
    pub signals: Vec<DashSignal>,
    /// "Low fuel": fewer laps of fuel than this.
    pub low_fuel_laps: f32,
}

impl Default for DashBackground {
    fn default() -> Self {
        Self { enabled: true, signals: DashSignal::defaults(), low_fuel_laps: 2.0 }
    }
}

impl DashBackground {
    /// The signals in the order set, with any the saved settings don't have yet at the end.
    pub fn signals(&self) -> Vec<DashSignal> {
        let mut v: Vec<DashSignal> = self.signals.iter().filter(|s| DashSignal::defaults().iter().any(|d| d.id == s.id)).cloned().collect();
        for d in DashSignal::defaults() {
            if !v.iter().any(|s| s.id == d.id) {
                v.push(d);
            }
        }
        v
    }
}

/// One thing the background shows: its colour, how (`style`: "glow" round the edges, "fill"
/// the whole background, "border" a frame), how strong (0-100), `effect` ("steady", "flash",
/// "pulse") and for how long (`hold` seconds from when it starts; 0 while it lasts).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct DashSignal {
    pub id: String,
    pub on: bool,
    pub color: String,
    pub style: String,
    pub intensity: u8,
    pub effect: String,
    pub hold: f32,
}

impl Default for DashSignal {
    fn default() -> Self {
        Self { id: String::new(), on: true, color: "#ffffff".into(), style: "glow".into(), intensity: 70, effect: "steady".into(), hold: 0.0 }
    }
}

impl DashSignal {
    /// Every signal (id, colour, effect, hold), in the default order.
    pub const ALL: [(&'static str, &'static str, &'static str, f32); 11] = [
        ("checkered", "#e5e7eb", "flash", 0.0),
        ("red", "#ef4444", "flash", 0.0),
        ("black", "#ffffff", "flash", 0.0),
        ("repair", "#f97316", "pulse", 0.0),
        ("yellow", "#facc15", "flash", 0.0),
        ("debris", "#eab308", "steady", 0.0),
        ("blue", "#3b82f6", "pulse", 0.0),
        ("white", "#f9fafb", "steady", 0.0),
        ("green", "#22c55e", "steady", 5.0),
        ("pitLimiter", "#3b82f6", "steady", 0.0),
        ("lowFuel", "#f59e0b", "pulse", 0.0),
    ];

    pub fn defaults() -> Vec<DashSignal> {
        Self::ALL
            .iter()
            .map(|(id, color, effect, hold)| DashSignal {
                id: (*id).into(),
                color: (*color).into(),
                effect: (*effect).into(),
                hold: *hold,
                // Black on black would not show: a white frame, as a black flag is shown.
                style: if *id == "black" { "border".into() } else { "glow".into() },
                ..Default::default()
            })
            .collect()
    }
}

/// VR: the overlays shown in the headset as SteamVR overlays (desktop app on Windows).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct VrConfig {
    pub enabled: bool,
    /// "auto" (SteamVR overlays while SteamVR runs, the OpenXR layer otherwise or whenever
    /// the layer is running inside the game), "steamvr" (SteamVR overlays only) or "openxr"
    /// (the app's OpenXR layer inside the game, any OpenXR runtime, no SteamVR needed).
    pub mode: String,
    /// Overlays placed "as on my screen" sit on an imaginary screen this far in front of the
    /// seated position (m), this wide (m), raised or lowered by `height` (m) and moved right
    /// (+) or left (-) by `offset` (m).
    pub distance: f64,
    pub width: f64,
    pub height: f64,
    pub offset: f64,
}

impl Default for VrConfig {
    fn default() -> Self {
        Self { enabled: false, mode: "auto".into(), distance: 0.9, width: 1.2, height: -0.05, offset: 0.0 }
    }
}

/// A saved arrangement of overlays (which ones, where, and their settings).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub overlays: Vec<OverlayInstance>,
    /// Session types this layout is switched to automatically when one starts:
    /// "practice", "qualifying", "warmup", "race".
    pub sessions: Vec<String>,
    /// Car classes it is for: ids from [`CAR_CLASSES`] ("gt3", "tcr"...), or a game's own class
    /// name exactly as it shows ("GT3 Class"). Empty: any car.
    pub classes: Vec<String>,
    /// Particular cars it is for, by the game's name for them ("BMW M4 GT3"). With `classes`,
    /// either matching is enough.
    pub cars: Vec<String>,
}

/// The car classes a layout can be set for, and what in the game's class and car names marks
/// a car as one: (id, name, words). Checked in order; the first match is the car's class.
pub const CAR_CLASSES: &[(&str, &str, &[&str])] = &[
    // Before GT3: "Porsche 911 GT3 Cup" is a cup car.
    ("cup", "Porsche Cup", &["gt3 cup", "992 cup", "porsche cup", "carrera cup", "supercup"]),
    ("gtp", "GTP / Hypercar", &["gtp", "hypercar", "hyper", "lmdh", "lmh"]),
    ("lmp2", "LMP2", &["lmp2"]),
    ("lmp3", "LMP3", &["lmp3"]),
    ("gte", "GTE", &["gte", "gtlm", "lmgte"]),
    ("gt3", "GT3", &["gt3"]),
    ("gt4", "GT4", &["gt4"]),
    ("tcr", "TCR", &["tcr"]),
    ("mx5", "MX-5", &["mx-5", "mx5", "miata"]),
    ("formula", "Formula / open wheel", &["formula", "f1", "f3", "f4", "fr2.0", "fr3.5", "super formula", "skip barber", "ir-18", "ir18", "indycar", "pm-18", "usf", "dallara", "open wheel"]),
    ("stock", "Stock cars / oval", &["nascar", "xfinity", "truck", "arca", "late model", "stock car", "legends", "next gen", "cup series", "modified", "sprint car", "dirt"]),
];

/// Which of [`CAR_CLASSES`] a car is, from its class and car names (None: none of them).
pub fn car_class_of(class_name: &str, car_name: &str) -> Option<&'static str> {
    let text = format!("{} {}", class_name.to_lowercase(), car_name.to_lowercase());
    // As a whole word ("f1" is not in "FF1600").
    let word = |w: &str| {
        text.match_indices(w).any(|(i, _)| {
            let before = text[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            let after = text[i + w.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
            before && after
        })
    };
    CAR_CLASSES.iter().find(|(_, _, words)| words.iter().any(|w| word(w))).map(|(id, _, _)| *id)
}

/// The smallest rectangle holding both ([x, y, width, height]).
pub fn rect_union(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
}

/// The area a host window covers: its overlays' extent and a margin, inside the monitor; the
/// whole monitor while overlays are being moved (they can go anywhere on it). The area it has
/// is kept while it still holds them and is not much bigger, so a row more or less in a fitted
/// overlay does not move the window each time.
pub fn host_area(monitor: [f64; 4], need: Option<[f64; 4]>, current: Option<[f64; 4]>, edit: bool) -> [f64; 4] {
    let Some(n) = need.filter(|_| !edit) else { return monitor };
    let grow = |r: [f64; 4], m: f64| [r[0] - m, r[1] - m, r[2] + 2.0 * m, r[3] + 2.0 * m];
    let clip = |r: [f64; 4]| {
        let (x, y) = (r[0].max(monitor[0]), r[1].max(monitor[1]));
        let (x2, y2) = ((r[0] + r[2]).min(monitor[0] + monitor[2]), (r[1] + r[3]).min(monitor[1] + monitor[3]));
        [x, y, (x2 - x).max(1.0), (y2 - y).max(1.0)]
    };
    let holds = |o: [f64; 4], i: [f64; 4]| o[0] <= i[0] && o[1] <= i[1] && o[0] + o[2] >= i[0] + i[2] && o[1] + o[3] >= i[1] + i[3];
    let tight = clip(grow(n, 8.0));
    if let Some(c) = current {
        if holds(c, tight) && c[2] * c[3] <= clip(grow(n, 160.0))[2] * clip(grow(n, 160.0))[3] {
            return c;
        }
    }
    clip(grow(n, 48.0))
}

/// Practice goals for a car at a track (Race history → Practice goals): a lap time to beat, how
/// consistent the clean laps should be, and clean laps in a row. Any left unset is not a goal.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Goal {
    pub car: String,
    pub track_id: i64,
    /// The track's name, for the list (the id is what is matched).
    pub track: String,
    /// Seconds.
    pub lap: Option<f32>,
    /// The spread (standard deviation, seconds) of the last five clean laps, at most.
    pub consistency: Option<f32>,
    pub clean_laps: Option<u32>,
}

impl Goal {
    /// How the goals went in a session so far.
    pub fn result(&self, r: &crate::engine::debrief::Report) -> crate::engine::debrief::GoalResult {
        // A lap goal counts on a clean lap (no incident, no pit lane); the clean-laps goal on
        // the longest run this session (met stays met after a later incident).
        let best = r.best_clean_lap();
        let spread = r.consistency(5);
        let (_, streak) = r.clean_streak();
        crate::engine::debrief::GoalResult {
            lap: self.lap,
            lap_met: self.lap.is_some_and(|g| best.is_some_and(|b| b <= g)),
            consistency: self.consistency,
            consistency_met: self.consistency.is_some_and(|g| spread.is_some_and(|c| c <= g)),
            clean_laps: self.clean_laps,
            clean_met: self.clean_laps.is_some_and(|g| streak >= g),
        }
    }

    pub fn is_set(&self) -> bool {
        self.lap.is_some() || self.consistency.is_some() || self.clean_laps.is_some()
    }
}

/// The kind of session for automatic layouts, from iRacing's SessionType ("Lone Qualify",
/// "Open Practice", "Race", "Warmup", "Offline Testing"...).
pub fn session_category(kind: &str) -> &'static str {
    let k = kind.to_lowercase();
    if k.contains("race") || k.contains("heat") || k.contains("feature") {
        "race"
    } else if k.contains("qual") {
        "qualifying"
    } else if k.contains("warm") {
        "warmup"
    } else if k.is_empty() {
        ""
    } else {
        "practice"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FuelConfig {
    /// Number of recent valid laps averaged for consumption.
    pub avg_laps: usize,
    /// Extra laps of fuel to carry as safety margin.
    pub margin_laps: f32,
    pub include_caution_laps: bool,
    pub include_pit_laps: bool,
    /// Average every lap, clean or not (pit-lane and caution laps too); a lap you refuelled
    /// on never counts, as its use cannot be measured.
    pub any_laps: bool,
    /// The race's length for the estimate before it starts, when the game does not say
    /// (Le Mans Ultimate tells it only once in the race session): minutes, or laps (0: none).
    pub race_minutes: f32,
    pub race_laps: i32,
}

impl Default for FuelConfig {
    fn default() -> Self {
        Self { avg_laps: 5, margin_laps: 1.0, include_caution_laps: false, include_pit_laps: false, any_laps: false, race_minutes: 0.0, race_laps: 0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PitRejoinConfig {
    /// Seconds stood in the box at your stop; 0 = from the stops seen (yours, else your class's).
    pub stop_seconds: f32,
    /// Seconds the pit lane costs until it has been measured from cars driving through it.
    pub lane_seconds: f32,
    /// Opt-in: send your measured stops (car, tyres, litres and seconds only) to the shared
    /// pool, so others get stop times for cars they have not stopped in yet.
    pub share: bool,
    /// Use the shared pool's stop times for cars you have not stopped in yet.
    pub use_shared: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ShiftPointsConfig {
    /// Send what the app measured of your car's engine (the car and the curve's numbers only)
    /// to the shared curves, so everyone's shift lights learn the car sooner.
    pub share: bool,
    /// Use everyone's curve for the car you are in until your own laps say where to change.
    pub use_shared: bool,
}

impl Default for ShiftPointsConfig {
    fn default() -> Self {
        Self { share: true, use_shared: true }
    }
}

impl Default for PitRejoinConfig {
    fn default() -> Self {
        Self { stop_seconds: 0.0, lane_seconds: 25.0, share: false, use_shared: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TyreConfig {
    /// TrackWetness level (1 dry .. 7 extremely wet) at which wets are advised.
    pub wet_threshold: i32,
    /// TrackWetness level at or below which slicks are advised again.
    pub dry_threshold: i32,
    /// Use what compound the rest of the class is running.
    pub use_field: bool,
    /// Compare recent lap times of cars on wets vs slicks.
    pub use_crossover: bool,
    /// Seconds a compound must be faster before the crossover counts.
    pub crossover_margin: f32,
}

impl Default for TyreConfig {
    fn default() -> Self {
        Self { wet_threshold: 4, dry_threshold: 2, use_field: true, use_crossover: true, crossover_margin: 0.5 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BattleConfig {
    /// Gaps above this (seconds) are not considered a battle.
    pub max_gap: f32,
}

impl Default for BattleConfig {
    fn default() -> Self {
        Self { max_gap: 3.0 }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct League {
    pub id: String,
    pub name: String,
    pub classes: Vec<LeagueClass>,
    pub driver_overrides: Vec<DriverOverride>,
    /// What to do with cars matching no class: "iracing" keeps the sim class, "other" groups them.
    pub fallback: String,
    /// iRacing league this was imported from (0 = built by hand).
    pub iracing_league_id: i64,
    pub season_id: i64,
    pub season_name: String,
    pub points: PointsConfig,
    /// Championship totals before the current race, from the league's season standings.
    pub season_points: Vec<SeasonEntry>,
    pub imported_at: String,
    /// Leave out the class tags some leagues put in names ("(P) Max Power" shows as
    /// "Max Power").
    pub strip_name_class: bool,
    /// Show drivers with no class at all (no main class, "—" picked on the roster, and no
    /// secondary class): off leaves them off every overlay, e.g. a safety car.
    pub show_unclassed: bool,
    /// Teams (Team builder): a driver is in the team named on their roster row (or the
    /// team iRacing gives them), matched by name.
    pub teams: Vec<LeagueTeam>,
}

impl League {
    /// Leagues from before 1.5.3 had "secondary" classes, only ever a driver's secondary
    /// class: they become plain classes that work as before. Their rules (never used) are
    /// dropped, so the rules give nobody that class as their main one, and a roster pick of
    /// one as a main class (never used either) is cleared. Does nothing to newer leagues.
    pub fn upgrade_roles(&mut self) {
        let old: Vec<String> = self.classes.iter().filter(|c| c.role == "secondary").map(|c| c.id.clone()).collect();
        for c in &mut self.classes {
            if c.role == "secondary" {
                c.rules = ClassRules::default();
            }
            c.role.clear();
        }
        for o in &mut self.driver_overrides {
            if old.contains(&o.class_id) {
                o.class_id.clear();
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LeagueTeam {
    pub name: String,
    /// Used where space is tight.
    pub short: String,
    /// CSS hex colour, "" for none (the class colour is used instead).
    pub color: String,
    /// Logo files in the data folder's team-logos (see `server.rs`): the full logo and a small
    /// one (a badge that reads well tiny); "" for none.
    pub logo: String,
    pub logo_small: String,
    /// Other leagues (ids) this team is kept in step with.
    pub shared: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PointsConfig {
    /// Points for P1, P2, ... (anything beyond the table scores `default_points`).
    pub table: Vec<f32>,
    pub default_points: f32,
    /// "class" scores by position in class, "overall" by overall position.
    pub basis: String,
    pub fastest_lap_bonus: f32,
    /// Bonus for the pole sitter (qualifying P1, by class or overall like the points basis).
    pub pole_bonus: f32,
    /// Bonus for leading at least one lap.
    pub lap_led_bonus: f32,
    /// Bonus for leading the most laps.
    pub most_laps_led_bonus: f32,
    /// Points every classified finisher receives (participation).
    pub finish_bonus: f32,
    pub system_name: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SeasonEntry {
    pub customer_id: i64,
    pub name: String,
    pub points: f32,
    pub position: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Corner {
    pub name: String,
    pub number: i32,
    /// The last turn number of a corner made of several (Spa's Bus Stop is 18 to 19), else 0.
    #[serde(skip_serializing_if = "is_zero")]
    pub last: i32,
    /// The turn number as iRacing's map writes it when it has a letter ("10a", "10a-10b");
    /// empty when the numbers say it all.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Lap fractions (0..1).
    pub start: f32,
    pub end: f32,
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdatePostpone {
    pub version: String,
    /// Unix time (seconds) until which the pop-up stays away; `None` = skip this version.
    pub until: Option<i64>,
}

impl UpdatePostpone {
    /// The start-up pop-up should stay away for `version` at `now` (unix seconds).
    pub fn holds(&self, version: &str, now: i64) -> bool {
        self.version == version && self.until.is_none_or(|u| now < u)
    }
}

/// Credentials for the iRacing Data API (OAuth "password limited" grant). Secrets are stored
/// masked (base64 SHA-256, as iRacing's token endpoint expects), never in plain text.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IracingApiConfig {
    pub client_id: String,
    pub client_secret_masked: String,
    pub username: String,
    pub password_masked: String,
}

impl IracingApiConfig {
    pub fn configured(&self) -> bool {
        !self.client_id.is_empty() && !self.client_secret_masked.is_empty() && !self.username.is_empty() && !self.password_masked.is_empty()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LeagueClass {
    pub id: String,
    pub name: String,
    /// CSS hex colour, e.g. "#ff4d4d".
    pub color: String,
    pub rules: ClassRules,
    /// Before 1.5.3, "secondary" made this a class only for drivers' secondary class (its
    /// rules unused, never a main class). Classes no longer have a kind: each driver has a
    /// main and a secondary class picked from all of them. Cleared by `League::upgrade_roles`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub role: String,
}

/// A car joins the class if ANY populated rule matches. Text rules are
/// case-insensitive globs (`*` and `?`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClassRules {
    pub car_ids: Vec<i64>,
    pub car_names: Vec<String>,
    pub car_numbers: Vec<String>,
    pub customer_ids: Vec<i64>,
    pub team_names: Vec<String>,
    pub driver_names: Vec<String>,
    pub iracing_class_ids: Vec<i64>,
    /// iRacing car classes by name ("GT3", "*LMP2*"), as the session shows them.
    pub iracing_class_names: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DriverOverride {
    pub customer_id: i64,
    /// iRacing name as pulled from a session or the league roster (for reference).
    pub name: String,
    /// League car number; replaces the number shown in overlays when set.
    pub car_number: String,
    /// League class this driver races in (a `LeagueClass::id`); takes priority over class rules.
    pub class_id: String,
    /// Their secondary class (any `LeagueClass::id`), if any: a Rookie Cup, a Pro-Am trophy.
    pub class2_id: String,
    pub display_name: String,
    pub team_name: String,
    /// ISO country code shown as the driver's flag, overriding their iRacing flair.
    pub country: String,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Garage61Config {
    pub enabled: bool,
    /// Personal access token from garage61.net → Developer → My applications.
    pub token: String,
    /// Connected with a Garage 61 sign-in (g61auth): the access token, the refresh token
    /// that renews it, when it runs out (Unix seconds) and whose account it is.
    pub oauth_access: String,
    pub oauth_refresh: String,
    pub oauth_expires: u64,
    pub oauth_name: String,
    pub include_team: bool,
    pub refresh_minutes: u32,
    /// Laps searched: "all", "season" (current iRacing season), "seasons2" (current and
    /// previous), or a number of days ("90", "30", "7").
    pub period: String,
    /// Lap to compare with live: "personal" (your best), "team" (fastest in your teams) or "off".
    pub reference: String,
    /// Only laps driven in similar conditions: track temperature within `temp_range` °C and
    /// the same dry / wet track.
    pub match_conditions: bool,
    pub temp_range: f32,
    /// The analysis lap to compare with (Garage 61 lap id) when `reference` is "analysis"; empty:
    /// the fastest lap in your latest analysis with laps in the car and track.
    pub analysis_lap: String,
    /// Put the reference lap's ghost file into iRacing's lap files, for iRacing's own delta
    /// (Options → Split time delta → the comparison lap).
    pub ghost_to_iracing: bool,
}

impl Default for Garage61Config {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            oauth_access: String::new(),
            oauth_refresh: String::new(),
            oauth_expires: 0,
            oauth_name: String::new(),
            include_team: true,
            refresh_minutes: 5,
            period: "all".into(),
            reference: "personal".into(),
            match_conditions: false,
            temp_range: 6.0,
            analysis_lap: String::new(),
            ghost_to_iracing: false,
        }
    }
}

pub fn default_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Apex Overlays");
    // Earlier builds used "ApexOverlays": move existing settings across once.
    let old = base.join("ApexOverlays");
    if !dir.exists() && old.is_dir() {
        let _ = std::fs::rename(&old, &dir);
    }
    dir
}

/// Shared, observable config with atomic persistence.
#[derive(Clone)]
pub struct ConfigStore {
    inner: Arc<RwLock<Config>>,
    path: Option<Arc<PathBuf>>,
    tx: Arc<watch::Sender<u64>>,
}

/// One game's overlays with their saved layouts and the layout in use.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GameSet {
    pub overlays: Vec<OverlayInstance>,
    pub layouts: Vec<Layout>,
    pub active_layout: String,
    /// The VR screen layout (distance, width, height, offset; see `VrConfig`), so each game's
    /// overlays sit where suits that game in the headset. VR on/off and how stay shared.
    pub vr_screen: Option<[f64; 4]>,
}

impl Config {
    /// Bring in `game`'s overlays and layouts, keeping the current ones for the game they
    /// belong to. A game used for the first time starts from a copy of the current set.
    /// Returns whether anything changed.
    pub fn switch_game(&mut self, game: &str) -> bool {
        if game.is_empty() || game == "mock" || game == self.layout_game {
            return false;
        }
        if !self.layout_game.is_empty() {
            let v = &self.vr;
            let current = GameSet {
                overlays: self.overlays.clone(),
                layouts: self.layouts.clone(),
                active_layout: self.active_layout.clone(),
                vr_screen: Some([v.distance, v.width, v.height, v.offset]),
            };
            self.game_sets.insert(self.layout_game.clone(), current);
        }
        if let Some(set) = self.game_sets.remove(game) {
            self.overlays = set.overlays;
            self.layouts = set.layouts;
            self.active_layout = set.active_layout;
            if let Some([distance, width, height, offset]) = set.vr_screen {
                (self.vr.distance, self.vr.width, self.vr.height, self.vr.offset) = (distance, width, height, offset);
            }
            // Overlays added in versions since this set was last used.
            self.add_new_kinds();
        }
        self.layout_game = game.to_string();
        true
    }

    /// Switch to a saved layout. The arrangement in use is first kept in the layout it came
    /// from, so moving or changing overlays is never lost by switching.
    pub fn apply_layout(&mut self, id: &str) -> bool {
        if !self.layouts.iter().any(|l| l.id == id) {
            return false;
        }
        let current = self.overlays.clone();
        if let Some(active) = self.layouts.iter_mut().find(|l| l.id == self.active_layout) {
            active.overlays = current.clone();
        }
        if let Some(next) = self.layouts.iter().find(|l| l.id == id) {
            let mut overlays = next.overlays.clone();
            // Overlays the layout does not have come along switched off, with the same id, so
            // their hotkeys work in every layout and they can be switched on there too.
            for o in current.into_iter().filter(|o| !next.overlays.iter().any(|n| n.id == o.id)) {
                overlays.push(OverlayInstance { enabled: false, ..o });
            }
            self.overlays = overlays;
        }
        self.active_layout = id.to_string();
        true
    }

    /// Bring a config saved by an older version up to date.
    pub fn migrate(&mut self) {
        if self.version < 2 {
            // 0.9.2: VR mode "auto" replaces the old default "steamvr" (which left the overlays
            // out of the headset with OpenXR-only runtimes such as Virtual Desktop's).
            if self.vr.mode == "steamvr" {
                self.vr.mode = "auto".into();
            }
        }
        if self.version < 3 {
            // 2.0.9: Standings and Relative follow Theme → Design unless set on their own. The
            // ones made before keep the look they had (modern, the old default).
            let keep_modern = |list: &mut Vec<OverlayInstance>| {
                for o in list.iter_mut().filter(|o| o.kind == "standings" || o.kind == "relative") {
                    if !o.settings.is_object() {
                        o.settings = serde_json::json!({});
                    }
                    if let Some(m) = o.settings.as_object_mut() {
                        m.entry("look").or_insert_with(|| "modern".into());
                    }
                }
            };
            keep_modern(&mut self.overlays);
            for l in &mut self.layouts {
                keep_modern(&mut l.overlays);
            }
            for g in self.game_sets.values_mut() {
                keep_modern(&mut g.overlays);
                for l in &mut g.layouts {
                    keep_modern(&mut l.overlays);
                }
            }
        }
        for l in &mut self.leagues {
            l.upgrade_roles();
        }
        self.version = CONFIG_VERSION;
        self.add_new_kinds();
    }

    /// Overlay kinds added in later versions, set up (switched off) in existing configs so
    /// they appear in the overlay list and the hotkeys straight away.
    pub fn add_new_kinds(&mut self) {
        let defaults = catalogue();
        for kind in [
            "safety",
            "delta",
            "inputGraph",
            "startLights",
            "forecast",
            "laptimes",
            "energy",
            "radar",
            "carsettings",
            "tyredata",
            "shiftlights",
            "pitRejoin",
            "cornerTimes",
            "pitStrategy",
            "rival",
            "sectorCompare",
            "stint",
        ] {
            if self.known_kinds.iter().any(|k| k == kind) {
                continue;
            }
            self.known_kinds.push(kind.to_string());
            if self.overlays.iter().any(|o| o.kind == kind) {
                continue;
            }
            let Some(mut o) = defaults.iter().find(|o| o.kind == kind).cloned() else { continue };
            let mut id = kind.to_string();
            let mut n = 2;
            while self.overlays.iter().any(|x| x.id == id) {
                id = format!("{kind}-{n}");
                n += 1;
            }
            o.id = id;
            o.enabled = false;
            self.overlays.push(o);
        }
    }

    /// The saved layout set to switch to for this kind of session.
    pub fn layout_for_session(&self, category: &str) -> Option<String> {
        self.layout_for(category, "", "")
    }

    /// The saved layout to switch to for this kind of session in this car: the most particular
    /// one that fits. A layout fits when each thing it is set for matches (its session types,
    /// its classes or cars; one left empty matches anything). Set for this very car beats set
    /// for its class, and with a session type beats without; a layout set for nothing is never
    /// switched to automatically.
    pub fn layout_for(&self, category: &str, class_name: &str, car_name: &str) -> Option<String> {
        let class = car_class_of(class_name, car_name);
        let same = |a: &str, b: &str| !b.is_empty() && a.trim().eq_ignore_ascii_case(b.trim());
        let mut best: Option<(u8, &Layout)> = None;
        for l in &self.layouts {
            let by_session = !l.sessions.is_empty();
            if by_session && (category.is_empty() || !l.sessions.iter().any(|s| s == category)) {
                continue;
            }
            let car_hit = l.cars.iter().any(|c| same(c, car_name));
            let class_hit = l.classes.iter().any(|c| class.is_some_and(|k| c == k) || same(c, class_name));
            let by_car = !l.cars.is_empty() || !l.classes.is_empty();
            if by_car && !car_hit && !class_hit {
                continue;
            }
            let score = if car_hit { 4 } else if class_hit { 2 } else { 0 } + u8::from(by_session);
            if score == 0 {
                continue;
            }
            if best.is_none_or(|(b, _)| score > b) {
                best = Some((score, l));
            }
        }
        best.map(|(_, l)| l.id.clone())
    }

    /// The saved layout after the one in use (wrapping round).
    pub fn next_layout(&self) -> Option<String> {
        let i = self.layouts.iter().position(|l| l.id == self.active_layout).map_or(0, |i| i + 1);
        self.layouts.get(i % self.layouts.len().max(1)).map(|l| l.id.clone())
    }

    /// Show or hide one overlay.
    pub fn toggle_overlay(&mut self, id: &str) {
        if let Some(o) = self.overlays.iter_mut().find(|o| o.id == id) {
            o.enabled = !o.enabled;
        }
    }
}

/// One overlay for the log: its kind, and its id when that says more (a second one, say).
fn overlay_name(o: &OverlayInstance) -> String {
    if o.id == o.kind {
        o.kind.clone()
    } else {
        format!("{} ({})", o.kind, o.id)
    }
}

/// What changed in the overlays, for the log: switched on or off, added, removed, the layout
/// or game set in use. Moves, sizes and settings are left out (they change all the time).
fn log_overlay_changes(old: &[OverlayInstance], new: &[OverlayInstance], old_layout: &str, layout: &str, old_game: &str, game: &str) {
    if old_game != game {
        log::info!("overlays: now using the {game} set of overlays");
    }
    if old_layout != layout {
        log::info!("overlays: layout {} in use", if layout.is_empty() { "(none)" } else { layout });
    }
    let mut lines = vec![];
    for o in new {
        match old.iter().find(|x| x.id == o.id) {
            Some(x) if x.enabled != o.enabled => lines.push(format!("{} switched {}", overlay_name(o), if o.enabled { "on" } else { "off" })),
            None => lines.push(format!("{} added ({})", overlay_name(o), if o.enabled { "on" } else { "off" })),
            _ => {}
        }
    }
    for o in old.iter().filter(|o| !new.iter().any(|n| n.id == o.id)) {
        lines.push(format!("{} removed", overlay_name(o)));
    }
    // A whole layout arriving at once is one line, not one per overlay.
    if lines.len() > 6 {
        log::info!("overlays: {} changes ({}, ...)", lines.len(), lines[..4].join(", "));
    } else if !lines.is_empty() {
        log::info!("overlays: {}", lines.join(", "));
    }
}

impl Config {
    /// The overlays and how they are set up, for the log at start-up (and in reports): what is
    /// on, and the settings that hide one or change its size by itself.
    pub fn overlay_summary(&self) -> String {
        let on: Vec<String> = self
            .overlays
            .iter()
            .filter(|o| o.enabled)
            .map(|o| {
                let s = &o.settings;
                let flag = |k: &str| s.get(k).and_then(|v| v.as_bool());
                let mut notes = vec![];
                if flag("hideWhenNotDriving") == Some(true) {
                    notes.push("only in the car".to_string());
                }
                if flag("hideInPits") == Some(true) {
                    notes.push("hidden in pits".to_string());
                }
                if flag("raceOnly") == Some(true) {
                    notes.push("races only".to_string());
                }
                if flag("hideWhenDisconnected") == Some(false) {
                    notes.push("shown without a game".to_string());
                }
                if let Some(m) = s.get("mode").and_then(|v| v.as_str()) {
                    notes.push(format!("mode {m}"));
                }
                if flag("showHeader") == Some(false) {
                    notes.push("no header".to_string());
                }
                if notes.is_empty() {
                    overlay_name(o)
                } else {
                    format!("{} [{}]", overlay_name(o), notes.join(", "))
                }
            })
            .collect();
        let hk = self.hotkeys.overlays.iter().filter(|(_, k)| !k.trim().is_empty()).map(|(id, k)| format!("{id}={k}")).collect::<Vec<_>>();
        format!(
            "{} of {} on: {}{}{}",
            on.len(),
            self.overlays.len(),
            on.join(", "),
            if self.layouts.is_empty() {
                String::new()
            } else {
                format!("; {} saved layouts, in use: {}", self.layouts.len(), if self.active_layout.is_empty() { "none" } else { &self.active_layout })
            },
            if hk.is_empty() { String::new() } else { format!("; overlay hotkeys: {}", hk.join(", ")) },
        )
    }
}

impl ConfigStore {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join("config.json");
        let cfg = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| match serde_json::from_str::<Config>(&s) {
                Ok(c) => Some(c),
                Err(e) => {
                    log::warn!("config.json is invalid ({e}); keeping a backup and using defaults");
                    let _ = std::fs::copy(&path, dir.join("config.invalid.json"));
                    None
                }
            })
            .unwrap_or_default();
        let mut cfg = cfg;
        cfg.migrate();
        let s = Self::new(cfg, Some(path));
        s.save();
        s
    }

    pub fn new(cfg: Config, path: Option<PathBuf>) -> Self {
        Self { inner: Arc::new(RwLock::new(cfg)), path: path.map(Arc::new), tx: Arc::new(watch::channel(0).0) }
    }

    pub fn get(&self) -> Config {
        self.inner.read().unwrap().clone()
    }

    pub fn read<R>(&self, f: impl FnOnce(&Config) -> R) -> R {
        f(&self.inner.read().unwrap())
    }

    pub fn update(&self, f: impl FnOnce(&mut Config)) {
        {
            let mut c = self.inner.write().unwrap();
            let before = (c.overlays.clone(), c.active_layout.clone(), c.layout_game.clone());
            f(&mut c);
            log_overlay_changes(&before.0, &c.overlays, &before.1, &c.active_layout, &before.2, &c.layout_game);
        }
        self.save();
        self.tx.send_modify(|v| *v += 1);
    }

    pub fn replace(&self, cfg: Config) {
        self.update(|c| *c = cfg);
    }

    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.tx.subscribe()
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        let json = serde_json::to_string_pretty(&*self.inner.read().unwrap()).unwrap_or_default();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = path.with_extension("json.tmp");
        match std::fs::write(&tmp, json) {
            Ok(()) => {
                if let Err(e) = std::fs::rename(&tmp, path.as_ref()) {
                    log::error!("could not save the settings to {}: {e}", path.display());
                }
            }
            Err(e) => log::error!("could not save the settings to {}: {e}", tmp.display()),
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn migrate_moves_old_vr_default_to_auto_once() {
        let mut c = Config { version: 1, ..Config::default() };
        c.vr.mode = "steamvr".into();
        c.migrate();
        assert_eq!((c.vr.mode.as_str(), c.version), ("auto", CONFIG_VERSION));
        // A choice made after the update stays.
        c.vr.mode = "steamvr".into();
        c.migrate();
        assert_eq!(c.vr.mode, "steamvr");
        let mut c = Config { version: 1, ..Config::default() };
        c.vr.mode = "openxr".into();
        c.migrate();
        assert_eq!(c.vr.mode, "openxr");
    }
    #[test]
    fn overlay_summary_names_what_hides_an_overlay() {
        let mut c = Config { overlays: catalogue(), ..Default::default() };
        let st = c.overlays.iter_mut().find(|o| o.kind == "standings").unwrap();
        st.settings = serde_json::json!({ "hideInPits": true, "mode": "myClass" });
        c.hotkeys.overlays.insert("standings".into(), "F5".into());
        let s = c.overlay_summary();
        assert!(s.contains("standings [hidden in pits, mode myClass]"), "{s}");
        assert!(s.contains("overlay hotkeys: standings=F5"), "{s}");
        assert!(s.starts_with(&format!("{} of {} on", c.overlays.iter().filter(|o| o.enabled).count(), c.overlays.len())), "{s}");
    }

    #[test]
    fn update_postpone() {
        let later = UpdatePostpone { version: "0.6.0".into(), until: Some(1_000) };
        assert!(later.holds("0.6.0", 999));
        assert!(!later.holds("0.6.0", 1_000), "reminder time reached");
        assert!(!later.holds("0.7.0", 0), "a newer version always pops up");
        let skip = UpdatePostpone { version: "0.6.0".into(), until: None };
        assert!(skip.holds("0.6.0", i64::MAX));
        assert!(!skip.holds("0.6.1", 0));
    }

    use super::*;

    #[test]
    fn standings_and_relative_made_before_keep_the_modern_look() {
        let mut c = Config { version: 2, ..Config::default() };
        let o = |id: &str, kind: &str, settings: serde_json::Value| OverlayInstance { id: id.into(), kind: kind.into(), name: String::new(), enabled: true, x: 0, y: 0, width: 100, height: 100, settings, vr_rect: None };
        c.overlays = vec![o("s", "standings", serde_json::json!({})), o("r", "relative", serde_json::json!({ "look": "classic" })), o("f", "fuel", serde_json::json!({}))];
        c.layouts = vec![Layout { id: "l".into(), name: "L".into(), overlays: vec![o("s2", "standings", serde_json::Value::Null)], sessions: vec![], ..Default::default() }];
        c.migrate();
        assert_eq!(c.overlays[0].settings["look"], "modern");
        assert_eq!(c.overlays[1].settings["look"], "classic", "a look set by hand stays");
        assert!(c.overlays[2].settings.get("look").is_none(), "other overlays untouched");
        assert_eq!(c.layouts[0].overlays[0].settings["look"], "modern");
        assert_eq!(c.version, CONFIG_VERSION);
    }

    #[test]
    fn each_game_keeps_its_own_overlays_and_layouts() {
        let mut c = Config { overlays: catalogue(), ..Config::default() };
        let n = c.overlays.len();
        // First game read: the current set becomes iRacing's.
        assert!(c.switch_game("iracing"));
        assert!(!c.switch_game("iracing"), "already iRacing's");
        assert!(!c.switch_game("") && !c.switch_game("mock"), "no game / the mock change nothing");
        c.overlays[0].x = 111;
        c.layouts.push(Layout { id: "ir".into(), name: "iRacing race".into(), ..Default::default() });
        // LMU for the first time: a copy of the current set to start from.
        assert!(c.switch_game("lmu"));
        assert_eq!((c.overlays.len(), c.overlays[0].x, c.layouts.len()), (n, 111, 1));
        // Changes in LMU stay in LMU, the VR screen layout too (VR on/off stays shared).
        c.overlays[0].x = 222;
        c.vr.distance = 1.5;
        c.vr.enabled = true;
        c.overlays.truncate(3);
        c.layouts.clear();
        assert!(c.switch_game("iracing"));
        assert_eq!((c.overlays.len(), c.overlays[0].x, c.layouts.len()), (n, 111, 1), "iRacing's set is back as it was");
        assert_eq!((c.vr.distance, c.vr.enabled), (0.9, true), "iRacing's VR screen distance, VR still on");
        assert!(c.switch_game("lmu"));
        assert_eq!((c.overlays[0].x, c.layouts.len()), (222, 0), "and LMU's");
        assert_eq!(c.vr.distance, 1.5);
        // Overlays deleted from a set stay deleted when it is brought back.
        assert_eq!(c.overlays.len(), 3);
        // Saved and loaded with the config.
        let back: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.layout_game, "lmu");
        assert_eq!(back.game_sets["iracing"].overlays[0].x, 111);
    }

    #[test]
    fn vr_position_is_separate_from_the_screen_one() {
        let mut o = OverlayInstance { x: 10, y: 20, width: 300, height: 100, ..Default::default() };
        // Not moved in VR yet: VR uses the screen position.
        assert_eq!(o.geometry(true), o.geometry(false));
        // Nothing extra is saved until there is a VR position.
        assert!(!serde_json::to_string(&o).unwrap().contains("vrRect"));
        o.vr_rect = Some(Rect { x: 500, y: 600, width: 200, height: 80 });
        assert_eq!(o.geometry(false), Rect { x: 10, y: 20, width: 300, height: 100 });
        assert_eq!(o.geometry(true), Rect { x: 500, y: 600, width: 200, height: 80 });
        let back: OverlayInstance = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back, o);
    }

    #[test]
    fn partial_config_fills_defaults() {
        let c: Config = serde_json::from_str(r#"{"units":"imperial","fuel":{"marginLaps":2}}"#).unwrap();
        assert_eq!(c.units, "imperial");
        assert_eq!(c.fuel.margin_laps, 2.0);
        assert_eq!(c.fuel.avg_laps, 5);
        assert_eq!(c.server.port, 8182);
    }

    #[test]
    fn layouts_swap_and_remember_changes() {
        let ov = |id: &str, x: i32| OverlayInstance { id: id.into(), kind: "relative".into(), enabled: true, x, ..Default::default() };
        let mut c = Config {
            overlays: vec![ov("a", 0)],
            layouts: vec![
                Layout { id: "race".into(), name: "Race".into(), overlays: vec![ov("a", 0)], ..Default::default() },
                Layout { id: "quali".into(), name: "Quali".into(), overlays: vec![ov("b", 5)], ..Default::default() },
            ],
            active_layout: "race".into(),
            ..Default::default()
        };
        // Move an overlay, swap away and back: the move is kept.
        c.overlays[0].x = 100;
        assert!(c.apply_layout("quali"));
        assert_eq!(c.overlays[0].id, "b");
        assert_eq!(c.next_layout().as_deref(), Some("race"));
        c.apply_layout("race");
        assert_eq!(c.overlays[0].x, 100);
        assert!(!c.apply_layout("nope"));
        c.toggle_overlay("a");
        assert!(!c.overlays[0].enabled);
        assert_eq!(Config::default().next_layout(), None);
        // Automatic layouts per session type.
        c.layouts[1].sessions = vec!["qualifying".into()];
        assert_eq!(c.layout_for_session(session_category("Lone Qualify")).as_deref(), Some("quali"));
        assert_eq!(c.layout_for_session(session_category("Race")), None);
        assert_eq!(session_category("Offline Testing"), "practice");
        assert_eq!(session_category("Warmup"), "warmup");
        assert_eq!(session_category("Heat 1"), "race");
        // An overlay only in one layout comes along, switched off, so its hotkey still works.
        c.apply_layout("quali");
        assert_eq!(c.overlays.iter().map(|o| (o.id.as_str(), o.enabled)).collect::<Vec<_>>(), vec![("b", true), ("a", false)]);
    }

    #[test]
    fn a_host_window_covers_its_overlays_not_the_monitor() {
        let mon = [0.0, 0.0, 1920.0, 1080.0];
        // Overlays top left and bottom right: from one to the other, a margin round.
        let need = rect_union([20.0, 20.0, 700.0, 380.0], [1500.0, 850.0, 340.0, 210.0]);
        assert_eq!(need, [20.0, 20.0, 1820.0, 1040.0]);
        let a = host_area(mon, Some([20.0, 20.0, 700.0, 380.0]), None, false);
        assert_eq!(a, [0.0, 0.0, 768.0, 448.0], "48 px round, inside the monitor");
        // Moving overlays: the whole monitor.
        assert_eq!(host_area(mon, Some(need), Some(a), true), mon);
        // A row more in a fitted overlay: the window stays as it is.
        assert_eq!(host_area(mon, Some([20.0, 20.0, 700.0, 404.0]), Some(a), false), a);
        // Grown past it: a new area; much smaller than it: a new area too.
        assert_ne!(host_area(mon, Some([20.0, 20.0, 700.0, 600.0]), Some(a), false), a);
        assert_eq!(host_area(mon, Some([20.0, 20.0, 300.0, 100.0]), Some(mon), false), [0.0, 0.0, 368.0, 168.0]);
        // Nothing known yet: the monitor.
        assert_eq!(host_area(mon, None, None, false), mon);
    }

    #[test]
    fn layouts_for_car_classes_and_cars() {
        assert_eq!(car_class_of("GT3 Class", "BMW M4 GT3"), Some("gt3"));
        assert_eq!(car_class_of("", "Porsche 911 GT3 Cup (992)"), Some("cup"));
        assert_eq!(car_class_of("Hyper", "Toyota GR010"), Some("gtp"));
        assert_eq!(car_class_of("TCR", "Audi RS 3 LMS"), Some("tcr"));
        assert_eq!(car_class_of("", "Ray FF1600"), None);
        let lay = |id: &str, sessions: &[&str], classes: &[&str], cars: &[&str]| Layout {
            id: id.into(),
            name: id.into(),
            sessions: sessions.iter().map(|s| s.to_string()).collect(),
            classes: classes.iter().map(|s| s.to_string()).collect(),
            cars: cars.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        };
        let mut c = Config {
            layouts: vec![
                lay("race", &["race"], &[], &[]),
                lay("gt-tin", &[], &["gt3", "gt4"], &[]),
                lay("gt3-race", &["race"], &["gt3"], &[]),
                lay("m4", &[], &[], &["BMW M4 GT3"]),
                lay("manual", &[], &[], &[]),
            ],
            ..Default::default()
        };
        // A class layout for several classes, in any session.
        assert_eq!(c.layout_for("practice", "GT4 Class", "Aston Martin Vantage GT4").as_deref(), Some("gt-tin"));
        // Class and session beats class alone and session alone.
        assert_eq!(c.layout_for("race", "GT3 Class", "Ferrari 296 GT3").as_deref(), Some("gt3-race"));
        // That very car beats its class.
        assert_eq!(c.layout_for("race", "GT3 Class", "bmw m4 gt3").as_deref(), Some("m4"));
        // Another class: the session layout; nothing set for practice in it.
        assert_eq!(c.layout_for("race", "TCR", "Honda Civic Type R").as_deref(), Some("race"));
        assert_eq!(c.layout_for("practice", "TCR", "Honda Civic Type R"), None);
        // A game's own class name works too.
        c.layouts.push(lay("ff", &[], &["FF1600"], &[]));
        assert_eq!(c.layout_for("practice", "FF1600", "Ray FF1600").as_deref(), Some("ff"));
    }

    #[test]
    fn a_fresh_install_starts_with_no_overlays() {
        let mut c = Config::default();
        c.migrate();
        assert!(c.overlays.is_empty(), "the user picks their own");
        // Every type in the catalogue is already known: none is added behind their back.
        c.add_new_kinds();
        assert!(c.overlays.is_empty());
        // A config saved by an older version (no known kinds yet) gets the newer types once,
        // and one the user then deletes is not brought back.
        let old = r#"{"overlays":[{"id":"relative","kind":"relative","x":0,"y":0,"width":400,"height":300}]}"#;
        let mut c: Config = serde_json::from_str(old).unwrap();
        assert!(c.known_kinds.is_empty());
        c.migrate();
        assert!(c.overlays.iter().any(|o| o.kind == "tyredata" && !o.enabled), "offered, switched off");
        c.overlays.retain(|o| o.kind != "tyredata");
        c.migrate();
        assert!(!c.overlays.iter().any(|o| o.kind == "tyredata"), "deleted stays deleted");
        let back: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(back.known_kinds.iter().any(|k| k == "tyredata"));
    }

    #[test]
    fn new_overlay_kinds_are_added_switched_off() {
        // A config from an older version: nothing offered yet.
        let mut c = Config {
            overlays: vec![OverlayInstance { id: "safety".into(), kind: "relative".into(), ..Default::default() }],
            known_kinds: vec![],
            ..Default::default()
        };
        c.add_new_kinds();
        let added: Vec<_> = c.overlays.iter().skip(1).map(|o| (o.id.as_str(), o.kind.as_str(), o.enabled)).collect();
        assert_eq!(
            added,
            vec![
                ("safety-2", "safety", false),
                ("delta", "delta", false),
                ("inputGraph", "inputGraph", false),
                ("startLights", "startLights", false),
                ("forecast", "forecast", false),
                ("laptimes", "laptimes", false),
                ("energy", "energy", false),
                ("radar", "radar", false),
                ("carsettings", "carsettings", false),
                ("tyredata", "tyredata", false),
                ("shiftlights", "shiftlights", false),
                ("pitRejoin", "pitRejoin", false),
                ("cornerTimes", "cornerTimes", false),
                ("pitStrategy", "pitStrategy", false),
                ("rival", "rival", false),
                ("sectorCompare", "sectorCompare", false),
                ("stint", "stint", false)
            ]
        );
        c.add_new_kinds();
        assert_eq!(c.overlays.len(), 18);
    }
}
