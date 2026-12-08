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

const BG: &str = "#FF0D1016";
const PANEL: &str = "#FF161B23";
const KEY: &str = "#FF262D39";
const ON: &str = "#FF2EAD5B";
const TEXT: &str = "#FFE8EBF1";
const DIM: &str = "#FF8D97A8";
const ACCENT: &str = "#FFFF3D57";

/// A plugin property, as the dashboard reads it in JavaScript.
fn prop(name: &str) -> String {
    format!("$prop('ApexOverlays.{name}')")
}

fn js(expr: String) -> Value {
    json!({ "Formula": { "JSExt": 0, "Interpreter": 1, "Expression": expr }, "Mode": 2 })
}

fn rect(name: &str, l: f64, t: f64, w: f64, h: f64, color: &str, color_js: Option<String>) -> Value {
    let mut v = json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.RectangleItem, SimHub.Plugins",
        "IsRectangleItem": true,
        "BackgroundColor": color,
        "BorderStyle": { "RadiusTopLeft": 10, "RadiusTopRight": 10, "RadiusBottomLeft": 10, "RadiusBottomRight": 10 },
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    });
    if let Some(c) = color_js {
        v["Bindings"] = json!({ "BackgroundColor": js(c) });
    }
    v
}

/// Text; `align`: 0 left, 1 centre, 2 right.
#[allow(clippy::too_many_arguments)]
fn text(name: &str, l: f64, t: f64, w: f64, h: f64, size: f64, bold: bool, color: &str, align: i32, fixed: &str, text_js: Option<String>) -> Value {
    let mut v = json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.TextItem, SimHub.Plugins",
        "IsTextItem": true,
        "Font": "Roboto", "FontWeight": if bold { "Bold" } else { "Normal" }, "FontSize": size,
        "Text": fixed, "TextColor": color, "HorizontalAlignment": align, "VerticalAlignment": 1,
        "BackgroundColor": "#00FFFFFF",
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    });
    if let Some(e) = text_js {
        v["Bindings"] = json!({ "Text": js(e) });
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
        "ButtonStyle": 0, "IsEnabled": true, "DisabledOpacity": 50, "PressedOpacity": 60,
        "BackgroundColor": "#00FFFFFF",
        "Height": h, "Left": l, "Top": t, "Width": w,
        "Visible": true, "BlinkPhasisInverted": false, "Name": name,
    })
}

/// A button: its key (lit when `on_js` is true), its label (or a live one), the tap area.
#[allow(clippy::too_many_arguments)]
fn button(items: &mut Vec<Value>, name: &str, l: f64, t: f64, w: f64, h: f64, label: &str, label_js: Option<String>, action: &str, on_js: Option<String>) {
    items.push(rect(&format!("{name}Key"), l, t, w, h, KEY, on_js.map(|c| format!("return {c} ? '{ON}' : '{KEY}';"))));
    // Long labels smaller, to stay on one line.
    let size = if label.chars().count() > 9 { 22.0 } else { 28.0 };
    items.push(text(&format!("{name}Label"), l, t, w, h, size, true, TEXT, 1, label, label_js));
    items.push(tap(name, l, t, w, h, action));
}

/// The dashboard (.djson).
pub fn dashboard() -> Value {
    let mut items: Vec<Value> = vec![rect("Background", 0.0, 0.0, W, H, BG, None)];
    // Title and what the last press did.
    items.push(text("Title", 24.0, 10.0, 400.0, 50.0, 30.0, true, ACCENT, 0, "PIT STOP", None));
    items.push(text(
        "Message",
        420.0,
        10.0,
        836.0,
        50.0,
        24.0,
        true,
        TEXT,
        2,
        "",
        Some(format!("var m = {}; if (!{}) return 'Apex Overlays not running'; return m ? m : '';", prop("Pit.Message"), prop("Connected"))),
    ));

    // Fuel (left).
    items.push(rect("FuelPanel", 16.0, 70.0, 616.0, 560.0, PANEL, None));
    items.push(text("FuelTitle", 36.0, 80.0, 300.0, 40.0, 22.0, true, DIM, 0, "FUEL", None));
    items.push(text(
        "FuelSet",
        36.0,
        120.0,
        576.0,
        90.0,
        64.0,
        true,
        TEXT,
        1,
        "",
        Some(format!(
            "if (!{}) return 'NO FUEL'; var v = {}; if (v == null) return '–'; return '+' + ({} ? (v * 0.264172).toFixed(1) + ' gal' : v.toFixed(1) + ' L');",
            prop("Pit.FuelOn"),
            prop("Pit.FuelAdd"),
            prop("Imperial")
        )),
    ));
    items.push(text(
        "FuelNeeds",
        36.0,
        210.0,
        576.0,
        40.0,
        22.0,
        false,
        DIM,
        1,
        "",
        Some(format!(
            "var need = {}; var tank = {}; var s = 'In tank ' + (tank == null ? '–' : tank.toFixed(1)); if (need != null) s += '   ·   To the finish: add ' + need.toFixed(1); return s + ({} ? '   ·   AUTO FUEL' : '');",
            prop("Fuel.ToAdd"),
            prop("Fuel.Level"),
            prop("Pit.AutoFuel")
        )),
    ));
    let (bw, bh, gap) = (180.0, 100.0, 18.0);
    let row = |i: usize| 36.0 + i as f64 * (bw + gap);
    button(&mut items, "FuelLess", row(0), 270.0, bw, bh, "– FUEL", None, "fuelRemove", None);
    button(&mut items, "FuelMore", row(1), 270.0, bw, bh, "+ FUEL", None, "fuelAdd", None);
    button(&mut items, "FuelPlan", row(2), 270.0, bw, bh, "TO FINISH", None, "fuelPlan", None);
    button(&mut items, "FuelFull", row(0), 388.0, bw, bh, "FILL UP", None, "fuelFull", None);
    button(&mut items, "FuelOnOff", row(1), 388.0, bw, bh, "FUEL", None, "fuelToggle", Some(prop("Pit.FuelOn")));
    button(&mut items, "AutoFuel", row(2), 388.0, bw, bh, "AUTO FUEL", None, "autoFuelToggle", Some(prop("Pit.AutoFuel")));
    button(&mut items, "Tearoff", row(0), 506.0, bw, bh, "TEAR-OFF", None, "tearoffToggle", Some(prop("Pit.TearOff")));
    button(&mut items, "FastRepair", row(1), 506.0, bw, bh, "FAST REPAIR", None, "fastRepairToggle", Some(prop("Pit.FastRepair")));
    button(&mut items, "Clear", row(2), 506.0, bw, bh, "CLEAR ALL", None, "pitClear", None);

    // Tyres (right): the car from above, a key for each tyre with its pressure.
    items.push(rect("TyrePanel", 648.0, 70.0, 616.0, 560.0, PANEL, None));
    items.push(text("TyreTitle", 668.0, 80.0, 300.0, 40.0, 22.0, true, DIM, 0, "TYRES", None));
    let pressure = |c: &str| {
        format!(
            "var p = {}; var n = '{c}'; if (p == null) return n; return n + '  ' + ({} ? (p * 0.145038).toFixed(1) : Math.round(p));",
            prop(&format!("Pit.Pressure{c}")),
            prop("Imperial")
        )
    };
    let (tw, th) = (190.0, 120.0);
    for (i, c) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
        let l = if i % 2 == 0 { 680.0 } else { 1042.0 };
        let t = if i < 2 { 130.0 } else { 270.0 };
        button(&mut items, &format!("Tyre{c}"), l, t, tw, th, c, Some(pressure(c)), &format!("tyre{c}"), Some(prop(&format!("Pit.Tyre{c}"))));
    }
    items.push(rect("CarBody", 900.0, 140.0, 112.0, 240.0, KEY, None));
    items.push(text("Compound", 880.0, 230.0, 152.0, 60.0, 20.0, true, TEXT, 1, "", Some(format!("var c = {}; return c ? c : '';", prop("Pit.Compound")))));
    let row2 = |i: usize| 668.0 + i as f64 * (bw + gap);
    button(&mut items, "TyresAll", row2(0), 400.0, bw, 90.0, "ALL FOUR", None, "tyresAll", None);
    button(&mut items, "TyresFront", row2(1), 400.0, bw, 90.0, "FRONTS", None, "tyresFront", None);
    button(&mut items, "TyresRear", row2(2), 400.0, bw, 90.0, "REARS", None, "tyresRear", None);
    button(&mut items, "PressureDown", row2(0), 508.0, bw, 90.0, "– PRESSURE", None, "pressureDown", None);
    button(&mut items, "PressureUp", row2(1), 508.0, bw, 90.0, "+ PRESSURE", None, "pressureUp", None);
    button(&mut items, "CompoundNext", row2(2), 508.0, bw, 90.0, "COMPOUND", None, "compoundNext", None);

    // The fuel calculator along the bottom.
    items.push(text(
        "Calculator",
        24.0,
        644.0,
        1232.0,
        60.0,
        24.0,
        false,
        DIM,
        1,
        "",
        Some(format!(
            "function f(v, d) {{ return v == null ? '–' : v.toFixed(d); }} return 'Laps in tank ' + f({}, 1) + '   ·   Laps to go ' + f({}, 1) + '   ·   Per lap ' + f({}, 2) + '   ·   Stops ' + ({} == null ? '–' : {}) + '   ·   P' + ({} == null ? '–' : {});",
            prop("Fuel.LapsInTank"),
            prop("Fuel.LapsToGo"),
            prop("Fuel.PerLap"),
            prop("Fuel.Stops"),
            prop("Fuel.Stops"),
            prop("ClassPosition"),
            prop("ClassPosition")
        )),
    ));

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
