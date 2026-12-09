//! Ready-made SimHub dashboards, 1280 × 400 (a wheel or dash screen, or a phone on its side),
//! installed with the SimHub plugin (`simhub::install`): their buttons run the plugin's
//! actions, their text reads its properties (and SimHub's own for the flag).
//!
//! - "Apex Overlays Pit Stop": set up the next iRacing stop. What is set (fuel, each tyre,
//!   pressures, compound, tear-off, fast repair, auto fuel) with a button for each change,
//!   the fuel calculator's numbers and what the last press did.
//! - "Apex Overlays Race": four pages (Drive, Car, Tyres, Strategy), a tap on the page tile
//!   for the next.
//!
//! The look is a motorsport dash: a black screen tiled with dark cells, a small grey label at
//! the top of each and its figure big and white under it, colour only where it means
//! something (the shift lights, a purple best lap, a cell filled green or red when it is good
//! or bad news, a key filled green while it is on).
//!
//! Written in SimHub Dash Studio's own format (.djson, version 2).

use serde_json::{json, Value};

pub const PIT: &str = "Apex Overlays Pit Stop";
pub const RACE: &str = "Apex Overlays Race";
const W: f64 = 1280.0;
const H: f64 = 400.0;

/// Screen, cells, keys you can tap.
const BG: &str = "#FF000000";
const CELL: &str = "#FF101318";
const KEY: &str = "#FF1A1E26";
/// Labels, figures, figures that matter less.
const LABEL: &str = "#FF7D8797";
const TEXT: &str = "#FFF4F6F9";
const DIM: &str = "#FFA3ACBA";
/// Labels on a filled cell.
const LABEL_ON: &str = "#D9FFFFFF";
/// Meanings: good, bad, warning, personal best, information, the brand.
const GOOD: &str = "#FF1F9D55";
const GOOD_TEXT: &str = "#FF4ADE80";
const BAD_TEXT: &str = "#FFFF6B7F";
const AMBER: &str = "#FFFFB020";
const PURPLE: &str = "#FFC084FC";
const BLUE: &str = "#FF3B82F6";
const BRAND: &str = "#FFE5243B";
/// Cells are this far apart (the black between them draws the grid).
const GAP: f64 = 4.0;
/// The type: Barlow Condensed (bundled with the dashboards, `FONT_FILES`), sharp and narrow.
const FONT: &str = "Barlow Condensed";

/// The bundled font's files: (name, bytes), and its licence (SIL Open Font License).
pub const FONT_FILES: &[(&str, &[u8])] = &[
    ("BarlowCondensed-Medium.ttf", include_bytes!("../../../data/simhub/fonts/BarlowCondensed-Medium.ttf")),
    ("BarlowCondensed-SemiBold.ttf", include_bytes!("../../../data/simhub/fonts/BarlowCondensed-SemiBold.ttf")),
    ("BarlowCondensed-Bold.ttf", include_bytes!("../../../data/simhub/fonts/BarlowCondensed-Bold.ttf")),
    ("BarlowCondensed-ExtraBold.ttf", include_bytes!("../../../data/simhub/fonts/BarlowCondensed-ExtraBold.ttf")),
    ("OFL.txt", include_bytes!("../../../data/simhub/fonts/OFL.txt")),
];

/// One of SimHub's own properties, as a dashboard reads it in JavaScript.
fn core(name: &str) -> String {
    format!("$prop('DataCorePlugin.GameData.{name}')")
}

/// A plugin property, as the dashboard reads it in JavaScript.
fn prop(name: &str) -> String {
    format!("$prop('ApexOverlays.{name}')")
}

fn js(expr: String) -> Value {
    json!({ "Formula": { "JSExt": 0, "Interpreter": 1, "Expression": expr }, "Mode": 2 })
}

/// A rectangle; its colour can follow the data.
#[allow(clippy::too_many_arguments)]
fn rect(name: &str, l: f64, t: f64, w: f64, h: f64, radius: f64, color: &str, color_js: Option<String>) -> Value {
    let mut v = json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.RectangleItem, SimHub.Plugins",
        "IsRectangleItem": true,
        "BackgroundColor": color,
        "BorderStyle": { "RadiusTopLeft": radius, "RadiusTopRight": radius, "RadiusBottomLeft": radius, "RadiusBottomRight": radius },
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    });
    if let Some(c) = color_js {
        v["Bindings"] = json!({ "BackgroundColor": js(c) });
    }
    v
}

/// Text; `align`: 0 left, 1 centre, 2 right. Its text and colour can follow the data.
#[allow(clippy::too_many_arguments)]
fn text(
    name: &str,
    l: f64,
    t: f64,
    w: f64,
    h: f64,
    size: f64,
    weight: &str,
    color: &str,
    align: i32,
    fixed: &str,
    text_js: Option<String>,
    color_js: Option<String>,
) -> Value {
    let mut v = json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.TextItem, SimHub.Plugins",
        "IsTextItem": true,
        "Font": FONT, "FontWeight": weight, "FontSize": size,
        "Text": fixed, "TextColor": color, "HorizontalAlignment": align, "VerticalAlignment": 1,
        "BackgroundColor": "#00FFFFFF",
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    });
    let mut b = serde_json::Map::new();
    if let Some(e) = text_js {
        b.insert("Text".into(), js(e));
    }
    if let Some(c) = color_js {
        b.insert("TextColor".into(), js(c));
    }
    if !b.is_empty() {
        v["Bindings"] = Value::Object(b);
    }
    v
}

/// The tap area that runs a plugin action (on top of what is drawn for it).
fn tap(name: &str, r: [f64; 4], action: &str) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.ButtonItem, SimHub.Plugins",
        "AutoSize": false,
        "SimulatedKey": 0,
        "SimulatedKeyV2": { "Win": false, "Ctrl": false, "Alt": false, "Shift": false },
        "SimulateKey": false,
        "TriggerAction": if action.is_empty() { "None".to_string() } else { format!("ApexOverlays.{action}") },
        "TriggerSimHubInputName": "",
        "TriggerControlMapperRoleName": "",
        "ButtonStyle": 0, "IsEnabled": true, "DisabledOpacity": 50, "PressedOpacity": 55,
        "BackgroundColor": "#00FFFFFF",
        "Height": r[3], "Left": r[0], "Top": r[1], "Width": r[2],
        "Visible": true, "BlinkPhasisInverted": false, "Name": name,
    })
}

/// A cell of the grid: a label at its top, its figure under it.
#[derive(Default)]
struct Cell {
    /// The figure (JavaScript), and its size; none: a label only.
    value: Option<String>,
    size: f64,
    /// 0 left, 1 centre, 2 right.
    align: i32,
    /// The label when it follows the data (JavaScript).
    label_js: Option<String>,
    /// The cell's colour (JavaScript), e.g. green when good news; else `fill` or the usual.
    fill_js: Option<String>,
    fill: Option<&'static str>,
    /// The figure's colour (JavaScript), else `color` or white.
    color_js: Option<String>,
    color: Option<&'static str>,
    /// The label's colour, for a filled cell.
    label_color: Option<&'static str>,
}

fn cell(items: &mut Vec<Value>, name: &str, r: [f64; 4], label: &str, c: Cell) {
    let [l, t, w, h] = r;
    items.push(rect(&format!("{name}Cell"), l, t, w, h, 6.0, c.fill.unwrap_or(CELL), c.fill_js));
    let has_label = !label.is_empty() || c.label_js.is_some();
    if has_label {
        items.push(text(
            &format!("{name}Label"),
            l + 12.0,
            t + 6.0,
            w - 24.0,
            18.0,
            13.0,
            "SemiBold",
            c.label_color.unwrap_or(LABEL),
            0,
            label,
            c.label_js,
            None,
        ));
    }
    if let Some(v) = c.value {
        let (vt, vh) = if has_label { (t + 22.0, h - 26.0) } else { (t, h) };
        let size = if c.size > 0.0 { c.size } else { (vh * 0.62).min(40.0) };
        items.push(text(&format!("{name}Value"), l + 12.0, vt, w - 24.0, vh, size, "SemiBold", c.color.unwrap_or(TEXT), c.align, "", Some(v), c.color_js));
    }
}

/// A key: a cell you tap to run an action, filled green while `on_js` is true.
fn key(items: &mut Vec<Value>, name: &str, r: [f64; 4], label: &str, value: Option<String>, action: &str, on_js: Option<String>) {
    let on = on_js.clone();
    let lit = |yes: &str, no: &str| on.as_ref().map(|o| format!("return {o} ? '{yes}' : '{no}';"));
    let big = value.is_none();
    cell(
        items,
        name,
        r,
        if big { "" } else { label },
        Cell {
            value: Some(value.unwrap_or_else(|| format!("return '{label}';"))),
            size: if big { 24.0 } else { 0.0 },
            align: if big { 1 } else { 0 },
            fill: Some(KEY),
            fill_js: lit(GOOD, KEY),
            label_color: on_js.as_ref().map(|_| LABEL_ON),
            ..Default::default()
        },
    );
    items.push(tap(name, r, action));
}

/// `n` cells across `[x, x + w]`: their left edges and width.
fn split(x: f64, w: f64, n: usize) -> Vec<(f64, f64)> {
    let cw = (w - GAP * (n - 1) as f64) / n as f64;
    (0..n).map(|i| (x + i as f64 * (cw + GAP), cw)).collect()
}

/// JavaScript: fuel in the user's units (`v`: litres).
fn vol(v: &str) -> String {
    format!("({} ? ({v} * 0.264172).toFixed(1) + ' gal' : {v}.toFixed(1) + ' L')", prop("Imperial"))
}

/// JavaScript: a number with `d` decimals, or a dash.
fn num(v: &str, d: usize) -> String {
    format!("var v = {v}; return (v == null || isNaN(v)) ? '—' : Number(v).toFixed({d});")
}

/// JavaScript: a lap time (seconds) as 1:43.981, or a dash.
fn laptime(v: &str) -> String {
    format!("var t = {v}; if (t == null || t <= 0) return '—'; var m = Math.floor(t / 60); var s = t - m * 60; return (m > 0 ? m + ':' + (s < 10 ? '0' : '') : '') + s.toFixed(3);")
}

/// JavaScript: a car setting (TC, ABS, map...) or a dash when the car has none.
fn setting(name: &str, d: usize) -> String {
    num(&prop(name), d)
}

// ---------------------------------------------------------------------------------------
// The race dashboard.

const PAGES: [&str; 4] = ["DRIVE", "CAR", "TYRES", "STRATEGY"];
/// The page key, bottom right on every page: a tap goes to the next page.
const NAV: [f64; 4] = [1140.0, 342.0, 116.0, 48.0];
/// Thin lines between the parts of a page.
const DIVIDER: &str = "#FF1C2129";
/// The three columns of a page: left, middle, right (left edge, width).
const COL_L: (f64, f64) = (32.0, 368.0);
const COL_M: (f64, f64) = (430.0, 420.0);
const COL_R: (f64, f64) = (880.0, 368.0);

fn line(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64) {
    items.push(rect(name, l, t, w, h, 0.0, DIVIDER, None));
}

/// A figure on the black: a small grey label, the figure under it. `align`: 0 left, 1
/// centre, 2 right.
#[allow(clippy::too_many_arguments)]
fn field(
    items: &mut Vec<Value>,
    name: &str,
    l: f64,
    t: f64,
    w: f64,
    align: i32,
    label: &str,
    label_js: Option<String>,
    value: String,
    size: f64,
    color: &str,
    color_js: Option<String>,
) {
    items.push(text(&format!("{name}Label"), l, t, w, 18.0, 14.0, "SemiBold", LABEL, align, label, label_js, None));
    items.push(text(&format!("{name}Value"), l, t + 16.0, w, size * 1.15, size, "Bold", color, align, "", Some(value), color_js));
}

/// What every race page has: shift lights along the top, the flag under them, the line over
/// the bottom row and the page key.
fn race_frame(items: &mut Vec<Value>, page: usize) {
    items.push(rect("Background", 0.0, 0.0, W, H, 0.0, BG, None));
    // Shift lights from the app's revs and the car's shift point: green, yellow, red, all
    // blue at the shift point.
    let rpm = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    let n = 20;
    let cw = (1000.0 - 10.0 * (n - 1) as f64) / n as f64;
    for i in 0..n {
        let at = 0.78 + 0.21 * i as f64 / (n - 1) as f64;
        let color = if i < 7 {
            "#FF22C55E"
        } else if i < 14 {
            "#FFFACC15"
        } else {
            "#FFEF4444"
        };
        items.push(rect(
            &format!("Shift{i}"),
            140.0 + i as f64 * (cw + 10.0),
            6.0,
            cw,
            12.0,
            6.0,
            "#FF15181E",
            Some(format!("{rpm} if (f >= 1) return '{BLUE}'; return f >= {at:.4} ? '{color}' : '#FF15181E';")),
        ));
    }
    // The flag out: a line across under the lights.
    let flag = format!(
        "if ({}) return '#FFFACC15'; if ({}) return '{BLUE}'; if ({}) return '#FFFFFFFF'; if ({}) return '#FFB0B8C4'; return '#00000000';",
        core("Flag_Yellow"),
        core("Flag_Blue"),
        core("Flag_White"),
        core("Flag_Checkered")
    );
    items.push(rect("Flag", 0.0, 24.0, W, 3.0, 0.0, "#00000000", Some(flag)));
    line(items, "BottomLine", 32.0, 328.0, W - 64.0, 1.5);
    // The page key.
    let [l, t, w, h] = NAV;
    items.push(rect("PageCell", l, t, w, h, h / 2.0, KEY, None));
    items.push(text("PageName", l, t, w, h, 18.0, "Bold", TEXT, 1, &format!("{} ›", PAGES[(page + 1) % PAGES.len()]), None, None));
    let mut next = tap("NextPage", NAV, "");
    next["Behavior"] = json!({ "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Behaviors.Buttons.NextScreenBehavior, SimHub.Plugins" });
    items.push(next);
}

/// The row along the bottom, left of the page key.
fn bottom_row(items: &mut Vec<Value>, fields: Vec<(&str, String)>) {
    let n = fields.len() as f64;
    let w = (NAV[0] - 20.0 - 32.0) / n;
    for (k, (label, value)) in fields.into_iter().enumerate() {
        let name = format!("Row{}", label.replace([' ', '.'], ""));
        field(items, &name, 32.0 + k as f64 * w, 338.0, w - 12.0, 0, label, None, value, 30.0, TEXT, None);
    }
}

/// The two lines between the columns.
fn column_lines(items: &mut Vec<Value>) {
    line(items, "LineL", 415.0, 44.0, 1.5, 268.0);
    line(items, "LineR", 865.0, 44.0, 1.5, 268.0);
}

/// JavaScript: the colour for a signed difference (`v`: above 0 slower / worse).
fn worse_better(v: &str) -> String {
    format!("var x = {v}; if (x == null) return '{TEXT}'; return x > 0.02 ? '{BAD_TEXT}' : x < -0.02 ? '{GOOD_TEXT}' : '{TEXT}';")
}

/// Page 1, driving: the gear in the middle, delta and lap times left, position, lap and
/// fuel right, the car's settings along the bottom.
fn race_drive() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 0);
    column_lines(&mut items);
    let (l, lw) = COL_L;
    let (r, rw) = COL_R;

    // Left: delta, last and best lap.
    let d = format!("(function() {{ var d = {}; return d == null ? {} : d; }})()", prop("Delta.SessionBest"), prop("Delta.Game"));
    field(
        &mut items,
        "Delta",
        l,
        38.0,
        lw,
        0,
        "DELTA",
        None,
        format!("var x = {d}; if (x == null) return '—'; return (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(2);"),
        84.0,
        TEXT,
        Some(worse_better(&d)),
    );
    line(&mut items, "LeftRule", l, 156.0, lw, 1.5);
    field(&mut items, "Last", l, 168.0, lw, 0, "LAST LAP", None, laptime(&prop("Lap.Last")), 48.0, TEXT, None);
    field(&mut items, "Best", l, 246.0, lw, 0, "BEST LAP", None, laptime(&prop("Lap.Best")), 48.0, PURPLE, None);

    // Middle: the gear, speed under it (the pit limiter instead, when it is on).
    let (m, mw) = COL_M;
    let zone = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    items.push(text(
        "Gear",
        m,
        30.0,
        mw,
        236.0,
        250.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("var g = {}; if (g == null) return '–'; return g < 0 ? 'R' : g == 0 ? 'N' : String(g);", prop("Car.Gear"))),
        Some(format!("{zone} return f >= 1 ? '#FF7FB2FF' : '{TEXT}';")),
    ));
    let limiter = prop("Engine.PitLimiter");
    items.push(text(
        "Speed",
        m,
        262.0,
        mw,
        44.0,
        34.0,
        "SemiBold",
        DIM,
        1,
        "",
        Some(format!(
            "var k = {}, m = {}; var s = k == null ? '' : ({} ? Math.round(m) + ' MPH' : Math.round(k) + ' KM/H'); if ({limiter}) return 'PIT LIMITER  ' + s; if ({}) return 'STALLED'; return s;",
            prop("Car.SpeedKmh"),
            prop("Car.SpeedMph"),
            prop("Imperial"),
            prop("Engine.Stalled")
        )),
        Some(format!("return ({limiter} || {}) ? '{AMBER}' : '{DIM}';", prop("Engine.Stalled"))),
    ));

    // Right: position, lap, fuel.
    field(
        &mut items,
        "Pos",
        r,
        38.0,
        rw,
        2,
        "",
        Some(format!("var n = {}; return 'POSITION' + (n ? ' · ' + n + ' CARS' : '');", prop("Session.Cars"))),
        format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition")),
        84.0,
        TEXT,
        None,
    );
    line(&mut items, "RightRule", r, 156.0, rw, 1.5);
    field(
        &mut items,
        "Lap",
        r,
        168.0,
        rw,
        2,
        "",
        Some(format!(
            "var t = {}; if (t == null) return 'LAP'; var m = Math.floor(t / 60), s = Math.floor(t % 60); return 'LAP · ' + m + ':' + (s < 10 ? '0' : '') + s + ' LEFT';",
            prop("Session.TimeLeft")
        )),
        format!("var l = {}, n = {}; if (!l) return '—'; return n != null ? l + ' / ' + (l + n) : String(l);", prop("Lap"), prop("Session.LapsLeft")),
        48.0,
        TEXT,
        None,
    );
    let (tank, togo) = (prop("Fuel.LapsInTank"), prop("Fuel.LapsToGo"));
    field(
        &mut items,
        "Fuel",
        r,
        246.0,
        rw,
        2,
        "",
        Some(format!(
            "var t = {tank}, g = {togo}; if (t == null || g == null) return 'FUEL'; var s = t - g; return s >= 0 ? 'FUEL · ' + s.toFixed(1) + ' LAPS SPARE' : 'FUEL · ' + (-s).toFixed(1) + ' LAPS SHORT';"
        )),
        format!("var t = {tank}; return t == null ? '—' : t.toFixed(1) + ' LAPS';"),
        48.0,
        TEXT,
        Some(format!("var t = {tank}, g = {togo}; if (t == null || g == null) return '{TEXT}'; return t >= g ? '{TEXT}' : '{AMBER}';")),
    );

    // Along the bottom: the car's settings.
    bottom_row(
        &mut items,
        vec![
            ("TC", setting("Car.TC", 0)),
            ("TC2", setting("Car.TC2", 0)),
            ("ABS", setting("Car.ABS", 0)),
            ("BB", setting("Car.BrakeBias", 1)),
            ("MAP", setting("Car.ThrottleMap", 0)),
            ("MIX", setting("Car.FuelMix", 0)),
        ],
    );
    items
}

/// Page 2, the car: its settings, the engine with ignition and starter, warnings, pedals.
fn race_car() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 1);
    // Left: the settings, two rows of four.
    let settings = [
        ("BRAKE BIAS", setting("Car.BrakeBias", 1)),
        ("TC", setting("Car.TC", 0)),
        ("TC2", setting("Car.TC2", 0)),
        ("ABS", setting("Car.ABS", 0)),
        ("THROTTLE MAP", setting("Car.ThrottleMap", 0)),
        ("FUEL MIX", setting("Car.FuelMix", 0)),
        ("ENGINE BRAKE", setting("Car.EngineBraking", 0)),
        (
            "ARB F / R",
            format!(
                "var f = {}, r = {}; if (f == null && r == null) return '—'; return (f == null ? '—' : f) + ' / ' + (r == null ? '—' : r);",
                prop("Car.ARBFront"),
                prop("Car.ARBRear")
            ),
        ),
    ];
    for (k, (label, v)) in settings.into_iter().enumerate() {
        let (x, y) = (32.0 + (k % 4) as f64 * 150.0, if k < 4 { 40.0 } else { 186.0 });
        field(&mut items, &format!("Set{k}"), x, y, 140.0, 0, label, None, v, 60.0, TEXT, None);
    }
    line(&mut items, "SetRule", 32.0, 166.0, 590.0, 1.5);
    line(&mut items, "LineMid", 640.0, 44.0, 1.5, 268.0);

    // Right: the engine, ignition and starter, warnings, pedals.
    let (stalled, running) = (prop("Engine.Stalled"), prop("Engine.Running"));
    field(
        &mut items,
        "Engine",
        668.0,
        40.0,
        300.0,
        0,
        "ENGINE",
        None,
        format!("if ({stalled}) return 'STALLED'; if (!{running}) return 'OFF'; if ({}) return 'PIT LIMITER'; return 'RUNNING';", prop("Engine.PitLimiter")),
        52.0,
        TEXT,
        Some(format!(
            "if ({stalled}) return '{BAD_TEXT}'; if (!{running}) return '{DIM}'; if ({}) return '{AMBER}'; return '{GOOD_TEXT}';",
            prop("Engine.PitLimiter")
        )),
    );
    // They press the game's keys (iRacing: I and S by default).
    for (k, (name, label, vk, fill)) in [("Ignition", "IGNITION", 73u32, BRAND), ("Starter", "STARTER", 83u32, KEY)].into_iter().enumerate() {
        let r = [1000.0 + k as f64 * 128.0, 50.0, 120.0, 64.0];
        items.push(rect(&format!("{name}Cell"), r[0], r[1], r[2], r[3], 32.0, fill, None));
        items.push(text(&format!("{name}Label"), r[0], r[1], r[2], r[3], 18.0, "Bold", TEXT, 1, label, None, None));
        let mut b = tap(name, r, "");
        b["SimulateKey"] = json!(true);
        b["SimulatedKey"] = json!(vk);
        items.push(b);
    }
    let warnings = [
        ("WATER TEMP", "Engine.WaterTempWarning"),
        ("OIL TEMP", "Engine.OilTempWarning"),
        ("OIL PRESSURE", "Engine.OilPressureWarning"),
        ("FUEL PRESSURE", "Engine.FuelPressureWarning"),
        ("REV LIMITER", "Engine.RevLimiter"),
    ];
    let list = warnings.iter().map(|(n, p)| format!("if ({}) a.push('{n}');", prop(p))).collect::<Vec<_>>().join(" ");
    field(
        &mut items,
        "Warnings",
        668.0,
        132.0,
        580.0,
        0,
        "WARNINGS",
        None,
        format!("var a = []; {list} return a.length ? a.join(' · ') : 'ALL CLEAR';"),
        26.0,
        GOOD_TEXT,
        Some(format!("var a = []; {list} return a.length ? '{BAD_TEXT}' : '{GOOD_TEXT}';")),
    );
    for (k, (label, p, color)) in
        [("THROTTLE", "Car.Throttle", "#FF22C55E"), ("BRAKE", "Car.Brake", "#FFEF4444"), ("CLUTCH", "Car.Clutch", BLUE)].into_iter().enumerate()
    {
        let t = 210.0 + k as f64 * 34.0;
        let f = format!("var v = {}; if (v == null) v = 0; v = Math.max(0, Math.min(1, v));", prop(p));
        let (bx, bw) = (780.0, 400.0);
        items.push(text(&format!("Ped{k}Label"), 668.0, t, 110.0, 24.0, 14.0, "SemiBold", LABEL, 0, label, None, None));
        items.push(rect(&format!("Ped{k}Track"), bx, t + 9.0, bw, 6.0, 3.0, "#FF1D2129", None));
        let mut bar = rect(&format!("Ped{k}Bar"), bx, t + 9.0, bw, 6.0, 3.0, color, None);
        bar["Bindings"] = json!({ "Width": js(format!("{f} return v * {bw};")) });
        items.push(bar);
        items.push(text(&format!("Ped{k}"), 1190.0, t, 58.0, 24.0, 18.0, "Bold", TEXT, 2, "", Some(format!("{f} return Math.round(v * 100) + '%';")), None));
    }
    bottom_row(
        &mut items,
        vec![
            (
                "SPEED",
                format!(
                    "var k = {}, m = {}; if (k == null) return '—'; return {} ? Math.round(m) + '' : Math.round(k) + '';",
                    prop("Car.SpeedKmh"),
                    prop("Car.SpeedMph"),
                    prop("Imperial")
                ),
            ),
            ("RPM", format!("var r = {}; return r == null ? '—' : String(Math.round(r));", prop("Car.Rpm"))),
            ("STEERING", format!("var s = {}; return s == null ? '—' : Math.round(s * 57.3) + '°';", prop("Car.Steering"))),
            ("LAT G", num(&prop("Car.LatG"), 2)),
            ("LONG G", num(&prop("Car.LongG"), 2)),
        ],
    );
    items
}

/// Page 3, tyres: each tyre's tread across it (coloured cold, right, warm, hot), its pressure,
/// wear and brake; the compound and the conditions in the middle.
fn race_tyres() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 2);
    column_lines(&mut items);
    line(&mut items, "TyreRuleL", COL_L.0, 172.0, COL_L.1, 1.5);
    line(&mut items, "TyreRuleR", COL_R.0, 172.0, COL_R.1, 1.5);
    let heat = |v: &str| {
        format!(
            "var v = {v}; var o = {} || 85; if (v == null) return '{DIM}'; return v < o - 20 ? '#FF60A5FA' : v < o + 8 ? '{GOOD_TEXT}' : v < o + 18 ? '{AMBER}' : '{BAD_TEXT}';",
            prop("Tyre.Optimal")
        )
    };
    for (i, (c, label)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let (x, w) = if i % 2 == 0 { COL_L } else { COL_R };
        let t = if i < 2 { 38.0 } else { 184.0 };
        let align = if i % 2 == 0 { 0 } else { 2 };
        items.push(text(&format!("T{c}Label"), x, t, w, 18.0, 14.0, "SemiBold", LABEL, align, label, None, None));
        // The tread across the tyre, outside to inside.
        for (k, z) in ["L", "M", "R"].iter().enumerate() {
            let v = prop(&format!("Tyre.{c}.Temp{z}"));
            let zw = w / 3.0;
            items.push(text(
                &format!("T{c}{z}"),
                x + k as f64 * zw,
                t + 18.0,
                zw,
                66.0,
                56.0,
                "Bold",
                TEXT,
                1,
                "",
                Some(format!("var v = {v}; return v == null ? '—' : String(Math.round(v));")),
                Some(heat(&v)),
            ));
        }
        items.push(text(
            &format!("T{c}More"),
            x,
            t + 88.0,
            w,
            28.0,
            19.0,
            "SemiBold",
            DIM,
            align,
            "",
            Some(format!(
                "var p = {}, w = {}, b = {}; var a = []; if (p != null) a.push({} ? (p * 0.145038).toFixed(1) + ' PSI' : Math.round(p) + ' KPA'); if (w != null) a.push(Math.round(w) + '% TREAD'); if (b != null) a.push(Math.round(b) + '° BRAKE'); return a.join('  ·  ');",
                prop(&format!("Tyre.{c}.Pressure")),
                prop(&format!("Tyre.{c}.Wear")),
                prop(&format!("Tyre.{c}.Brake")),
                prop("Imperial")
            )),
            None,
        ));
    }
    // Middle: the compound and the conditions.
    let (m, mw) = COL_M;
    field(
        &mut items,
        "Compound",
        m,
        38.0,
        mw,
        1,
        "",
        Some(format!("var o = {}; return ({} ? 'LIVE' : 'AT THE LAST STOP') + (o ? ' · IDEAL ' + o + '°' : '');", prop("Tyre.Optimal"), prop("Tyre.Live"))),
        format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Pit.Compound")),
        64.0,
        TEXT,
        None,
    );
    field(
        &mut items,
        "Surface",
        m,
        150.0,
        mw,
        1,
        "TRACK",
        None,
        format!(
            "var v = {}; var n = ['—','DRY','MOSTLY DRY','VERY LIGHTLY WET','LIGHTLY WET','MODERATELY WET','VERY WET','EXTREMELY WET']; return v == null ? '—' : (n[v] || String(v));",
            prop("Weather.Wetness")
        ),
        34.0,
        TEXT,
        None,
    );
    items.push(text(
        "Conditions",
        m,
        222.0,
        mw,
        32.0,
        22.0,
        "SemiBold",
        DIM,
        1,
        "",
        Some(format!(
            "var t = {}, a = {}, r = {}; var s = []; if (t != null) s.push('TRACK ' + Math.round(t) + '°'); if (a != null) s.push('AIR ' + Math.round(a) + '°'); if (r) s.push('RAIN ' + Math.round(r) + '%'); return s.join('  ·  ');",
            prop("Weather.TrackTemp"),
            prop("Weather.AirTemp"),
            prop("Weather.Rain")
        )),
        None,
    ));
    bottom_row(
        &mut items,
        vec![
            ("TRACK", format!("var n = {}; return n ? String(n).toUpperCase() : '—';", prop("Track.Name"))),
            ("CORNER", format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Track.Corner"))),
        ],
    );
    items
}

/// Page 4, strategy: fuel, the finish and the stop.
fn race_strategy() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 3);
    column_lines(&mut items);
    let (l, lw) = COL_L;
    let (m, mw) = COL_M;
    let (r, rw) = COL_R;
    let v = |p: &str| format!("var v = {}; return v == null ? '—' : {};", prop(p), vol("v"));
    // Left: what is in the tank and how far it goes.
    field(
        &mut items,
        "Fuel",
        l,
        38.0,
        lw,
        0,
        "",
        Some(format!("var c = {}; return 'FUEL' + (c ? ' · ' + {} + ' TANK' : '');", prop("Fuel.Capacity"), vol("c"))),
        v("Fuel.Level"),
        84.0,
        TEXT,
        None,
    );
    line(&mut items, "LeftRule", l, 156.0, lw, 1.5);
    let half = (lw - 12.0) / 2.0;
    field(&mut items, "InTank", l, 168.0, half, 0, "LAPS OF FUEL", None, num(&prop("Fuel.LapsInTank"), 1), 48.0, TEXT, None);
    field(&mut items, "ToGo", l + half + 12.0, 168.0, half, 0, "LAPS TO GO", None, num(&prop("Fuel.LapsToGo"), 1), 48.0, TEXT, None);
    field(&mut items, "PerLap", l, 246.0, half, 0, "PER LAP", None, v("Fuel.PerLap"), 48.0, TEXT, None);
    field(&mut items, "Target", l + half + 12.0, 246.0, half, 0, "TARGET", None, v("Fuel.TargetPerLap"), 48.0, TEXT, None);

    // Middle: at the finish, and the plan.
    let fin = prop("Fuel.AtFinish");
    field(
        &mut items,
        "AtFinish",
        m,
        38.0,
        mw,
        1,
        "AT THE FINISH",
        None,
        format!("var v = {fin}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", vol("Math.abs(v)")),
        84.0,
        TEXT,
        Some(format!("var v = {fin}; return v == null ? '{TEXT}' : v >= 0 ? '{GOOD_TEXT}' : '{BAD_TEXT}';")),
    );
    let plan = [
        ("ADD AT THE STOP", format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'NONE' : '+' + {});", prop("Fuel.ToAdd"), vol("v"))),
        (
            "STOPS · WINDOW",
            format!(
                "var s = {}, a = {}, b = {}; if (s == null) return '—'; return s + (a ? '  ·  LAP ' + a + (b ? '–' + b : '') : '');",
                prop("Fuel.Stops"),
                prop("Fuel.WindowOpensLap"),
                prop("Fuel.WindowClosesLap")
            ),
        ),
    ];
    for (k, (label, val)) in plan.into_iter().enumerate() {
        field(&mut items, &format!("Plan{k}"), m, 168.0 + k as f64 * 78.0, mw, 1, label, None, val, 44.0, TEXT, None);
    }

    // Right: the next stop as set up.
    field(
        &mut items,
        "Stop",
        r,
        38.0,
        rw,
        2,
        "NEXT STOP",
        None,
        format!(
            "if ({}) return 'AUTO'; var v = {}; if (!{} || v == null) return 'NO FUEL'; return '+' + {};",
            prop("Pit.AutoFuel"),
            prop("Pit.FuelAdd"),
            prop("Pit.FuelOn"),
            vol("v")
        ),
        84.0,
        TEXT,
        None,
    );
    line(&mut items, "RightRule", r, 156.0, rw, 1.5);
    let tyres = ["LF", "RF", "LR", "RR"].iter().map(|c| format!("if ({}) t.push('{c}');", prop(&format!("Pit.Tyre{c}")))).collect::<Vec<_>>().join(" ");
    field(
        &mut items,
        "StopTyres",
        r,
        168.0,
        rw,
        2,
        "",
        Some(format!("var c = {}; return 'TYRES' + (c ? ' · ' + String(c).toUpperCase() : '');", prop("Pit.Compound"))),
        format!("var t = []; {tyres} return t.length == 4 ? 'ALL FOUR' : t.length ? t.join(' ') : 'NONE';"),
        48.0,
        TEXT,
        None,
    );
    field(
        &mut items,
        "StopMore",
        r,
        246.0,
        rw,
        2,
        "ALSO",
        None,
        format!(
            "var a = []; if ({}) a.push('TEAR-OFF'); if ({}) a.push('FAST REPAIR'); var r = {}; if (r) a.push(Math.round(r) + 's REPAIRS'); return a.length ? a.join(' · ') : '—';",
            prop("Pit.TearOff"),
            prop("Pit.FastRepair"),
            prop("Pit.RepairTime")
        ),
        30.0,
        TEXT,
        None,
    );
    bottom_row(
        &mut items,
        vec![
            ("FUEL LAST LAP", v("Fuel.LastLap")),
            ("PER HOUR", v("Fuel.UsePerHour")),
            ("TO LEADER", format!("var g = {}; return g == null ? '—' : g.toFixed(1) + 's';", prop("Gap.ToLeader"))),
            ("INCIDENTS", format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents"))),
        ],
    );
    items
}

// ---------------------------------------------------------------------------------------
// The pit stop dashboard.

fn pit_items() -> Vec<Value> {
    let mut items = vec![rect("Background", 0.0, 0.0, W, H, 0.0, BG, None)];
    // What the last press did, across the top.
    cell(
        &mut items,
        "Message",
        [4.0, 4.0, W - 8.0, 40.0],
        "",
        Cell {
            value: Some(format!(
                "if (!{}) return 'APEX OVERLAYS IS NOT RUNNING'; var m = {}; return m ? String(m).toUpperCase() : 'PIT STOP · READY';",
                prop("Connected"),
                prop("Pit.Message")
            )),
            size: 22.0,
            align: 1,
            ..Default::default()
        },
    );
    let y0 = 48.0;
    // Fuel.
    let (fx, fw) = (4.0, 500.0);
    let f = split(fx, fw, 4);
    key(&mut items, "FuelLess", [f[0].0, y0, f[0].1, 100.0], "−", None, "fuelRemove", None);
    cell(
        &mut items,
        "FuelSet",
        [f[1].0, y0, f[1].1 * 2.0 + GAP, 100.0],
        "FUEL TO ADD",
        Cell {
            value: Some(format!(
                "if ({}) return 'AUTO'; var v = {}; if (!{} || v == null) return 'NONE'; return '+' + {};",
                prop("Pit.AutoFuel"),
                prop("Pit.FuelAdd"),
                prop("Pit.FuelOn"),
                vol("v")
            )),
            size: 52.0,
            align: 1,
            ..Default::default()
        },
    );
    key(&mut items, "FuelMore", [f[3].0, y0, f[3].1, 100.0], "+", None, "fuelAdd", None);
    for n in ["FuelLessValue", "FuelMoreValue"] {
        if let Some(v) = items.iter_mut().find(|i| i["Name"] == n) {
            v["FontSize"] = json!(48.0);
        }
    }
    // The tank now and after the stop.
    let tank = [fx, y0 + 104.0, fw, 64.0];
    cell(
        &mut items,
        "Tank",
        tank,
        "",
        Cell {
            label_js: Some(format!(
                "var l = {}, a = {}, n = {}; if (l == null) return 'TANK'; var s = 'TANK ' + {} + '  →  ' + {}; if (n != null) s += '   ·   FINISH NEEDS +' + {}; return s;",
                prop("Fuel.Level"),
                prop("Pit.FuelAfterStop"),
                prop("Fuel.ToAdd"),
                vol("l"),
                vol("a"),
                vol("n")
            )),
            ..Default::default()
        },
    );
    let (bx, bw) = (fx + 12.0, fw - 24.0);
    let share =
        |p: &str| format!("var c = {}, v = {}; if (!c || v == null) return 0; return Math.max(0, Math.min(1, v / c)) * {bw};", prop("Fuel.Capacity"), prop(p));
    items.push(rect("TankTrack", bx, tank[1] + 34.0, bw, 14.0, 4.0, "#FF1D2129", None));
    for (n, p, c) in [("TankAfter", "Pit.FuelAfterStop", GOOD), ("TankNow", "Fuel.Level", "#FFE5E7EB")] {
        let mut r = rect(n, bx, tank[1] + 34.0, bw, 14.0, 4.0, c, None);
        r["Bindings"] = json!({ "Width": js(share(p)) });
        items.push(r);
    }
    let half = split(fx, fw, 2);
    let y2 = y0 + 172.0;
    key(&mut items, "FuelPlan", [half[0].0, y2, half[0].1, 84.0], "TO THE FINISH", None, "fuelPlan", None);
    if let Some(v) = items.iter_mut().find(|i| i["Name"] == "FuelPlanCell") {
        v["BackgroundColor"] = json!(BRAND);
    }
    key(&mut items, "FuelFull", [half[1].0, y2, half[1].1, 84.0], "FILL UP", None, "fuelFull", None);
    let y3 = y2 + 88.0;
    key(&mut items, "Clear", [half[0].0, y3, half[0].1, H - 4.0 - y3], "CLEAR ALL", None, "pitClear", None);
    cell(
        &mut items,
        "Calc",
        [half[1].0, y3, half[1].1, H - 4.0 - y3],
        "LAPS OF FUEL · TO GO",
        Cell {
            value: Some(format!(
                "var a = {}, b = {}; return (a == null ? '—' : a.toFixed(1)) + ' / ' + (b == null ? '—' : b.toFixed(1));",
                prop("Fuel.LapsInTank"),
                prop("Fuel.LapsToGo")
            )),
            size: 32.0,
            ..Default::default()
        },
    );
    // Service: what is done at the stop besides fuel and tyres.
    let (sx, sw) = (508.0, 248.0);
    let sh = (H - 4.0 - y0 - 3.0 * GAP) / 4.0;
    for (k, (name, label, action, p)) in [
        ("Refuel", "REFUEL", "fuelToggle", "Pit.FuelOn"),
        ("AutoFuel", "AUTO FUEL", "autoFuelToggle", "Pit.AutoFuel"),
        ("Tearoff", "TEAR-OFF", "tearoffToggle", "Pit.TearOff"),
        ("FastRepair", "FAST REPAIR", "fastRepairToggle", "Pit.FastRepair"),
    ]
    .iter()
    .enumerate()
    {
        let on = prop(p);
        key(&mut items, name, [sx, y0 + k as f64 * (sh + GAP), sw, sh], label, Some(format!("return {on} ? 'ON' : 'OFF';")), action, Some(on));
    }
    // Tyres: each one (lit when it is changed, with its pressure), then the groups, the
    // pressures and the compound.
    let (tx, tw) = (760.0, 516.0);
    let tc = split(tx, tw, 2);
    for (i, (c, label)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let (x, w) = tc[i % 2];
        let on = prop(&format!("Pit.Tyre{c}"));
        key(
            &mut items,
            &format!("Tyre{c}"),
            [x, y0 + (i / 2) as f64 * 104.0, w, 100.0],
            label,
            Some(format!(
                "var p = {}; if (p == null) return '—'; return {} ? (p * 0.145038).toFixed(1) + ' PSI' : Math.round(p) + ' KPA';",
                prop(&format!("Pit.Pressure{c}")),
                prop("Imperial")
            )),
            &format!("tyre{c}"),
            Some(on),
        );
        if let Some(v) = items.iter_mut().find(|v| v["Name"] == format!("Tyre{c}Value")) {
            v["FontSize"] = json!(40.0);
        }
    }
    let y4 = y0 + 208.0;
    for ((x, w), (name, label, action)) in
        split(tx, tw, 3).into_iter().zip([("TyresAll", "ALL FOUR", "tyresAll"), ("TyresFront", "FRONTS", "tyresFront"), ("TyresRear", "REARS", "tyresRear")])
    {
        key(&mut items, name, [x, y4, w, 66.0], label, None, action, None);
    }
    let y5 = y4 + 70.0;
    let p3 = split(tx, tw, 3);
    key(&mut items, "PressureDown", [p3[0].0, y5, p3[0].1, H - 4.0 - y5], "− PRESSURE", None, "pressureDown", None);
    key(&mut items, "PressureUp", [p3[1].0, y5, p3[1].1, H - 4.0 - y5], "+ PRESSURE", None, "pressureUp", None);
    key(
        &mut items,
        "CompoundNext",
        [p3[2].0, y5, p3[2].1, H - 4.0 - y5],
        "COMPOUND ›",
        Some(format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Pit.Compound"))),
        "compoundNext",
        None,
    );
    items
}

/// A dashboard file (.djson) round its pages: (name, id, items).
fn wrap(id: &str, pages: Vec<(&str, &str, Vec<Value>)>, meta: Value) -> Value {
    let screens: Vec<Value> = pages
        .into_iter()
        .map(|(name, screen_id, items)| {
            json!({
                "RenderingSkip": 0,
                "Name": name,
                "InGameScreen": true,
                "IdleScreen": true,
                "PitScreen": false,
                "ScreenId": screen_id,
                "AllowOverlays": true,
                "IsForegroundLayer": false,
                "IsOverlayLayer": false,
                "OverlayTriggerExpression": { "Expression": "" },
                "ScreenEnabledExpression": { "Expression": "" },
                "OverlayMaxDuration": 0,
                "OverlayMinDuration": 0,
                "IsBackgroundLayer": false,
                "BackgroundColor": BG,
                "Items": items,
                "MinimumRefreshIntervalMS": 0.0,
            })
        })
        .collect();
    json!({
        "DashboardDebugManager": {},
        "Version": 2,
        "Id": id,
        "BaseHeight": H,
        "BaseWidth": W,
        "BackgroundColor": BG,
        "Screens": screens,
        "SnapToGrid": true,
        "HideLabels": true,
        "ShowForeground": true,
        "ForegroundOpacity": 100.0,
        "ShowBackground": true,
        "BackgroundOpacity": 100.0,
        "ShowBoundingRectangles": false,
        "GridSize": 5,
        "Images": [],
        "Metadata": meta,
        "ShowOnScreenControls": true,
        "IsOverlay": false,
        "EnableClickThroughOverlay": true,
        "EnableOnDashboardMessaging": true,
        "UseStrictJSIsolation": false,
        "UseStrictJSIsolationWarning": true,
    })
}

fn meta(title: &str, description: &str, screens: usize) -> Value {
    let all: Vec<usize> = (0..screens).collect();
    json!({
        "ScreenCount": screens as f64,
        "InGameScreensIndexs": all,
        "IdleScreensIndexs": all,
        "MainPreviewIndex": 0,
        "IsOverlay": false,
        "OverlaySizeWarning": false,
        "MetadataVersion": 2.0,
        "EnableOnDashboardMessaging": true,
        "PitScreensIndexs": [],
        "SimHubVersion": "9.10.15",
        "Width": W,
        "Height": H,
        "Title": title,
        "Author": "Apex Labs",
        "Category": "Apex Overlays",
        "Description": description,
        "DashboardVersion": "2.0",
    })
}

/// Every dashboard: (name, .djson, .djson.metadata, preview picture).
pub fn dashboards() -> Vec<(&'static str, Value, Value, &'static [u8])> {
    let pit_meta = meta(PIT, "Set up your next iRacing pit stop from a wheel or dash screen: fuel, tyres, pressures, compound, tear-off, fast repair and auto fuel, with the fuel calculator's numbers. Needs the Apex Overlays plugin.", 1);
    let race_meta = meta(
        RACE,
        "Three pages (tap the tabs for the next): Drive (shift lights, gear, speed, pedals, brake bias / TC / ABS, delta, position, lap times, the cars ahead and behind, fuel), Car (each tyre's temperature, pressure, wear and brake, pedals, settings, engine and weather) and Strategy (fuel in full, the next stop, gaps and the session). Needs the Apex Overlays plugin.",
        4,
    );
    vec![
        (
            PIT,
            wrap("5e0a1c9d-3b7f-4d2a-8c61-9f0e1d2c3b4a", vec![("Pit stop", "a7c3e8f0-6d1b-4f2e-9a55-0c1d2e3f4a5b", pit_items())], pit_meta.clone()),
            pit_meta,
            include_bytes!("../../../data/simhub/pit.png"),
        ),
        (
            RACE,
            wrap(
                "8b2d4e6f-1a3c-4e5d-9f70-2b4c6d8e0f1a",
                vec![
                    ("Drive", "c4d5e6f7-8091-4a2b-bc3d-4e5f60718293", race_drive()),
                    ("Car", "d5e6f708-91a2-4b3c-8d4e-5f6071829304", race_car()),
                    ("Tyres", "f7081920-b3c4-4d5e-8f60-718293041526", race_tyres()),
                    ("Strategy", "e6f70819-a2b3-4c4d-9e5f-607182930415", race_strategy()),
                ],
                race_meta.clone(),
            ),
            race_meta,
            include_bytes!("../../../data/simhub/race.png"),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
        out.push(v);
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }

    #[test]
    fn buttons_run_real_actions_and_text_reads_real_properties() {
        let props = crate::simhub::properties();
        for (name, d, _, png) in dashboards() {
            assert!(png.starts_with(b"\x89PNG"), "{name}");
            let mut all = vec![];
            walk(&d, &mut all);
            let actions: Vec<&str> = all.iter().filter_map(|v| v.get("TriggerAction")?.as_str()).collect();
            for a in actions.iter().filter(|a| **a != "None") {
                assert!(crate::engine::pitcontrol::is_pit_action(a.strip_prefix("ApexOverlays.").unwrap()), "{a}");
            }
            if name == PIT {
                // Every pit action has a button (the oval sides aside).
                for (id, _, _) in crate::engine::pitcontrol::ACTIONS {
                    assert!(matches!(*id, "tyresLeft" | "tyresRight") || actions.contains(&format!("ApexOverlays.{id}").as_str()), "{id}");
                }
            }
            let text = d.to_string();
            for p in text.split("$prop('ApexOverlays.").skip(1).map(|s| s.split('\'').next().unwrap()) {
                assert!(props.iter().any(|x| x == p), "{name}: {p}");
            }
            for screen in d["Screens"].as_array().unwrap() {
                let items = screen["Items"].as_array().unwrap();
                let mut names: Vec<&str> = items.iter().map(|i| i["Name"].as_str().unwrap()).collect();
                let n = names.len();
                names.sort();
                names.dedup();
                assert_eq!(names.len(), n, "{name}: names used twice");
                for i in items {
                    let (l, t, w, h) = (i["Left"].as_f64().unwrap(), i["Top"].as_f64().unwrap(), i["Width"].as_f64().unwrap(), i["Height"].as_f64().unwrap());
                    // Glows reach a little past what they surround.
                    let slack = if i["Name"].as_str().unwrap().contains("Glow") { 10.0 } else { 0.0 };
                    assert!(l >= -slack && t >= -slack && l + w <= W + slack && t + h <= H + slack, "{name}: {}", i["Name"]);
                }
            }
        }
    }
}

#[cfg(test)]
mod dump {
    /// Writes the dashboards for checking outside (`APEX_DASH_OUT=dir cargo test dump_dashboards`).
    #[test]
    fn dump_dashboards() {
        if let Ok(dir) = std::env::var("APEX_DASH_OUT") {
            for (name, d, _, _) in super::dashboards() {
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}.djson")), d.to_string()).unwrap();
            }
        }
    }
}
