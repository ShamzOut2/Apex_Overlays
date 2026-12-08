//! A ready-made SimHub dashboard for the pit stop controls ("Apex Overlays Pit Stop"): for a
//! phone, tablet or wheel screen. What is set for the next stop (fuel, each tyre, pressures,
//! compound, tear-off, fast repair, auto fuel) with a button for each change, the fuel
//! calculator's numbers, and what the last press did. Installed with the SimHub plugin
//! (`simhub::install`); its buttons run the plugin's actions, its text reads its properties.
//!
//! Written in SimHub Dash Studio's own format (.djson, version 2).

use serde_json::{json, Value};

pub const NAME: &str = "Apex Overlays Pit Stop";
const W: f64 = 1280.0;
const H: f64 = 720.0;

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

/// The dashboard (.djson).
pub fn dashboard() -> Value {
    let mut items: Vec<Value> = vec![rect("Background", 0.0, 0.0, W, H, 0.0, BG, None, None)];
    let imperial = prop("Imperial");

    // Header: the title, and a chip with what the last press did.
    items.push(rect("TitleMark", 24.0, 22.0, 6.0, 34.0, 3.0, ACCENT, None, None));
    items.push(text("Title", 42.0, 14.0, 300.0, 32.0, 26.0, "Bold", TEXT, 0, "PIT STOP", None, None));
    items.push(text("Subtitle", 42.0, 42.0, 300.0, 20.0, 13.0, "SemiBold", FAINT, 0, "APEX OVERLAYS", None, None));
    panel(&mut items, "Chip", 640.0, 18.0, 616.0, 44.0, 22.0, LINE, CARD, None, None);
    items.push(text(
        "Message",
        660.0,
        18.0,
        576.0,
        44.0,
        18.0,
        "SemiBold",
        TEXT,
        1,
        "",
        Some(format!(
            "if (!{}) return 'Apex Overlays is not running'; var m = {}; return m ? m : 'Ready: tap to set up your stop';",
            prop("Connected"),
            prop("Pit.Message")
        )),
        None,
    ));

    // Fuel card.
    panel(&mut items, "FuelCard", 16.0, 76.0, 600.0, 560.0, 22.0, LINE, CARD, None, None);
    items.push(text("FuelTitle", 40.0, 92.0, 200.0, 24.0, 15.0, "Bold", DIM, 0, "FUEL", None, None));
    let state = format!("{} ? 'AUTO FUEL' : ({} ? 'REFUEL ON' : 'NO REFUEL')", prop("Pit.AutoFuel"), prop("Pit.FuelOn"));
    items.push(text(
        "FuelState",
        392.0,
        92.0,
        200.0,
        24.0,
        14.0,
        "Bold",
        DIM,
        2,
        "",
        Some(format!("return {state};")),
        Some(format!("return ({} || {}) ? '{ON_TEXT}' : '{FAINT}';", prop("Pit.AutoFuel"), prop("Pit.FuelOn"))),
    ));
    let vol = |v: &str| format!("({imperial} ? ({v} * 0.264172).toFixed(1) + ' gal' : {v}.toFixed(1) + ' L')");
    items.push(text(
        "FuelSet",
        40.0,
        118.0,
        552.0,
        84.0,
        68.0,
        "Bold",
        TEXT,
        0,
        "",
        Some(format!("var v = {}; if (!{} || v == null) return '—'; return '+' + {};", prop("Pit.FuelAdd"), prop("Pit.FuelOn"), vol("v"))),
        None,
    ));
    items.push(text(
        "FuelSub",
        40.0,
        200.0,
        552.0,
        26.0,
        16.0,
        "Normal",
        DIM,
        0,
        "",
        Some(format!(
            "var l = {}, a = {}, n = {}; if (l == null) return ''; var s = 'In tank ' + {} + '  →  ' + {}; if (n != null) s += '      To the finish +' + {}; return s;",
            prop("Fuel.Level"),
            prop("Pit.FuelAfterStop"),
            prop("Fuel.ToAdd"),
            vol("l"),
            vol("a"),
            vol("n")
        )),
        None,
    ));
    // The tank: what is in it, and what it will hold after the stop.
    let bar = 552.0;
    let share =
        |v: &str| format!("var c = {}; var v = {v}; if (!c || v == null) return 0; return Math.max(0, Math.min(1, v / c)) * {bar};", prop("Fuel.Capacity"));
    items.push(rect("TankTrack", 40.0, 236.0, bar, 10.0, 5.0, LINE, None, None));
    items.push(rect("TankAfter", 40.0, 236.0, bar, 10.0, 5.0, "#FF1F6B43", None, Some(share(&prop("Pit.FuelAfterStop")))));
    items.push(rect("TankNow", 40.0, 236.0, bar, 10.0, 5.0, "#FFB9C2D0", None, Some(share(&prop("Fuel.Level")))));
    let (kw, kh, gap) = (172.0, 104.0, 18.0);
    let col = |i: usize| 40.0 + i as f64 * (kw + gap);
    let row = |i: usize| 268.0 + i as f64 * (kh + gap);
    key(&mut items, "FuelLess", col(0), row(0), kw, kh, "−  FUEL", None, "fuelRemove", Look::Plain);
    key(&mut items, "FuelMore", col(1), row(0), kw, kh, "+  FUEL", None, "fuelAdd", Look::Plain);
    key(&mut items, "FuelPlan", col(2), row(0), kw, kh, "TO FINISH", None, "fuelPlan", Look::Primary);
    key(&mut items, "FuelFull", col(0), row(1), kw, kh, "FILL UP", None, "fuelFull", Look::Plain);
    key(&mut items, "FuelOnOff", col(1), row(1), kw, kh, "REFUEL", None, "fuelToggle", Look::On(prop("Pit.FuelOn")));
    key(&mut items, "AutoFuel", col(2), row(1), kw, kh, "AUTO FUEL", None, "autoFuelToggle", Look::On(prop("Pit.AutoFuel")));
    key(&mut items, "Tearoff", col(0), row(2), kw, kh, "TEAR-OFF", None, "tearoffToggle", Look::On(prop("Pit.TearOff")));
    key(&mut items, "FastRepair", col(1), row(2), kw, kh, "FAST REPAIR", None, "fastRepairToggle", Look::On(prop("Pit.FastRepair")));
    key(&mut items, "Clear", col(2), row(2), kw, kh, "CLEAR ALL", None, "pitClear", Look::Plain);

    // Tyre card: the car from above, a tall key for each tyre with its pressure.
    panel(&mut items, "TyreCard", 632.0, 76.0, 632.0, 560.0, 22.0, LINE, CARD, None, None);
    items.push(text("TyreTitle", 656.0, 92.0, 200.0, 24.0, 15.0, "Bold", DIM, 0, "TYRES", None, None));
    items.push(text(
        "Compound",
        1040.0,
        92.0,
        200.0,
        24.0,
        14.0,
        "Bold",
        ON_TEXT,
        2,
        "",
        Some(format!("var c = {}; return c ? String(c).toUpperCase() : '';", prop("Pit.Compound"))),
        None,
    ));
    panel(&mut items, "Car", 846.0, 132.0, 204.0, 288.0, 44.0, LINE, "#FF0B0E13", None, None);
    items.push(rect("CarCockpit", 918.0, 238.0, 60.0, 76.0, 18.0, LINE, None, None));
    items.push(text("CarFront", 846.0, 140.0, 204.0, 24.0, 13.0, "Bold", FAINT, 1, "▲ FRONT", None, None));
    let pressure = |c: &str| {
        format!(
            "var p = {}; if (p == null) return '—'; return {imperial} ? (p * 0.145038).toFixed(1) : String(Math.round(p));",
            prop(&format!("Pit.Pressure{c}"))
        )
    };
    let unit = format!("return {imperial} ? 'PSI' : 'KPA';");
    for (i, (c, caption)) in [("LF", "LEFT FRONT"), ("RF", "RIGHT FRONT"), ("LR", "LEFT REAR"), ("RR", "RIGHT REAR")].iter().enumerate() {
        let l = if i % 2 == 0 { 656.0 } else { 1080.0 };
        let t = if i < 2 { 132.0 } else { 282.0 };
        key(&mut items, &format!("Tyre{c}"), l, t, 160.0, 138.0, caption, Some(pressure(c)), &format!("tyre{c}"), Look::On(prop(&format!("Pit.Tyre{c}"))));
        items.push(text(&format!("Tyre{c}Unit"), l, t + 104.0, 160.0, 22.0, 12.0, "Bold", FAINT, 1, "", Some(unit.clone()), None));
    }
    let (tw, th) = (186.0, 82.0);
    let tcol = |i: usize| 656.0 + i as f64 * (tw + 13.0);
    key(&mut items, "TyresAll", tcol(0), 440.0, tw, th, "ALL FOUR", None, "tyresAll", Look::Plain);
    key(&mut items, "TyresFront", tcol(1), 440.0, tw, th, "FRONTS", None, "tyresFront", Look::Plain);
    key(&mut items, "TyresRear", tcol(2), 440.0, tw, th, "REARS", None, "tyresRear", Look::Plain);
    key(&mut items, "PressureDown", tcol(0), 536.0, tw, th, "−  PRESSURE", None, "pressureDown", Look::Plain);
    key(&mut items, "PressureUp", tcol(1), 536.0, tw, th, "+  PRESSURE", None, "pressureUp", Look::Plain);
    key(&mut items, "CompoundNext", tcol(2), 536.0, tw, th, "COMPOUND", None, "compoundNext", Look::Plain);

    // The fuel calculator along the bottom: a tile per number.
    let tiles: [(&str, String); 5] = [
        ("LAPS IN TANK", format!("var v = {}; return v == null ? '—' : v.toFixed(1);", prop("Fuel.LapsInTank"))),
        ("LAPS TO GO", format!("var v = {}; return v == null ? '—' : v.toFixed(1);", prop("Fuel.LapsToGo"))),
        ("PER LAP", format!("var v = {}; return v == null ? '—' : {};", prop("Fuel.PerLap"), vol("v"))),
        ("STOPS", format!("var v = {}; return v == null ? '—' : String(v);", prop("Fuel.Stops"))),
        ("POSITION", format!("var v = {}; return v ? 'P' + v : '—';", prop("ClassPosition"))),
    ];
    let tile_w = (W - 32.0 - 4.0 * 16.0) / 5.0;
    for (i, (label, value)) in tiles.into_iter().enumerate() {
        let l = 16.0 + i as f64 * (tile_w + 16.0);
        panel(&mut items, &format!("Stat{i}"), l, 650.0, tile_w, 56.0, 16.0, LINE, CARD, None, None);
        items.push(text(&format!("Stat{i}Label"), l + 18.0, 650.0, tile_w - 36.0, 56.0, 13.0, "Bold", FAINT, 0, label, None, None));
        items.push(text(&format!("Stat{i}Value"), l + 18.0, 650.0, tile_w - 36.0, 56.0, 22.0, "Bold", TEXT, 2, "", Some(value), None));
    }

    let screen_id = "a7c3e8f0-6d1b-4f2e-9a55-0c1d2e3f4a5b";
    json!({
        "DashboardDebugManager": {},
        "Version": 2,
        "Id": "5e0a1c9d-3b7f-4d2a-8c61-9f0e1d2c3b4a",
        "BaseHeight": H,
        "BaseWidth": W,
        "BackgroundColor": BG,
        "Screens": [{
            "RenderingSkip": 0,
            "Name": "Pit stop",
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
        "Metadata": metadata(),
        "ShowOnScreenControls": true,
        "IsOverlay": false,
        "EnableClickThroughOverlay": true,
        "EnableOnDashboardMessaging": true,
        "UseStrictJSIsolation": false,
        "UseStrictJSIsolationWarning": true,
    })
}

/// The dashboard's details (also the .djson.metadata file next to it).
pub fn metadata() -> Value {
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
        "Title": NAME,
        "Author": "Apex Labs",
        "Category": "Apex Overlays",
        "Description": "Set up your next iRacing pit stop from a phone, tablet or wheel screen: fuel, tyres, pressures, compound, tear-off, fast repair and auto fuel, with the fuel calculator's numbers. Needs the Apex Overlays plugin.",
        "DashboardVersion": "1.0",
    })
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
        let d = dashboard();
        let mut all = vec![];
        walk(&d, &mut all);
        let actions: Vec<&str> = all.iter().filter_map(|v| v.get("TriggerAction")?.as_str()).collect();
        assert!(actions.len() >= 19, "{}", actions.len());
        for a in &actions {
            let id = a.strip_prefix("ApexOverlays.").unwrap();
            assert!(crate::engine::pitcontrol::is_pit_action(id), "{a}");
        }
        // Every pit action has a button.
        for (id, _, _) in crate::engine::pitcontrol::ACTIONS {
            let tyre_group = matches!(*id, "tyresLeft" | "tyresRight");
            assert!(tyre_group || actions.contains(&format!("ApexOverlays.{id}").as_str()), "{id}");
        }
        // Properties read are the plugin's.
        let text = d.to_string();
        for p in text.split("$prop('ApexOverlays.").skip(1).map(|s| s.split('\'').next().unwrap()) {
            assert!(crate::simhub::PROPERTIES.contains(&p), "{p}");
        }
        // Each item named once; inside the dashboard.
        let items = d["Screens"][0]["Items"].as_array().unwrap();
        let mut names: Vec<&str> = items.iter().map(|i| i["Name"].as_str().unwrap()).collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
        for i in items {
            let (l, t, w, h) = (i["Left"].as_f64().unwrap(), i["Top"].as_f64().unwrap(), i["Width"].as_f64().unwrap(), i["Height"].as_f64().unwrap());
            assert!(l >= 0.0 && t >= 0.0 && l + w <= W && t + h <= H, "{}", i["Name"]);
        }
    }
}

#[cfg(test)]
mod dump {
    /// Writes the dashboard for checking outside (`APEX_DASH_OUT=path cargo test dump_dashboard`).
    #[test]
    fn dump_dashboard() {
        if let Ok(p) = std::env::var("APEX_DASH_OUT") {
            std::fs::write(p, super::dashboard().to_string()).unwrap();
        }
    }
}
