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
const BAD: &str = "#FFD32F45";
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

/// A key that presses a key on the PC (SimHub sends it to the game, which must have the
/// focus): `vk` is the Windows key code (I = 73, S = 83).
fn key_press(items: &mut Vec<Value>, name: &str, r: [f64; 4], label: &str, fill: &'static str, vk: u32) {
    cell(items, name, r, "", Cell { value: Some(format!("return '{label}';")), size: 22.0, align: 1, fill: Some(fill), ..Default::default() });
    let mut b = tap(name, r, "");
    b["SimulateKey"] = json!(true);
    b["SimulatedKey"] = json!(vk);
    items.push(b);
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

/// JavaScript: green, red or the usual cell, by the sign of `v` (above `edge`: `pos`).
fn by_sign(v: &str, edge: f64, pos: &str, neg: &str) -> String {
    format!("var x = {v}; if (x == null) return '{CELL}'; return x > {edge} ? '{pos}' : x < -{edge} ? '{neg}' : '{CELL}';")
}

// ---------------------------------------------------------------------------------------
// The race dashboard.

const PAGES: [&str; 4] = ["DRIVE", "CAR", "TYRES", "STRATEGY"];
/// The page key, bottom right on every page: a tap goes to the next page.
const NAV: [f64; 4] = [1160.0, 330.0, 116.0, 64.0];
/// The grid under the shift lights.
const TOP: f64 = 26.0;

/// What every race page has: shift lights along the top, the flag under them, the page key
/// (at `nav`).
fn race_frame(items: &mut Vec<Value>, page: usize, nav: [f64; 4]) {
    items.push(rect("Background", 0.0, 0.0, W, H, 0.0, BG, None));
    // Shift lights from the app's revs and the car's shift point: green, yellow, red, all
    // blue at the shift point.
    let rpm = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    let n = 24;
    for (i, (x, w)) in split(4.0, W - 8.0, n).into_iter().enumerate() {
        let at = 0.78 + 0.21 * i as f64 / (n - 1) as f64;
        let color = if i < 8 {
            "#FF22C55E"
        } else if i < 16 {
            "#FFFACC15"
        } else {
            "#FFEF4444"
        };
        items.push(rect(
            &format!("Shift{i}"),
            x,
            4.0,
            w,
            14.0,
            3.0,
            "#FF14171C",
            Some(format!("{rpm} if (f >= 1) return '{BLUE}'; return f >= {at:.4} ? '{color}' : '#FF14171C';")),
        ));
    }
    // The flag out: a line under the lights.
    let flag = format!(
        "if ({}) return '#FFFACC15'; if ({}) return '{BLUE}'; if ({}) return '#FFFFFFFF'; if ({}) return '#FFB0B8C4'; return '#00000000';",
        core("Flag_Yellow"),
        core("Flag_Blue"),
        core("Flag_White"),
        core("Flag_Checkered")
    );
    items.push(rect("Flag", 4.0, 20.0, W - 8.0, 3.0, 1.5, "#00000000", Some(flag)));
    // The page key.
    let [l, t, w, h] = nav;
    items.push(rect("PageCell", l, t, w, h, 6.0, KEY, None));
    items.push(text("PageLabel", l + 12.0, t + 6.0, w - 24.0, 18.0, 13.0, "SemiBold", LABEL, 0, &format!("{} / {}", page + 1, PAGES.len()), None, None));
    items.push(text("PageName", l + 12.0, t + 24.0, w - 24.0, h - 28.0, 19.0, "Bold", TEXT, 0, &format!("{} ›", PAGES[(page + 1) % PAGES.len()]), None, None));
    let mut next = tap("NextPage", nav, "");
    next["Behavior"] = json!({ "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Behaviors.Buttons.NextScreenBehavior, SimHub.Plugins" });
    items.push(next);
}

/// Rows down a column from TOP: their tops for these heights.
fn rows(heights: &[f64]) -> Vec<f64> {
    let mut y = TOP;
    heights
        .iter()
        .map(|h| {
            let t = y;
            y += h + GAP;
            t
        })
        .collect()
}

/// Page 1, driving.
fn race_drive() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 0, NAV);
    let hs = [80.0, 70.0, 70.0, 70.0, 64.0];
    let ys = rows(&hs);
    let left = split(4.0, 400.0, 2);
    let right = split(876.0, 400.0, 2);
    let at = |col: (f64, f64), row: usize| [col.0, ys[row], col.1, hs[row]];

    // Left: position and lap, lap times, the cars round you, incidents and stint.
    cell(
        &mut items,
        "Pos",
        at(left[0], 0),
        "POSITION",
        Cell {
            value: Some(format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition"))),
            size: 44.0,
            fill: Some(BRAND),
            label_color: Some(LABEL_ON),
            ..Default::default()
        },
    );
    cell(
        &mut items,
        "Lap",
        at(left[1], 0),
        "LAP",
        Cell {
            value: Some(format!(
                "var l = {}, n = {}; if (!l) return '—'; return n != null ? l + ' / ' + (l + n) : String(l);",
                prop("Lap"),
                prop("Session.LapsLeft")
            )),
            size: 44.0,
            ..Default::default()
        },
    );
    cell(&mut items, "Last", at(left[0], 1), "LAST LAP", Cell { value: Some(laptime(&prop("Lap.Last"))), size: 32.0, ..Default::default() });
    cell(
        &mut items,
        "Best",
        at(left[1], 1),
        "BEST LAP",
        Cell { value: Some(laptime(&prop("Lap.Best"))), size: 32.0, color: Some(PURPLE), ..Default::default() },
    );
    cell(&mut items, "Pred", at(left[0], 2), "PREDICTED", Cell { value: Some(laptime(&prop("Delta.PredictedLap"))), size: 32.0, ..Default::default() });
    let vs = prop("Delta.AllTimeBest");
    cell(
        &mut items,
        "VsEver",
        at(left[1], 2),
        "VS BEST EVER",
        Cell {
            value: Some(format!("var x = {vs}; if (x == null) return '—'; return (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(3);")),
            size: 32.0,
            fill_js: Some(by_sign(&vs, 0.02, BAD, GOOD)),
            ..Default::default()
        },
    );
    for (k, (side, sign)) in [("Ahead", "−"), ("Behind", "+")].iter().enumerate() {
        let good = if k == 0 { "tr < 0" } else { "tr > 0" };
        cell(
            &mut items,
            side,
            at(left[k], 3),
            "",
            Cell {
                label_js: Some(format!(
                    "var n = {}, p = {}; if (!n) return '{}'; return (p ? 'P' + p + '  ' : '') + String(n).toUpperCase();",
                    prop(&format!("Gap.{side}Name")),
                    prop(&format!("Gap.{side}Position")),
                    side.to_uppercase()
                )),
                value: Some(format!("var g = {}; return g == null ? '—' : '{sign}' + g.toFixed(1);", prop(&format!("Gap.{side}")))),
                size: 32.0,
                color_js: Some(format!(
                    "var tr = {}; if (tr == null) return '{TEXT}'; return ({good}) ? '{GOOD_TEXT}' : '{BAD_TEXT}';",
                    prop(&format!("Gap.{side}Trend"))
                )),
                ..Default::default()
            },
        );
    }
    cell(
        &mut items,
        "Inc",
        at(left[0], 4),
        "INCIDENTS",
        Cell { value: Some(format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents"))), size: 30.0, ..Default::default() },
    );
    cell(&mut items, "Stint", at(left[1], 4), "STINT LAP", Cell { value: Some(num(&prop("Lap.Stint"), 0)), size: 30.0, ..Default::default() });

    // Centre: the gear with speed, revs and pedals; the delta; the car's settings.
    let (cx, cw) = (408.0, 464.0);
    let gear = [cx, TOP, cw, 230.0];
    items.push(rect("GearCell", gear[0], gear[1], gear[2], gear[3], 6.0, CELL, None));
    let zone = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    let engine = format!(
        "if ({}) return 'STALLED'; if (!{}) return 'ENGINE OFF'; if ({}) return 'PIT LIMITER'; return '';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    items.push(text("EngineState", cx + 12.0, TOP + 6.0, 200.0, 18.0, 13.0, "SemiBold", AMBER, 0, "", Some(engine), None));
    items.push(text(
        "RpmText",
        cx + cw - 212.0,
        TOP + 6.0,
        200.0,
        18.0,
        13.0,
        "SemiBold",
        LABEL,
        2,
        "",
        Some(format!("var r = {}; return r ? Math.round(r) + ' RPM' : '';", prop("Car.Rpm"))),
        None,
    ));
    items.push(text(
        "Gear",
        cx + 60.0,
        TOP + 10.0,
        cw - 120.0,
        170.0,
        168.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("var g = {}; if (g == null) return '–'; return g < 0 ? 'R' : g == 0 ? 'N' : String(g);", prop("Car.Gear"))),
        Some(format!("{zone} return f >= 1 ? '#FF7FB2FF' : '{TEXT}';")),
    ));
    items.push(text(
        "Speed",
        cx + 60.0,
        TOP + 172.0,
        cw - 120.0,
        34.0,
        28.0,
        "SemiBold",
        DIM,
        1,
        "",
        Some(format!(
            "var k = {}, m = {}; if (k == null) return ''; return {} ? Math.round(m) + ' MPH' : Math.round(k) + ' KM/H';",
            prop("Car.SpeedKmh"),
            prop("Car.SpeedMph"),
            prop("Imperial")
        )),
        None,
    ));
    // Revs: a bar along the bottom of the cell, in the colour of the shift lights.
    let bar_w = cw - 24.0;
    items.push(rect("RpmTrack", cx + 12.0, TOP + 214.0, bar_w, 6.0, 3.0, "#FF1D2129", None));
    let mut rpm_bar = rect(
        "RpmBar",
        cx + 12.0,
        TOP + 214.0,
        bar_w,
        6.0,
        3.0,
        "#FF22C55E",
        Some(format!("{zone} return f >= 1 ? '{BLUE}' : f >= 0.95 ? '#FFEF4444' : f >= 0.88 ? '#FFFACC15' : '#FF22C55E';")),
    );
    rpm_bar["Bindings"]["Width"] =
        js(format!("var r = {} || 0, red = {} || 8000; return Math.max(0, Math.min(1, r / red)) * {bar_w};", prop("Car.Rpm"), prop("Car.RedlineRpm")));
    items.push(rpm_bar);
    // Pedals: brake left, throttle right, filling from the bottom.
    let (pt, ph) = (TOP + 30.0, 172.0);
    for (name, p, color, l) in [("Brake", "Car.Brake", "#FFEF4444", cx + 14.0), ("Throttle", "Car.Throttle", "#FF22C55E", cx + cw - 24.0)] {
        items.push(rect(&format!("{name}Track"), l, pt, 10.0, ph, 5.0, "#FF1D2129", None));
        let f = format!("var v = {}; if (v == null) v = 0; var f = Math.max(0, Math.min(1, v));", prop(p));
        let mut bar = rect(&format!("{name}Bar"), l, pt, 10.0, ph, 5.0, color, None);
        bar["Bindings"] = json!({ "Height": js(format!("{f} return f * {ph};")), "Top": js(format!("{f} return {pt} + (1 - f) * {ph};")) });
        items.push(bar);
    }
    // Delta to your best this session: the cell fills green or red.
    let d = format!("(function() {{ var d = {}; return d == null ? {} : d; }})()", prop("Delta.SessionBest"), prop("Delta.Game"));
    cell(
        &mut items,
        "Delta",
        [cx, TOP + 234.0, cw, 66.0],
        "DELTA · SESSION BEST",
        Cell {
            value: Some(format!("var x = {d}; if (x == null) return '—'; return (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(3);")),
            size: 40.0,
            align: 2,
            fill_js: Some(by_sign(&d, 0.02, BAD, GOOD)),
            label_color: Some(LABEL_ON),
            ..Default::default()
        },
    );
    if let Some(v) = items.iter_mut().find(|i| i["Name"] == "DeltaValue") {
        v["Top"] = json!(TOP + 234.0);
        v["Height"] = json!(66.0);
    }
    // The car's settings.
    let settings = [
        ("BB", setting("Car.BrakeBias", 1)),
        ("TC", setting("Car.TC", 0)),
        ("TC2", setting("Car.TC2", 0)),
        ("ABS", setting("Car.ABS", 0)),
        ("MAP", setting("Car.ThrottleMap", 0)),
        ("MIX", setting("Car.FuelMix", 0)),
    ];
    for ((x, w), (label, v)) in split(cx, cw, 6).into_iter().zip(settings) {
        cell(&mut items, &format!("Set{label}"), [x, TOP + 304.0, w, 64.0], label, Cell { value: Some(v), size: 30.0, ..Default::default() });
    }

    // Right: fuel, then the session and where you are on the lap.
    cell(
        &mut items,
        "Fuel",
        at(right[0], 0),
        "FUEL",
        Cell { value: Some(format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.Level"), vol("v"))), size: 40.0, ..Default::default() },
    );
    cell(&mut items, "FuelLaps", at(right[1], 0), "LAPS OF FUEL", Cell { value: Some(num(&prop("Fuel.LapsInTank"), 1)), size: 40.0, ..Default::default() });
    cell(
        &mut items,
        "PerLap",
        at(right[0], 1),
        "PER LAP",
        Cell { value: Some(format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v"))), size: 32.0, ..Default::default() },
    );
    let fin = prop("Fuel.AtFinish");
    cell(
        &mut items,
        "AtFinish",
        at(right[1], 1),
        "AT THE FINISH",
        Cell {
            value: Some(format!("var v = {fin}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", vol("Math.abs(v)"))),
            size: 32.0,
            fill_js: Some(format!("var v = {fin}; return v == null ? '{CELL}' : v >= 0 ? '{GOOD}' : '{BAD}';")),
            label_color: Some(LABEL_ON),
            ..Default::default()
        },
    );
    cell(
        &mut items,
        "ToAdd",
        at(right[0], 2),
        "ADD AT THE STOP",
        Cell {
            value: Some(format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'none' : '+' + {});", prop("Fuel.ToAdd"), vol("v"))),
            size: 32.0,
            ..Default::default()
        },
    );
    let this = prop("Fuel.ThisLapDelta");
    cell(
        &mut items,
        "ThisLap",
        at(right[1], 2),
        "THIS LAP",
        Cell {
            value: Some(format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.ThisLapUsed"), vol("v"))),
            size: 32.0,
            color_js: Some(format!("var d = {this}; return d == null ? '{TEXT}' : d >= 0 ? '{GOOD_TEXT}' : '{BAD_TEXT}';")),
            ..Default::default()
        },
    );
    cell(
        &mut items,
        "Clock",
        at(right[0], 3),
        "TIME LEFT",
        Cell {
            value: Some(format!(
                "var t = {}, l = {}; if (l != null) return l + ' laps'; if (t == null) return '—'; var h = Math.floor(t / 3600), m = Math.floor(t % 3600 / 60), s = Math.floor(t % 60); return (h > 0 ? h + ':' + (m < 10 ? '0' : '') : '') + m + ':' + (s < 10 ? '0' : '') + s;",
                prop("Session.TimeLeft"),
                prop("Session.LapsLeft")
            )),
            size: 32.0,
            ..Default::default()
        },
    );
    cell(
        &mut items,
        "Overall",
        at(right[1], 3),
        "OVERALL",
        Cell {
            value: Some(format!("var p = {}, n = {}; return p ? 'P' + p + (n ? ' / ' + n : '') : '—';", prop("Position"), prop("Session.Cars"))),
            size: 32.0,
            ..Default::default()
        },
    );
    // Where you are on the lap: the corner, and you and the cars ahead and behind on a line.
    let track = [876.0, ys[4], 400.0 - NAV[2] - GAP, hs[4]];
    cell(
        &mut items,
        "Track",
        track,
        "",
        Cell { label_js: Some(format!("var c = {}; return c ? String(c).toUpperCase() : 'ON TRACK';", prop("Track.Corner"))), ..Default::default() },
    );
    let (sx, sw) = (track[0] + 14.0, track[2] - 28.0);
    let sy = track[1] + 44.0;
    items.push(rect("LapLine", sx, sy, sw, 4.0, 2.0, "#FF2A303A", None));
    for (name, p, color, size) in
        [("DotBehind", "Track.BehindPct", BAD_TEXT, 10.0), ("DotAhead", "Track.AheadPct", AMBER, 10.0), ("DotMe", "Track.LapPct", TEXT, 14.0)]
    {
        let mut dot = rect(name, sx, sy + 2.0 - size / 2.0, size, size, size / 2.0, color, None);
        dot["Bindings"] = json!({ "Left": js(format!("var p = {}; if (p == null) return -100; return {sx} + p * {sw} - {};", prop(p), size / 2.0)) });
        items.push(dot);
    }
    items
}

/// Page 2, the car: its settings, the engine with ignition and starter, warning lights,
/// pedals and motion.
fn race_car() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 1, NAV);
    // Settings changed from the wheel: 4 × 4.
    let settings = [
        ("BRAKE BIAS", setting("Car.BrakeBias", 1)),
        ("PEAK BIAS", setting("Car.PeakBias", 1)),
        ("TC", setting("Car.TC", 0)),
        ("TC2", setting("Car.TC2", 0)),
        ("ABS", setting("Car.ABS", 0)),
        ("THROTTLE MAP", setting("Car.ThrottleMap", 0)),
        ("FUEL MIX", setting("Car.FuelMix", 0)),
        ("ENGINE BRAKE", setting("Car.EngineBraking", 0)),
        ("POWER", setting("Car.EnginePower", 0)),
        ("ARB FRONT", setting("Car.ARBFront", 0)),
        ("ARB REAR", setting("Car.ARBRear", 0)),
        ("WEIGHT JACKER", setting("Car.WeightJacker", 1)),
        ("DIFF ENTRY", setting("Car.DiffEntry", 0)),
        ("DIFF MID", setting("Car.DiffMiddle", 0)),
        ("DIFF EXIT", setting("Car.DiffExit", 0)),
        ("DEPLOY", setting("Car.Deploy", 0)),
    ];
    let hs = [89.0; 4];
    let ys = rows(&hs);
    let cols = split(4.0, 792.0, 4);
    for (k, (label, v)) in settings.into_iter().enumerate() {
        let (x, w) = cols[k % 4];
        cell(&mut items, &format!("CS{k}"), [x, ys[k / 4], w, hs[0]], label, Cell { value: Some(v), size: 40.0, ..Default::default() });
    }
    // The engine: its state, ignition and starter.
    let (rx, rw) = (800.0, 476.0);
    let r = split(rx, rw, 4);
    let state_fill = format!(
        "if ({}) return '{BAD}'; if (!{}) return '{CELL}'; if ({}) return '#FF8A5A00'; return '{GOOD}';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    cell(
        &mut items,
        "Engine",
        [r[0].0, TOP, r[0].1 * 2.0 + GAP, 100.0],
        "ENGINE",
        Cell {
            value: Some(format!(
                "if ({}) return 'STALLED'; if (!{}) return 'OFF'; if ({}) return 'PIT LIMITER'; return 'RUNNING';",
                prop("Engine.Stalled"),
                prop("Engine.Running"),
                prop("Engine.PitLimiter")
            )),
            size: 40.0,
            fill_js: Some(state_fill),
            label_color: Some(LABEL_ON),
            ..Default::default()
        },
    );
    // They press the game's keys (iRacing: I and S by default).
    key_press(&mut items, "Ignition", [r[2].0, TOP, r[2].1, 100.0], "IGNITION", BRAND, 73);
    key_press(&mut items, "Starter", [r[3].0, TOP, r[3].1, 100.0], "STARTER", KEY, 83);
    // Warning lights: red when on.
    let warnings = [
        ("WATER °", "Engine.WaterTempWarning"),
        ("OIL °", "Engine.OilTempWarning"),
        ("OIL P", "Engine.OilPressureWarning"),
        ("FUEL P", "Engine.FuelPressureWarning"),
        ("LIMITER", "Engine.PitLimiter"),
        ("REV LIM", "Engine.RevLimiter"),
    ];
    for ((x, w), (label, p)) in split(rx, rw, 6).into_iter().zip(warnings) {
        let on = prop(p);
        cell(
            &mut items,
            &format!("Warn{label}").replace([' ', '°'], ""),
            [x, TOP + 104.0, w, 62.0],
            label,
            Cell {
                value: Some(format!("return {on} ? 'ON' : 'OK';")),
                size: 24.0,
                fill_js: Some(format!("return {on} ? '{BAD}' : '{CELL}';")),
                color_js: Some(format!("return {on} ? '#FFFFFFFF' : '#FF4B5563';")),
                ..Default::default()
            },
        );
    }
    // Pedals.
    items.push(rect("PedalsCell", rx, TOP + 170.0, rw, 130.0, 6.0, CELL, None));
    items.push(text("PedalsLabel", rx + 12.0, TOP + 176.0, 200.0, 18.0, 13.0, "SemiBold", LABEL, 0, "PEDALS", None, None));
    for (k, (label, p, color)) in
        [("THROTTLE", "Car.Throttle", "#FF22C55E"), ("BRAKE", "Car.Brake", "#FFEF4444"), ("CLUTCH", "Car.Clutch", BLUE)].iter().enumerate()
    {
        let t = TOP + 202.0 + k as f64 * 32.0;
        let f = format!("var v = {}; if (v == null) v = 0; v = Math.max(0, Math.min(1, v));", prop(p));
        let (bx, bw) = (rx + 100.0, rw - 170.0);
        items.push(text(&format!("Ped{k}Label"), rx + 12.0, t, 90.0, 24.0, 15.0, "SemiBold", DIM, 0, label, None, None));
        items.push(rect(&format!("Ped{k}Track"), bx, t + 8.0, bw, 8.0, 4.0, "#FF1D2129", None));
        let mut bar = rect(&format!("Ped{k}Bar"), bx, t + 8.0, bw, 8.0, 4.0, color, None);
        bar["Bindings"] = json!({ "Width": js(format!("{f} return v * {bw};")) });
        items.push(bar);
        items.push(text(
            &format!("Ped{k}"),
            rx + rw - 64.0,
            t,
            52.0,
            24.0,
            17.0,
            "SemiBold",
            TEXT,
            2,
            "",
            Some(format!("{f} return Math.round(v * 100) + '%';")),
            None,
        ));
    }
    // Speed, steering and G, beside the page key.
    let motion = [
        (
            "SPEED",
            format!(
                "var k = {}, m = {}; if (k == null) return '—'; return {} ? Math.round(m) + '' : Math.round(k) + '';",
                prop("Car.SpeedKmh"),
                prop("Car.SpeedMph"),
                prop("Imperial")
            ),
        ),
        ("STEERING", format!("var s = {}; return s == null ? '—' : Math.round(s * 57.3) + '°';", prop("Car.Steering"))),
        ("LAT G", num(&prop("Car.LatG"), 2)),
        ("LONG G", num(&prop("Car.LongG"), 2)),
    ];
    for ((x, w), (label, v)) in split(rx, rw - NAV[2] - GAP, 4).into_iter().zip(motion) {
        cell(&mut items, &format!("Motion{label}").replace(' ', ""), [x, NAV[1], w, NAV[3]], label, Cell { value: Some(v), size: 30.0, ..Default::default() });
    }
    items
}

/// Page 3, tyres: each tyre's tread across it as a heat map, pressure, wear and brake; the
/// compound, the track and the weather.
fn race_tyres() -> Vec<Value> {
    let mut items = vec![];
    // The page key in the middle column, under the conditions.
    race_frame(&mut items, 2, [872.0 - 116.0, TOP + 284.0, 116.0, 84.0]);
    // A temperature's colour against the tyre's ideal: blue cold, green right, amber warm, red hot.
    let heat = |v: &str| {
        format!(
            "var v = {v}; var o = {} || 85; if (v == null) return '{CELL}'; return v < o - 20 ? '#FF1E5AA8' : v < o + 8 ? '{GOOD}' : v < o + 18 ? '#FFB7791F' : '{BAD}';",
            prop("Tyre.Optimal")
        )
    };
    for (i, (c, label)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let x = if i % 2 == 0 { 4.0 } else { 876.0 };
        let t = if i < 2 { TOP } else { TOP + 186.0 };
        let w = 400.0;
        let h = 182.0;
        items.push(rect(&format!("T{c}Cell"), x, t, w, h, 6.0, CELL, None));
        items.push(text(&format!("T{c}Label"), x + 12.0, t + 6.0, 200.0, 18.0, 13.0, "SemiBold", LABEL, 0, label, None, None));
        items.push(text(
            &format!("T{c}Avg"),
            x + w - 152.0,
            t + 6.0,
            140.0,
            18.0,
            13.0,
            "SemiBold",
            DIM,
            2,
            "",
            Some(format!("var v = {}; return v == null ? '' : 'AVG ' + Math.round(v) + '°';", prop(&format!("Tyre.{c}.Temp")))),
            None,
        ));
        // The tread across the tyre, outside to inside: three cells coloured by temperature.
        for ((zx, zw), z) in split(x + 12.0, w - 24.0, 3).into_iter().zip(["L", "M", "R"]) {
            let v = prop(&format!("Tyre.{c}.Temp{z}"));
            items.push(rect(&format!("T{c}{z}"), zx, t + 28.0, zw, 78.0, 6.0, CELL, Some(heat(&v))));
            items.push(text(
                &format!("T{c}{z}Value"),
                zx,
                t + 28.0,
                zw,
                78.0,
                40.0,
                "SemiBold",
                TEXT,
                1,
                "",
                Some(format!("var v = {v}; return v == null ? '—' : String(Math.round(v));")),
                None,
            ));
        }
        let figs = [
            (
                "PRESSURE",
                format!(
                    "var p = {}; if (p == null) return '—'; return {} ? (p * 0.145038).toFixed(1) : String(Math.round(p));",
                    prop(&format!("Tyre.{c}.Pressure")),
                    prop("Imperial")
                ),
            ),
            ("TREAD", format!("var v = {}; return v == null ? '—' : v.toFixed(0) + '%';", prop(&format!("Tyre.{c}.Wear")))),
            ("BRAKE", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop(&format!("Tyre.{c}.Brake")))),
        ];
        for ((fx, fw), (flabel, v)) in split(x + 12.0, w - 24.0, 3).into_iter().zip(figs) {
            items.push(text(&format!("T{c}{flabel}Label"), fx, t + 114.0, fw, 16.0, 12.0, "SemiBold", LABEL, 0, flabel, None, None));
            items.push(text(&format!("T{c}{flabel}"), fx, t + 130.0, fw, 40.0, 28.0, "SemiBold", TEXT, 0, "", Some(v), None));
        }
    }
    // The middle: compound and the conditions.
    let (mx, mw) = (408.0, 464.0);
    cell(
        &mut items,
        "Compound",
        [mx, TOP, mw, 100.0],
        "COMPOUND",
        Cell {
            value: Some(format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Pit.Compound"))),
            size: 48.0,
            label_js: Some(format!(
                "var o = {}; return 'COMPOUND  ·  ' + ({} ? 'LIVE' : 'AT THE LAST STOP') + (o ? '  ·  IDEAL ' + o + '°' : '');",
                prop("Tyre.Optimal"),
                prop("Tyre.Live")
            )),
            ..Default::default()
        },
    );
    let cond = [
        ("TRACK", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop("Weather.TrackTemp"))),
        ("AIR", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop("Weather.AirTemp"))),
        ("RAIN", format!("var v = {}; return v == null ? '—' : Math.round(v) + '%';", prop("Weather.Rain"))),
    ];
    for ((x, w), (label, v)) in split(mx, mw, 3).into_iter().zip(cond) {
        cell(&mut items, &format!("Cond{label}"), [x, TOP + 104.0, w, 86.0], label, Cell { value: Some(v), size: 40.0, ..Default::default() });
    }
    cell(
        &mut items,
        "Wet",
        [mx, TOP + 194.0, mw, 86.0],
        "TRACK SURFACE",
        Cell {
            value: Some(format!(
                "var v = {}; var n = ['—','DRY','MOSTLY DRY','VERY LIGHTLY WET','LIGHTLY WET','MODERATELY WET','VERY WET','EXTREMELY WET']; return v == null ? '—' : (n[v] || String(v));",
                prop("Weather.Wetness")
            )),
            size: 36.0,
            ..Default::default()
        },
    );
    cell(
        &mut items,
        "TrackName",
        [mx, TOP + 284.0, mw - 116.0 - GAP, 84.0],
        "TRACK",
        Cell {
            value: Some(format!(
                "var n = {}, l = {}; return n ? String(n).toUpperCase() + (l ? '  ·  ' + l.toFixed(2) + ' KM' : '') : '—';",
                prop("Track.Name"),
                prop("Track.LengthKm")
            )),
            size: 28.0,
            ..Default::default()
        },
    );
    items
}

/// Page 4, strategy: fuel in full, the next stop, the race.
fn race_strategy() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 3, NAV);
    // Fuel: 4 × 4.
    let v = |p: &str| format!("var v = {}; return v == null ? '—' : {};", prop(p), vol("v"));
    let fuel: [(&str, String); 16] = [
        ("IN THE TANK", v("Fuel.Level")),
        ("TANK", v("Fuel.Capacity")),
        ("PER LAP", v("Fuel.PerLap")),
        ("LAST LAP", v("Fuel.LastLap")),
        ("LAPS OF FUEL", num(&prop("Fuel.LapsInTank"), 1)),
        ("LAPS TO GO", num(&prop("Fuel.LapsToGo"), 1)),
        ("TO THE FINISH", v("Fuel.ToFinish")),
        ("ADD AT THE STOP", format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'none' : '+' + {});", prop("Fuel.ToAdd"), vol("v"))),
        ("STOPS", num(&prop("Fuel.Stops"), 0)),
        ("WINDOW OPENS", format!("var v = {}; return v ? 'LAP ' + v : '—';", prop("Fuel.WindowOpensLap"))),
        ("WINDOW CLOSES", format!("var v = {}; return v ? 'LAP ' + v : '—';", prop("Fuel.WindowClosesLap"))),
        ("AT THE FINISH", format!("var v = {}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", prop("Fuel.AtFinish"), vol("Math.abs(v)"))),
        ("TARGET PER LAP", v("Fuel.TargetPerLap")),
        ("SAVE TO SKIP A STOP", v("Fuel.SavePerLap")),
        ("PER HOUR", v("Fuel.UsePerHour")),
        ("LAPS PER TANK", num(&prop("Fuel.LapsPerTank"), 1)),
    ];
    let hs = [89.0; 4];
    let ys = rows(&hs);
    let cols = split(4.0, 632.0, 4);
    for (k, (label, val)) in fuel.into_iter().enumerate() {
        let (x, w) = cols[k % 4];
        let finish = label == "AT THE FINISH";
        let fin = prop("Fuel.AtFinish");
        cell(
            &mut items,
            &format!("F{k}"),
            [x, ys[k / 4], w, hs[0]],
            label,
            Cell {
                value: Some(val),
                size: 32.0,
                fill_js: finish.then(|| format!("var v = {fin}; return v == null ? '{CELL}' : v >= 0 ? '{GOOD}' : '{BAD}';")),
                label_color: finish.then_some(LABEL_ON),
                ..Default::default()
            },
        );
    }
    // The next stop as set up.
    let (sx, sw) = (640.0, 316.0);
    cell(
        &mut items,
        "StopFuel",
        [sx, TOP, sw, 89.0],
        "NEXT STOP · FUEL",
        Cell {
            value: Some(format!(
                "if ({}) return 'AUTO FUEL'; var v = {}; if (!{} || v == null) return 'NO FUEL'; return '+' + {};",
                prop("Pit.AutoFuel"),
                prop("Pit.FuelAdd"),
                prop("Pit.FuelOn"),
                vol("v")
            )),
            size: 40.0,
            ..Default::default()
        },
    );
    let halves = split(sx, sw, 2);
    for (i, c) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
        let (x, w) = halves[i % 2];
        let on = prop(&format!("Pit.Tyre{c}"));
        cell(
            &mut items,
            &format!("Stop{c}"),
            [x, TOP + 93.0 + (i / 2) as f64 * 93.0, w, 89.0],
            c,
            Cell {
                value: Some(format!(
                    "var p = {}; if (p == null) return '—'; return {} ? (p * 0.145038).toFixed(1) : String(Math.round(p));",
                    prop(&format!("Pit.Pressure{c}")),
                    prop("Imperial")
                )),
                size: 32.0,
                fill_js: Some(format!("return {on} ? '{GOOD}' : '{CELL}';")),
                label_color: Some(LABEL_ON),
                ..Default::default()
            },
        );
    }
    cell(
        &mut items,
        "StopMore",
        [sx, TOP + 279.0, sw, 89.0],
        "ALSO",
        Cell {
            value: Some(format!(
                "var a = []; if ({}) a.push('TEAR-OFF'); if ({}) a.push('FAST REPAIR'); var r = {}; if (r) a.push('REPAIRS ' + Math.round(r) + 's'); return a.length ? a.join(' · ') : '—';",
                prop("Pit.TearOff"),
                prop("Pit.FastRepair"),
                prop("Pit.RepairTime")
            )),
            size: 24.0,
            ..Default::default()
        },
    );
    // The race.
    let (rx, rw) = (960.0, 316.0);
    let rc = split(rx, rw, 2);
    let race: [(&str, String); 6] = [
        ("CLASS POSITION", format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition"))),
        ("OVERALL", format!("var p = {}, n = {}; return p ? 'P' + p + (n ? ' / ' + n : '') : '—';", prop("Position"), prop("Session.Cars"))),
        (
            "TO CLASS LEADER",
            format!(
                "var g = {}, l = {}; if (l) return l + (l == 1 ? ' LAP' : ' LAPS'); return g == null ? '—' : g.toFixed(1) + 's';",
                prop("Gap.ToClassLeader"),
                prop("Gap.ToClassLeaderLaps")
            ),
        ),
        ("TO LEADER", format!("var g = {}; return g == null ? '—' : g.toFixed(1) + 's';", prop("Gap.ToLeader"))),
        ("LAPS LEFT", num(&prop("Session.EstLapsLeft"), 1)),
        ("INCIDENTS", format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents"))),
    ];
    for (k, (label, val)) in race.into_iter().enumerate() {
        let (x, w) = rc[k % 2];
        cell(&mut items, &format!("R{k}"), [x, ys[k / 2], w, hs[0]], label, Cell { value: Some(val), size: 32.0, ..Default::default() });
    }
    cell(
        &mut items,
        "Stint",
        [rc[0].0, ys[3], rc[0].1 + rc[1].1 - NAV[2], hs[3]],
        "STINT LAP",
        Cell { value: Some(num(&prop("Lap.Stint"), 0)), size: 32.0, ..Default::default() },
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
