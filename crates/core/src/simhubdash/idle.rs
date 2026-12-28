//! The idle page: over every dashboard while no game is running. The Apex Overlays logo, the
//! time and date, a message and whether the app is running, in the colours set in SimHub's
//! Apex Overlays tab (the plugin gives them as `Idle.*`).

use super::racemain::{bind, blur, file_img, rc, tx};
use super::{js, prop};
use serde_json::{json, Value};

const FONT: &str = "Inter Display";

/// The idle page's settings the plugin gives (from its tab in SimHub), as `Idle.<name>`, and
/// the app's being up (`AppRunning`).
pub const SETTINGS: [&str; 12] = ["Enabled", "Message", "Clock", "Clock24", "Date", "Logo", "Status", "Accent", "Background", "LogoPath", "CustomLogoPath", "CustomLogoBox"];

/// The custom logo's boxes, by shape (width over height): the plugin shows the logo in the
/// one nearest its own shape (`Idle.CustomLogoBox`), so however the dashboard scales a
/// picture to its box, the logo is never squashed.
pub const LOGO_SHAPES: [f64; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.5];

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

    let time = format!(
        "var d = new Date(); var hr = d.getHours(), m = d.getMinutes(); var p = m < 10 ? '0' + m : '' + m; if ({} === false) {{ var ap = hr < 12 ? ' AM' : ' PM'; hr = hr % 12 || 12; return hr + ':' + p + ap; }} return (hr < 10 ? '0' : '') + hr + ':' + p;",
        opt("Clock24", "true")
    );
    let day = "var d = new Date(); var D = ['Sunday','Monday','Tuesday','Wednesday','Thursday','Friday','Saturday']; var M = ['January','February','March','April','May','June','July','August','September','October','November','December']; return (D[d.getDay()] + '  ·  ' + d.getDate() + ' ' + M[d.getMonth()]).toUpperCase();";
    let message = format!("return {};", opt("Message", "'Ready when you are'"));
    // With a custom logo: it large in the middle, the rest smaller under it; without, the
    // Apex Overlays logo small over a large clock.
    let custom = format!("(!!{})", prop("Idle.CustomLogoPath"));
    let when = |setting: Option<&str>, with_custom: bool| {
        let mine = if with_custom { custom.clone() } else { format!("!{custom}") };
        match setting {
            Some(s) => format!("return {} !== false && {mine};", opt(s, "true")),
            None => format!("return {mine};"),
        }
    };

    // Without: logo, time, date and message, one under the other, centred.
    let (logo, clock, date, msg) = (58.0 * u, 118.0 * u, 26.0 * u, 26.0 * u);
    let total = logo + 10.0 * u + clock + date + 8.0 * u + msg;
    let mut y = (h - total) / 2.0;
    let l = file_img("Logo", [cx - logo / 2.0, y, logo, logo]);
    let l = bind(l, "ImagePath", format!("return {} || '';", prop("Idle.LogoPath")));
    items.push(bind(l, "Visible", format!("return {} !== false && !!{} && !{custom};", opt("Logo", "true"), prop("Idle.LogoPath"))));
    y += logo + 10.0 * u;
    let c = bind(t("Clock", [0.0, y, w, clock], 104.0 * u, "Light", "#FFF4F1EA"), "Text", time.clone());
    items.push(bind(c, "Visible", when(Some("Clock"), false)));
    y += clock;
    let d = bind(t("Date", [0.0, y, w, date], 15.0 * u, "SemiBold", "#FF8E93A0"), "Text", day.to_string());
    items.push(bind(d, "Visible", when(Some("Date"), false)));
    y += date + 8.0 * u;
    let m = bind(t("Message", [0.0, y, w, msg], 19.0 * u, "Medium", "#FFC9CCD3"), "Text", message.clone());
    items.push(bind(m, "Visible", when(None, false)));

    // With: the custom logo in the middle (in the box nearest its shape), then the time, date
    // and message smaller under it.
    let (box_h, clock, date, msg) = (150.0 * u, 64.0 * u, 24.0 * u, 24.0 * u);
    let total = box_h + 12.0 * u + clock + date + 6.0 * u + msg;
    let top = ((h - 40.0 * u) - total) / 2.0;
    let box_w = w * 0.62;
    for (i, shape) in LOGO_SHAPES.iter().enumerate() {
        // As wide as the shape allows within the box, centred in it.
        let (lw, lh) = if box_h * shape <= box_w { (box_h * shape, box_h) } else { (box_w, box_w / shape) };
        let l = file_img(&format!("CustomLogo{i}"), [cx - lw / 2.0, top + (box_h - lh) / 2.0, lw, lh]);
        let l = bind(l, "ImagePath", format!("return {} || '';", prop("Idle.CustomLogoPath")));
        items.push(bind(l, "Visible", format!("return {custom} && {} == {i};", prop("Idle.CustomLogoBox"))));
    }
    let mut y = top + box_h + 12.0 * u;
    let c = bind(t("ClockSmall", [0.0, y, w, clock], 56.0 * u, "Light", "#FFF4F1EA"), "Text", time);
    items.push(bind(c, "Visible", when(Some("Clock"), true)));
    y += clock;
    let d = bind(t("DateSmall", [0.0, y, w, date], 14.0 * u, "SemiBold", "#FF8E93A0"), "Text", day.to_string());
    items.push(bind(d, "Visible", when(Some("Date"), true)));
    y += date + 6.0 * u;
    let m = bind(t("MessageSmall", [0.0, y, w, msg], 17.0 * u, "Medium", "#FFC9CCD3"), "Text", message);
    items.push(bind(m, "Visible", when(None, true)));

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_custom_logo_has_a_box_of_each_shape_inside_the_page() {
        for (w, h) in [(1280.0, 400.0), (800.0, 480.0), (854.0, 480.0)] {
            let page = layer(w, h);
            let items = page["Childrens"].as_array().unwrap();
            let boxes: Vec<&Value> = items.iter().filter(|i| i["Name"].as_str().is_some_and(|n| n.starts_with("Idle.CustomLogo"))).collect();
            assert_eq!(boxes.len(), LOGO_SHAPES.len());
            for (b, shape) in boxes.iter().zip(LOGO_SHAPES) {
                let (l, t, bw, bh) = (b["Left"].as_f64().unwrap(), b["Top"].as_f64().unwrap(), b["Width"].as_f64().unwrap(), b["Height"].as_f64().unwrap());
                assert!(l >= 0.0 && t >= 0.0 && l + bw <= w + 0.01 && t + bh <= h + 0.01, "{w}x{h}: box {shape} at {l},{t} {bw}x{bh}");
                assert!((bw / bh - shape).abs() < 0.01, "the box keeps the logo's shape");
                let vis = b["Bindings"]["Visible"].to_string();
                assert!(vis.contains("CustomLogoBox") && vis.contains("CustomLogoPath"), "shown only with a custom logo, in its box");
            }
            // Without one, the page as before: the Apex logo and the large clock.
            let clock = items.iter().find(|i| i["Name"] == "Idle.Clock").unwrap();
            assert!(clock["Bindings"]["Visible"].to_string().contains("!(!!"), "the large clock gives way to a custom logo");
        }
    }
}
