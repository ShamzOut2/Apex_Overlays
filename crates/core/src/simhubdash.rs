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

/// The race dashboard's items.
fn race_items() -> Vec<Value> {
    let mut items: Vec<Value> = vec![rect("Background", 0.0, 0.0, W, H, 0.0, BG, None, None)];
    // Shift lights across the top: green, yellow, red, all blue at the limit.
    let n = 20;
    let (sl, sw, sg) = (240.0, 38.0, 4.0);
    let rpm = format!("var r = {}, m = {} || {} || 8000; var f = r / m;", core("Rpms"), core("MaxRpm"), core("CarSettings_MaxRPM"));
    for i in 0..n {
        let at = 0.75 + 0.22 * i as f64 / (n - 1) as f64;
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
            Some(format!("{rpm} if (f >= 0.985) return '#FF3D9BFF'; return f >= {at:.4} ? '{color}' : '{LINE}';")),
            None,
        ));
    }

    // Centre: gear, speed.
    panel(&mut items, "Centre", 456.0, 44.0, 368.0, 230.0, 28.0, LINE, CARD, None, None);
    items.push(text(
        "Gear",
        456.0,
        44.0,
        368.0,
        160.0,
        140.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("var g = {}; return g == null ? '–' : String(g);", core("Gear"))),
        None,
    ));
    items.push(text(
        "Speed",
        456.0,
        196.0,
        368.0,
        60.0,
        30.0,
        "SemiBold",
        DIM,
        1,
        "",
        Some(format!("var s = {}; var u = {}; if (s == null) return ''; var t = String(u || '').toUpperCase(); return Math.round(s) + (t.indexOf('MPH') >= 0 ? ' mph' : ' km/h');", core("SpeedLocal"), core("SpeedLocalUnit"))),
        None,
    ));

    // Delta to your best this session: the number and a bar from the middle.
    let delta = format!("var d = {}; if (d == null) d = {};", prop("Delta.SessionBest"), prop("Delta.Game"));
    panel(&mut items, "DeltaCard", 456.0, 288.0, 368.0, 100.0, 28.0, LINE, CARD, None, None);
    items.push(text("DeltaTitle", 480.0, 296.0, 200.0, 20.0, 11.0, "Bold", FAINT, 0, "DELTA · SESSION BEST", None, None));
    items.push(text(
        "Delta",
        456.0,
        310.0,
        368.0,
        52.0,
        38.0,
        "Bold",
        TEXT,
        1,
        "",
        Some(format!("{delta} if (d == null) return '—'; return (d > 0 ? '+' : d < 0 ? '−' : '') + Math.abs(d).toFixed(3);")),
        Some(format!("{delta} if (d == null) return '{TEXT}'; return d > 0.005 ? '{RED_TEXT}' : d < -0.005 ? '{ON_TEXT}' : '{TEXT}';")),
    ));
    let (mid, half) = (640.0, 160.0);
    items.push(rect("DeltaTrack", mid - half, 368.0, 2.0 * half, 6.0, 3.0, LINE, None, None));
    // Slower: red to the right; faster: green to the left (full at one second).
    let width = format!("{delta} if (d == null) return 0; return Math.min(1, Math.abs(d)) * {half};");
    items.push(rect(
        "DeltaSlow",
        mid,
        368.0,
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
        368.0,
        half,
        6.0,
        3.0,
        ON_LINE,
        None,
        Some(format!("{delta} if (d == null || d >= 0) return 0; return Math.min(1, -d) * {half};")),
    );
    fast["Bindings"]["Left"] = js(format!("{delta} if (d == null || d >= 0) return {mid}; return {mid} - Math.min(1, -d) * {half};"));
    items.push(fast);
    let _ = width;
    items.push(rect("DeltaMid", mid - 1.0, 362.0, 2.0, 18.0, 1.0, DIM, None, None));

    // Left: position, lap, laps and time left.
    panel(&mut items, "Left", 16.0, 44.0, 424.0, 344.0, 28.0, LINE, CARD, None, None);
    items.push(text("PosTitle", 40.0, 56.0, 200.0, 20.0, 11.0, "Bold", FAINT, 0, "POSITION", None, None));
    items.push(text(
        "Pos",
        40.0,
        72.0,
        200.0,
        84.0,
        64.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition"))),
        None,
    ));
    items.push(text(
        "Field",
        40.0,
        150.0,
        200.0,
        22.0,
        14.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!("var p = {}, n = {}; return p ? 'P' + p + ' overall · ' + n + ' cars' : '';", prop("Position"), prop("Session.Cars"))),
        None,
    ));
    items.push(text("LapTitle", 260.0, 56.0, 156.0, 20.0, 11.0, "Bold", FAINT, 2, "LAP", None, None));
    items.push(text("Lap", 260.0, 72.0, 156.0, 84.0, 48.0, "Bold", TEXT, 2, "", Some(format!("var l = {}; return l ? String(l) : '—';", prop("Lap"))), None));
    items.push(text(
        "Left2",
        260.0,
        150.0,
        156.0,
        22.0,
        14.0,
        "SemiBold",
        DIM,
        2,
        "",
        Some(format!(
            "var t = {}, l = {}; if (l != null) return l + ' to go'; if (t == null) return ''; var m = Math.floor(t / 60), s = Math.floor(t % 60); return m + ':' + (s < 10 ? '0' : '') + s + ' left';",
            prop("Session.TimeLeft"),
            prop("Session.LapsLeft")
        )),
        None,
    ));
    items.push(rect("LeftRule", 40.0, 188.0, 376.0, 1.5, 0.0, LINE, None, None));
    let lap = |v: String| {
        format!("var t = {v}; if (t == null || t <= 0) return '—'; var m = Math.floor(t / 60); var s = t - m * 60; return (m > 0 ? m + ':' + (s < 10 ? '0' : '') : '') + s.toFixed(3);")
    };
    for (k, (label, v)) in [("LAST", prop("Lap.Last")), ("BEST", prop("Lap.Best")), ("PREDICTED", prop("Delta.PredictedLap"))].into_iter().enumerate() {
        let t = 204.0 + k as f64 * 58.0;
        items.push(text(&format!("Time{k}Label"), 40.0, t, 160.0, 44.0, 12.0, "Bold", FAINT, 0, label, None, None));
        items.push(text(&format!("Time{k}"), 180.0, t, 236.0, 44.0, 28.0, "Bold", if k == 1 { "#FFC79BFF" } else { TEXT }, 2, "", Some(lap(v)), None));
    }

    // Right: the cars ahead and behind in your class, then fuel.
    panel(&mut items, "Right", 840.0, 44.0, 424.0, 344.0, 28.0, LINE, CARD, None, None);
    for (k, (side, title)) in [("Ahead", "AHEAD"), ("Behind", "BEHIND")].iter().enumerate() {
        let t = 56.0 + k as f64 * 92.0;
        items.push(text(&format!("{side}Title"), 864.0, t, 200.0, 20.0, 11.0, "Bold", FAINT, 0, title, None, None));
        items.push(text(
            &format!("{side}Name"),
            864.0,
            t + 20.0,
            250.0,
            34.0,
            20.0,
            "SemiBold",
            TEXT,
            0,
            "",
            Some(format!(
                "var n = {}, p = {}; if (!n) return '—'; return (p ? 'P' + p + '  ' : '') + n;",
                prop(&format!("Gap.{side}Name")),
                prop(&format!("Gap.{side}Position"))
            )),
            None,
        ));
        items.push(text(
            &format!("{side}Trend"),
            864.0,
            t + 52.0,
            250.0,
            22.0,
            13.0,
            "SemiBold",
            DIM,
            0,
            "",
            Some(format!(
                "var tr = {}; if (tr == null) return ''; var closing = {} ? tr < 0 : tr < 0; return (closing ? 'closing ' : 'pulling away ') + Math.abs(tr).toFixed(2) + ' s/lap';",
                prop(&format!("Gap.{side}Trend")),
                if k == 0 { "true" } else { "false" }
            )),
            Some(format!(
                "var tr = {}; if (tr == null) return '{DIM}'; return ({}) ? '{ON_TEXT}' : '{RED_TEXT}';",
                prop(&format!("Gap.{side}Trend")),
                if k == 0 { "tr < 0" } else { "tr > 0" }
            )),
        ));
        items.push(text(
            &format!("{side}Gap"),
            1110.0,
            t + 14.0,
            130.0,
            56.0,
            34.0,
            "Bold",
            TEXT,
            2,
            "",
            Some(format!("var g = {}; return g == null ? '—' : '{}' + g.toFixed(1);", prop(&format!("Gap.{side}")), if k == 0 { "−" } else { "+" })),
            None,
        ));
    }
    items.push(rect("RightRule", 864.0, 244.0, 376.0, 1.5, 0.0, LINE, None, None));
    for (k, (label, v)) in [
        ("FUEL LAPS", format!("var v = {}; return v == null ? '—' : v.toFixed(1);", prop("Fuel.LapsInTank"))),
        ("PER LAP", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v"))),
        ("ADD AT STOP", format!("var v = {}; return v == null ? '—' : (v <= 0 ? 'none' : '+' + {});", prop("Fuel.ToAdd"), vol("v"))),
    ]
    .into_iter()
    .enumerate()
    {
        let l = 864.0 + k as f64 * 128.0;
        items.push(text(&format!("Fuel{k}Label"), l, 260.0, 120.0, 20.0, 11.0, "Bold", FAINT, 0, label, None, None));
        items.push(text(&format!("Fuel{k}"), l, 282.0, 124.0, 40.0, 24.0, "Bold", TEXT, 0, "", Some(v), None));
    }
    items.push(text(
        "FuelLine",
        864.0,
        330.0,
        376.0,
        40.0,
        13.0,
        "SemiBold",
        DIM,
        0,
        "",
        Some(format!(
            "var t = {}, g = {}; if (t == null || g == null) return ''; var spare = t - g; return spare >= 0 ? 'Fuel to the finish ✓  (' + spare.toFixed(1) + ' laps spare)' : 'Short by ' + (-spare).toFixed(1) + ' laps';",
            prop("Fuel.LapsInTank"),
            prop("Fuel.LapsToGo")
        )),
        Some(format!("var t = {}, g = {}; if (t == null || g == null) return '{DIM}'; return t >= g ? '{ON_TEXT}' : '{RED_TEXT}';", prop("Fuel.LapsInTank"), prop("Fuel.LapsToGo"))),
    ));
    items
}

/// A dashboard file (.djson) round its items.
fn wrap(id: &str, screen_id: &str, screen: &str, items: Vec<Value>, meta: Value) -> Value {
    json!({
        "DashboardDebugManager": {},
        "Version": 2,
        "Id": id,
        "BaseHeight": H,
        "BaseWidth": W,
        "BackgroundColor": BG,
        "Screens": [{
            "RenderingSkip": 0,
            "Name": screen,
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
        }],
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

fn meta(title: &str, description: &str) -> Value {
    json!({
        "ScreenCount": 1.0,
        "InGameScreensIndexs": [0],
        "IdleScreensIndexs": [0],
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
    let pit_meta = meta(PIT, "Set up your next iRacing pit stop from a wheel or dash screen: fuel, tyres, pressures, compound, tear-off, fast repair and auto fuel, with the fuel calculator's numbers. Needs the Apex Overlays plugin.");
    let race_meta = meta(RACE, "For driving: shift lights, gear and speed, delta to your best, position and lap, the cars ahead and behind with their gaps, lap times and fuel. Needs the Apex Overlays plugin.");
    vec![
        (
            PIT,
            wrap("5e0a1c9d-3b7f-4d2a-8c61-9f0e1d2c3b4a", "a7c3e8f0-6d1b-4f2e-9a55-0c1d2e3f4a5b", "Pit stop", pit_items(), pit_meta.clone()),
            pit_meta,
            include_bytes!("../../../data/simhub/pit.png"),
        ),
        (
            RACE,
            wrap("8b2d4e6f-1a3c-4e5d-9f70-2b4c6d8e0f1a", "c4d5e6f7-8091-4a2b-bc3d-4e5f60718293", "Race", race_items(), race_meta.clone()),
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
        for (name, d, _, png) in dashboards() {
            assert!(png.starts_with(b"\x89PNG"), "{name}");
            let mut all = vec![];
            walk(&d, &mut all);
            let actions: Vec<&str> = all.iter().filter_map(|v| v.get("TriggerAction")?.as_str()).collect();
            for a in &actions {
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
                assert!(crate::simhub::PROPERTIES.contains(&p), "{name}: {p}");
            }
            let items = d["Screens"][0]["Items"].as_array().unwrap();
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
