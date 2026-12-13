//! The idle page: over every dashboard while no game is running. The Apex Overlays logo, the
//! time and date, a message and whether the app is running, in the colours set in SimHub's
//! Apex Overlays tab (the plugin gives them as `Idle.*`).

use super::racemain::{bind, blur, file_img, rc, tx};
use super::{js, prop};
use serde_json::{json, Value};

const FONT: &str = "Inter Display";

/// The idle page's settings the plugin gives (from its tab in SimHub), as `Idle.<name>`, and
/// the app's being up (`AppRunning`).
pub const SETTINGS: [&str; 10] = ["Enabled", "Message", "Clock", "Clock24", "Date", "Logo", "Status", "Accent", "Background", "LogoPath"];

fn t(name: &str, r: [f64; 4], size: f64, weight: &str, color: &str) -> Value {
    let mut v = tx(name, r, size, weight, color, 1, "");
    v["Font"] = json!(FONT);
    v
}

/// JavaScript: an `Idle.*` setting, or `def` without the plugin's.
fn opt(name: &str, def: &str) -> String {
    format!("(function(v) {{ return v == null || v === '' ? {def} : v; }})({})", prop(&format!("Idle.{name}")))
}

/// The idle page for a `w` x `h` screen: a layer over everything else.
pub fn layer(w: f64, h: f64) -> Value {
    let u = (h / 400.0).min(w / 800.0);
    let cx = w / 2.0;
    let accent = opt("Accent", "'#FFA855F7'");
    let on = |name: &str| format!("return {} !== false;", opt(name, "true"));
    let mut items = vec![];
    items.push(bind(rc("Background", [0.0, 0.0, w, h], "#FF0B0D12"), "BackgroundColor", format!("return {};", opt("Background", "'#FF0B0D12'"))));
    // A soft glow of the accent behind the clock, and a line of it along the bottom.
    let glow = blur(rc("Glow", [cx - 260.0 * u, h / 2.0 - 70.0 * u, 520.0 * u, 140.0 * u], "#22A855F7"), 90.0 * u);
    items.push(bind(glow, "BackgroundColor", format!("var a = {accent}; return '#24' + String(a).slice(-6);")));
    items.push(bind(rc("Line", [0.0, h - 4.0 * u, w, 4.0 * u], "#FFA855F7"), "BackgroundColor", format!("return {accent};")));

    // Logo, time, date and message, one under the other, centred.
    let (logo, clock, date, msg) = (58.0 * u, 118.0 * u, 26.0 * u, 26.0 * u);
    let total = logo + 10.0 * u + clock + date + 8.0 * u + msg;
    let mut y = (h - total) / 2.0;
    let l = file_img("Logo", [cx - logo / 2.0, y, logo, logo]);
    let l = bind(l, "ImagePath", format!("return {} || '';", prop("Idle.LogoPath")));
    items.push(bind(l, "Visible", format!("return {} !== false && !!{};", opt("Logo", "true"), prop("Idle.LogoPath"))));
    y += logo + 10.0 * u;
    let time = format!(
        "var d = new Date(); var hr = d.getHours(), m = d.getMinutes(); var p = m < 10 ? '0' + m : '' + m; if ({} === false) {{ var ap = hr < 12 ? ' AM' : ' PM'; hr = hr % 12 || 12; return hr + ':' + p + ap; }} return (hr < 10 ? '0' : '') + hr + ':' + p;",
        opt("Clock24", "true")
    );
    let c = bind(t("Clock", [0.0, y, w, clock], 104.0 * u, "Light", "#FFF4F1EA"), "Text", time);
    items.push(bind(c, "Visible", on("Clock")));
    y += clock;
    let day = "var d = new Date(); var D = ['Sunday','Monday','Tuesday','Wednesday','Thursday','Friday','Saturday']; var M = ['January','February','March','April','May','June','July','August','September','October','November','December']; return (D[d.getDay()] + '  ·  ' + d.getDate() + ' ' + M[d.getMonth()]).toUpperCase();";
    let d = bind(t("Date", [0.0, y, w, date], 15.0 * u, "SemiBold", "#FF8E93A0"), "Text", day.to_string());
    items.push(bind(d, "Visible", on("Date")));
    y += date + 8.0 * u;
    items.push(bind(t("Message", [0.0, y, w, msg], 19.0 * u, "Medium", "#FFC9CCD3"), "Text", format!("return {};", opt("Message", "'Ready when you are'"))));

    // Along the bottom: whether the app is running (left), the name (right).
    let up = prop("AppRunning");
    let dot =
        bind(rc("StatusDot", [24.0 * u, h - 30.0 * u, 8.0 * u, 8.0 * u], "#FF2EE07F"), "BackgroundColor", format!("return {up} ? '#FF2EE07F' : '#FFFF5C5C';"));
    let mut dot = super::racemain::radius(dot, 4.0 * u);
    dot = bind(dot, "Visible", on("Status"));
    items.push(dot);
    let st = tx("Status", [38.0 * u, h - 38.0 * u, w / 2.0, 24.0 * u], 13.0 * u, "SemiBold", "#FF8E93A0", 0, "");
    let mut st = bind(st, "Text", format!("return {up} ? 'APEX OVERLAYS CONNECTED' : 'APEX OVERLAYS IS NOT RUNNING';"));
    st["Font"] = json!(FONT);
    items.push(bind(st, "Visible", on("Status")));
    let mut name = tx("Name", [w / 2.0, h - 38.0 * u, w / 2.0 - 24.0 * u, 24.0 * u], 13.0 * u, "Bold", "#FF6E7380", 2, "A P E X   O V E R L A Y S");
    name["Font"] = json!(FONT);
    items.push(name);

    let items: Vec<Value> = items
        .into_iter()
        .map(|mut i| {
            let n = i["Name"].as_str().unwrap_or_default().to_string();
            i["Name"] = json!(format!("Idle.{n}"));
            i
        })
        .collect();
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.Layer, SimHub.Plugins",
        "Group": false,
        "Repetitions": 0,
        "Childrens": items,
        "Visible": true,
        "BlinkPhasisInverted": false,
        "Name": "Idle",
        "RenderingSkip": 0,
        "MinimumRefreshIntervalMS": 0.0,
        "Bindings": { "Visible": js(format!("return !$prop('DataCorePlugin.GameRunning') && {} !== false;", opt("Enabled", "true"))) },
    })
}
