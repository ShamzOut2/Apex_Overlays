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

/// The car's settings, each in its own colour wherever it shows: (label, long label,
/// property, decimals, colour).
const SETTINGS: [(&str, &str, &str, usize, &str); 6] = [
    ("BB", "BRAKE BIAS", "Car.BrakeBias", 1, "#FFEF4444"),
    ("TC", "TC", "Car.TC", 0, "#FF60A5FA"),
    ("TC2", "TC2", "Car.TC2", 0, "#FF22D3EE"),
    ("ABS", "ABS", "Car.ABS", 0, "#FFFACC15"),
    ("MAP", "THROTTLE MAP", "Car.ThrottleMap", 0, "#FFC084FC"),
    ("MIX", "FUEL MIX", "Car.FuelMix", 0, "#FF4ADE80"),
];

/// `color` ("#FFrrggbb") at `alpha` ("33" for a fifth).
fn faded(color: &str, alpha: &str) -> String {
    format!("#{alpha}{}", &color[3..])
}

/// The car's settings as a row of chips filled in each one's colour across `[x, y, w, h]`
/// (faded, the figure in the colour, while the car hasn't got it).
fn setting_chips(items: &mut Vec<Value>, r: [f64; 4]) {
    let [x, y, w, h] = r;
    let gap = 8.0;
    let cw = (w - gap * (SETTINGS.len() - 1) as f64) / SETTINGS.len() as f64;
    for (k, (label, _, p, d, color)) in SETTINGS.into_iter().enumerate() {
        let l = x + k as f64 * (cw + gap);
        let has = format!("{} != null", prop(p));
        let dim = faded(color, "33");
        items.push(rect(&format!("Chip{label}"), l, y, cw, h, 10.0, color, Some(format!("return {has} ? '{color}' : '{dim}';"))));
        let ink = |a: &str| Some(format!("return {has} ? '#{a}000000' : '{color}';"));
        items.push(text(&format!("Chip{label}Label"), l, y + 4.0, cw, 16.0, 14.0, "Bold", "#B3000000", 1, label, None, ink("B3")));
        items.push(text(&format!("Chip{label}Value"), l, y + 17.0, cw, h - 19.0, 28.0, "Bold", "#FF000000", 1, "", Some(setting(p, d)), ink("FF")));
    }
}

// ---------------------------------------------------------------------------------------
// The race dashboard.

/// The race dashboard's pages (one screen, a layer each; the plugin keeps which is shown and
/// its `Page.<id>` actions show one).
pub const PAGE_IDS: [&str; 8] = ["MAIN", "DRIVE", "RELATIVE", "STANDINGS", "MAP", "CAR", "TYRES", "STRATEGY"];
/// The page key, bottom right on every page: a tap goes to the next page.
const NAV: [f64; 4] = [1124.0, 342.0, 132.0, 48.0];
/// The key back to the main page, left of it.
const HOME: [f64; 4] = [1000.0, 342.0, 116.0, 48.0];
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

/// The top of the race dashboard, over every page: shift lights from the app's revs and the
/// car's shift point (green, yellow, red, all blue at the shift point) and the flag under them.
fn race_top(items: &mut Vec<Value>) {
    items.push(rect("Background", 0.0, 0.0, W, H, 0.0, BG, None));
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
    let flag = format!(
        "if ({}) return '#FFFACC15'; if ({}) return '{BLUE}'; if ({}) return '#FFFFFFFF'; if ({}) return '#FFB0B8C4'; return '#00000000';",
        core("Flag_Yellow"),
        core("Flag_Blue"),
        core("Flag_White"),
        core("Flag_Checkered")
    );
    items.push(rect("Flag", 0.0, 24.0, W, 3.0, 0.0, "#00000000", Some(flag)));
}

/// A key that shows a page (`page` one of `PAGE_IDS`): the plugin keeps which one is shown.
fn page_key(items: &mut Vec<Value>, name: &str, r: [f64; 4], label: &str, page: &str, color: &str) {
    items.push(rect(&format!("{name}Cell"), r[0], r[1], r[2], r[3], (r[3] / 2.0).min(24.0), KEY, None));
    items.push(text(&format!("{name}Label"), r[0], r[1], r[2], r[3], 18.0, "Bold", color, 1, label, None, None));
    let mut b = tap(name, r, "");
    b["TriggerAction"] = json!(format!("ApexOverlays.Page.{page}"));
    items.push(b);
}

/// What every page but the main one has: the line over the bottom row, the key home and the
/// key to the next page.
fn race_frame(items: &mut Vec<Value>, page: &str) {
    line(items, "BottomLine", 32.0, 328.0, W - 64.0, 1.5);
    page_key(items, "Home", HOME, "‹  MAIN", "MAIN", DIM);
    let pages = &PAGE_IDS[1..];
    let next = pages[(pages.iter().position(|p| *p == page).unwrap_or(0) + 1) % pages.len()];
    page_key(items, "Next", NAV, &format!("{next} ›"), next, TEXT);
}

/// The row along the bottom, left of the page key.
fn bottom_row(items: &mut Vec<Value>, fields: Vec<(&str, String)>) {
    bottom_row_in(items, fields.into_iter().map(|(l, v)| (l, v, TEXT)).collect());
}

/// The row along the bottom with each figure in its own colour.
fn bottom_row_in(items: &mut Vec<Value>, fields: Vec<(&str, String, &str)>) {
    let n = fields.len() as f64;
    let w = (HOME[0] - 20.0 - 32.0) / n;
    for (k, (label, value, color)) in fields.into_iter().enumerate() {
        let name = format!("Row{}", label.replace([' ', '.'], ""));
        field(items, &name, 32.0 + k as f64 * w, 338.0, w - 12.0, 0, label, None, value, 30.0, color, None);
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
    race_frame(&mut items, "DRIVE");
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

    // Along the bottom: the car's settings, each in its colour.
    bottom_row_in(&mut items, SETTINGS.iter().map(|(l, _, p, d, c)| (*l, setting(p, *d), *c)).collect());
    items
}

/// What the main page's two boxes can show, in the order a tap goes through them.
pub const WIDGETS: [&str; 7] = ["STANDINGS", "RELATIVE", "MAP", "TIMING", "FUEL", "TYRES", "GAPS"];
/// The main page's boxes: left and right.
const BOX_L: [f64; 4] = [16.0, 32.0, 392.0, 360.0];
const BOX_R: [f64; 4] = [872.0, 32.0, 392.0, 360.0];

/// The main page: what you need to drive. Revs along the top, the gear in the middle inside a
/// ring in the engine's colour (green running, grey off, red stalled, amber pit limiter; a tap
/// on it is the ignition), revs and speed either side, laps left under it and the car's settings
/// in their colours under that; either side a box showing one of `WIDGETS` (its own layer, see
/// `race_items`), and a key to the other pages.
fn race_main() -> Vec<Value> {
    let mut items = vec![];
    let (cx, cw) = (424.0, 432.0);
    let zone = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    items.push(rect("RpmTrack", cx, 36.0, cw, 8.0, 4.0, "#FF15181E", None));
    let mut bar = rect(
        "RpmBar",
        cx,
        36.0,
        cw,
        8.0,
        4.0,
        "#FF22C55E",
        Some(format!("{zone} return f >= 1 ? '{BLUE}' : f >= 0.94 ? '#FFEF4444' : f >= 0.86 ? '#FFFACC15' : '#FF22C55E';")),
    );
    bar["Bindings"]["Width"] =
        js(format!("var r = {} || 0, red = {} || 8000; return Math.max(0, Math.min(1, r / red)) * {cw};", prop("Car.Rpm"), prop("Car.RedlineRpm")));
    items.push(bar);
    field(
        &mut items,
        "Rpm",
        cx,
        100.0,
        110.0,
        0,
        "RPM",
        None,
        format!("var r = {}; return r == null ? '—' : String(Math.round(r));", prop("Car.Rpm")),
        38.0,
        TEXT,
        None,
    );
    field(
        &mut items,
        "Speed",
        cx + cw - 110.0,
        100.0,
        110.0,
        2,
        "",
        Some(format!("return {} ? 'MPH' : 'KM/H';", prop("Imperial"))),
        format!(
            "var k = {}, m = {}; if (k == null) return '—'; return {} ? String(Math.round(m)) : String(Math.round(k));",
            prop("Car.SpeedKmh"),
            prop("Car.SpeedMph"),
            prop("Imperial")
        ),
        38.0,
        TEXT,
        None,
    );
    // The gear inside the engine's ring.
    let (stalled, running, limiter) = (prop("Engine.Stalled"), prop("Engine.Running"), prop("Engine.PitLimiter"));
    let ring = [556.0, 50.0, 168.0, 168.0];
    items.push(rect(
        "Ring",
        ring[0],
        ring[1],
        ring[2],
        ring[3],
        84.0,
        "#FF2A2F38",
        Some(format!("if ({stalled}) return '#FFEF4444'; if (!{running}) return '#FF2A2F38'; if ({limiter}) return '{AMBER}'; return '#FF22C55E';")),
    ));
    items.push(rect("RingInside", ring[0] + 8.0, ring[1] + 8.0, ring[2] - 16.0, ring[3] - 16.0, 76.0, BG, None));
    items.push(text(
        "Gear",
        ring[0],
        ring[1] + 2.0,
        ring[2],
        ring[3] - 32.0,
        112.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("var g = {}; if (g == null) return '–'; return g < 0 ? 'R' : g == 0 ? 'N' : String(g);", prop("Car.Gear"))),
        Some(format!("{zone} return f >= 1 ? '#FF7FB2FF' : '{TEXT}';")),
    ));
    items.push(text(
        "EngineState",
        ring[0],
        ring[1] + ring[3] - 44.0,
        ring[2],
        20.0,
        13.0,
        "Bold",
        DIM,
        1,
        "",
        Some(format!("if ({stalled}) return 'STALLED'; if (!{running}) return 'IGNITION'; if ({limiter}) return 'PIT LIMITER'; return 'RUNNING';")),
        Some(format!("if ({stalled}) return '#FFFF6B7F'; if (!{running}) return '{DIM}'; if ({limiter}) return '{AMBER}'; return '{GOOD_TEXT}';")),
    ));
    // A tap on the ring: the ignition (iRacing's I key by default).
    let mut ign = tap("Ignition", ring, "");
    ign["SimulateKey"] = json!(true);
    ign["SimulatedKey"] = json!(73);
    items.push(ign);
    // Laps left, under the gear.
    field(
        &mut items,
        "LapsLeft",
        cx,
        220.0,
        cw,
        1,
        "",
        Some(format!("var l = {}; return l != null ? 'LAPS LEFT' : 'LAPS LEFT (ESTIMATED)';", prop("Session.LapsLeft"))),
        format!(
            "var l = {}, e = {}; if (l != null) return String(l); if (e == null) return '—'; return String(Math.ceil(e));",
            prop("Session.LapsLeft"),
            prop("Session.EstLapsLeft")
        ),
        32.0,
        TEXT,
        None,
    );
    // The car's settings, each in its colour.
    setting_chips(&mut items, [cx, 282.0, cw, 54.0]);
    // The other pages.
    page_key(&mut items, "Pages", [570.0, 346.0, 140.0, 44.0], "ALL PAGES ›", "DRIVE", DIM);
    items
}

/// One of the main page's boxes showing `widget`: its name at the top, what it shows, and a tap
/// anywhere on it for the next (`action`).
fn widget(widget: &str, b: [f64; 4], action: &str) -> Vec<Value> {
    let mut items = vec![];
    let [bx, by, bw, bh] = b;
    items.push(rect("Box", bx, by, bw, bh, 12.0, CELL, None));
    items.push(text("Title", bx + 16.0, by + 8.0, bw - 120.0, 20.0, 14.0, "Bold", LABEL, 0, widget, None, None));
    items.push(text("Hint", bx + bw - 116.0, by + 8.0, 100.0, 20.0, 13.0, "SemiBold", "#FF4B5563", 2, "TAP ›", None, None));
    let c = [bx + 16.0, by + 36.0, bw - 32.0, bh - 46.0];
    let [x, y, w, h] = c;
    let row_bg = |items: &mut Vec<Value>, name: &str, t: f64, rh: f64, me: &str| {
        items.push(rect(name, x - 8.0, t + 1.0, w + 16.0, rh - 2.0, 6.0, "#00000000", Some(format!("return {me} ? '#FF1F242D' : '#00000000';"))));
    };
    match widget {
        "STANDINGS" => {
            let n = super::topics::EXTERNAL_STANDINGS;
            let rh = h / n as f64;
            for k in 1..=n {
                let p = |f: &str| prop(&format!("Std.{k}.{f}"));
                let t = y + (k - 1) as f64 * rh;
                let me = p("Me");
                row_bg(&mut items, &format!("S{k}Bg"), t, rh, &me);
                let color = Some(format!("return {me} ? '{AMBER}' : '{TEXT}';"));
                items.push(text(
                    &format!("S{k}Pos"),
                    x,
                    t,
                    30.0,
                    rh,
                    19.0,
                    "Bold",
                    TEXT,
                    2,
                    "",
                    Some(format!("var v = {}; return v ? String(v) : '';", p("Pos"))),
                    color.clone(),
                ));
                items.push(text(
                    &format!("S{k}Name"),
                    x + 42.0,
                    t,
                    w - 130.0,
                    rh,
                    19.0,
                    "SemiBold",
                    TEXT,
                    0,
                    "",
                    Some(format!("var v = {}; return v ? String(v).toUpperCase() : '';", p("Name"))),
                    color,
                ));
                items.push(text(
                    &format!("S{k}Gap"),
                    x + w - 84.0,
                    t,
                    84.0,
                    rh,
                    19.0,
                    "SemiBold",
                    DIM,
                    2,
                    "",
                    Some(format!(
                        "if ({}) return 'PIT'; var g = {}; if (g == null) return ''; return typeof g == 'string' ? g : g.toFixed(1);",
                        p("InPit"),
                        p("Gap")
                    )),
                    Some(format!("return {} ? '{AMBER}' : '{DIM}';", p("InPit"))),
                ));
            }
        }
        "RELATIVE" => {
            let n = super::topics::EXTERNAL_RELATIVE;
            let rh = h / (2 * n + 1) as f64;
            for (row, k) in (-n..=n).rev().enumerate() {
                let p = |f: &str| prop(&format!("Rel.{k}.{f}"));
                let t = y + row as f64 * rh;
                let me = p("Me");
                row_bg(&mut items, &format!("R{row}Bg"), t, rh, &me);
                items.push(rect(&format!("R{row}Class"), x, t + rh * 0.25, 4.0, rh * 0.5, 2.0, "#00000000", Some(class_color(&p("ClassColor"), "#00000000"))));
                let color = Some(format!(
                    "if ({me}) return '{AMBER}'; var d = {}; if (d > 0) return '#FFFF8A8A'; if (d < 0) return '#FF7FB2FF'; return '{TEXT}';",
                    p("LapDiff")
                ));
                items.push(text(
                    &format!("R{row}Pos"),
                    x + 12.0,
                    t,
                    44.0,
                    rh,
                    20.0,
                    "Bold",
                    TEXT,
                    0,
                    "",
                    Some(format!("var v = {}; return v ? 'P' + v : '';", p("Pos"))),
                    color.clone(),
                ));
                items.push(text(
                    &format!("R{row}Name"),
                    x + 60.0,
                    t,
                    w - 136.0,
                    rh,
                    20.0,
                    "SemiBold",
                    TEXT,
                    0,
                    "",
                    Some(format!("var v = {}; return v ? String(v).toUpperCase() : '';", p("Name"))),
                    color,
                ));
                items.push(text(
                    &format!("R{row}Gap"),
                    x + w - 70.0,
                    t,
                    70.0,
                    rh,
                    20.0,
                    "SemiBold",
                    DIM,
                    2,
                    "",
                    Some(format!("var g = {}; if (g == null || {me}) return ''; return Math.abs(g).toFixed(1);", p("Gap"))),
                    None,
                ));
            }
        }
        "MAP" => map_dots(&mut items, "", c, 4.0, 9.0, 14.0),
        "TIMING" => {
            let d = format!("(function() {{ var d = {}; return d == null ? {} : d; }})()", prop("Delta.SessionBest"), prop("Delta.Game"));
            field(
                &mut items,
                "Delta",
                x,
                y,
                w,
                0,
                "DELTA",
                None,
                format!("var x = {d}; if (x == null) return '—'; return (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(2);"),
                60.0,
                TEXT,
                Some(worse_better(&d)),
            );
            for (k, (label, v, color)) in [
                ("LAST", laptime(&prop("Lap.Last")), TEXT),
                ("BEST", laptime(&prop("Lap.Best")), PURPLE),
                ("PREDICTED", laptime(&prop("Delta.PredictedLap")), TEXT),
            ]
            .into_iter()
            .enumerate()
            {
                let t = y + 96.0 + k as f64 * 70.0;
                line(&mut items, &format!("T{k}Line"), x, t - 6.0, w, 1.5);
                items.push(text(&format!("T{k}Label"), x, t, 140.0, 56.0, 15.0, "SemiBold", LABEL, 0, label, None, None));
                items.push(text(&format!("T{k}"), x + 120.0, t, w - 120.0, 56.0, 34.0, "Bold", color, 2, "", Some(v), None));
            }
        }
        "FUEL" => {
            let (tank, togo) = (prop("Fuel.LapsInTank"), prop("Fuel.LapsToGo"));
            field(
                &mut items,
                "Laps",
                x,
                y,
                w,
                0,
                "",
                Some(format!(
                    "var t = {tank}, g = {togo}; if (t == null || g == null) return 'LAPS OF FUEL'; var s = t - g; return 'LAPS OF FUEL · ' + Math.abs(s).toFixed(1) + (s >= 0 ? ' SPARE' : ' SHORT');"
                )),
                format!("var t = {tank}; return t == null ? '—' : t.toFixed(1);"),
                60.0,
                TEXT,
                Some(format!("var t = {tank}, g = {togo}; if (t == null || g == null) return '{TEXT}'; return t >= g ? '{TEXT}' : '{AMBER}';")),
            );
            let fin = prop("Fuel.AtFinish");
            let rows = [
                ("PER LAP", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v")), None),
                (
                    "AT THE FINISH",
                    format!("var v = {fin}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", vol("Math.abs(v)")),
                    Some(format!("var v = {fin}; return v == null ? '{TEXT}' : v >= 0 ? '{GOOD_TEXT}' : '{BAD_TEXT}';")),
                ),
                ("ADD AT THE STOP", format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'NONE' : '+' + {});", prop("Fuel.ToAdd"), vol("v")), None),
            ];
            for (k, (label, v, c)) in rows.into_iter().enumerate() {
                let t = y + 96.0 + k as f64 * 70.0;
                line(&mut items, &format!("F{k}Line"), x, t - 6.0, w, 1.5);
                items.push(text(&format!("F{k}Label"), x, t, 170.0, 56.0, 15.0, "SemiBold", LABEL, 0, label, None, None));
                items.push(text(&format!("F{k}"), x + 150.0, t, w - 150.0, 56.0, 34.0, "Bold", TEXT, 2, "", Some(v), c));
            }
        }
        "TYRES" => {
            let heat = format!(
                "var o = {} || 85; if (v == null) return '{DIM}'; return v < o - 20 ? '#FF60A5FA' : v < o + 8 ? '{GOOD_TEXT}' : v < o + 18 ? '{AMBER}' : '{BAD_TEXT}';",
                prop("Tyre.Optimal")
            );
            let (hw, hh) = ((w - 16.0) / 2.0, (h - 16.0) / 2.0);
            for (i, c) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
                let (tx, ty) = (x + (i % 2) as f64 * (hw + 16.0), y + (i / 2) as f64 * (hh + 16.0));
                let v = prop(&format!("Tyre.{c}.Temp"));
                items.push(text(&format!("{c}Label"), tx, ty, hw, 18.0, 14.0, "SemiBold", LABEL, 1, c, None, None));
                items.push(text(
                    &format!("{c}Temp"),
                    tx,
                    ty + 14.0,
                    hw,
                    74.0,
                    60.0,
                    "Bold",
                    TEXT,
                    1,
                    "",
                    Some(format!("var v = {v}; return v == null ? '—' : Math.round(v) + '°';")),
                    Some(format!("var v = {v}; {heat}")),
                ));
                items.push(text(
                    &format!("{c}More"),
                    tx,
                    ty + 90.0,
                    hw,
                    24.0,
                    17.0,
                    "SemiBold",
                    DIM,
                    1,
                    "",
                    Some(format!(
                        "var p = {}, w = {}; var a = []; if (p != null) a.push({} ? (p * 0.145038).toFixed(1) + ' PSI' : Math.round(p) + ' KPA'); if (w != null) a.push(Math.round(w) + '%'); return a.join(' · ');",
                        prop(&format!("Tyre.{c}.Pressure")),
                        prop(&format!("Tyre.{c}.Wear")),
                        prop("Imperial")
                    )),
                    None,
                ));
            }
        }
        _ => {
            // GAPS: the cars ahead and behind in your class, and the leader.
            for (k, (side, sign)) in [("Ahead", "−"), ("Behind", "+")].iter().enumerate() {
                let t = y + k as f64 * 104.0;
                let good = if k == 0 { "tr < 0" } else { "tr > 0" };
                field(
                    &mut items,
                    side,
                    x,
                    t,
                    w,
                    0,
                    "",
                    Some(format!(
                        "var n = {}; return '{}' + (n ? ' · ' + String(n).toUpperCase() : '');",
                        prop(&format!("Gap.{side}Name")),
                        side.to_uppercase()
                    )),
                    format!("var g = {}; return g == null ? '—' : '{sign}' + g.toFixed(1);", prop(&format!("Gap.{side}"))),
                    48.0,
                    TEXT,
                    None,
                );
                items.push(text(
                    &format!("{side}Trend"),
                    x,
                    t + 72.0,
                    w,
                    22.0,
                    16.0,
                    "SemiBold",
                    DIM,
                    0,
                    "",
                    Some(format!(
                        "var tr = {}; if (tr == null) return ''; return (tr < 0 ? 'CLOSING ' : 'PULLING AWAY ') + Math.abs(tr).toFixed(2) + ' S/LAP';",
                        prop(&format!("Gap.{side}Trend"))
                    )),
                    Some(format!(
                        "var tr = {}; if (tr == null) return '{DIM}'; return ({good}) ? '{GOOD_TEXT}' : '{BAD_TEXT}';",
                        prop(&format!("Gap.{side}Trend"))
                    )),
                ));
            }
            line(&mut items, "LeaderLine", x, y + 210.0, w, 1.5);
            field(
                &mut items,
                "Leader",
                x,
                y + 222.0,
                w,
                0,
                "TO THE LEADER",
                None,
                format!("var g = {}; return g == null ? '—' : g.toFixed(1) + 's';", prop("Gap.ToLeader")),
                40.0,
                TEXT,
                None,
            );
        }
    }
    items.push(tap("Tap", b, action));
    items
}

/// A layer, shown while `shown_js` is true; its items' names prefixed with `id` (one screen
/// holds them all).
fn layer_when(id: &str, items: Vec<Value>, shown_js: String, visible: bool) -> Value {
    let items: Vec<Value> = items
        .into_iter()
        .map(|mut i| {
            let n = i["Name"].as_str().unwrap_or_default().to_string();
            i["Name"] = json!(format!("{id}.{n}"));
            i
        })
        .collect();
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.Layer, SimHub.Plugins",
        "Group": false,
        "Repetitions": 0,
        "Childrens": items,
        "Visible": visible,
        "BlinkPhasisInverted": false,
        "Name": id,
        "RenderingSkip": 0,
        "MinimumRefreshIntervalMS": 0.0,
        "Bindings": { "Visible": js(shown_js) },
    })
}

/// JavaScript: the main page is the one shown.
fn main_shown() -> String {
    format!("(function() {{ var p = {}; return !p || p == 'MAIN'; }})()", prop("Dash.Page"))
}

/// A page as a layer, shown while the plugin's page is `id`.
fn layer(id: &str, items: Vec<Value>) -> Value {
    let shown = if id == "MAIN" { format!("return {};", main_shown()) } else { format!("return {} == '{id}';", prop("Dash.Page")) };
    layer_when(&format!("Page {id}"), items, shown, id == "MAIN")
}

/// The race dashboard's one screen: the top over every page, a layer for each page, and on the
/// main page a layer for each view of each box (shown while the box is set to it).
fn race_items() -> Vec<Value> {
    let mut items = vec![];
    race_top(&mut items);
    let pages: [(&str, Vec<Value>); 8] = [
        ("MAIN", race_main()),
        ("DRIVE", race_drive()),
        ("RELATIVE", race_relative()),
        ("STANDINGS", race_standings()),
        ("MAP", race_map()),
        ("CAR", race_car()),
        ("TYRES", race_tyres()),
        ("STRATEGY", race_strategy()),
    ];
    for (id, page) in pages {
        items.push(layer(id, page));
    }
    for (side, b, action, default) in [("Left", BOX_L, "dashLeftNext", "STANDINGS"), ("Right", BOX_R, "dashRightNext", "RELATIVE")] {
        for w in WIDGETS {
            let shown = format!("return {} && ({} || '{default}') == '{w}';", main_shown(), prop(&format!("Dash.{side}")));
            items.push(layer_when(&format!("{side} {w}"), widget(w, b, action), shown, w == default));
        }
    }
    items
}

/// JavaScript: a class colour from the app ("#rrggbb") as SimHub's "#AARRGGBB", or `none`.
fn class_color(v: &str, none: &str) -> String {
    format!("var c = {v}; return (c && String(c).length == 7) ? '#FF' + String(c).slice(1) : '{none}';")
}

/// Page 2, the relative: three cars ahead of you on track, you, three behind; a car a lap
/// ahead in red, a lap behind in blue.
fn race_relative() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, "RELATIVE");
    let cols: [(&str, f64, f64, i32); 5] =
        [("POS", 52.0, 60.0, 0), ("#", 124.0, 80.0, 0), ("DRIVER", 214.0, 560.0, 0), ("RATING", 790.0, 220.0, 0), ("GAP", 1020.0, 228.0, 2)];
    for (label, x, w, align) in cols {
        items.push(text(&format!("RelHead{}", label.replace('#', "No")), x, 30.0, w, 18.0, 13.0, "SemiBold", LABEL, align, label, None, None));
    }
    let n = super::topics::EXTERNAL_RELATIVE;
    for (row, k) in (-n..=n).rev().enumerate() {
        let p = |f: &str| prop(&format!("Rel.{k}.{f}"));
        let t = 50.0 + row as f64 * 39.0;
        let name = format!("Rel{row}");
        let me = p("Me");
        items.push(rect(&format!("{name}Bg"), 32.0, t, W - 64.0, 36.0, 6.0, "#00000000", Some(format!("return {me} ? '#FF1A1F28' : '#00000000';"))));
        items.push(rect(&format!("{name}Class"), 32.0, t + 6.0, 5.0, 24.0, 2.5, "#00000000", Some(class_color(&p("ClassColor"), "#00000000"))));
        let color =
            format!("if ({me}) return '{AMBER}'; var d = {}; if (d > 0) return '#FFFF8A8A'; if (d < 0) return '#FF7FB2FF'; return '{TEXT}';", p("LapDiff"));
        let cells: [(&str, String, f64, f64, i32); 5] = [
            ("Pos", format!("var v = {}; return v ? 'P' + v : '';", p("Pos")), 52.0, 60.0, 0),
            ("No", format!("var v = {}; return v ? '#' + v : '';", p("Number")), 124.0, 80.0, 0),
            (
                "Name",
                format!("var v = {}; var pit = {}; return v ? String(v).toUpperCase() + (pit ? '   PIT' : '') : '';", p("Name"), p("InPit")),
                214.0,
                560.0,
                0,
            ),
            (
                "Rating",
                format!(
                    "var i = {}, l = {}; var a = []; if (l) a.push(String(l)); if (i) a.push((i / 1000).toFixed(1) + 'K'); return a.join('  ·  ');",
                    p("IRating"),
                    p("License")
                ),
                790.0,
                220.0,
                0,
            ),
            ("Gap", format!("var g = {}; if (g == null || {me}) return ''; return Math.abs(g).toFixed(1);", p("Gap")), 1020.0, 228.0, 2),
        ];
        for (f, v, x, w, align) in cells {
            let c = if f == "Rating" { None } else { Some(color.clone()) };
            items.push(text(&format!("{name}{f}"), x, t, w, 36.0, 24.0, "Bold", if f == "Rating" { DIM } else { TEXT }, align, "", Some(v), c));
        }
    }
    bottom_row(
        &mut items,
        vec![
            ("YOUR RATING", format!("var i = {}; return i ? (i / 1000).toFixed(2) + 'K' : '—';", prop("Rel.0.IRating"))),
            ("LICENCE", format!("var l = {}; return l ? String(l) : '—';", prop("Rel.0.License"))),
            ("INCIDENTS", format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents"))),
        ],
    );
    items
}

/// A standings cell: field, value (JavaScript), left, width, alignment, colour (JavaScript).
type StdCell<'a> = (&'a str, String, f64, f64, i32, Option<String>);

/// Page 3, the standings of your class: the top of it, or the leaders and the cars round you.
fn race_standings() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, "STANDINGS");
    let cols: [(&str, f64, f64, i32); 7] = [
        ("POS", 32.0, 50.0, 2),
        ("#", 100.0, 70.0, 0),
        ("DRIVER", 180.0, 450.0, 0),
        ("GAP", 640.0, 150.0, 2),
        ("INTERVAL", 800.0, 150.0, 2),
        ("LAST LAP", 960.0, 160.0, 2),
        ("STOPS", 1130.0, 118.0, 2),
    ];
    for (label, x, w, align) in cols {
        items.push(text(&format!("StdHead{}", label.replace(['#', ' '], "No")), x, 30.0, w, 18.0, 13.0, "SemiBold", LABEL, align, label, None, None));
    }
    for k in 1..=super::topics::EXTERNAL_STANDINGS {
        let p = |f: &str| prop(&format!("Std.{k}.{f}"));
        let t = 50.0 + (k - 1) as f64 * 30.0;
        let name = format!("Std{k}");
        let me = p("Me");
        items.push(rect(&format!("{name}Bg"), 24.0, t + 1.0, W - 48.0, 28.0, 6.0, "#00000000", Some(format!("return {me} ? '#FF1A1F28' : '#00000000';"))));
        let color = format!("return {me} ? '{AMBER}' : '{TEXT}';");
        let gap = |f: &str| format!("var g = {}; if (g == null) return ''; return typeof g == 'string' ? g : g.toFixed(1);", p(f));
        let cells: [StdCell; 7] = [
            ("Pos", format!("var v = {}; return v ? String(v) : '';", p("Pos")), 32.0, 50.0, 2, Some(color.clone())),
            ("No", format!("var v = {}; return v ? '#' + v : '';", p("Number")), 100.0, 70.0, 0, None),
            ("Name", format!("var v = {}; return v ? String(v).toUpperCase() : '';", p("Name")), 180.0, 450.0, 0, Some(color.clone())),
            ("Gap", gap("Gap"), 640.0, 150.0, 2, None),
            ("Int", gap("Interval"), 800.0, 150.0, 2, None),
            ("Last", laptime(&p("Last")), 960.0, 160.0, 2, Some(format!("return {} ? '{PURPLE}' : '{TEXT}';", p("ClassBest")))),
            (
                "Stops",
                format!("if ({}) return 'PIT'; var v = {}; return v == null ? '' : String(v);", p("InPit"), p("Stops")),
                1130.0,
                118.0,
                2,
                Some(format!("return {} ? '{AMBER}' : '{DIM}';", p("InPit"))),
            ),
        ];
        for (f, v, x, w, align, c) in cells {
            items.push(text(
                &format!("{name}{f}"),
                x,
                t,
                w,
                30.0,
                21.0,
                "SemiBold",
                if f == "No" { DIM } else { TEXT },
                align,
                "",
                Some(v.replace("return '—';", "return '';").replace("? '—'", "? ''")),
                c,
            ));
        }
    }
    bottom_row(
        &mut items,
        vec![
            ("CLASS", format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Std.Class"))),
            ("CARS", num(&prop("Std.Cars"), 0)),
            ("SOF", format!("var v = {}; return v ? (v / 1000).toFixed(2) + 'K' : '—';", prop("Std.Sof"))),
            ("CLASS BEST", laptime(&prop("Std.ClassBest"))),
        ],
    );
    items
}

/// The track map drawn in a box: the outline as dots, every car in its class colour (dimmed in
/// the pits), you in white on top; fitted to the box without stretching (`Map.Aspect`).
fn map_dots(items: &mut Vec<Value>, prefix: &str, b: [f64; 4], dot: f64, car: f64, me: f64) {
    let [bx, by, bw, bh] = b;
    // The drawing's size in the box, and where it starts.
    let fit = format!("var a = {} || 1; var s = Math.min({bw} / a, {bh}); var dw = s * a, dh = s;", prop("Map.Aspect"));
    let place = |x: &str, y: &str, size: f64| {
        (
            js(format!("{fit} var v = {x}; return v == null ? -100 : {bx} + ({bw} - dw) / 2 + v * dw - {};", size / 2.0)),
            js(format!("{fit} var v = {y}; return v == null ? -100 : {by} + ({bh} - dh) / 2 + v * dh - {};", size / 2.0)),
        )
    };
    for i in 0..super::topics::EXTERNAL_MAP_POINTS {
        let mut d = rect(&format!("{prefix}Outline{i}"), bx, by, dot, dot, dot / 2.0, "#FF2E343E", None);
        let (l, t) = place(&prop(&format!("Map.X{i}")), &prop(&format!("Map.Y{i}")), dot);
        d["Bindings"] = json!({ "Left": l, "Top": t });
        items.push(d);
    }
    for k in 0..super::topics::EXTERNAL_MAP_CARS {
        let p = |f: &str| prop(&format!("Map.C{k}.{f}"));
        let mut d = rect(&format!("{prefix}Car{k}"), bx, by, car, car, car / 2.0, DIM, None);
        let (l, t) = place(&p("X"), &p("Y"), car);
        let color = format!(
            "var c = {}; var a = {} ? '66' : 'FF'; return (c && String(c).length == 7) ? '#' + a + String(c).slice(1) : '#' + a + 'A3ACBA';",
            p("Color"),
            p("InPit")
        );
        d["Bindings"] = json!({ "Left": l, "Top": t, "BackgroundColor": js(color) });
        items.push(d);
    }
    let mut m = rect(&format!("{prefix}MapMe"), bx, by, me, me, me / 2.0, "#FFFFFFFF", None);
    let (l, t) = place(&prop("Map.Me.X"), &prop("Map.Me.Y"), me);
    m["Bindings"] = json!({ "Left": l, "Top": t });
    items.push(m);
    items.push(text(
        &format!("{prefix}MapWait"),
        bx,
        by,
        bw,
        bh,
        (bh / 12.0).clamp(14.0, 22.0),
        "SemiBold",
        LABEL,
        1,
        "",
        Some(format!("return {} ? '' : 'THE MAP SHOWS ONCE THE TRACK IS KNOWN';", prop("Map.Ready"))),
        None,
    ));
}

/// Page 4, the track map: the outline, every car on it in its class colour, you in white.
fn race_map() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, "MAP");
    map_dots(&mut items, "", [330.0, 38.0, 620.0, 280.0], 7.0, 14.0, 22.0);
    // Either side: where you are, and the cars round you.
    field(
        &mut items,
        "MapCorner",
        32.0,
        38.0,
        260.0,
        0,
        "CORNER",
        None,
        format!("var c = {}; return c ? String(c).toUpperCase() : '—';", prop("Track.Corner")),
        34.0,
        TEXT,
        None,
    );
    field(
        &mut items,
        "MapPct",
        32.0,
        118.0,
        260.0,
        0,
        "LAP",
        None,
        format!("var p = {}; return p == null ? '—' : Math.round(p * 100) + '%';", prop("Track.LapPct")),
        34.0,
        TEXT,
        None,
    );
    field(
        &mut items,
        "MapPos",
        32.0,
        198.0,
        260.0,
        0,
        "POSITION",
        None,
        format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition")),
        34.0,
        TEXT,
        None,
    );
    for (k, (side, sign)) in [("Ahead", "−"), ("Behind", "+")].iter().enumerate() {
        field(
            &mut items,
            &format!("Map{side}"),
            988.0,
            38.0 + k as f64 * 100.0,
            260.0,
            2,
            "",
            Some(format!("var n = {}; return '{}' + (n ? ' · ' + String(n).toUpperCase() : '');", prop(&format!("Gap.{side}Name")), side.to_uppercase())),
            format!("var g = {}; return g == null ? '—' : '{sign}' + g.toFixed(1);", prop(&format!("Gap.{side}"))),
            34.0,
            TEXT,
            None,
        );
    }
    bottom_row(
        &mut items,
        vec![
            ("TRACK", format!("var n = {}; return n ? String(n).toUpperCase() : '—';", prop("Track.Name"))),
            ("LENGTH", format!("var v = {}; return v == null ? '—' : v.toFixed(2) + ' KM';", prop("Track.LengthKm"))),
        ],
    );
    items
}

/// Page 2, the car: its settings, the engine with ignition and starter, warnings, pedals.
fn race_car() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, "CAR");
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
        let color = SETTINGS.iter().find(|s| s.1 == label).map_or(TEXT, |s| s.4);
        field(&mut items, &format!("Set{k}"), x, y, 140.0, 0, label, None, v, 60.0, color, None);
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
    race_frame(&mut items, "TYRES");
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
    race_frame(&mut items, "STRATEGY");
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
        "A main page with what you need to drive (shift lights, revs, the gear inside the engine's ring, speed, laps left) and a dock of the other pages either side: Drive, Relative, Standings, Map, Car, Tyres and Strategy. Needs the Apex Overlays plugin.",
        1,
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
            wrap("8b2d4e6f-1a3c-4e5d-9f70-2b4c6d8e0f1a", vec![("Race", "c4d5e6f7-8091-4a2b-bc3d-4e5f60718293", race_items())], race_meta.clone()),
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
                let id = a.strip_prefix("ApexOverlays.").unwrap();
                let page = id.strip_prefix("Page.").is_some_and(|p| PAGE_IDS.contains(&p));
                let general = crate::actions::GENERAL.iter().any(|g| g.0 == id);
                assert!(page || general || crate::engine::pitcontrol::is_pit_action(id), "{a}");
            }
            if name == RACE {
                // Every page can be reached from the main one, and back.
                for p in &PAGE_IDS[1..] {
                    assert!(actions.contains(&format!("ApexOverlays.Page.{p}").as_str()), "{p}");
                }
                assert!(actions.contains(&"ApexOverlays.Page.MAIN"));
                // Each box cycles through its views with a tap.
                assert!(actions.contains(&"ApexOverlays.dashLeftNext") && actions.contains(&"ApexOverlays.dashRightNext"));
            }
            if name == PIT {
                // Every pit action has a button (the oval sides aside).
                for (id, _, _) in crate::engine::pitcontrol::ACTIONS {
                    assert!(matches!(*id, "tyresLeft" | "tyresRight") || actions.contains(&format!("ApexOverlays.{id}").as_str()), "{id}");
                }
            }
            let text = d.to_string();
            for p in text.split("$prop('ApexOverlays.").skip(1).map(|s| s.split('\'').next().unwrap()) {
                assert!(p == "Dash.Page" || props.iter().any(|x| x == p), "{name}: {p}");
            }
            for screen in d["Screens"].as_array().unwrap() {
                // The items, those inside layers (the race dashboard's pages) too.
                let mut items: Vec<&Value> = vec![];
                for i in screen["Items"].as_array().unwrap() {
                    match i["Childrens"].as_array() {
                        Some(c) => items.extend(c.iter()),
                        None => items.push(i),
                    }
                }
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
