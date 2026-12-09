//! Ready-made SimHub dashboards, 1280 × 400 (a wheel or dash screen, or a phone on its side),
//! installed with the SimHub plugin (`simhub::install`): their buttons run the plugin's
//! actions, their text reads its properties (and SimHub's own, for speed, gear and revs).
//!
//! - "Apex Overlays Pit Stop": set up the next iRacing stop. What is set (fuel, each tyre,
//!   pressures, compound, tear-off, fast repair, auto fuel) with a button for each change,
//!   the fuel calculator's numbers and what the last press did.
//! - "Apex Overlays Race": for driving. Shift lights, gear and speed, delta to your best,
//!   position, the cars ahead and behind, lap times and fuel.
//!
//! Written in SimHub Dash Studio's own format (.djson, version 2).

use serde_json::{json, Value};

pub const PIT: &str = "Apex Overlays Pit Stop";
pub const RACE: &str = "Apex Overlays Race";
const W: f64 = 1280.0;
const H: f64 = 400.0;

const BG: &str = "#FF07090D";
const CARD: &str = "#FF0F1319";
const LINE: &str = "#FF1F2733";
const KEY: &str = "#FF161C25";
const KEY_LINE: &str = "#FF2A3342";
const ON_FILL: &str = "#FF0F2E1D";
const ON_LINE: &str = "#FF2EAD5B";
const ON_TEXT: &str = "#FF7CF0AE";
const TEXT: &str = "#FFEEF1F6";
const DIM: &str = "#FF8A94A6";
const FAINT: &str = "#FF5A6578";
const ACCENT: &str = "#FFFF3D57";
const RED_TEXT: &str = "#FFFF7A8A";
// Each card's colour: what it is about at a glance.
const CYAN: &str = "#FF22D3EE";
const AMBER: &str = "#FFFFB020";
const VIOLET: &str = "#FFA78BFA";
const LIME: &str = "#FF4ADE80";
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

/// The colour of each card, by name.
fn accent_of(card: &str) -> Option<&'static str> {
    Some(match card {
        "Left" | "TMid" | "RaceCard" => CYAN,
        "Centre" | "EngineCard" => ACCENT,
        "Right" | "FuelCard" => AMBER,
        "Strip" | "TLF" | "TRF" | "TLR" | "TRR" | "TyreCard" => VIOLET,
        "SetCard" | "StopCard" | "ServiceCard" => LIME,
        _ => return None,
    })
}

/// A colour at another opacity ("#FF22D3EE", "33" → "#3322D3EE").
fn alpha(color: &str, a: &str) -> String {
    format!("#{a}{}", &color[3..])
}

fn num_of(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

/// Puts `item` just before the item called `name` (drawn under it).
fn insert_before(items: &mut Vec<Value>, name: &str, item: Value) {
    let at = items.iter().position(|i| i["Name"] == name).unwrap_or(items.len());
    items.insert(at, item);
}

/// The finishing look, over a page's items: the bundled type throughout, each card in its
/// colour (an outline in it, a tint along its top and a bar on its edge, its title in it),
/// captions a touch brighter, sharper shift lights.
fn style(mut items: Vec<Value>) -> Vec<Value> {
    // Cards: (name, accent, box).
    let cards: Vec<(String, &str, [f64; 4])> = items
        .iter()
        .filter_map(|i| {
            let n = i["Name"].as_str()?.strip_suffix("Line")?;
            let a = accent_of(n)?;
            Some((n.to_string(), a, [num_of(i, "Left"), num_of(i, "Top"), num_of(i, "Width"), num_of(i, "Height")]))
        })
        .collect();
    for (name, accent, [l, t, w, h]) in &cards {
        if let Some(line) = items.iter_mut().find(|i| i["Name"] == format!("{name}Line")) {
            line["BackgroundColor"] = json!(alpha(accent, "66"));
        }
        let radius =
            items.iter().find(|i| i["Name"] == format!("{name}Fill")).map(|i| i["BorderStyle"]["RadiusTopLeft"].as_f64().unwrap_or(20.0)).unwrap_or(20.0);
        let at = items.iter().position(|i| i["Name"] == format!("{name}Fill")).map_or(items.len(), |p| p + 1);
        let mut tint = rect(&format!("{name}Tint"), l + 1.5, t + 1.5, w - 3.0, (h * 0.5).min(30.0), radius, &alpha(accent, "12"), None, None);
        tint["BorderStyle"]["RadiusBottomLeft"] = json!(0.0);
        tint["BorderStyle"]["RadiusBottomRight"] = json!(0.0);
        let bar = rect(&format!("{name}Bar"), l + radius, *t, 56.0, 3.0, 1.5, accent, None, None);
        items.insert(at, bar);
        items.insert(at, tint);
    }
    let card_at = |l: f64, t: f64| cards.iter().find(|(_, _, b)| l >= b[0] && l <= b[0] + b[2] && t >= b[1] && t <= b[1] + b[3]).map(|c| c.1);
    for i in items.iter_mut() {
        let name = i["Name"].as_str().unwrap_or_default().to_string();
        if i.get("IsTextItem").is_some() {
            i["Font"] = json!(FONT);
            let size = num_of(i, "FontSize");
            let weight = match i["FontWeight"].as_str().unwrap_or("Normal") {
                "Normal" => "Medium",
                "SemiBold" => "SemiBold",
                _ if size >= 40.0 => "ExtraBold",
                _ => "Bold",
            };
            i["FontWeight"] = json!(weight);
            // The narrow type takes a little more size for the same width.
            i["FontSize"] = json!((size * if size >= 16.0 { 1.14 } else { 1.12 }).round());
            if i["TextColor"] == FAINT {
                i["TextColor"] = json!("#FF8792A6");
            }
            // A card's title in its colour.
            if name.ends_with("Title") && name != "Title" && size <= 13.0 {
                if let Some(a) = card_at(num_of(i, "Left"), num_of(i, "Top")) {
                    i["TextColor"] = json!(a);
                }
            }
        }
        // Shift lights: taller, squarer, darker when off.
        if name.starts_with("Shift") && i.get("IsRectangleItem").is_some() {
            i["Top"] = json!(11.0);
            i["Height"] = json!(20.0);
            for k in ["RadiusTopLeft", "RadiusTopRight", "RadiusBottomLeft", "RadiusBottomRight"] {
                i["BorderStyle"][k] = json!(4.0);
            }
            if let Some(e) = i["Bindings"]["BackgroundColor"]["Formula"]["Expression"].as_str() {
                let e = e.replace(&format!("'{LINE}'"), "'#FF11151C'");
                i["Bindings"]["BackgroundColor"]["Formula"]["Expression"] = json!(e);
            }
        }
    }
    items
}

/// One of SimHub's own properties (speed, gear, revs), as a dashboard reads it in JavaScript.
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

/// A rounded rectangle; its colour and width can follow the data.
#[allow(clippy::too_many_arguments)]
fn rect(name: &str, l: f64, t: f64, w: f64, h: f64, radius: f64, color: &str, color_js: Option<String>, width_js: Option<String>) -> Value {
    let mut v = json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.RectangleItem, SimHub.Plugins",
        "IsRectangleItem": true,
        "BackgroundColor": color,
        "BorderStyle": { "RadiusTopLeft": radius, "RadiusTopRight": radius, "RadiusBottomLeft": radius, "RadiusBottomRight": radius },
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    });
    let mut b = serde_json::Map::new();
    if let Some(c) = color_js {
        b.insert("BackgroundColor".into(), js(c));
    }
    if let Some(wj) = width_js {
        b.insert("Width".into(), js(wj));
    }
    if !b.is_empty() {
        v["Bindings"] = Value::Object(b);
    }
    v
}

/// An outlined panel: a 1.5 px line round a fill (both can follow the data).
#[allow(clippy::too_many_arguments)]
fn panel(
    items: &mut Vec<Value>,
    name: &str,
    l: f64,
    t: f64,
    w: f64,
    h: f64,
    radius: f64,
    line: &str,
    fill: &str,
    line_js: Option<String>,
    fill_js: Option<String>,
) {
    items.push(rect(&format!("{name}Line"), l, t, w, h, radius, line, line_js, None));
    items.push(rect(&format!("{name}Fill"), l + 1.5, t + 1.5, w - 3.0, h - 3.0, (radius - 1.5).max(0.0), fill, fill_js, None));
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
        "Font": "Segoe UI", "FontWeight": weight, "FontSize": size,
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

/// The tap area that runs an action (on top of what is drawn for it).
fn tap(name: &str, l: f64, t: f64, w: f64, h: f64, action: &str) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.ButtonItem, SimHub.Plugins",
        "AutoSize": false,
        "SimulatedKey": 0,
        "SimulatedKeyV2": { "Win": false, "Ctrl": false, "Alt": false, "Shift": false },
        "SimulateKey": false,
        "TriggerAction": format!("ApexOverlays.{action}"),
        "TriggerSimHubInputName": "",
        "TriggerControlMapperRoleName": "",
        "ButtonStyle": 0, "IsEnabled": true, "DisabledOpacity": 50, "PressedOpacity": 55,
        "BackgroundColor": "#00FFFFFF",
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name,
    })
}

/// How a key looks: plain, lit green while `on_js` is true, or the one main action (accent).
enum Look {
    Plain,
    On(String),
    Primary,
}

/// A key: outlined, its label (two lines: a small caption over a big value, or one), the tap area.
#[allow(clippy::too_many_arguments)]
fn key(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64, label: &str, value_js: Option<String>, action: &str, look: Look) {
    let (line, fill, txt, line_js, fill_js, txt_js) = match &look {
        Look::Plain => (KEY_LINE, KEY, TEXT, None, None, None),
        Look::Primary => (ACCENT, ACCENT, "#FFFFFFFF", None, None, None),
        Look::On(c) => (
            KEY_LINE,
            KEY,
            TEXT,
            Some(format!("return {c} ? '{ON_LINE}' : '{KEY_LINE}';")),
            Some(format!("return {c} ? '{ON_FILL}' : '{KEY}';")),
            Some(format!("return {c} ? '{ON_TEXT}' : '{TEXT}';")),
        ),
    };
    panel(items, &format!("{name}Key"), l, t, w, h, 16.0, line, fill, line_js, fill_js);
    match value_js {
        // A caption and a live value under it (a tyre: "LEFT FRONT" over its pressure).
        Some(v) => {
            items.push(text(&format!("{name}Caption"), l, t + 14.0, w, 24.0, 15.0, "SemiBold", DIM, 1, label, None, None));
            items.push(text(&format!("{name}Value"), l, t + 38.0, w, h - 52.0, 40.0, "Bold", txt, 1, "", Some(v), txt_js));
        }
        None => {
            let size = if label.chars().count() > 10 { 19.0 } else { 22.0 };
            items.push(text(&format!("{name}Label"), l, t, w, h, size, "Bold", txt, 1, label, None, txt_js));
        }
    }
    items.push(tap(name, l, t, w, h, action));
}

/// A soft glow round something lit (a green halo while `on_js` is true, nothing otherwise).
#[allow(clippy::too_many_arguments)]
fn glow(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64, radius: f64, on_js: &str) {
    for (k, (grow, alpha)) in [(10.0, "14"), (5.0, "2A")].iter().enumerate() {
        items.push(rect(
            &format!("{name}Glow{k}"),
            l - grow,
            t - grow,
            w + 2.0 * grow,
            h + 2.0 * grow,
            radius + grow,
            "#00000000",
            Some(format!("return {on_js} ? '#{alpha}2EAD5B' : '#00000000';")),
            None,
        ));
    }
}

/// A pill toggle with a status dot: lit green while `on_js` is true.
#[allow(clippy::too_many_arguments)]
fn toggle(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64, label: &str, action: &str, on_js: &str) {
    glow(items, name, l, t, w, h, h / 2.0, on_js);
    panel(
        items,
        &format!("{name}Key"),
        l,
        t,
        w,
        h,
        h / 2.0,
        KEY_LINE,
        KEY,
        Some(format!("return {on_js} ? '{ON_LINE}' : '{KEY_LINE}';")),
        Some(format!("return {on_js} ? '{ON_FILL}' : '{KEY}';")),
    );
    let d = 10.0;
    items.push(rect(
        &format!("{name}Dot"),
        l + 18.0,
        t + (h - d) / 2.0,
        d,
        d,
        d / 2.0,
        FAINT,
        Some(format!("return {on_js} ? '{ON_LINE}' : '{FAINT}';")),
        None,
    ));
    items.push(text(
        &format!("{name}Label"),
        l + 36.0,
        t,
        w - 46.0,
        h,
        15.0,
        "Bold",
        TEXT,
        0,
        label,
        None,
        Some(format!("return {on_js} ? '{ON_TEXT}' : '{DIM}';")),
    ));
    items.push(tap(name, l, t, w, h, action));
}

/// A capsule split into tap segments (a segmented control): (label or live text, action).
#[allow(clippy::too_many_arguments)]
fn segments(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64, parts: &[(&str, Option<String>, &str, f64)]) {
    panel(items, &format!("{name}Capsule"), l, t, w, h, h / 2.0, KEY_LINE, KEY, None, None);
    let total: f64 = parts.iter().map(|p| p.3).sum();
    let mut x = l;
    for (k, (label, live, action, share)) in parts.iter().enumerate() {
        let sw = w * share / total;
        if k > 0 {
            items.push(rect(&format!("{name}Divider{k}"), x, t + h * 0.25, 1.5, h * 0.5, 0.0, KEY_LINE, None, None));
        }
        let big = label.chars().count() <= 2;
        items.push(text(
            &format!("{name}Part{k}"),
            x,
            t,
            sw,
            h,
            if big { (h * 0.42).min(34.0) } else { 14.0 },
            if big { "SemiBold" } else { "Bold" },
            if big { TEXT } else { DIM },
            1,
            label,
            live.clone(),
            None,
        ));
        if !action.is_empty() {
            items.push(tap(&format!("{name}{k}"), x, t, sw, h, action));
        }
        x += sw;
    }
}

/// The radius of a key's two rectangles (line and fill), after it is made.
fn round_key(items: &mut [Value], name: &str, radius: f64) {
    for part in ["KeyLine", "KeyFill"] {
        if let Some(v) = items.iter_mut().find(|i| i["Name"] == format!("{name}{part}")) {
            let r = if part == "KeyFill" { radius - 1.5 } else { radius };
            for k in ["RadiusTopLeft", "RadiusTopRight", "RadiusBottomLeft", "RadiusBottomRight"] {
                v["BorderStyle"][k] = json!(r);
            }
        }
    }
}

/// Header: a live dot, the title, and a pill with `status_js` on the right.
fn header(items: &mut Vec<Value>, title: &str, status_js: String) {
    items.push(rect("LiveDot", 26.0, 22.0, 12.0, 12.0, 6.0, ACCENT, Some(format!("return {} ? '{ACCENT}' : '{FAINT}';", prop("Connected"))), None));
    items.push(text("Title", 48.0, 10.0, 360.0, 36.0, 22.0, "Bold", TEXT, 0, title, None, None));
    panel(items, "Toast", 760.0, 10.0, 504.0, 36.0, 18.0, LINE, CARD, None, None);
    items.push(text("Message", 776.0, 10.0, 472.0, 36.0, 15.0, "SemiBold", TEXT, 1, "", Some(status_js), None));
}

/// Fuel and gallons in the user's units (`v`: a JavaScript expression in litres).
fn vol(v: &str) -> String {
    format!("({} ? ({v} * 0.264172).toFixed(1) + ' gal' : {v}.toFixed(1) + ' L')", prop("Imperial"))
}

/// The pit stop dashboard's items.
fn pit_items() -> Vec<Value> {
    let mut items: Vec<Value> = vec![rect("Background", 0.0, 0.0, W, H, 0.0, BG, None, None)];
    header(
        &mut items,
        "Pit stop",
        format!("if (!{}) return 'Apex Overlays is not running'; var m = {}; return m ? m : 'Ready';", prop("Connected"), prop("Pit.Message")),
    );
    let top = 58.0;
    let ch = H - top - 12.0;

    // Fuel card.
    panel(&mut items, "FuelCard", 16.0, top, 488.0, ch, 24.0, LINE, CARD, None, None);
    items.push(text("FuelTitle", 40.0, top + 12.0, 240.0, 20.0, 12.0, "Bold", FAINT, 0, "FUEL FOR THE STOP", None, None));
    items.push(text("ClearLabel", 360.0, top + 10.0, 120.0, 24.0, 12.0, "Bold", DIM, 2, "CLEAR ALL ✕", None, None));
    items.push(tap("Clear", 360.0, top + 4.0, 128.0, 34.0, "pitClear"));
    segments(
        &mut items,
        "FuelStepper",
        32.0,
        top + 42.0,
        456.0,
        84.0,
        &[
            ("−", None, "fuelRemove", 1.0),
            (
                "",
                Some(format!("var v = {}; if (!{} || v == null) return 'No fuel'; return '+' + {};", prop("Pit.FuelAdd"), prop("Pit.FuelOn"), vol("v"))),
                "",
                2.4,
            ),
            ("+", None, "fuelAdd", 1.0),
        ],
    );
    if let Some(v) = items.iter_mut().rev().find(|i| i["Name"] == "FuelStepperPart1") {
        v["FontSize"] = json!(42.0);
        v["FontWeight"] = json!("Bold");
        v["TextColor"] = json!(TEXT);
    }
    let bar = 456.0;
    let share =
        |v: &str| format!("var c = {}; var v = {v}; if (!c || v == null) return 0; return Math.max(0, Math.min(1, v / c)) * {bar};", prop("Fuel.Capacity"));
    items.push(rect("TankTrack", 32.0, top + 142.0, bar, 10.0, 5.0, LINE, None, None));
    items.push(rect("TankAfter", 32.0, top + 142.0, bar, 10.0, 5.0, "#FF1E7A4A", None, Some(share(&prop("Pit.FuelAfterStop")))));
    items.push(rect("TankNow", 32.0, top + 142.0, bar, 10.0, 5.0, "#FFDDE3EC", None, Some(share(&prop("Fuel.Level")))));
    items.push(text(
        "TankText",
        32.0,
        top + 156.0,
        bar,
        22.0,
        13.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var l = {}, a = {}, n = {}; if (l == null) return ''; var s = {} + '  →  ' + {}; if (n != null) s += '   ·   finish needs +' + {}; return s;",
            prop("Fuel.Level"),
            prop("Pit.FuelAfterStop"),
            prop("Fuel.ToAdd"),
            vol("l"),
            vol("a"),
            vol("n")
        )),
        None,
    ));
    key(&mut items, "FuelPlan", 32.0, top + 192.0, 270.0, 64.0, "FUEL TO FINISH", None, "fuelPlan", Look::Primary);
    round_key(&mut items, "FuelPlan", 32.0);
    key(&mut items, "FuelFull", 316.0, top + 192.0, 172.0, 64.0, "FILL UP", None, "fuelFull", Look::Plain);
    round_key(&mut items, "FuelFull", 32.0);
    items.push(text(
        "FuelCalc",
        32.0,
        top + 268.0,
        bar,
        42.0,
        13.0,
        "SemiBold",
        FAINT,
        0,
        "",
        Some(format!(
            "function f(v) {{ return v == null ? '—' : v.toFixed(1); }} return 'LAPS IN TANK ' + f({}) + '     LAPS TO GO ' + f({}) + '     STOPS ' + ({} == null ? '—' : {});",
            prop("Fuel.LapsInTank"),
            prop("Fuel.LapsToGo"),
            prop("Fuel.Stops"),
            prop("Fuel.Stops")
        )),
        None,
    ));

    // Service card: the toggles.
    panel(&mut items, "ServiceCard", 520.0, top, 232.0, ch, 24.0, LINE, CARD, None, None);
    items.push(text("ServiceTitle", 544.0, top + 12.0, 200.0, 20.0, 12.0, "Bold", FAINT, 0, "SERVICE", None, None));
    let (tw, th, tg) = (200.0, 56.0, 14.0);
    for (k, (name, label, action, p)) in [
        ("FuelOnOff", "Refuel", "fuelToggle", "Pit.FuelOn"),
        ("AutoFuel", "Auto fuel", "autoFuelToggle", "Pit.AutoFuel"),
        ("Tearoff", "Tear-off", "tearoffToggle", "Pit.TearOff"),
        ("FastRepair", "Fast repair", "fastRepairToggle", "Pit.FastRepair"),
    ]
    .iter()
    .enumerate()
    {
        toggle(&mut items, name, 536.0, top + 44.0 + k as f64 * (th + tg), tw, th, label, action, &prop(p));
    }

    // Tyre card.
    panel(&mut items, "TyreCard", 768.0, top, 496.0, ch, 24.0, LINE, CARD, None, None);
    items.push(text("TyreTitle", 792.0, top + 12.0, 200.0, 20.0, 12.0, "Bold", FAINT, 0, "TYRES", None, None));
    items.push(text(
        "Compound",
        1040.0,
        top + 12.0,
        200.0,
        20.0,
        12.0,
        "Bold",
        ON_TEXT,
        2,
        "",
        Some(format!("var c = {}; return c ? String(c).toUpperCase() : '';", prop("Pit.Compound"))),
        None,
    ));
    panel(&mut items, "Car", 944.0, top + 42.0, 144.0, 196.0, 48.0, LINE, "#FF0A0D12", None, None);
    items.push(rect("CarNose", 996.0, top + 50.0, 40.0, 5.0, 2.5, KEY_LINE, None, None));
    items.push(rect("CarCockpit", 990.0, top + 118.0, 52.0, 56.0, 18.0, LINE, None, None));
    let imperial = prop("Imperial");
    let pressure = |c: &str| {
        format!(
            "var p = {}; if (p == null) return '—'; return {imperial} ? (p * 0.145038).toFixed(1) : String(Math.round(p));",
            prop(&format!("Pit.Pressure{c}"))
        )
    };
    let unit = format!("return {imperial} ? 'PSI' : 'KPA';");
    for (i, (c, caption)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let l = if i % 2 == 0 { 784.0 } else { 1104.0 };
        let t = top + if i < 2 { 42.0 } else { 146.0 };
        let on = prop(&format!("Pit.Tyre{c}"));
        glow(&mut items, &format!("Tyre{c}"), l, t, 144.0, 92.0, 22.0, &on);
        key(&mut items, &format!("Tyre{c}"), l, t, 144.0, 92.0, caption, Some(pressure(c)), &format!("tyre{c}"), Look::On(on));
        round_key(&mut items, &format!("Tyre{c}"), 22.0);
        // Smaller type to fit the shorter key.
        for (part, size, top_at, height) in [("Caption", 11.0, 8.0, 18.0), ("Value", 30.0, 26.0, 40.0)] {
            if let Some(v) = items.iter_mut().find(|i| i["Name"] == format!("Tyre{c}{part}")) {
                v["FontSize"] = json!(size);
                v["Top"] = json!(t + top_at);
                v["Height"] = json!(height);
            }
        }
        items.push(text(&format!("Tyre{c}Unit"), l, t + 66.0, 144.0, 18.0, 10.0, "Bold", FAINT, 1, "", Some(unit.clone()), None));
    }
    let row = top + 254.0;
    segments(
        &mut items,
        "TyreSet",
        784.0,
        row,
        196.0,
        60.0,
        &[("ALL", None, "tyresAll", 1.0), ("FRONT", None, "tyresFront", 1.2), ("REAR", None, "tyresRear", 1.1)],
    );
    segments(&mut items, "Pressure", 990.0, row, 150.0, 60.0, &[("−", None, "pressureDown", 1.0), ("PSI", None, "", 1.0), ("+", None, "pressureUp", 1.0)]);
    if let Some(v) = items.iter_mut().find(|i| i["Name"] == "PressurePart1") {
        v["Bindings"] = json!({ "Text": js(format!("return {imperial} ? 'PSI' : 'KPA';")) });
    }
    panel(&mut items, "CompoundKey", 1150.0, row, 98.0, 60.0, 30.0, KEY_LINE, KEY, None, None);
    items.push(text("CompoundLabel", 1150.0, row, 98.0, 60.0, 13.0, "Bold", TEXT, 1, "TYRE ›", None, None));
    items.push(tap("CompoundNext", 1150.0, row, 98.0, 60.0, "compoundNext"));
    items
}

/// A figure with its caption over it: (caption, value) at (l, t), `w` wide.
#[allow(clippy::too_many_arguments)]
fn stat(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, caption: &str, value_js: String, size: f64, align: i32, color_js: Option<String>) {
    items.push(text(&format!("{name}Caption"), l, t, w, 18.0, 11.0, "Bold", FAINT, align, caption, None, None));
    items.push(text(&format!("{name}Value"), l, t + 16.0, w, size * 1.35, size, "Bold", TEXT, align, "", Some(value_js), color_js));
}

/// JavaScript: a number with `d` decimals, or a dash.
fn num(v: &str, d: usize) -> String {
    format!("var v = {v}; return (v == null || isNaN(v)) ? '—' : Number(v).toFixed({d});")
}

/// JavaScript: a lap time (seconds) as 1:43.981, or a dash.
fn laptime(v: &str) -> String {
    format!("var t = {v}; if (t == null || t <= 0) return '—'; var m = Math.floor(t / 60); var s = t - m * 60; return (m > 0 ? m + ':' + (s < 10 ? '0' : '') : '') + s.toFixed(3);")
}

/// JavaScript: a signed delta (+0.214 / −0.214) and its colour (red slower, green faster).
fn signed(v: &str, d: usize) -> (String, String) {
    (
        format!("var x = {v}; if (x == null) return '—'; return (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed({d});"),
        format!("var x = {v}; if (x == null) return '{TEXT}'; return x > 0.005 ? '{RED_TEXT}' : x < -0.005 ? '{ON_TEXT}' : '{TEXT}';"),
    )
}

/// The race dashboard's pages: the shift lights and page tabs on each, then the page.
const PAGES: [&str; 4] = ["DRIVE", "CAR", "TYRES", "STRATEGY"];

/// A button that presses a key on the PC (SimHub sends it to the game, which must have the
/// focus): `vk` is the Windows key code (I = 73, S = 83).
fn key_press(name: &str, l: f64, t: f64, w: f64, h: f64, vk: u32) -> Value {
    let mut b = tap(name, l, t, w, h, "");
    b["TriggerAction"] = json!("None");
    b["SimulateKey"] = json!(true);
    b["SimulatedKey"] = json!(vk);
    b
}

/// What every race page has: the flag along the top edge, the page tabs (a tap on them goes
/// to the next page), shift lights and the session clock.
fn race_frame(items: &mut Vec<Value>, page: usize) {
    items.push(rect("Background", 0.0, 0.0, W, H, 0.0, BG, None, None));
    let flag = format!(
        "if ({}) return '#FFFFC233'; if ({}) return '#FF3D9BFF'; if ({}) return '#FFFFFFFF'; if ({}) return '#FFDDE3EC'; if ({}) return '#FF2EAD5B'; return '#00000000';",
        core("Flag_Yellow"),
        core("Flag_Blue"),
        core("Flag_White"),
        core("Flag_Checkered"),
        core("Flag_Green")
    );
    items.push(rect("Flag", 0.0, 0.0, W, 4.0, 0.0, "#00000000", Some(flag), None));
    for (k, p) in PAGES.iter().enumerate() {
        let l = 16.0 + k as f64 * 58.0;
        let on = k == page;
        items.push(rect(&format!("Tab{k}"), l, 10.0, 54.0, 24.0, 12.0, if on { KEY_LINE } else { CARD }, None, None));
        items.push(text(&format!("Tab{k}Label"), l, 10.0, 54.0, 24.0, 9.0, "Bold", if on { TEXT } else { FAINT }, 1, p, None, None));
    }
    let mut next = tap("NextPage", 10.0, 4.0, 236.0, 36.0, "");
    next["TriggerAction"] = json!("None");
    next["Behavior"] = json!({ "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Behaviors.Buttons.NextScreenBehavior, SimHub.Plugins" });
    items.push(next);
    // Shift lights from the app's revs (SimHub's when it has none): green, yellow, red, all
    // blue at the shift point.
    let n = 20;
    let (sl, sw, sg) = (256.0, 36.0, 4.0);
    let rpm = format!(
        "var r = {} || {} || 0; var red = {} || {} || 8000; var sh = {} || red * 0.97; var f = r / sh;",
        prop("Car.Rpm"),
        core("Rpms"),
        prop("Car.RedlineRpm"),
        core("MaxRpm"),
        prop("Car.ShiftRpm")
    );
    for i in 0..n {
        let at = 0.80 + 0.19 * i as f64 / (n - 1) as f64;
        let color = if i < 8 {
            "#FF2EAD5B"
        } else if i < 15 {
            "#FFFFC233"
        } else {
            "#FFFF3D57"
        };
        items.push(rect(
            &format!("Shift{i}"),
            sl + i as f64 * (sw + sg),
            14.0,
            sw,
            14.0,
            7.0,
            LINE,
            Some(format!("{rpm} if (f >= 1) return '#FF3D9BFF'; return f >= {at:.4} ? '{color}' : '{LINE}';")),
            None,
        ));
    }
    items.push(text(
        "Clock",
        1068.0,
        8.0,
        196.0,
        28.0,
        16.0,
        "Bold",
        DIM,
        2,
        "",
        Some(format!(
            "var t = {}, l = {}; if (l != null) return l + ' laps left'; if (t == null) return ''; var h = Math.floor(t / 3600), m = Math.floor(t % 3600 / 60), s = Math.floor(t % 60); return (h > 0 ? h + ':' + (m < 10 ? '0' : '') : '') + m + ':' + (s < 10 ? '0' : '') + s;",
            prop("Session.TimeLeft"),
            prop("Session.LapsLeft")
        )),
        None,
    ));
}

/// JavaScript: a car setting (TC, ABS, map...) or a dash when the car has none.
fn setting(name: &str, d: usize) -> String {
    format!("var v = {}; return v == null ? '—' : Number(v).toFixed({d});", prop(name))
}

/// A small label-over-value chip (a setting, a warning).
#[allow(clippy::too_many_arguments)]
fn chip(
    items: &mut Vec<Value>,
    name: &str,
    l: f64,
    t: f64,
    w: f64,
    h: f64,
    caption: &str,
    value_js: String,
    fill_js: Option<String>,
    value_color_js: Option<String>,
) {
    panel(items, &format!("{name}Box"), l, t, w, h, 12.0, LINE, KEY, None, fill_js);
    items.push(text(&format!("{name}Caption"), l, t + 6.0, w, 14.0, 9.0, "Bold", FAINT, 1, caption, None, None));
    items.push(text(&format!("{name}Value"), l, t + 18.0, w, h - 22.0, (h * 0.42).min(24.0), "Bold", TEXT, 1, "", Some(value_js), value_color_js));
}

/// Page 1, driving: position and lap times; gear, speed, revs, pedals and the car's settings;
/// delta, the cars round you and fuel; where you are on the lap.
fn race_drive() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 0);

    // Left: position, lap, incidents, then the lap times.
    panel(&mut items, "Left", 16.0, 44.0, 330.0, 296.0, 24.0, LINE, CARD, None, None);
    stat(&mut items, "Pos", 36.0, 52.0, 130.0, "POSITION", format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition")), 40.0, 0, None);
    stat(&mut items, "Lap", 170.0, 52.0, 70.0, "LAP", num(&prop("Lap"), 0), 26.0, 0, None);
    stat(&mut items, "Inc", 240.0, 52.0, 86.0, "INC", format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents")), 26.0, 2, None);
    items.push(text(
        "Field",
        36.0,
        116.0,
        290.0,
        18.0,
        12.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var p = {}, n = {}, s = {}; var a = []; if (p) a.push('P' + p + '/' + n + ' overall'); if (s) a.push('stint lap ' + s); return a.join('  ·  ');",
            prop("Position"),
            prop("Session.Cars"),
            prop("Lap.Stint")
        )),
        None,
    ));
    items.push(rect("LeftRule", 36.0, 136.0, 290.0, 1.5, 0.0, LINE, None, None));
    let (dall, dall_c) = signed(&prop("Delta.AllTimeBest"), 3);
    let rows: [(&str, String, &str, Option<String>); 5] = [
        ("LAST", laptime(&prop("Lap.Last")), TEXT, None),
        ("BEST", laptime(&prop("Lap.Best")), "#FFC79BFF", None),
        ("BEST EVER", laptime(&prop("Lap.AllTimeBest")), DIM, None),
        ("PREDICTED", laptime(&prop("Delta.PredictedLap")), TEXT, None),
        ("VS EVER", dall, TEXT, Some(dall_c)),
    ];
    for (k, (label, v, color, c)) in rows.into_iter().enumerate() {
        let t = 142.0 + k as f64 * 38.0;
        items.push(text(&format!("Time{k}Label"), 36.0, t, 120.0, 36.0, 10.0, "Bold", FAINT, 0, label, None, None));
        items.push(text(&format!("Time{k}"), 140.0, t, 186.0, 36.0, 21.0, "Bold", color, 2, "", Some(v), c));
    }

    // Centre: engine state, gear, speed and revs, the pedals, then the car's settings.
    panel(&mut items, "Centre", 362.0, 44.0, 556.0, 296.0, 24.0, LINE, CARD, None, None);
    let engine = format!(
        "if ({}) return 'STALLED'; if (!{}) return 'ENGINE OFF'; if ({}) return 'PIT LIMITER'; return 'RUNNING';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    let engine_c = format!(
        "if ({}) return '{RED_TEXT}'; if (!{}) return '{FAINT}'; if ({}) return '#FFFFC233'; return '{ON_TEXT}';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    items.push(text(
        "Engine",
        410.0,
        52.0,
        200.0,
        20.0,
        11.0,
        "Bold",
        ON_TEXT,
        0,
        "",
        Some(format!("return '● ' + (function() {{ {engine} }})();")),
        Some(engine_c),
    ));
    items.push(text(
        "Rpm",
        670.0,
        52.0,
        200.0,
        20.0,
        11.0,
        "Bold",
        DIM,
        2,
        "",
        Some(format!("var r = {}; return r == null ? '' : Math.round(r) + ' RPM';", prop("Car.Rpm"))),
        None,
    ));
    items.push(text(
        "Gear",
        540.0,
        60.0,
        200.0,
        130.0,
        112.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("var g = {}; if (g == null) return '–'; return g < 0 ? 'R' : g == 0 ? 'N' : String(g);", prop("Car.Gear"))),
        None,
    ));
    items.push(text(
        "Speed",
        540.0,
        180.0,
        200.0,
        34.0,
        24.0,
        "SemiBold",
        DIM,
        1,
        "",
        Some(format!(
            "var k = {}, m = {}; if (k == null) return ''; return {} ? Math.round(m) + ' mph' : Math.round(k) + ' km/h';",
            prop("Car.SpeedKmh"),
            prop("Car.SpeedMph"),
            prop("Imperial")
        )),
        None,
    ));
    // The pedals: brake and clutch left, throttle right, filling from the bottom; G either side.
    let (pt, ph) = (80.0, 150.0);
    for (name, p, color, l) in
        [("Clutch", "Car.Clutch", "#FF3D9BFF", 386.0), ("Brake", "Car.Brake", ACCENT, 410.0), ("Throttle", "Car.Throttle", ON_LINE, 880.0)]
    {
        items.push(rect(&format!("{name}Track"), l, pt, 14.0, ph, 7.0, LINE, None, None));
        let f = format!("var v = {}; if (v == null) v = 0; var f = Math.max(0, Math.min(1, v));", prop(p));
        let mut bar = rect(&format!("{name}Bar"), l, pt, 14.0, ph, 7.0, color, None, None);
        bar["Bindings"] = json!({ "Height": js(format!("{f} return f * {ph};")), "Top": js(format!("{f} return {pt} + (1 - f) * {ph};")) });
        items.push(bar);
    }
    items.push(text(
        "GForce",
        440.0,
        190.0,
        110.0,
        40.0,
        11.0,
        "Bold",
        FAINT,
        0,
        "",
        Some(format!(
            "var a = {}, b = {}; if (a == null) return ''; return 'LAT ' + Math.abs(a).toFixed(1) + 'g\\nLONG ' + Math.abs(b).toFixed(1) + 'g';",
            prop("Car.LatG"),
            prop("Car.LongG")
        )),
        None,
    ));
    items.push(text(
        "Abs",
        740.0,
        190.0,
        124.0,
        40.0,
        11.0,
        "Bold",
        FAINT,
        2,
        "",
        Some(format!("var a = []; if ({}) a.push('ABS'); if ({}) a.push('REV LIMIT'); return a.join('\\n');", prop("Car.Abs"), prop("Engine.RevLimiter"))),
        Some("return '#FFFFC233';".to_string()),
    ));
    let settings = [
        ("BB", setting("Car.BrakeBias", 1)),
        ("TC", setting("Car.TC", 0)),
        ("TC2", setting("Car.TC2", 0)),
        ("ABS", setting("Car.ABS", 0)),
        ("MAP", setting("Car.ThrottleMap", 0)),
        ("MIX", setting("Car.FuelMix", 0)),
    ];
    let cw = (524.0 - 5.0 * 8.0) / 6.0;
    for (k, (cap, v)) in settings.into_iter().enumerate() {
        chip(&mut items, &format!("Set{k}"), 378.0 + k as f64 * (cw + 8.0), 248.0, cw, 80.0, cap, v, None, None);
    }

    // The gear lit in the colour of the revs (green, yellow, red, blue to shift).
    let zone = format!(
        "var r = {} || 0; var red = {} || 8000; var sh = {} || red * 0.97; var f = r / sh; var c = f >= 1 ? '3D9BFF' : f >= 0.94 ? 'FF3D57' : f >= 0.88 ? 'FFC233' : f >= 0.80 ? '2EAD5B' : '';",
        prop("Car.Rpm"),
        prop("Car.RedlineRpm"),
        prop("Car.ShiftRpm")
    );
    insert_before(
        &mut items,
        "Gear",
        rect("GearGlow", 570.0, 74.0, 140.0, 112.0, 34.0, "#00000000", Some(format!("{zone} return c ? '#2A' + c : '#0AFFFFFF';")), None),
    );
    if let Some(g) = items.iter_mut().find(|i| i["Name"] == "Gear") {
        g["Bindings"]["TextColor"] = js(format!("{zone} return c == '3D9BFF' ? '#FF7FC1FF' : '#FFFFFFFF';"));
    }
    // The position on a badge in the brand colour.
    insert_before(&mut items, "PosValue", rect("PosBadge", 36.0, 70.0, 104.0, 40.0, 10.0, ACCENT, None, None));
    if let Some(p) = items.iter_mut().find(|i| i["Name"] == "PosValue") {
        p["Left"] = json!(36.0);
        p["Width"] = json!(104.0);
        p["Top"] = json!(70.0);
        p["Height"] = json!(40.0);
        p["FontSize"] = json!(34.0);
        p["HorizontalAlignment"] = json!(1);
        p["TextColor"] = json!("#FFFFFFFF");
    }

    // Right: delta, the cars ahead and behind, fuel.
    panel(&mut items, "Right", 934.0, 44.0, 330.0, 296.0, 24.0, LINE, CARD, None, None);
    let delta = format!("var d = {}; if (d == null) d = {};", prop("Delta.SessionBest"), prop("Delta.Game"));
    items.push(text("DeltaTitle", 954.0, 52.0, 200.0, 16.0, 10.0, "Bold", FAINT, 0, "DELTA · SESSION BEST", None, None));
    items.push(text(
        "Delta",
        954.0,
        66.0,
        290.0,
        40.0,
        32.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("{delta} if (d == null) return '—'; return (d > 0 ? '+' : d < 0 ? '−' : '') + Math.abs(d).toFixed(3);")),
        Some(format!("{delta} if (d == null) return '{TEXT}'; return d > 0.005 ? '{RED_TEXT}' : d < -0.005 ? '{ON_TEXT}' : '{TEXT}';")),
    ));
    // The delta on a pill tinted green (faster) or red (slower).
    insert_before(
        &mut items,
        "Delta",
        rect(
            "DeltaPill",
            950.0,
            68.0,
            168.0,
            40.0,
            20.0,
            "#00000000",
            Some(format!("{delta} if (d == null) return '#00000000'; return d > 0.005 ? '#33FF3D57' : d < -0.005 ? '#332EAD5B' : '#14FFFFFF';")),
            None,
        ),
    );
    if let Some(d) = items.iter_mut().find(|i| i["Name"] == "Delta") {
        d["Left"] = json!(950.0);
        d["Width"] = json!(168.0);
        d["Top"] = json!(68.0);
        d["Height"] = json!(40.0);
        d["HorizontalAlignment"] = json!(1);
    }
    let (mid, half) = (1099.0, 145.0);
    items.push(rect("DeltaTrack", mid - half, 112.0, 2.0 * half, 6.0, 3.0, LINE, None, None));
    items.push(rect(
        "DeltaSlow",
        mid,
        112.0,
        half,
        6.0,
        3.0,
        ACCENT,
        None,
        Some(format!("{delta} if (d == null || d <= 0) return 0; return Math.min(1, d) * {half};")),
    ));
    let mut fast = rect(
        "DeltaFast",
        mid - half,
        112.0,
        half,
        6.0,
        3.0,
        ON_LINE,
        None,
        Some(format!("{delta} if (d == null || d >= 0) return 0; return Math.min(1, -d) * {half};")),
    );
    fast["Bindings"]["Left"] = js(format!("{delta} if (d == null || d >= 0) return {mid}; return {mid} - Math.min(1, -d) * {half};"));
    items.push(fast);
    items.push(rect("DeltaMid", mid - 1.0, 106.0, 2.0, 18.0, 1.0, DIM, None, None));
    for (k, side) in ["Ahead", "Behind"].iter().enumerate() {
        let t = 130.0 + k as f64 * 56.0;
        items.push(text(
            &format!("{side}Name"),
            954.0,
            t,
            210.0,
            24.0,
            14.0,
            "SemiBold",
            TEXT,
            0,
            "",
            Some(format!(
                "var n = {}, p = {}; if (!n) return '{}  —'; return (p ? 'P' + p + '  ' : '') + n;",
                prop(&format!("Gap.{side}Name")),
                prop(&format!("Gap.{side}Position")),
                side.to_uppercase()
            )),
            None,
        ));
        let good = if k == 0 { "tr < 0" } else { "tr > 0" };
        items.push(text(
            &format!("{side}Trend"),
            954.0,
            t + 22.0,
            210.0,
            20.0,
            11.0,
            "SemiBold",
            DIM,
            0,
            "",
            Some(format!(
                "var tr = {}, c = {}; if (tr == null) return ''; var s = (tr < 0 ? 'closing ' : 'pulling away ') + Math.abs(tr).toFixed(2) + ' s/lap'; if (c != null) s += ' · ' + c.toFixed(0) + ' laps'; return s;",
                prop(&format!("Gap.{side}Trend")),
                prop(&format!("Gap.{side}LapsToCatch"))
            )),
            Some(format!("var tr = {}; if (tr == null) return '{DIM}'; return ({good}) ? '{ON_TEXT}' : '{RED_TEXT}';", prop(&format!("Gap.{side}Trend")))),
        ));
        items.push(text(
            &format!("{side}Gap"),
            1150.0,
            t,
            94.0,
            42.0,
            24.0,
            "Bold",
            TEXT,
            2,
            "",
            Some(format!("var g = {}; return g == null ? '—' : '{}' + g.toFixed(1);", prop(&format!("Gap.{side}")), if k == 0 { "−" } else { "+" })),
            None,
        ));
    }
    items.push(rect("RightRule", 954.0, 244.0, 290.0, 1.5, 0.0, LINE, None, None));
    stat(&mut items, "FuelLaps", 954.0, 252.0, 96.0, "FUEL LAPS", num(&prop("Fuel.LapsInTank"), 1), 20.0, 0, None);
    stat(
        &mut items,
        "FuelPer",
        1050.0,
        252.0,
        96.0,
        "PER LAP",
        format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v")),
        20.0,
        0,
        None,
    );
    stat(
        &mut items,
        "FuelEnd",
        1146.0,
        252.0,
        98.0,
        "AT FINISH",
        format!("var v = {}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", prop("Fuel.AtFinish"), vol("Math.abs(v)")),
        20.0,
        2,
        Some(format!("var v = {}; return v == null ? '{TEXT}' : v >= 0 ? '{ON_TEXT}' : '{RED_TEXT}';", prop("Fuel.AtFinish"))),
    );
    items.push(text(
        "FuelThisLap",
        954.0,
        306.0,
        290.0,
        26.0,
        11.0,
        "Bold",
        DIM,
        0,
        "",
        Some(format!(
            "var u = {}, d = {}; if (u == null) return ''; return 'THIS LAP ' + {} + (d == null ? '' : (d >= 0 ? '  ·  saving ' : '  ·  over ') + Math.abs(d).toFixed(2));",
            prop("Fuel.ThisLapUsed"),
            prop("Fuel.ThisLapDelta"),
            vol("u")
        )),
        Some(format!("var d = {}; return d == null ? '{DIM}' : d >= 0 ? '{ON_TEXT}' : '{RED_TEXT}';", prop("Fuel.ThisLapDelta"))),
    ));

    // Where you are on the lap: the corner, a strip with you and the cars ahead and behind.
    panel(&mut items, "Strip", 16.0, 350.0, 1248.0, 42.0, 21.0, LINE, CARD, None, None);
    items.push(text(
        "Corner",
        36.0,
        350.0,
        220.0,
        42.0,
        15.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("var c = {}; return c ? c : '—';", prop("Track.Corner"))),
        None,
    ));
    let (sx, sw) = (260.0, 880.0);
    items.push(rect("LapLine", sx, 369.0, sw, 4.0, 2.0, KEY_LINE, None, None));
    for (name, p, color, size) in
        [("DotBehind", "Track.BehindPct", RED_TEXT, 12.0), ("DotAhead", "Track.AheadPct", "#FFFFC233", 12.0), ("DotMe", "Track.LapPct", TEXT, 16.0)]
    {
        let mut dot = rect(name, sx, 371.0 - size / 2.0, size, size, size / 2.0, color, None, None);
        dot["Bindings"] = json!({
            "Left": js(format!("var p = {}; if (p == null) return -100; return {sx} + p * {sw} - {};", prop(p), size / 2.0)),
        });
        items.push(dot);
    }
    items.push(text(
        "LapPct",
        1150.0,
        350.0,
        94.0,
        42.0,
        13.0,
        "Bold",
        DIM,
        2,
        "",
        Some(format!("var p = {}; return p == null ? '' : Math.round(p * 100) + '%';", prop("Track.LapPct"))),
        None,
    ));
    items
}

/// Page 2, the car: its settings, the engine with ignition and starter, warning lights, pedals.
fn race_car() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 1);
    // Settings changed from the wheel.
    panel(&mut items, "SetCard", 16.0, 44.0, 620.0, 344.0, 24.0, LINE, CARD, None, None);
    items.push(text("SetTitle", 36.0, 52.0, 300.0, 18.0, 11.0, "Bold", FAINT, 0, "CAR SETTINGS", None, None));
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
    let (cw, ch) = ((588.0 - 3.0 * 8.0) / 4.0, 68.0);
    for (k, (cap, v)) in settings.into_iter().enumerate() {
        chip(&mut items, &format!("CS{k}"), 32.0 + (k % 4) as f64 * (cw + 8.0), 76.0 + (k / 4) as f64 * (ch + 8.0), cw, ch, cap, v, None, None);
    }
    // The engine.
    panel(&mut items, "EngineCard", 652.0, 44.0, 612.0, 344.0, 24.0, LINE, CARD, None, None);
    items.push(text("EngineTitle", 672.0, 52.0, 300.0, 18.0, 11.0, "Bold", FAINT, 0, "ENGINE", None, None));
    let state = format!(
        "if ({}) return 'STALLED'; if (!{}) return 'OFF'; if ({}) return 'PIT LIMITER'; return 'RUNNING';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    let state_c = format!(
        "if ({}) return '{RED_TEXT}'; if (!{}) return '{DIM}'; if ({}) return '#FFFFC233'; return '{ON_TEXT}';",
        prop("Engine.Stalled"),
        prop("Engine.Running"),
        prop("Engine.PitLimiter")
    );
    items.push(text("EngineState", 672.0, 70.0, 280.0, 52.0, 38.0, "Bold", TEXT, 0, "", Some(state), Some(state_c)));
    items.push(text(
        "EngineRpm",
        672.0,
        120.0,
        280.0,
        22.0,
        14.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var r = {}, s = {}; if (r == null) return ''; return Math.round(r) + ' rpm' + (s ? '  ·  shift ' + Math.round(s) : '');",
            prop("Car.Rpm"),
            prop("Car.ShiftRpm")
        )),
        None,
    ));
    // Ignition and starter: they press the game's keys (iRacing: I and S by default).
    for (k, (name, label, vk)) in [("Ignition", "IGNITION", 73u32), ("Starter", "STARTER", 83u32)].iter().enumerate() {
        let l = 968.0 + k as f64 * 140.0;
        panel(
            &mut items,
            &format!("{name}Key"),
            l,
            64.0,
            130.0,
            76.0,
            38.0,
            if k == 0 { ACCENT } else { KEY_LINE },
            if k == 0 { "#FF3A1219" } else { KEY },
            None,
            None,
        );
        items.push(text(&format!("{name}Label"), l, 64.0, 130.0, 76.0, 16.0, "Bold", if k == 0 { RED_TEXT } else { TEXT }, 1, label, None, None));
        items.push(key_press(name, l, 64.0, 130.0, 76.0, *vk));
    }
    // Warning lights.
    let warnings = [
        ("WATER TEMP", "Engine.WaterTempWarning"),
        ("OIL TEMP", "Engine.OilTempWarning"),
        ("OIL PRESS", "Engine.OilPressureWarning"),
        ("FUEL PRESS", "Engine.FuelPressureWarning"),
        ("PIT LIMITER", "Engine.PitLimiter"),
        ("REV LIMIT", "Engine.RevLimiter"),
    ];
    let ww = (572.0 - 5.0 * 8.0) / 6.0;
    for (k, (cap, p)) in warnings.into_iter().enumerate() {
        let on = prop(p);
        chip(
            &mut items,
            &format!("Warn{k}"),
            672.0 + k as f64 * (ww + 8.0),
            156.0,
            ww,
            56.0,
            cap,
            format!("return {on} ? 'ON' : 'OK';"),
            Some(format!("return {on} ? '#FF3A1219' : '{KEY}';")),
            Some(format!("return {on} ? '{RED_TEXT}' : '{FAINT}';")),
        );
    }
    // Pedals, steering and G.
    for (k, (label, p, color)) in
        [("THROTTLE", "Car.Throttle", ON_LINE), ("BRAKE", "Car.Brake", ACCENT), ("CLUTCH", "Car.Clutch", "#FF3D9BFF")].iter().enumerate()
    {
        let t = 226.0 + k as f64 * 30.0;
        let f = format!("var v = {}; if (v == null) v = 0; v = Math.max(0, Math.min(1, v));", prop(p));
        items.push(text(&format!("In{k}Label"), 672.0, t, 90.0, 22.0, 10.0, "Bold", FAINT, 0, label, None, None));
        items.push(rect(&format!("In{k}Track"), 760.0, t + 7.0, 420.0, 8.0, 4.0, LINE, None, None));
        items.push(rect(&format!("In{k}Bar"), 760.0, t + 7.0, 420.0, 8.0, 4.0, color, None, Some(format!("{f} return v * 420;"))));
        items.push(text(&format!("In{k}"), 1186.0, t, 58.0, 22.0, 13.0, "Bold", TEXT, 2, "", Some(format!("{f} return Math.round(v * 100) + '%';")), None));
    }
    items.push(text(
        "Motion",
        672.0,
        320.0,
        572.0,
        56.0,
        14.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var k = {}, s = {}, la = {}, lo = {}; if (k == null) return ''; return Math.round(k) + ' km/h   ·   steering ' + Math.round((s || 0) * 57.3) + '°   ·   lateral ' + (la || 0).toFixed(2) + 'g   ·   long ' + (lo || 0).toFixed(2) + 'g';",
            prop("Car.SpeedKmh"),
            prop("Car.Steering"),
            prop("Car.LatG"),
            prop("Car.LongG")
        )),
        None,
    ));
    items
}

/// Page 3, tyres: each tyre's tread across it, pressure, wear and brake; the compound, the
/// track and the weather.
fn race_tyres() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 2);
    let hot = format!(
        "var o = {} || 85; if (v == null) return '{FAINT}'; return v < o - 20 ? '#FF7AB8FF' : v > o + 15 ? '{RED_TEXT}' : '{ON_TEXT}';",
        prop("Tyre.Optimal")
    );
    for (i, (c, caption)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let l = if i % 2 == 0 { 16.0 } else { 864.0 };
        let t = if i < 2 { 44.0 } else { 220.0 };
        let (w, h) = (400.0, 168.0);
        panel(&mut items, &format!("T{c}"), l, t, w, h, 22.0, LINE, CARD, None, None);
        items.push(text(&format!("T{c}Title"), l + 20.0, t + 8.0, 200.0, 18.0, 11.0, "Bold", FAINT, 0, caption, None, None));
        items.push(text(
            &format!("T{c}Avg"),
            l + 220.0,
            t + 4.0,
            160.0,
            26.0,
            18.0,
            "Bold",
            TEXT,
            2,
            "",
            Some(format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop(&format!("Tyre.{c}.Temp")))),
            Some(format!("var v = {}; {hot}", prop(&format!("Tyre.{c}.Temp")))),
        ));
        // The tread across the tyre: three zones, coloured cold / right / hot.
        let zw = (w - 40.0 - 2.0 * 6.0) / 3.0;
        for (k, z) in ["L", "M", "R"].iter().enumerate() {
            let zl = l + 20.0 + k as f64 * (zw + 6.0);
            let v = prop(&format!("Tyre.{c}.Temp{z}"));
            items.push(rect(
                &format!("T{c}Z{z}"),
                zl,
                t + 34.0,
                zw,
                54.0,
                12.0,
                KEY,
                Some(format!("var v = {v}; var c = (function(){{ {hot} }})(); return v == null ? '{KEY}' : c.replace('#FF', '#33');")),
                None,
            ));
            items.push(text(
                &format!("T{c}Z{z}Value"),
                zl,
                t + 34.0,
                zw,
                54.0,
                24.0,
                "Bold",
                TEXT,
                1,
                "",
                Some(format!("var v = {v}; return v == null ? '—' : String(Math.round(v));")),
                Some(format!("var v = {v}; {hot}")),
            ));
        }
        let figs = [
            (
                "PRESSURE",
                format!(
                    "var p = {}; if (p == null) return '—'; return {} ? (p * 0.145038).toFixed(1) + ' psi' : Math.round(p) + ' kPa';",
                    prop(&format!("Tyre.{c}.Pressure")),
                    prop("Imperial")
                ),
            ),
            ("TREAD LEFT", format!("var v = {}; return v == null ? '—' : v.toFixed(0) + '%';", prop(&format!("Tyre.{c}.Wear")))),
            ("BRAKE", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop(&format!("Tyre.{c}.Brake")))),
            ("CARCASS", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop(&format!("Tyre.{c}.Carcass")))),
        ];
        for (k, (cap, v)) in figs.into_iter().enumerate() {
            stat(&mut items, &format!("T{c}F{k}"), l + 20.0 + k as f64 * 92.0, t + 100.0, 90.0, cap, v, 17.0, 0, None);
        }
    }
    // The middle: compound, the window, track and weather.
    panel(&mut items, "TMid", 432.0, 44.0, 416.0, 344.0, 22.0, LINE, CARD, None, None);
    items.push(text("TMidTitle", 452.0, 52.0, 300.0, 18.0, 11.0, "Bold", FAINT, 0, "TYRES & TRACK", None, None));
    items.push(text(
        "TCompound",
        452.0,
        70.0,
        376.0,
        48.0,
        34.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("var c = {}; return c ? String(c) : '—';", prop("Pit.Compound"))),
        None,
    ));
    items.push(text(
        "TNote",
        452.0,
        118.0,
        376.0,
        20.0,
        12.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var o = {}; return ({} ? 'Live' : 'As measured at the last stop') + (o ? '  ·  ideal ' + o + '°' : '');",
            prop("Tyre.Optimal"),
            prop("Tyre.Live")
        )),
        None,
    ));
    let figs = [
        ("TRACK", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop("Weather.TrackTemp"))),
        ("AIR", format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", prop("Weather.AirTemp"))),
        ("WETNESS", format!("var v = {}; var n = ['—','Dry','Mostly dry','Very lightly wet','Lightly wet','Moderately wet','Very wet','Extremely wet']; return v == null ? '—' : (n[v] || String(v));", prop("Weather.Wetness"))),
        ("RAIN", format!("var v = {}; return v == null ? '—' : Math.round(v) + '%';", prop("Weather.Rain"))),
        ("TRACK", format!("var n = {}; return n ? String(n) : '—';", prop("Track.Name"))),
        ("LENGTH", format!("var v = {}; return v == null ? '—' : v.toFixed(2) + ' km';", prop("Track.LengthKm"))),
    ];
    for (k, (cap, v)) in figs.into_iter().enumerate() {
        let (cl, ct) = (452.0 + (k % 2) as f64 * 190.0, 150.0 + (k / 2) as f64 * 76.0);
        stat(&mut items, &format!("TF{k}"), cl, ct, 186.0, cap, v, if k == 4 { 15.0 } else { 22.0 }, 0, None);
    }
    items
}

/// Page 3, strategy: fuel in full, the stop as set up, gaps and the session.
fn race_strategy() -> Vec<Value> {
    let mut items = vec![];
    race_frame(&mut items, 3);
    // Fuel.
    panel(&mut items, "FuelCard", 16.0, 44.0, 600.0, 344.0, 28.0, LINE, CARD, None, None);
    items.push(text("FuelTitle", 40.0, 54.0, 300.0, 18.0, 11.0, "Bold", FAINT, 0, "FUEL", None, None));
    items.push(text(
        "FuelLevel",
        40.0,
        72.0,
        300.0,
        56.0,
        44.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.Level"), vol("v"))),
        None,
    ));
    items.push(text(
        "FuelOf",
        330.0,
        80.0,
        262.0,
        44.0,
        14.0,
        "SemiBold",
        DIM,
        2,
        "",
        Some(format!("var c = {}; return c ? 'of ' + {} + ' tank' : '';", prop("Fuel.Capacity"), vol("c"))),
        None,
    ));
    let share =
        format!("var c = {}, v = {}; if (!c || v == null) return 0; return Math.max(0, Math.min(1, v / c)) * 552;", prop("Fuel.Capacity"), prop("Fuel.Level"));
    items.push(rect("TankTrack", 40.0, 134.0, 552.0, 10.0, 5.0, LINE, None, None));
    items.push(rect("TankNow", 40.0, 134.0, 552.0, 10.0, 5.0, "#FFDDE3EC", None, Some(share)));
    let fuel_figs = [
        ("PER LAP (AVG)", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v"))),
        ("LAST LAP", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.LastLap"), vol("v"))),
        ("LAPS IN TANK", num(&prop("Fuel.LapsInTank"), 1)),
        ("LAPS TO GO", num(&prop("Fuel.LapsToGo"), 1)),
        ("TO THE FINISH", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.ToFinish"), vol("v"))),
        ("TO ADD", format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'none' : '+' + {});", prop("Fuel.ToAdd"), vol("v"))),
        ("STOPS", num(&prop("Fuel.Stops"), 0)),
        ("WINDOW FROM", format!("var v = {}; return v ? 'lap ' + v : '—';", prop("Fuel.WindowOpensLap"))),
        ("SAVE TO SKIP A STOP", format!("var v = {}; return v == null ? '—' : {} + '/lap';", prop("Fuel.SavePerLap"), vol("v"))),
        ("AT THE FINISH", format!("var v = {}; return v == null ? '—' : (v >= 0 ? '+' : '−') + {};", prop("Fuel.AtFinish"), vol("Math.abs(v)"))),
        ("TARGET PER LAP", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.TargetPerLap"), vol("v"))),
        ("PER HOUR", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.UsePerHour"), vol("v"))),
    ];
    for (k, (cap, v)) in fuel_figs.into_iter().enumerate() {
        let (l, t) = (40.0 + (k % 4) as f64 * 140.0, 156.0 + (k / 4) as f64 * 76.0);
        stat(&mut items, &format!("F{k}"), l, t, 136.0, cap, v, 20.0, 0, None);
    }
    // The stop as set up.
    panel(&mut items, "StopCard", 632.0, 44.0, 300.0, 344.0, 28.0, LINE, CARD, None, None);
    items.push(text("StopTitle", 656.0, 54.0, 260.0, 18.0, 11.0, "Bold", FAINT, 0, "NEXT STOP", None, None));
    items.push(text(
        "StopFuel",
        656.0,
        72.0,
        260.0,
        52.0,
        34.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!(
            "if ({}) return 'Auto fuel'; var v = {}; if (!{} || v == null) return 'No fuel'; return '+' + {};",
            prop("Pit.AutoFuel"),
            prop("Pit.FuelAdd"),
            prop("Pit.FuelOn"),
            vol("v")
        )),
        None,
    ));
    for (i, c) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
        let (l, t) = (656.0 + (i % 2) as f64 * 128.0, 134.0 + (i / 2) as f64 * 62.0);
        let on = prop(&format!("Pit.Tyre{c}"));
        panel(
            &mut items,
            &format!("Stop{c}"),
            l,
            t,
            120.0,
            54.0,
            16.0,
            KEY_LINE,
            KEY,
            Some(format!("return {on} ? '{ON_LINE}' : '{KEY_LINE}';")),
            Some(format!("return {on} ? '{ON_FILL}' : '{KEY}';")),
        );
        items.push(text(
            &format!("Stop{c}Label"),
            l,
            t,
            120.0,
            54.0,
            15.0,
            "Bold",
            TEXT,
            1,
            "",
            Some(format!(
                "var p = {}; return '{c}' + (p == null ? '' : '  ' + ({} ? (p * 0.145038).toFixed(1) : Math.round(p)));",
                prop(&format!("Pit.Pressure{c}")),
                prop("Imperial")
            )),
            Some(format!("return {on} ? '{ON_TEXT}' : '{DIM}';")),
        ));
    }
    items.push(text(
        "StopMore",
        656.0,
        262.0,
        260.0,
        110.0,
        13.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var a = []; var c = {}; if (c) a.push('Compound: ' + c); a.push('Tear-off: ' + ({} ? 'yes' : 'no')); a.push('Fast repair: ' + ({} ? 'yes' : 'no')); var r = {}; if (r) a.push('Repairs: ' + Math.round(r) + ' s'); return a.join('\\n');",
            prop("Pit.Compound"),
            prop("Pit.TearOff"),
            prop("Pit.FastRepair"),
            prop("Pit.RepairTime")
        )),
        None,
    ));
    // Gaps and the session.
    panel(&mut items, "RaceCard", 948.0, 44.0, 316.0, 344.0, 28.0, LINE, CARD, None, None);
    items.push(text("RaceTitle", 972.0, 54.0, 260.0, 18.0, 11.0, "Bold", FAINT, 0, "RACE", None, None));
    let race_figs = [
        ("CLASS POSITION", format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition"))),
        ("OVERALL", format!("var p = {}, n = {}; return p ? 'P' + p + ' / ' + n : '—';", prop("Position"), prop("Session.Cars"))),
        (
            "TO CLASS LEADER",
            format!(
                "var g = {}, l = {}; if (l) return l + (l == 1 ? ' lap' : ' laps'); return g == null ? '—' : g.toFixed(1) + ' s';",
                prop("Gap.ToClassLeader"),
                prop("Gap.ToClassLeaderLaps")
            ),
        ),
        ("TO LEADER", format!("var g = {}; return g == null ? '—' : g.toFixed(1) + ' s';", prop("Gap.ToLeader"))),
        ("LAPS LEFT (EST.)", num(&prop("Session.EstLapsLeft"), 1)),
        ("INCIDENTS", format!("var v = {}; return v == null ? '—' : v + 'x';", prop("Incidents"))),
    ];
    for (k, (cap, v)) in race_figs.into_iter().enumerate() {
        let (l, t) = (972.0 + (k % 2) as f64 * 140.0, 78.0 + (k / 2) as f64 * 98.0);
        stat(&mut items, &format!("R{k}"), l, t, 136.0, cap, v, 24.0, 0, None);
    }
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
                "Items": style(items),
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
