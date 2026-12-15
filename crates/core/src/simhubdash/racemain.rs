//! The race dashboard's main page: shift lights and a rev bar across the top in the car's own
//! range, the gear in a slanted box (its outline shows the ignition, filled blue on the pit
//! limiter), a box either side showing a view you choose, the car's settings and the
//! conditions along the bottom; the background lights up for flags and more.

use serde_json::{json, Value};

use super::{core, js, layer_when, main_shown, prop, tap, H, W};

/// The type here: Barlow (bundled, `super::FONT_FILES`), with its italics.
pub const FONT: &str = "Barlow";

pub const BG: &str = "#FF0B0C10";
const CELL: &str = "#FF1B1D23";
const STRIPE: &str = "#FF16181D";
const LABEL: &str = "#FF8A909C";
const TEXT: &str = "#FFF3F4F6";
const DIM: &str = "#FF9CA3AF";
const FAINT: &str = "#FF5B616E";
const GREEN: &str = "#FF34D399";
const AMBER: &str = "#FFFFB020";
const ORANGE: &str = "#FFFB923C";
const RED: &str = "#FFFF4D4D";
const BEST: &str = "#FFC084FC";

/// What the main page's two boxes can show, in the order a tap goes through them.
pub const WIDGETS: [&str; 9] = ["STANDINGS", "RELATIVE", "FUEL", "MAP", "INCIDENTS", "STRATEGY", "TIMING", "TYRES", "GAPS"];
/// The boxes: left and right.
const BOX_L: [f64; 4] = [20.0, 96.0, 410.0, 244.0];
const BOX_R: [f64; 4] = [850.0, 96.0, 410.0, 244.0];

// ---------------------------------------------------------------------------------------
// Building blocks.

pub(super) fn rc(name: &str, r: [f64; 4], color: &str) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.RectangleItem, SimHub.Plugins",
        "IsRectangleItem": true,
        "BackgroundColor": color,
        "BorderStyle": { "RadiusTopLeft": 0.0, "RadiusTopRight": 0.0, "RadiusBottomLeft": 0.0, "RadiusBottomRight": 0.0 },
        "Height": r[3], "Left": r[0], "Top": r[1], "Width": r[2],
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    })
}

/// One of the dashboard's own pictures (`data/simhub/images`, drawn by tools/simhub_images.py),
/// stretched to `r`.
pub(super) fn img(name: &str, image: &str, r: [f64; 4]) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.ImageItem, SimHub.Plugins",
        "Image": image, "AutoSize": false, "AutoSizeScale": 1.0,
        "BackgroundColor": "#00FFFFFF", "Opacity": 100.0,
        "Height": r[3], "Left": r[0], "Top": r[1], "Width": r[2],
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    })
}

/// A picture from a file (its path bound), fitted in `r` keeping its proportions.
pub(super) fn file_img(name: &str, r: [f64; 4]) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.ImageFromFileItem, SimHub.Plugins",
        "ImagePath": "",
        "BackgroundColor": "#00FFFFFF", "Opacity": 100.0,
        "Height": r[3], "Left": r[0], "Top": r[1], "Width": r[2],
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    })
}

pub(super) fn radius(mut v: Value, r: f64) -> Value {
    v["BorderStyle"] = json!({ "RadiusTopLeft": r, "RadiusTopRight": r, "RadiusBottomLeft": r, "RadiusBottomRight": r });
    v
}

/// Blurred (a soft glow), `r` px.
pub(super) fn blur(mut v: Value, r: f64) -> Value {
    v["EnableBlur"] = json!(true);
    v["BlurRadius"] = json!(r);
    v
}

pub(super) fn bind(mut v: Value, key: &str, expr: String) -> Value {
    if !v["Bindings"].is_object() {
        v["Bindings"] = json!({});
    }
    v["Bindings"][key] = js(expr);
    v
}

/// Text; `align` 0 left, 1 centre, 2 right.
pub(super) fn tx(name: &str, r: [f64; 4], size: f64, weight: &str, color: &str, align: i32, fixed: &str) -> Value {
    json!({
        "$type": "SimHub.Plugins.OutputPlugins.GraphicalDash.Models.TextItem, SimHub.Plugins",
        "IsTextItem": true,
        "Font": FONT, "FontWeight": weight, "FontStyle": "Normal", "FontSize": size,
        "Text": fixed, "TextColor": color, "HorizontalAlignment": align, "VerticalAlignment": 1,
        "BackgroundColor": "#00FFFFFF",
        "ShadowDepth": 0, "ShadowBlur": 0, "ShadowDirection": 315, "ShadowColor": "#00000000",
        "Height": r[3], "Left": r[0], "Top": r[1], "Width": r[2],
        "Visible": true, "BlinkPhasisInverted": false, "Name": name, "RenderingSkip": 0, "MinimumRefreshIntervalMS": 0.0,
    })
}

fn italic(mut v: Value) -> Value {
    v["FontStyle"] = json!("Italic");
    v
}

fn glow(mut v: Value, color: &str, size: f64) -> Value {
    v["ShadowColor"] = json!(color);
    v["ShadowBlur"] = json!(size);
    v
}

/// A label's letters spaced out (hair spaces), as the design's small capitals.
fn sp(s: &str) -> String {
    s.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("\u{200A}")
}

/// JavaScript: the same for a value.
fn spj(expr: &str) -> String {
    format!("String({expr}).split('').join('\\u200A')")
}

/// JavaScript: the accent colour at alpha `a` ("FF", "40"...).
fn accent(a: &str) -> String {
    format!("('#{a}' + String({} || '#FFA855F7').slice(3))", prop("Dash.Accent"))
}

/// `color` ("#FFrrggbb") at alpha `a`.
fn alpha(color: &str, a: &str) -> String {
    format!("#{a}{}", &color[3..])
}

/// JavaScript: about how wide `expr`'s text is at `size` px (to put a unit after a figure).
fn est(expr: &str, size: f64) -> String {
    format!(
        "(function(s) {{ s = String(s); var n = 0; for (var i = 0; i < s.length; i++) {{ var c = s.charAt(i); n += (c == '.' || c == ':' || c == ',') ? 0.24 : c == '1' ? 0.42 : c == ' ' ? 0.22 : 0.57; }} return n * {size}; }})({expr})"
    )
}

/// JavaScript: a lap or sector time ("1:42.511", "34.212"), "—" without one.
fn time(expr: &str) -> String {
    format!(
        "(function(t) {{ if (t == null || t <= 0) return '—'; var m = Math.floor(t / 60), s = t - m * 60; return m > 0 ? m + ':' + (s < 10 ? '0' : '') + s.toFixed(3) : s.toFixed(3); }})({expr})"
    )
}

/// JavaScript: litres or gallons.
fn vol(expr: &str, d: usize) -> String {
    format!("(function(v) {{ if (v == null) return '—'; return ({} ? v * 0.264172 : v).toFixed({d}); }})({expr})", prop("Imperial"))
}

fn vol_unit() -> String {
    format!("return {} ? 'gal' : 'L';", prop("Imperial"))
}

/// A box: a little lighter than the screen, its corners cut top left and bottom right, the
/// accent line along its top.
fn frame(items: &mut Vec<Value>, name: &str, b: [f64; 4], cut: f64) {
    items.push(img(&format!("{name}Panel"), "panel", b));
    items.push(bind(rc(&format!("{name}Line"), [b[0] + cut, b[1], b[2] - cut, 2.0], "#FFA855F7"), "BackgroundColor", format!("return {};", accent("FF"))));
}

/// The slanted mark before a box's title: the accent through a slanted hole.
fn slash(items: &mut Vec<Value>, name: &str, x: f64, y: f64) {
    items.push(bind(rc(&format!("{name}Colour"), [x, y, 14.0, 14.0], "#FFA855F7"), "BackgroundColor", format!("return {};", accent("FF"))));
    items.push(img(&format!("{name}Cut"), "slash_mask", [x, y, 14.0, 14.0]));
}

/// A view's title and what is on its right.
fn head(items: &mut Vec<Value>, b: [f64; 4], title: &str, right: String) {
    let [x, y, w, _] = b;
    slash(items, "Mark", x + 16.0, y + 16.0);
    items.push(tx("Title", [x + 34.0, y + 12.0, 220.0, 22.0], 13.0, "Bold", TEXT, 0, &sp(title)));
    items.push(bind(tx("Head", [x + w - 218.0, y + 12.0, 200.0, 22.0], 12.0, "SemiBold", LABEL, 2, ""), "Text", right));
}

/// The fade the design uses: a block of colour (`color_js` gives it at an alpha), fading out to
/// the right into the background it sits on (`over`: "cell", "panel" or "stripe").
fn fade(items: &mut Vec<Value>, name: &str, r: [f64; 4], over: &str, color_js: &dyn Fn(&str) -> String) {
    items.push(bind(rc(&format!("{name}Colour"), r, "#00000000"), "BackgroundColor", color_js("5C")));
    items.push(img(&format!("{name}Out"), &format!("fade_{over}"), r));
}

/// A cell: its label, a figure and a unit after it.
#[allow(clippy::too_many_arguments)]
fn cell(items: &mut Vec<Value>, name: &str, r: [f64; 4], label: &str, value: String, unit: Option<String>, color: &str, size: f64) {
    let [x, y, w, h] = r;
    items.push(rc(&format!("{name}Cell"), r, CELL));
    let lc = if color == GREEN { GREEN } else { LABEL };
    items.push(tx(&format!("{name}Label"), [x + 11.0, y + 7.0, w - 22.0, 16.0], 11.0, "SemiBold", lc, 0, &sp(label)));
    let vt = y + 22.0;
    let vh = h - 26.0;
    items.push(bind(italic(tx(&format!("{name}Value"), [x + 11.0, vt, w - 22.0, vh], size, "Bold", color, 0, "")), "Text", value.clone()));
    if let Some(u) = unit {
        let left = format!("var v = (function() {{ {value} }})(); return {x} + 11 + {} + 4;", est("v", size));
        let v = tx(&format!("{name}Unit"), [x + 60.0, vt + vh * 0.5 - 2.0, 60.0, vh * 0.5], 12.0, "SemiBold", LABEL, 0, "");
        items.push(bind(bind(v, "Text", u), "Left", left));
    }
}

// ---------------------------------------------------------------------------------------
// The top: shift lights and the rev bar.

/// JavaScript: the revs (SimHub's own, so they follow the game as quickly as it reads them)
/// and the car's range and shift-light points.
fn revs() -> String {
    format!(
        "var r = {} || 0; var red = {} || {} || 8000; var last = {} || {} || red * 0.97; var first = {} || last * 0.8; if (first >= last) first = last * 0.8; var blink = {} || last;",
        core("Rpms"),
        prop("Car.RedlineRpm"),
        core("CarSettings_MaxRPM"),
        prop("Car.ShiftLastRpm"),
        prop("Car.ShiftRpm"),
        prop("Car.ShiftFirstRpm"),
        prop("Car.ShiftBlinkRpm"),
    )
}

fn top(items: &mut Vec<Value>) {
    let rv = revs();
    // Fifteen shift lights between the car's first and last points, all blue and blinking at
    // its shift point.
    let n = 15;
    let (lw, pitch) = (34.0, 42.4);
    let x0 = W / 2.0 - (n as f64 * pitch - (pitch - lw)) / 2.0;
    for i in 0..n {
        let color = if i < 5 {
            "green"
        } else if i < 10 {
            "amber"
        } else {
            "red"
        };
        let e = format!(
            "{rv} if (r >= blink) return Math.floor(Date.now() / 120) % 2 ? 'light_blue' : 'light_off'; return r >= first + (last - first) * {i} / {} ? 'light_{color}' : 'light_off';",
            n - 1
        );
        let x = x0 + i as f64 * pitch;
        items.push(bind(img(&format!("Light{i}"), "light_off", [x, 8.0, lw + 4.0, 12.0]), "Image", e));
    }
    // The rev bar: slanted stripes across, over the car's range to its redline: white, then
    // green from the first shift light, amber, red at the shift point.
    let n = 56;
    let (x0, bw) = (10.0, W - 20.0);
    let pitch = bw / n as f64;
    for i in 0..n {
        let e = format!(
            "{rv} var s0 = ({} || 0) / 100; var v = red * (s0 + (1 - s0) * {f:.5}); if (r < v) return 'rev_off'; if (v < first) return 'rev_white'; if (v < (first + last) / 2) return 'rev_green'; if (v < blink) return 'rev_amber'; return 'rev_red';",
            prop("Dash.RevStart"),
            f = (i as f64 + 0.5) / n as f64
        );
        // Each stripe a picture (14 wide, leaning 20 across its 34 x 44).
        let left = x0 + (i as f64 + 0.5) * pitch - 17.0;
        items.push(bind(img(&format!("Rev{i}"), "rev_off", [left, 30.0, 34.0, 44.0]), "Image", e));
    }
    // Its scale in thousands, to the car's redline (every other one past 12000).
    for k in 0..=20 {
        let v = tx(&format!("Scale{k}"), [x0, 78.0, 20.0, 14.0], 11.0, "SemiBold", FAINT, 1, &k.to_string());
        // From where the bar starts (set in the app), to the redline.
        let s0 = format!("var s0 = ({} || 0) / 100 * red;", prop("Dash.RevStart"));
        let v = bind(v, "Left", format!("{rv} {s0} return {x0} + ({k} * 1000 - s0) / (red - s0) * {bw} - 10;"));
        items.push(bind(v, "Visible", format!("{rv} {s0} return {k} * 1000 <= red && {k} * 1000 >= s0 && {k} % ((red - s0) > 12000 ? 2 : 1) == 0;")));
    }
}

// ---------------------------------------------------------------------------------------
// The background: flags and more, as set in the app.

/// Items under everything, lit by the plugin's `Dash.Bg.*`: a fill, a glow round the edges or a
/// frame, steady, flashing or pulsing.
pub fn signals() -> Vec<Value> {
    signals_sized(W, H)
}

/// The same on a screen `w` by `h`.
pub fn signals_sized(w: f64, h: f64) -> Vec<Value> {
    let color = |style: &str, max: f64| {
        format!(
            "var c = {}; if (!c || {} != '{style}') return '#00000000'; var e = {}; var ph = e == 'flash' ? (Math.floor(Date.now() / 350) % 2 ? 1 : 0.12) : e == 'pulse' ? 0.55 + 0.45 * Math.sin(Date.now() / 220) : 1; var a = Math.round(Math.max(0, Math.min(1, ({} || 70) / 100 * {max} * ph)) * 255); return '#' + (a < 16 ? '0' : '') + a.toString(16) + String(c).slice(3);",
            prop("Dash.Bg.Color"),
            prop("Dash.Bg.Style"),
            prop("Dash.Bg.Effect"),
            prop("Dash.Bg.Intensity")
        )
    };
    let mut v = vec![bind(rc("SigFill", [0.0, 0.0, w, h], "#00000000"), "BackgroundColor", color("fill", 0.45))];
    let g = 46.0;
    for (n, r) in [("T", [0.0, 0.0, w, g]), ("B", [0.0, h - g, w, g]), ("L", [0.0, 0.0, g, h]), ("R", [w - g, 0.0, g, h])] {
        v.push(bind(blur(rc(&format!("SigGlow{n}"), r, "#00000000"), 36.0), "BackgroundColor", color("glow", 0.9)));
    }
    let b = 7.0;
    for (n, r) in [("T", [0.0, 0.0, w, b]), ("B", [0.0, h - b, w, b]), ("L", [0.0, 0.0, b, h]), ("R", [w - b, 0.0, b, h])] {
        v.push(bind(rc(&format!("SigBorder{n}"), r, "#00000000"), "BackgroundColor", color("border", 1.0)));
    }
    v
}

// ---------------------------------------------------------------------------------------
// The gear box.

/// The box's corners: top from (537, 97) to (787, 97), bottom from (493, 285) to (745, 285);
/// its picture (with the glow round it) is a little bigger.
const GEAR_TOP: f64 = 97.0;
const GEAR_BOTTOM: f64 = 285.0;
const GEAR_PIC: [f64; 4] = [478.0, 82.0, 324.0, 218.0];

/// The ignition, inside the box top left: a dot and ON or OFF.
fn ignition(items: &mut Vec<Value>, on: bool, color: &str) {
    let (x, y) = (550.0, 106.0);
    items.push(radius(rc("IgnDot", [x, y + 5.0, 8.0, 8.0], if on { color } else { "#00000000" }), 4.0));
    if !on {
        let mut ring = radius(rc("IgnRing", [x, y + 5.0, 8.0, 8.0], "#00000000"), 4.0);
        ring["BorderStyle"]["BorderColor"] = json!(color);
        for s in ["BorderTop", "BorderBottom", "BorderLeft", "BorderRight"] {
            ring["BorderStyle"][s] = json!(1.5);
        }
        items.push(ring);
    }
    items.push(tx("IgnText", [x + 13.0, y, 80.0, 18.0], 11.0, "Bold", color, 0, &sp(if on { "IGN ON" } else { "IGN OFF" })));
}

/// The gear (SimHub's own, as quick as the game); `small` leaves room under it.
fn gear(items: &mut Vec<Value>, color: &str, glow_color: Option<&str>, small: bool) {
    let g = format!(
        "var g = {}; if (g == null || g === '') g = {}; if (g == null) return '–'; g = String(g); return g == '0' ? 'N' : g == '-1' ? 'R' : g;",
        core("Gear"),
        prop("Car.Gear")
    );
    let r = if small { [515.0, 110.0, 250.0, 140.0] } else { [515.0, 112.0, 250.0, 172.0] };
    let mut v = italic(tx("Gear", r, if small { 140.0 } else { 178.0 }, "ExtraBold", color, 1, ""));
    if let Some(c) = glow_color {
        v = glow(v, c, 28.0);
    }
    items.push(bind(v, "Text", g));
}

/// The gear box in each state, a layer each: running (red, SHIFT at the shift point),
/// stalled (red, blinking), ignition off (grey) and the pit limiter (filled blue).
pub fn gear_layers() -> Vec<Value> {
    gear_layers_when(&main_shown())
}

/// The same, shown while `main` (JavaScript) is true.
fn gear_layers_when(main: &str) -> Vec<Value> {
    let (run, stall, lim) = (prop("Engine.Running"), prop("Engine.Stalled"), prop("Engine.PitLimiter"));
    let rv = revs();
    let mut out = vec![];

    let mut on = vec![img("Box", "gear_on", GEAR_PIC)];
    ignition(&mut on, true, GREEN);
    gear(&mut on, TEXT, Some("#AAFF2A2A"), false);
    on.push(bind(
        tx("State", [585.0, 102.0, 140.0, 20.0], 13.0, "Bold", "#FFFF5A4E", 1, ""),
        "Text",
        format!("{rv} if ({stall}) return '{}'; return r >= blink ? '{}' : '';", sp("STALLED"), sp("SHIFT")),
    ));
    out.push(layer_when("Gear On", on, format!("return {main} && !{lim} && ({run} || ({stall} && Math.floor(Date.now() / 300) % 2 == 0));"), true));

    let mut off = vec![img("Box", "gear_off", GEAR_PIC)];
    ignition(&mut off, false, DIM);
    gear(&mut off, "#FF3F4451", None, false);
    out.push(layer_when("Gear Off", off, format!("return {main} && !{lim} && !{run} && !({stall} && Math.floor(Date.now() / 300) % 2 == 0);"), false));

    let mut pit = vec![img("Box", "gear_pit", GEAR_PIC)];
    ignition(&mut pit, true, TEXT);
    gear(&mut pit, TEXT, Some("#AA0B1E5B"), true);
    pit.push(bind(
        tx("State", [500.0, 250.0, 240.0, 26.0], 17.0, "Bold", TEXT, 1, &sp("PIT LIMITER")),
        "TextColor",
        "return Math.floor(Date.now() / 500) % 2 ? '#FFFFFFFF' : '#B3FFFFFF';".into(),
    ));
    out.push(layer_when("Gear Pit", pit, format!("return {main} && {lim};"), false));
    out
}

// ---------------------------------------------------------------------------------------
// The main page.

/// Under the gear layers: the top, the boxes' frames and the row along the bottom.
pub fn items() -> Vec<Value> {
    let mut items = vec![];
    // A soft glow of the accent behind the bottom row.
    items.push(bind(blur(rc("AccentGlow", [330.0, 318.0, 620.0, 82.0], "#30A855F7"), 60.0), "BackgroundColor", format!("return {};", accent("30"))));
    top(&mut items);
    frame(&mut items, "BoxL", BOX_L, 14.0);
    frame(&mut items, "BoxR", BOX_R, 14.0);
    bottom(&mut items);
    items
}

/// Over the gear layers: the revs and the speed, and what a tap does.
pub fn over() -> Vec<Value> {
    let mut items = gear_over();
    let mut pages = tap("Pages", [520.0, 288.0, 240.0, 52.0], "");
    pages["TriggerAction"] = json!("ApexOverlays.Page.DRIVE");
    items.push(pages);
    items.push(tap("TapLeft", BOX_L, "dashLeftNext"));
    items.push(tap("TapRight", BOX_R, "dashRightNext"));
    items
}

/// The revs and the speed with the gear box, and the tap on it (the ignition).
fn gear_over() -> Vec<Value> {
    let mut items = vec![];
    let rv = revs();
    items.push(bind(italic(tx("Rpm", [650.0, 102.0, 122.0, 28.0], 24.0, "Bold", AMBER, 2, "")), "Text", format!("{rv} return String(Math.round(r));")));
    items.push(tx("RpmUnit", [650.0, 128.0, 118.0, 14.0], 10.0, "Bold", DIM, 2, &sp("RPM")));
    let speed = format!(
        "var k = {}, m = {}; if (k == null) k = {}; if (m == null) m = {}; if (k == null) return '—'; return String(Math.round({} ? m : k));",
        core("SpeedKmh"),
        core("SpeedMph"),
        prop("Car.SpeedKmh"),
        prop("Car.SpeedMph"),
        prop("Imperial")
    );
    items.push(bind(italic(tx("Speed", [520.0, 286.0, 144.0, 58.0], 52.0, "ExtraBold", TEXT, 2, "")), "Text", speed));
    items.push(bind(
        tx("SpeedUnit", [670.0, 314.0, 70.0, 20.0], 12.0, "Bold", DIM, 0, ""),
        "Text",
        format!("return {} ? '{}' : '{}';", prop("Imperial"), sp("MPH"), sp("KM/H")),
    ));
    // A tap on the gear: the ignition (iRacing's I key); on the speed: the other pages; on a
    // box: its next view.
    // The key it presses is set in the app (I, iRacing's, at first; none switches it off).
    let mut ign = tap("Ignition", [500.0, GEAR_TOP, 280.0, GEAR_BOTTOM - GEAR_TOP], "");
    ign["SimulateKey"] = json!(true);
    ign["SimulatedKey"] = json!(73);
    let key = prop("Dash.IgnitionKey");
    let ign = bind(ign, "SimulateKey", format!("var k = {key}; return k == null || k > 0;"));
    items.push(bind(ign, "SimulatedKey", format!("var k = {key}; return k == null ? 73 : k;")));
    items
}

/// JavaScript: the delta to your best this session, your best ever, or the game's own (as set
/// in the app).
fn delta_js() -> String {
    format!(
        "({} == 'alltime' ? {} : {} == 'game' ? {} : {})",
        prop("Dash.DeltaTo"),
        prop("Delta.AllTimeBest"),
        prop("Dash.DeltaTo"),
        prop("Delta.Game"),
        prop("Delta.SessionBest")
    )
}

/// A kind of chip: (id, label, colour, the property with when it last changed, its figure).
pub type ChipKind = (&'static str, &'static str, &'static str, Option<&'static str>, String);

/// What a chip along the bottom can show (picked per chip in the app): (id, label, colour, the
/// property with when it last changed, its figure in JavaScript). The car's settings each in
/// their own colour (a change flashes, sweeps and grows the figure); the rest in the accent.
pub fn chip_kinds() -> Vec<ChipKind> {
    let setting = |p: &str, d: usize| format!("var v = {}; return (v == null || isNaN(v)) ? '—' : Number(v).toFixed({d});", prop(p));
    let deg = |p: &str| format!("var v = {}; if (v == null) return '—'; return Math.round({} ? v * 9 / 5 + 32 : v) + '°';", prop(p), prop("Imperial"));
    let clock = |secs: &str| {
        format!("t = Math.floor({secs}); var hh = Math.floor(t / 3600), mm = Math.floor(t % 3600 / 60), ss = t % 60; return (hh > 0 ? hh + ':' + (mm < 10 ? '0' : '') : '') + mm + ':' + (ss < 10 ? '0' : '') + ss;")
    };
    vec![
        ("TC", "TC", "#FF60A5FA", Some("Car.Changed.TC"), setting("Car.TC", 0)),
        ("TC2", "TC2", "#FF22D3EE", Some("Car.Changed.TC2"), setting("Car.TC2", 0)),
        ("ABS", "ABS", "#FFFACC15", Some("Car.Changed.ABS"), setting("Car.ABS", 0)),
        ("BB", "BB", "#FFEF4444", Some("Car.Changed.BB"), setting("Car.BrakeBias", 1)),
        ("MAP", "MAP", "#FF4ADE80", Some("Car.Changed.MAP"), setting("Car.ThrottleMap", 0)),
        ("MIX", "MIX", "#FFF472B6", Some("Car.Changed.MIX"), setting("Car.FuelMix", 0)),
        ("AIR", "AIR", "", None, deg("Weather.AirTemp")),
        ("TRACK", "TRACK", "", None, deg("Weather.TrackTemp")),
        (
            "SESSION",
            "SESSION",
            "",
            None,
            format!(
                "var t = {}; if (t == null || t < 0) {{ var l = {}; return l == null ? '—' : l + ' L'; }} {}",
                prop("Session.TimeLeft"),
                prop("Session.LapsLeft"),
                clock("t")
            ),
        ),
        (
            "LAPS",
            "LAPS LEFT",
            "",
            None,
            format!(
                "var l = {}, e = {}; if (l != null) return String(l); return e == null ? '—' : String(Math.ceil(e));",
                prop("Session.LapsLeft"),
                prop("Session.EstLapsLeft")
            ),
        ),
        (
            "LAP",
            "LAP",
            "",
            None,
            format!("var l = {}, t = {}; if (!l) return '—'; return t ? l + '/' + t : String(l);", prop("Lap"), prop("Session.TotalLaps")),
        ),
        ("FUEL", "FUEL LAPS", "", None, format!("var v = {}; return v == null ? '—' : Number(v).toFixed(1);", prop("Fuel.LapsInTank"))),
        ("POS", "POSITION", "", None, format!("var p = {}; return p ? 'P' + p : '—';", prop("ClassPosition"))),
        (
            "INC",
            "INCIDENTS",
            "",
            None,
            format!("var n = {}, l = {}; if (n == null) return '—'; return n + 'x' + (l ? '/' + l : '');", prop("Incidents"), prop("Incidents.Limit")),
        ),
        (
            "DELTA",
            "DELTA",
            "",
            None,
            format!("var d = {}; if (d == null) return '—'; return (d > 0 ? '+' : d < 0 ? '−' : '') + Math.abs(d).toFixed(2);", delta_js()),
        ),
        ("LAST", "LAST", "", None, format!("return {};", time(&prop("Lap.Last")))),
        ("BEST", "BEST", "", None, format!("return {};", time(&prop("Lap.Best")))),
        (
            "G61D",
            "G61 DELTA",
            "",
            None,
            format!("var d = {}; if (d == null) return '—'; return (d > 0 ? '+' : d < 0 ? '−' : '') + Math.abs(d).toFixed(2);", prop("Garage61.Delta")),
        ),
        ("G61OPT", "G61 OPT", "", None, format!("return {};", time(&prop("Garage61.Optimal")))),
        ("G61TEAM", "G61 TEAM", "", None, format!("return {};", time(&prop("Garage61.TeamBest")))),
        ("G61LAPS", "G61 LAPS", "", None, format!("var n = {}; return n == null ? '—' : String(n);", prop("Garage61.HereLaps"))),
        ("CLOCK", "TIME", "", None, "var d = new Date(); var m = d.getMinutes(); return d.getHours() + ':' + (m < 10 ? '0' : '') + m;".into()),
        ("NONE", "", "", None, "return '';".into()),
    ]
}

/// Along the bottom: eight chips, each showing what is picked for it in the app (`chip_kinds`).
fn bottom(items: &mut Vec<Value>) {
    let (y, h, gap) = (346.0, 44.0, 9.0);
    let (w, last_w) = (138.0, W - 40.0 - 7.0 * (138.0 + gap));
    let kinds = chip_kinds();
    let mut x = 20.0;
    for k in 0..crate::topics::SimhubDashChips::N {
        let cw = if k == crate::topics::SimhubDashChips::N - 1 { last_w } else { w };
        let n = format!("Chip{k}");
        let id = format!("var id = {} || '{}';", prop(&format!("Dash.Chip{k}")), crate::config::SimhubDash::CHIPS[k]);
        // JavaScript: its colour ("rrggbb"): the setting's own, else the accent.
        let colors = kinds.iter().filter(|c| !c.2.is_empty()).map(|c| format!("{}: '{}'", c.0, &c.2[3..])).collect::<Vec<_>>().join(", ");
        let rgb = format!("{id} var c = {{ {colors} }}[id]; if (!c) c = String({} || '#FFA855F7').slice(3);", prop("Dash.Accent"));
        let none = format!("{id} if (id == 'NONE') return '#00000000';");
        let col = |a: &str| format!("{none} {rgb} return '#{a}' + c;");
        items.push(img(&format!("{n}Body"), if cw > 150.0 { "chip_wide" } else { "chip" }, [x, y, cw, h]));
        fade(items, &format!("{n}Fade"), [x + 3.0, y, (cw * 0.7).round(), h], "cell", &col);
        items.push(bind(rc(&format!("{n}Bar"), [x, y, 3.0, h], "#00000000"), "BackgroundColor", col("FF")));
        // A setting's change: the chip flashes, a line sweeps along its bottom, the figure grows.
        let changed = kinds.iter().filter_map(|c| c.3.map(|p| format!("id == '{}' ? {} : ", c.0, prop(p)))).collect::<String>();
        let age = format!("{id} var t = {changed}null; var age = t ? Date.now() - t : 1e9;");
        items.push(bind(
            rc(&format!("{n}Flash"), [x, y, cw - 10.0, h], "#00000000"),
            "BackgroundColor",
            format!("{age} if (age > 900) return '#00000000'; {rgb} var a = Math.round(Math.max(0, 1 - age / 900) * 150); return '#' + (a < 16 ? '0' : '') + a.toString(16) + c;"),
        ));
        let sweep = rc(&format!("{n}Sweep"), [x, y + h - 3.0, 30.0, 3.0], "#FFFFFFFF");
        let sweep = bind(sweep, "Left", format!("{age} return {x} + Math.min(1, age / 600) * {};", cw - 40.0));
        items.push(bind(sweep, "Visible", format!("{age} return age < 600;")));
        let labels = kinds.iter().map(|c| format!("{}: '{}'", c.0, sp(c.1))).collect::<Vec<_>>().join(", ");
        let label = tx(&format!("{n}Label"), [x + 14.0, y, cw * 0.55, h], 12.0, "Bold", DIM, 0, "");
        let label = bind(label, "Text", format!("{id} return {{ {labels} }}[id] || '';"));
        items.push(bind(label, "TextColor", format!("{rgb} return '#FF' + c;")));
        let values = kinds.iter().map(|c| format!("if (id == '{}') return (function() {{ {} }})();", c.0, c.4)).collect::<String>();
        let v = italic(tx(&format!("{n}Value"), [x + cw - 120.0, y, 104.0, h], 24.0, "Bold", TEXT, 2, ""));
        let v = bind(v, "Text", format!("{id} {values} return '';"));
        let v = bind(
            v,
            "TextColor",
            format!(
                "{id} var d = id == 'DELTA' ? {} : id == 'G61D' ? {} : null; return d == null ? '{TEXT}' : d > 0 ? '{RED}' : '{GREEN}';",
                delta_js(),
                prop("Garage61.Delta")
            ),
        );
        items.push(bind(v, "FontSize", format!("{age} return 24 * (1 + 0.32 * Math.max(0, 1 - age / 450));")));
        x += cw + gap;
    }
}

/// Every view of both boxes, a layer each, shown while the box is set to it.
pub fn view_layers() -> Vec<Value> {
    let mut out = side_layers("Left", &main_shown());
    out.extend(side_layers("Right", &main_shown()));
    out
}

/// One box's views ("Left" or "Right"), each a layer shown while `main` (JavaScript) is true
/// and the box is set to it.
fn side_layers(side: &str, main: &str) -> Vec<Value> {
    let (b, default) = if side == "Left" { (BOX_L, "STANDINGS") } else { (BOX_R, "RELATIVE") };
    WIDGETS
        .iter()
        .map(|w| {
            let shown = format!("return {main} && ({} || '{default}') == '{w}';", prop(&format!("Dash.{side}")));
            layer_when(&format!("{side} {w}"), view(w, b), shown, *w == default)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// The views.

fn view(w: &str, b: [f64; 4]) -> Vec<Value> {
    let mut items = vec![];
    match w {
        "STANDINGS" => standings(&mut items, b),
        "RELATIVE" => relative(&mut items, b),
        "FUEL" => fuel(&mut items, b),
        "MAP" => map(&mut items, b),
        "INCIDENTS" => incidents(&mut items, b),
        "STRATEGY" => strategy(&mut items, b),
        "TIMING" => timing(&mut items, b),
        "TYRES" => tyres(&mut items, b),
        _ => gaps(&mut items, b),
    }
    items
}

/// The inside of box `b`: left, top, width.
fn inside(b: [f64; 4]) -> (f64, f64, f64) {
    (b[0] + 18.0, b[1] + 42.0, b[2] - 36.0)
}

/// A table row's background: striped, and your row in the accent's fade with a bar.
/// A row's background: striped every other row; on your row a bar in the accent. Returns your
/// row's highlight, for `badge` to lay over its cut-out (under the number): a picture the app
/// draws in the accent (`dashmap::me_rows`), the badge's shape cut out of it, the badge alone or
/// with its secondary class tab. Until the app has drawn it, the highlight stops short of the
/// badge and starts again after it.
#[allow(clippy::too_many_arguments)]
fn row_bg(items: &mut Vec<Value>, name: &str, x: f64, y: f64, w: f64, k: usize, me: &str, table: &str, badge: (f64, f64), class2: &str) -> Value {
    let over = if k % 2 == 1 { "stripe" } else { "panel" };
    if k % 2 == 1 {
        items.push(rc(&format!("{name}Stripe"), [x - 6.0, y, w + 12.0, 24.0], STRIPE));
    }
    let dir = prop("Dash.MeRowDir");
    let me_c = |a: &str| format!("return ({me} && !{dir}) ? {} : '#00000000';", accent(a));
    let (bx, bw) = badge;
    let gap = 4.0;
    items.push(bind(rc(&format!("{name}MeWash"), [x - 6.0, y, bx - gap - (x - 6.0), 24.0], "#00000000"), "BackgroundColor", me_c("5C")));
    let from = bx + bw + gap;
    fade(items, &format!("{name}Me"), [from, y, x - 6.0 + w * 0.9 - from, 24.0], over, &me_c);
    items.push(bind(
        rc(&format!("{name}MeBar"), [x - 9.0, y, 3.0, 24.0], "#00000000"),
        "BackgroundColor",
        format!("return {me} ? {} : '#00000000';", accent("FF")),
    ));
    let has2 = format!("({class2} != null && String({class2}).length == 7)");
    bind(
        file_img(&format!("{name}MeRow"), [x - 6.0, y, w + 12.0, 24.0]),
        "ImagePath",
        format!("var d = {dir}; if (!{me} || !d) return ''; return d + 'me-{table}-{over}-' + ({has2} ? 2 : 1) + '.png';"),
    )
}

/// A car's number on a slanted badge in its class colour (the league's where it sets one), the
/// number dark or white to suit; when the car has a secondary class (a Rookie Cup, a Pro-Am
/// trophy), a tab of the same lean in that class's colour at its end. Blocks of the colours
/// under a slanted cut-out in the row's background (`over`: "panel" or "stripe"); `p(f)`: the
/// row's property `f`.
fn badge(items: &mut Vec<Value>, name: &str, r: [f64; 4], over: &str, p: &dyn Fn(&str) -> String, highlight: Value) {
    let [x, y, w, h] = r;
    let (number, class, class2) = (p("Number"), p("ClassColor"), p("Class2Color"));
    // JavaScript: "rrggbb" from "#rrggbb", or `none`.
    let rgb = |v: &str, none: &str| format!("(function(c) {{ return (c && String(c).length == 7) ? String(c).slice(1) : '{none}'; }})({v})");
    let has2 = format!("(!!{number} && {class2} != null && String({class2}).length == 7)");
    // Where the badge ends and the tab starts, with a secondary class (see the cut-out).
    let cut = 26.0 / 36.0 * w;
    items.push(bind(
        rc(&format!("{name}Badge"), r, "#00000000"),
        "BackgroundColor",
        format!("if (!{number}) return '#00000000'; return '#FF' + {};", rgb(&class, "D9DCE3")),
    ));
    items.push(bind(
        rc(&format!("{name}Class2"), [x + cut, y, w - cut, h], "#00000000"),
        "BackgroundColor",
        format!("if (!{has2}) return '#00000000'; return '#FF' + {};", rgb(&class2, "000000")),
    ));
    let mask = img(&format!("{name}Cut"), &format!("badge_{over}"), r);
    items.push(bind(mask, "Image", format!("return {has2} ? 'badge2_{over}' : 'badge_{over}';")));
    // Your row's highlight, round the badge, under the number.
    items.push(highlight);
    // The number: dark on a light colour, white on a dark one; centred in the badge.
    let ink = format!(
        "var c = {}; var r = parseInt(c.substr(0, 2), 16), g = parseInt(c.substr(2, 2), 16), b = parseInt(c.substr(4, 2), 16); return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? '#FF111318' : '#FFFFFFFF';",
        rgb(&class, "D9DCE3")
    );
    let t = italic(tx(&format!("{name}No"), r, 12.0, "Bold", "#FF111318", 1, ""));
    let t = bind(bind(t, "Text", format!("var v = {number}; return v ? String(v) : '';")), "TextColor", ink);
    items.push(bind(t, "Width", format!("return {has2} ? {} : {w};", cut - 2.0)));
}

/// JavaScript: an iRating change ("+12", "−8", "0"), "" without one; and its colour.
fn ir_change(v: &str) -> (String, String) {
    (
        format!(
            "var d = {} === false ? null : {v}; if (d == null) return ''; return d > 0 ? '+' + d : d < 0 ? '−' + Math.abs(d) : '0';",
            prop("Dash.ShowIrChange")
        ),
        format!("var d = {v}; return d > 0 ? '{GREEN}' : d < 0 ? '{RED}' : '{DIM}';"),
    )
}

/// JavaScript: "M. Verstraete" from a full name.
/// Cut to the letters set in the app (`max_prop`, else `max`), with "…", so it stays in its
/// column (SimHub's text does not stop at its box).
fn short_name(v: &str, max_prop: &str, max: usize) -> String {
    format!(
        "(function(n) {{ if (!n) return ''; var m = {} || {max}; var p = String(n).trim().split(/\\s+/); var s = p.length > 1 ? p[0].charAt(0) + '. ' + p[p.length - 1] : p[0]; return s.length > m ? s.slice(0, m - 1) + '…' : s; }})({v})",
        prop(max_prop)
    )
}

fn standings(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y0, w) = inside(b);
    head(
        items,
        b,
        "STANDINGS",
        format!("var l = {}, t = {}; if (!l) return ''; return {};", prop("Lap"), prop("Session.TotalLaps"), spj("'LAP ' + l + (t ? ' / ' + t : '')")),
    );
    for k in 0..crate::topics::EXTERNAL_STANDINGS {
        let p = |f: &str| prop(&format!("Std.{}.{f}", k + 1));
        let y = y0 - 2.0 + k as f64 * 25.0;
        let n = format!("S{k}");
        let me = p("Me");
        let hl = row_bg(items, &n, x, y, w, k, &me, "std", (x + 28.0, 36.0), &p("Class2Color"));
        badge(items, &n, [x + 28.0, y + 3.0, 36.0, 18.0], if k % 2 == 1 { "stripe" } else { "panel" }, &p, hl);
        items.push(bind(
            italic(tx(&format!("{n}Pos"), [x, y, 22.0, 24.0], 15.0, "Bold", TEXT, 1, "")),
            "Text",
            format!("var v = {}; return v ? String(v) : '';", p("Pos")),
        ));
        items.push(bind(
            tx(&format!("{n}Name"), [x + 72.0, y, 104.0, 24.0], 15.0, "Medium", TEXT, 0, ""),
            "Text",
            format!("return {me} ? 'You' : {};", short_name(&p("Name"), "Dash.NameMaxStandings", 12)),
        ));
        // The iRating it would gain or lose: a column of its own (no licence badge here).
        let (dt, dc) = ir_change(&p("IrDelta"));
        items.push(bind(bind(italic(tx(&format!("{n}IrDelta"), [x + w - 198.0, y, 38.0, 24.0], 13.0, "Bold", DIM, 2, "")), "Text", dt), "TextColor", dc));
        let gap = format!(
            "if ({}) return 'PIT'; if (!{}) return ''; var g = {} == 'ahead' ? {} : {}; if (g == null || g == 'LEADER') return {} == 1 ? 'Leader' : ''; return typeof g == 'string' ? g : '+' + Number(g).toFixed(3);",
            p("InPit"),
            p("Pos"),
            prop("Dash.StandingsGap"),
            p("Interval"),
            p("Gap"),
            p("Pos")
        );
        let g = bind(italic(tx(&format!("{n}Gap"), [x + w - 160.0, y, 88.0, 24.0], 15.0, "Bold", TEXT, 2, "")), "Text", gap);
        items.push(bind(g, "TextColor", format!("return {} ? '{AMBER}' : '{TEXT}';", p("InPit"))));
        let last = bind(
            tx(&format!("{n}Last"), [x + w - 68.0, y, 68.0, 24.0], 14.0, "Medium", DIM, 2, ""),
            "Text",
            format!("return {} ? {} : '';", p("Pos"), time(&format!("({} == 'best' ? {} : {})", prop("Dash.StandingsTime"), p("Best"), p("Last")))),
        );
        items.push(bind(last, "TextColor", format!("return {} ? '{BEST}' : '{DIM}';", p("ClassBest"))));
    }
}

fn relative(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y0, w) = inside(b);
    head(items, b, "RELATIVE", format!("var s = {}; return s ? {} : '';", prop("Std.Sof"), spj("'SOF ' + Math.round(s)")));
    for (row, k) in (-crate::topics::EXTERNAL_RELATIVE..=crate::topics::EXTERNAL_RELATIVE).rev().enumerate() {
        let p = |f: &str| prop(&format!("Rel.{k}.{f}"));
        let y = y0 - 2.0 + row as f64 * 25.0;
        let n = format!("R{row}");
        let me = p("Me");
        let hl = row_bg(items, &n, x, y, w, row, &me, "rel", (x + 38.0, 36.0), &p("Class2Color"));
        // Cars a lap ahead or behind, greyed.
        let other = format!("({} != null && {} != 0)", p("LapDiff"), p("LapDiff"));
        let ink = format!("return {other} ? '{FAINT}' : '{TEXT}';");
        let pos = bind(
            italic(tx(&format!("{n}Pos"), [x, y, 36.0, 24.0], 15.0, "Bold", TEXT, 0, "")),
            "Text",
            format!("var v = {}; return v ? 'P' + v : '';", p("Pos")),
        );
        badge(items, &n, [x + 38.0, y + 3.0, 36.0, 18.0], if row % 2 == 1 { "stripe" } else { "panel" }, &p, hl);
        items.push(bind(pos, "TextColor", ink.clone()));
        let name = bind(
            tx(&format!("{n}Name"), [x + 82.0, y, 146.0, 24.0], 15.0, "Medium", TEXT, 0, ""),
            "Text",
            format!("return {me} ? 'You' : {};", short_name(&p("Name"), "Dash.NameMaxRelative", 17)),
        );
        items.push(bind(name, "TextColor", ink));
        // Licence and iRating ("C 1.9k") in the licence's colour, and the iRating it would gain
        // or lose ("+12" green, "−8" red); without a licence to show, the change on its own.
        // The badge ends where it always has: 58 wide, 72 with the change (its figures smaller),
        // so the names keep their room.
        let re = x + w - 68.0;
        let (w1, w2, dw) = (58.0, 72.0, 24.0);
        let has = format!("({} !== false && {} != null)", prop("Dash.ShowIrChange"), p("IrDelta"));
        // The licence, unless switched off in the app.
        let lic_on = format!("({} !== false && {})", prop("Dash.ShowLicence"), p("License"));
        let lic = format!("var c = {}; return (c && String(c).length == 7) ? String(c).slice(1) : '9CA3AF';", p("LicColor"));
        let bg = bind(
            radius(rc(&format!("{n}LicBg"), [re - w1, y + 4.0, w1, 16.0], "#00000000"), 2.0),
            "BackgroundColor",
            format!("if (!{lic_on}) return '#00000000'; var c = (function() {{ {lic} }})(); return '#33' + c;"),
        );
        let bg = bind(bg, "Left", format!("return {has} ? {} : {};", re - w2, re - w1));
        items.push(bind(bg, "Width", format!("return {has} ? {w2} : {w1};")));
        let (dt, dc) = ir_change(&p("IrDelta"));
        let d = tx(&format!("{n}IrDelta"), [re - dw - 3.0, y + 4.0, dw, 16.0], 10.5, "Bold", DIM, 2, "");
        items.push(bind(bind(d, "Text", dt), "TextColor", dc));
        let t = tx(&format!("{n}Lic"), [re - w1, y + 4.0, w1, 16.0], 11.0, "Bold", DIM, 1, "");
        let t = bind(t, "Left", format!("return {has} ? {} : {};", re - w2, re - w1));
        let t = bind(t, "Width", format!("return {has} ? {} : {w1};", w2 - dw - 3.0));
        let t = bind(t, "FontSize", format!("return {has} ? 10.5 : 11;"));
        let t = bind(
            t,
            "Text",
            format!(
                "var l = {}, ir = {}; if (!{lic_on}) return ''; return String(l).charAt(0) + (ir ? ' ' + (ir / 1000).toFixed(1) + 'k' : '');",
                p("License"),
                p("IRating")
            ),
        );
        items.push(bind(t, "TextColor", format!("var c = (function() {{ {lic} }})(); return '#FF' + c;")));
        let gap = format!("var g = {}; if (g == null) return ''; if ({me}) return '0.0'; return ({k} > 0 ? '+' : '-') + Math.abs(g).toFixed(1);", p("Gap"));
        let g = bind(italic(tx(&format!("{n}Gap"), [x + w - 62.0, y, 62.0, 24.0], 15.0, "Bold", TEXT, 2, "")), "Text", gap);
        let color = if k > 0 { GREEN } else { RED };
        items.push(bind(g, "TextColor", format!("if ({me}) return '{TEXT}'; if ({other}) return '{FAINT}'; return '{color}';")));
    }
}

fn fuel(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    head(items, b, "FUEL CALCULATOR", format!("var n = {}; return n ? {} : '';", prop("Fuel.AvgLaps"), spj("'AVG OF ' + n + ' LAPS'")));
    // What to add at the stop, big, in amber.
    let big = [x, y, 212.0, 122.0];
    items.push(rc("AddCell", big, CELL));
    fade(items, "AddFade", [x + 3.0, y, 180.0, 122.0], "cell", &|a| format!("return '{}';", alpha(AMBER, a)));
    items.push(rc("AddBar", [x, y, 3.0, 122.0], AMBER));
    items.push(tx("AddLabel", [x + 14.0, y + 9.0, 190.0, 16.0], 12.0, "Bold", AMBER, 0, &sp("ADD AT STOP")));
    let add = format!("var v = {}; if (v == null) return '—'; return (v > 0 ? '+' : '') + {};", prop("Fuel.ToAdd"), vol("v", 1));
    items.push(bind(
        italic(tx("Add", [x + 12.0, y + 26.0, 200.0, 58.0], 48.0, "ExtraBold", AMBER, 0, "")),
        "Text",
        format!("return (function() {{ {add} }})();"),
    ));
    let unit = tx("AddUnit", [x + 100.0, y + 54.0, 40.0, 24.0], 15.0, "Bold", DIM, 0, "");
    let unit = bind(unit, "Text", vol_unit());
    items.push(bind(unit, "Left", format!("var v = (function() {{ {add} }})(); return {x} + 12 + {} + 6;", est("v", 48.0))));
    items.push(bind(
        tx("AddNote", [x + 14.0, y + 88.0, 190.0, 18.0], 11.0, "SemiBold", LABEL, 0, ""),
        "Text",
        format!("var m = {}; return m == null ? '' : {};", prop("Fuel.MarginLaps"), spj("'INCL. ' + m + (m == 1 ? ' LAP' : ' LAPS') + ' MARGIN'")),
    ));
    let u = Some(vol_unit());
    cell(items, "Tank", [x + 221.0, y, w - 221.0, 57.0], "IN TANK", format!("return {};", vol(&prop("Fuel.Level"), 1)), u.clone(), TEXT, 22.0);
    cell(items, "OnFuel", [x + 221.0, y + 65.0, w - 221.0, 57.0], "LAPS ON FUEL", super::num(&prop("Fuel.LapsInTank"), 1), None, TEXT, 22.0);
    let cw = (w - 14.0) / 3.0;
    let yb = y + 130.0;
    cell(items, "PerLap", [x, yb, cw, 58.0], "PER LAP", format!("return {};", vol(&prop("Fuel.PerLap"), 2)), u.clone(), TEXT, 22.0);
    cell(
        items,
        "LapsLeft",
        [x + cw + 7.0, yb, cw, 58.0],
        "LAPS LEFT",
        format!("var v = {}; return v == null ? '—' : String(Math.ceil(v));", prop("Fuel.LapsToGo")),
        None,
        TEXT,
        22.0,
    );
    cell(items, "SaveTo", [x + 2.0 * (cw + 7.0), yb, cw, 58.0], "SAVE TO", format!("return {};", vol(&prop("Fuel.TargetPerLap"), 2)), u, GREEN, 22.0);
}

fn map(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    head(
        items,
        b,
        "TRACK MAP",
        format!(
            "var s = {}, c = {}; var a = []; if (s) a.push('S' + s); if (c) a.push(c); return {};",
            prop("Sector.Current"),
            prop("Track.Corner"),
            spj("a.join(' · ').toUpperCase()")
        ),
    );
    // The outline (a picture the app draws, coloured by sector), the cars, you, and pointers
    // standing off on the inside of the track: each class's leader, the flags.
    let mw = w - 124.0;
    let [bx, by, bw, bh] = [x, y, mw - 8.0, 186.0];
    items.push(bind(file_img("Outline", [bx, by, bw, bh]), "ImagePath", format!("var p = {}; return p ? String(p) : '';", prop("Map.Image"))));
    let fit = format!(
        "var ia = {} || 1; var s = Math.min({bw} / ia, {bh}); var dw = s * ia, dh = s; var ox = {bx} + ({bw} - dw) / 2, oy = {by} + ({bh} - dh) / 2; var px = {} || 0, py = {} || 0;",
        prop("Map.ImgAspect"),
        prop("Map.ImgPadX"),
        prop("Map.ImgPadY")
    );
    let ready = format!("{} != null", prop("Map.Image"));
    // JavaScript: where a point of the outline (u, v: 0..1 across it) is on the screen.
    let sx = |u: &str| format!("(ox + (px + ({u}) * (1 - 2 * px)) * dw)");
    let sy = |v: &str| format!("(oy + (py + ({v}) * (1 - 2 * py)) * dh)");
    let place = |items: &mut Vec<Value>, v: Value, xp: &str, yp: &str, size: f64, off: Option<f64>| {
        let (nx, ny) = (xp.replace(".X')", ".NX')"), yp.replace(".Y')", ".NY')"));
        let shift = |n: &str| off.map_or(String::new(), |o| format!(" + ({n} || 0) * {o}"));
        let v = bind(v, "Left", format!("{fit} var u = {xp}; if (u == null || !({ready})) return -100; return {} {} - {};", sx("u"), shift(&nx), size / 2.0));
        let v = bind(v, "Top", format!("{fit} var v = {yp}; if (v == null || !({ready})) return -100; return {} {} - {};", sy("v"), shift(&ny), size / 2.0));
        items.push(v);
    };
    for k in 0..crate::topics::EXTERNAL_MAP_CARS {
        let p = |f: &str| prop(&format!("Map.C{k}.{f}"));
        let color = format!(
            "var c = {}; var a = {} ? '66' : 'FF'; return (c && String(c).length == 7) ? '#' + a + String(c).slice(1) : '#' + a + '9CA3AF';",
            p("Color"),
            p("InPit")
        );
        let d = bind(radius(rc(&format!("Car{k}"), [bx, by, 7.0, 7.0], DIM), 3.5), "BackgroundColor", color);
        place(items, d, &p("X"), &p("Y"), 7.0, None);
    }
    // You: the accent, ringed in white.
    let ring = radius(rc("MeRing", [bx, by, 14.0, 14.0], "#FFFFFFFF"), 7.0);
    place(items, ring, &prop("Map.Me.X"), &prop("Map.Me.Y"), 14.0, None);
    let me = bind(radius(rc("Me", [bx, by, 10.0, 10.0], "#FFA855F7"), 5.0), "BackgroundColor", format!("return {};", accent("FF")));
    place(items, me, &prop("Map.Me.X"), &prop("Map.Me.Y"), 10.0, None);
    // The pointers: two dots from the car to a tag (the leader: P1 in its class colour; a flag).
    for k in 0..crate::topics::EXTERNAL_MAP_MARKS {
        let p = |f: &str| prop(&format!("Map.Mark{k}.{f}"));
        let kind = p("Kind");
        for (d, off) in [(0, 9.0), (1, 15.0)] {
            let dot = radius(rc(&format!("M{k}Dot{d}"), [bx, by, 3.0, 3.0], "#CCFFFFFF"), 1.5);
            place(items, dot, &p("X"), &p("Y"), 3.0, Some(off));
        }
        let lead = format!("{kind} == 'leader'");
        let tag = radius(rc(&format!("M{k}Tag"), [bx, by, 22.0, 15.0], "#FF9CA3AF"), 3.0);
        let tag = bind(
            tag,
            "BackgroundColor",
            format!("if (!({lead})) return '#00000000'; var c = {}; c = String(c || ''); return c.length == 9 ? c : c.length == 7 ? '#FF' + c.slice(1) : '#FF9CA3AF';", p("Color")),
        );
        place(items, tag, &p("X"), &p("Y"), 22.0, Some(27.0));
        let label = tx(&format!("M{k}Label"), [bx, by, 22.0, 15.0], 10.0, "Bold", "#FF0B0C10", 1, "");
        let label = bind(label, "Text", format!("return {lead} ? String({} || 'P1') : '';", p("Label")));
        place(items, label, &p("X"), &p("Y"), 22.0, Some(27.0));
        let flag = img(&format!("M{k}Flag"), "flag_yellow", [bx, by, 16.0, 12.0]);
        let flag = bind(flag, "Image", format!("var k = {kind}; return k == 'repair' ? 'flag_repair' : k == 'black' ? 'flag_black' : 'flag_yellow';"));
        let flag = bind(flag, "Visible", format!("var k = {kind}; return k == 'yellow' || k == 'repair' || k == 'black';"));
        place(items, flag, &p("X"), &p("Y"), 16.0, Some(26.0));
    }
    items.push(bind(
        tx("Wait", [bx, by, bw, bh], 13.0, "SemiBold", FAINT, 1, ""),
        "Text",
        format!("return {ready} ? '' : '{}';", sp("THE MAP SHOWS ONCE THE TRACK IS KNOWN")),
    ));
    // The sectors on the right: up to three, round the one you are in.
    for k in 0..3 {
        let r = [x + w - 114.0, y + k as f64 * 63.0, 114.0, 55.0];
        let slot = format!(
            "var n = {} || 0, c = {} || 1; var start = Math.max(0, Math.min(c - 2, n - 3)); var i = start + {k} + 1; if (i > n) i = 0;",
            prop("Sector.Count"),
            prop("Sector.Current")
        );
        let color = "if (!i) return '#FF3A3F4A'; if ($prop('ApexOverlays.Sector.' + i + '.Best')) return '#FFC084FC'; if ($prop('ApexOverlays.Sector.' + i + '.Live')) return '#FF34D399'; return '#FF6B7280';";
        items.push(rc(&format!("Sec{k}Cell"), r, CELL));
        items.push(bind(rc(&format!("Sec{k}Bar"), [r[0], r[1], 3.0, r[3]], "#FF3A3F4A"), "BackgroundColor", format!("{slot} {color}")));
        items.push(bind(
            tx(&format!("Sec{k}Label"), [r[0] + 12.0, r[1] + 7.0, 90.0, 16.0], 11.0, "SemiBold", LABEL, 0, ""),
            "Text",
            format!("{slot} return i ? {} : '';", spj("'S' + i")),
        ));
        let v = italic(tx(&format!("Sec{k}Time"), [r[0] + 12.0, r[1] + 22.0, 100.0, 30.0], 20.0, "Bold", DIM, 0, ""));
        let v = bind(v, "Text", format!("{slot} if (!i) return ''; return {};", time("$prop('ApexOverlays.Sector.' + i + '.Time')")));
        items.push(bind(v, "TextColor", format!("{slot} {}", color.replace("#FF3A3F4A'; if ($prop", "#FF6B7280'; if ($prop"))));
    }
}

fn incidents(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    let (inc, limit) = (prop("Incidents"), prop("Incidents.Limit"));
    head(items, b, "INCIDENTS", format!("var l = {limit}; return l ? {} : {};", spj("'LIMIT ' + l + 'X'"), spj("'NO LIMIT'")));
    let color = format!("var n = {inc} || 0, l = {limit}; if (!n) return '{TEXT}'; if (l && n >= l - 4) return '{RED}'; return '{AMBER}';");
    let big = bind(
        italic(tx("Count", [x, y - 2.0, 86.0, 60.0], 50.0, "ExtraBold", AMBER, 0, "")),
        "Text",
        format!("var n = {inc}; return n == null ? '—' : n + 'x';"),
    );
    items.push(bind(big, "TextColor", color));
    let bx = x + 92.0;
    let bw = w - 92.0;
    items.push(tx("ToLimit", [bx, y, 120.0, 16.0], 11.0, "SemiBold", LABEL, 0, &sp("TO LIMIT")));
    items.push(bind(
        tx("Left", [x + w - 160.0, y, 160.0, 16.0], 12.0, "Bold", TEXT, 2, ""),
        "Text",
        format!("var n = {inc} || 0, l = {limit}; if (!l) return '—'; return {};", spj("Math.max(0, l - n) + 'X LEFT'")),
    ));
    // The way to the limit: slanted segments, amber as they fill, the last few red.
    let n = 20;
    let sw = bw / n as f64;
    for i in 0..n {
        let e = format!(
            "var n = {inc} || 0, l = {limit}; var lit = l ? n / l * {n} > {i} : false; var end = {i} >= {n} - 3; if (lit) return end ? 'seg_red' : 'seg_amber'; return end ? 'seg_dimred' : 'seg_dim';"
        );
        let sx = bx + i as f64 * sw;
        items.push(bind(img(&format!("Seg{i}"), "seg_dim", [sx, y + 21.0, 14.0, 12.0]), "Image", e));
    }
    items.push(tx("Clean", [bx, y + 40.0, 120.0, 16.0], 11.0, "SemiBold", LABEL, 0, &sp("CLEAN LAPS")));
    items.push(bind(
        tx("CleanLaps", [x + w - 160.0, y + 40.0, 160.0, 16.0], 12.0, "Bold", GREEN, 2, ""),
        "Text",
        format!("var c = {}; if (c == null) return ''; return {};", prop("Incidents.CleanLaps"), spj("c + (c == 1 ? ' LAP' : ' IN A ROW')")),
    ));
    // The newest few: lap, corner, what, points.
    for k in 0..crate::topics::EXTERNAL_INCIDENTS {
        let p = |f: &str| prop(&format!("Inc.{}.{f}", k + 1));
        let ry = y + 66.0 + k as f64 * 26.0;
        if k % 2 == 1 {
            items.push(rc(&format!("I{k}Stripe"), [x - 6.0, ry, w + 12.0, 24.0], STRIPE));
        }
        items.push(bind(
            italic(tx(&format!("I{k}Lap"), [x + 4.0, ry, 40.0, 24.0], 15.0, "Bold", TEXT, 0, "")),
            "Text",
            format!("var v = {}; return v == null ? '' : 'L' + v;", p("Lap")),
        ));
        items.push(bind(
            tx(&format!("I{k}Corner"), [x + 46.0, ry, 46.0, 24.0], 14.0, "Medium", DIM, 0, ""),
            "Text",
            format!("var v = {}; return v ? String(v) : '';", p("Corner")),
        ));
        items.push(bind(
            tx(&format!("I{k}What"), [x + 96.0, ry, w - 150.0, 24.0], 15.0, "Medium", TEXT, 0, ""),
            "Text",
            format!("var v = {}; return v ? String(v) : '';", p("Label")),
        ));
        let pts = bind(
            italic(tx(&format!("I{k}Points"), [x + w - 50.0, ry, 46.0, 24.0], 15.0, "Bold", AMBER, 2, "")),
            "Text",
            format!("var v = {}; return v == null ? '' : v + 'x';", p("Points")),
        );
        items.push(bind(pts, "TextColor", format!("var v = {}; return v >= 4 ? '{RED}' : v >= 2 ? '{ORANGE}' : '{AMBER}';", p("Points"))));
    }
    items.push(bind(
        tx("None", [x, y + 66.0, w, 24.0], 13.0, "SemiBold", FAINT, 1, ""),
        "Text",
        format!("return {} == null ? '{}' : '';", prop("Inc.1.Lap"), sp("NO INCIDENTS")),
    ));
}

fn strategy(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    let stops = prop("Fuel.Stops");
    head(
        items,
        b,
        "PIT STRATEGY",
        format!("var s = {stops}; if (s == null) return ''; return {};", spj("s == 0 ? 'NO STOP' : s + (s == 1 ? ' STOP' : ' STOPS')")),
    );
    // The race as a line: laps done, the window to stop in, the lap to box, you.
    let (ty, th) = (y + 20.0, 12.0);
    let total = format!(
        "var tot = {} || 0, lap = {} || 0, a = {}, z = {}, bx = {};",
        prop("Session.TotalLaps"),
        prop("Lap"),
        prop("Fuel.WindowOpensLap"),
        prop("Fuel.WindowClosesLap"),
        prop("Pit.BoxLap")
    );
    let at = |v: &str| format!("(tot > 1 ? {x} + ({v} - 1) / (tot - 1) * {w} : {x})");
    items.push(rc("Track", [x, ty, w, th], "#FF2A2D35"));
    items.push(bind(
        rc("Done", [x, ty, 0.0, th], "#FF4A4F5A"),
        "Width",
        format!("{total} return tot > 1 ? Math.max(0, Math.min(1, (lap - 1) / (tot - 1))) * {w} : 0;"),
    ));
    let mut win = rc("Window", [x, ty - 2.0, 0.0, th + 4.0], "#2634D399");
    win["BorderStyle"]["BorderColor"] = json!(GREEN);
    for s in ["BorderTop", "BorderBottom", "BorderLeft", "BorderRight"] {
        win["BorderStyle"][s] = json!(1);
    }
    let win = bind(win, "Left", format!("{total} return a == null ? {x} : {};", at("a")));
    let win =
        bind(win, "Width", format!("{total} if (a == null || tot < 2) return 0; var e = z == null ? tot : z; return Math.max(3, {} - {});", at("e"), at("a")));
    items.push(win);
    let marker = |items: &mut Vec<Value>, name: &str, v: &str, color_js: String, label: String| {
        let m = rc(name, [x, ty - 6.0, 3.0, th + 12.0], TEXT);
        let m = bind(m, "Left", format!("{total} if ({v} == null || tot < 2) return -100; return {} - 1.5;", at(v)));
        items.push(bind(m, "BackgroundColor", color_js.clone()));
        let t = tx(&format!("{name}Label"), [x, ty - 22.0, 90.0, 16.0], 12.0, "Bold", TEXT, 1, "");
        let t =
            bind(t, "Left", format!("{total} if ({v} == null || tot < 2) return -200; return Math.max({x} - 20, Math.min({} - 70, {} - 45));", x + w, at(v)));
        items.push(bind(bind(t, "Text", label), "TextColor", color_js));
    };
    marker(items, "Now", "lap", format!("return '{TEXT}';"), format!("{total} return lap ? 'L' + lap : '';"));
    marker(items, "Box", "bx", format!("return {};", accent("FF")), format!("{total} return bx ? {} : '';", spj("'BOX L' + bx")));
    items.push(bind(tx("First", [x, ty + th + 4.0, 40.0, 14.0], 11.0, "SemiBold", LABEL, 0, ""), "Text", format!("{total} return tot ? 'L1' : '';")));
    items.push(bind(
        tx("Last", [x + w - 40.0, ty + th + 4.0, 40.0, 14.0], 11.0, "SemiBold", LABEL, 2, ""),
        "Text",
        format!("{total} return tot ? 'L' + tot : '';"),
    ));
    let wl = tx("WindowLabel", [x, ty + th + 4.0, 160.0, 14.0], 11.0, "Bold", GREEN, 1, "");
    let wl = bind(wl, "Text", format!("{total} if (a == null) return ''; return {};", spj("'WINDOW L' + a + (z != null ? '–' + z : '')")));
    items.push(bind(
        wl,
        "Left",
        format!(
            "{total} if (a == null) return -200; var e = z == null ? tot : z; return Math.max({x} + 30, Math.min({} - 190, ({} + {}) / 2 - 80));",
            x + w,
            at("a"),
            at("e")
        ),
    ));
    // The stop: fuel, tyres, what it costs, where you come out, the pit lane's limit.
    let cw = (w - 14.0) / 3.0;
    let r1 = y + 58.0;
    let add = format!("var v = {}; if (v == null) return '—'; return (v > 0 ? '+' : '') + {};", prop("Fuel.ToAdd"), vol("v", 1));
    cell(items, "Fuel", [x, r1, cw, 56.0], "FUEL", add, Some(vol_unit()), AMBER, 22.0);
    let tyres = format!(
        "var n = 0; [{}, {}, {}, {}].forEach(function(t) {{ if (t) n++; }}); return n ? n + ' new' : 'none';",
        prop("Pit.TyreLF"),
        prop("Pit.TyreRF"),
        prop("Pit.TyreLR"),
        prop("Pit.TyreRR")
    );
    cell(items, "Tyres", [x + cw + 7.0, r1, cw, 56.0], "TYRES", tyres, None, TEXT, 22.0);
    cell(items, "Loss", [x + 2.0 * (cw + 7.0), r1, cw, 56.0], "TIME LOSS", super::num(&prop("Pit.Loss"), 1), Some("return 's';".into()), TEXT, 22.0);
    let hw = (w - 7.0) / 2.0;
    let r2 = r1 + 64.0;
    cell(items, "Rejoin", [x, r2, hw, 56.0], "REJOIN", format!("var p = {}; return p ? 'P' + p : '—';", prop("Pit.RejoinPos")), None, TEXT, 22.0);
    items.push(bind(
        tx("RejoinGap", [x + 56.0, r2 + 30.0, hw - 64.0, 18.0], 11.0, "SemiBold", LABEL, 0, ""),
        "Text",
        format!(
            "var p = {}, g = {}; if (!p || g == null || p < 2) return ''; return '+' + g.toFixed(1) + 's to P' + (p - 1);",
            prop("Pit.RejoinPos"),
            prop("Pit.RejoinGap")
        ),
    ));
    let limit = format!(
        "var k = {}, m = {}; if (k == null) return '—'; return String({} ? m : k);",
        prop("Pit.SpeedLimitKmh"),
        prop("Pit.SpeedLimitMph"),
        prop("Imperial")
    );
    cell(items, "Limit", [x + hw + 7.0, r2, hw, 56.0], "PIT LIMIT", limit, Some(format!("return {} ? 'mph' : 'km/h';", prop("Imperial"))), TEXT, 22.0);
}

fn timing(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    head(items, b, "TIMING", format!("var s = {}; return s ? {} : '';", prop("Lap.Stint"), spj("'STINT LAP ' + s")));
    let d = delta_js();
    let delta = format!("var d = {d}; if (d == null) return '—'; return (d > 0 ? '+' : d < 0 ? '−' : '') + Math.abs(d).toFixed(2);");
    let dc = format!("var d = {d}; if (d == null) return '{TEXT}'; return d > 0 ? '{RED}' : '{GREEN}';");
    items.push(rc("DeltaCell", [x, y, w, 70.0], CELL));
    items.push(bind(
        tx("DeltaLabel", [x + 12.0, y + 8.0, 260.0, 16.0], 11.0, "SemiBold", LABEL, 0, &sp("DELTA TO BEST")),
        "Text",
        format!(
            "var t = {}; return t == 'alltime' ? '{}' : t == 'game' ? '{}' : '{}';",
            prop("Dash.DeltaTo"),
            sp("DELTA TO ALL-TIME BEST"),
            sp("DELTA (GAME)"),
            sp("DELTA TO SESSION BEST")
        ),
    ));
    items.push(bind(bind(italic(tx("Delta", [x + 12.0, y + 18.0, w - 24.0, 52.0], 44.0, "ExtraBold", TEXT, 0, "")), "Text", delta), "TextColor", dc));
    let hw = (w - 7.0) / 2.0;
    cell(items, "Last", [x, y + 78.0, hw, 54.0], "LAST", format!("return {};", time(&prop("Lap.Last"))), None, TEXT, 22.0);
    cell(items, "Best", [x + hw + 7.0, y + 78.0, hw, 54.0], "BEST", format!("return {};", time(&prop("Lap.Best"))), None, BEST, 22.0);
    cell(items, "Predicted", [x, y + 138.0, hw, 54.0], "PREDICTED", format!("return {};", time(&prop("Delta.PredictedLap"))), None, TEXT, 22.0);
    // Your Garage 61 optimal lap here when there is one (the target), else your all-time best.
    let g61 = prop("Garage61.Optimal");
    let target = format!("var g = {g61}; return g != null ? {} : {};", time("g"), time(&prop("Lap.AllTimeBest")));
    cell(items, "AllTime", [x + hw + 7.0, y + 138.0, hw, 54.0], "ALL-TIME BEST", target, None, DIM, 22.0);
    let n = items.len();
    let label = items.remove(n - 2);
    items.insert(n - 2, bind(label, "Text", format!("return {g61} != null ? '{}' : '{}';", sp("G61 OPTIMAL"), sp("ALL-TIME BEST"))));
}

fn tyres(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    head(items, b, "TYRES", format!("var c = {}; return c ? {} : '';", prop("Pit.Compound"), spj("String(c).toUpperCase()")));
    let hw = (w - 7.0) / 2.0;
    for (k, (t, label)) in [("LF", "FRONT LEFT"), ("RF", "FRONT RIGHT"), ("LR", "REAR LEFT"), ("RR", "REAR RIGHT")].into_iter().enumerate() {
        let p = |f: &str| prop(&format!("Tyre.{t}.{f}"));
        let r = [x + (k % 2) as f64 * (hw + 7.0), y + (k / 2) as f64 * 97.0, hw, 90.0];
        items.push(rc(&format!("{t}Cell"), r, CELL));
        items.push(tx(&format!("{t}Label"), [r[0] + 12.0, r[1] + 8.0, hw - 24.0, 16.0], 11.0, "SemiBold", LABEL, 0, &sp(label)));
        let temp = format!("var v = {}; if (v == null) return '—'; return Math.round({} ? v * 9 / 5 + 32 : v) + '°';", p("Temp"), prop("Imperial"));
        let color = format!(
            "var v = {}, o = {} || 85; if (v == null) return '{TEXT}'; if (v < o - 15) return '#FF60A5FA'; if (v <= o + 8) return '{GREEN}'; if (v <= o + 18) return '{AMBER}'; return '{RED}';",
            p("Temp"),
            prop("Tyre.Optimal")
        );
        items.push(bind(
            bind(italic(tx(&format!("{t}Temp"), [r[0] + 12.0, r[1] + 22.0, hw - 24.0, 40.0], 32.0, "ExtraBold", TEXT, 0, "")), "Text", temp),
            "TextColor",
            color,
        ));
        items.push(bind(
            tx(&format!("{t}More"), [r[0] + 12.0, r[1] + 62.0, hw - 24.0, 20.0], 13.0, "SemiBold", DIM, 0, ""),
            "Text",
            format!(
                "var p = {}, w = {}; var a = []; if (p != null) a.push(({} ? (p * 0.145038).toFixed(1) + ' psi' : Math.round(p) + ' kPa')); if (w != null) a.push(Math.round(w) + '% tread'); return a.join('  ·  ');",
                p("Pressure"),
                p("Wear"),
                prop("Imperial")
            ),
        ));
    }
}

fn gaps(items: &mut Vec<Value>, b: [f64; 4]) {
    let (x, y, w) = inside(b);
    head(items, b, "GAPS", format!("var p = {}; return p ? {} : '';", prop("ClassPosition"), spj("'P' + p + ' IN CLASS'")));
    for (k, (side, label)) in [("Ahead", "AHEAD"), ("Behind", "BEHIND")].into_iter().enumerate() {
        let p = |f: &str| prop(&format!("Gap.{side}{f}"));
        let r = [x, y + k as f64 * 66.0, w, 59.0];
        items.push(rc(&format!("{side}Cell"), r, CELL));
        items.push(bind(
            tx(&format!("{side}Label"), [r[0] + 12.0, r[1] + 8.0, w - 24.0, 16.0], 11.0, "SemiBold", LABEL, 0, ""),
            "Text",
            format!(
                "var n = {}, pos = {}; return {};",
                p("Name"),
                p("Position"),
                spj(&format!("'{label}' + (pos ? ' · P' + pos : '') + (n ? ' · ' + String(n).toUpperCase() : '')"))
            ),
        ));
        let sign = if k == 0 { "-" } else { "+" };
        items.push(bind(
            italic(tx(&format!("{side}Gap"), [r[0] + 12.0, r[1] + 22.0, 160.0, 34.0], 28.0, "ExtraBold", TEXT, 0, "")),
            "Text",
            format!("var g = {}; return g == null ? '—' : '{sign}' + g.toFixed(3);", p("")),
        ));
        // Closing (green) or losing (red) per lap.
        let trend = format!("var t = {}; if (t == null) return ''; return (t > 0 ? '+' : '') + t.toFixed(2) + ' / LAP';", p("Trend"));
        let good = if k == 0 { "t < 0" } else { "t > 0" };
        let tc = format!("var t = {}; if (t == null) return '{DIM}'; return {good} ? '{GREEN}' : '{RED}';", p("Trend"));
        items.push(bind(
            bind(italic(tx(&format!("{side}Trend"), [r[0] + w - 170.0, r[1] + 22.0, 158.0, 34.0], 18.0, "Bold", DIM, 2, "")), "Text", trend),
            "TextColor",
            tc,
        ));
    }
    let hw = (w - 7.0) / 2.0;
    let leader = |v: &str| format!("var g = {v}; return g == null ? '—' : '+' + g.toFixed(1);");
    cell(items, "ClassLeader", [x, y + 132.0, hw, 56.0], "TO CLASS LEADER", leader(&prop("Gap.ToClassLeader")), Some("return 's';".into()), TEXT, 22.0);
    cell(items, "Leader", [x + hw + 7.0, y + 132.0, hw, 56.0], "TO LEADER", leader(&prop("Gap.ToLeader")), Some("return 's';".into()), TEXT, 22.0);
}

// ---------------------------------------------------------------------------------------
// Other screen sizes: the main page's parts, moved and resized.

/// Where a size puts each part: the revs and their type size, the gear box, the left box,
/// the right box (None: not shown), and the chips (top left, height, type size, row gap).
type Layout = ([f64; 4], f64, [f64; 4], [f64; 4], Option<[f64; 4]>, ([f64; 2], f64, f64, f64));

/// The other sizes the race dashboard comes in: (width, height).
pub const SIZES: [(f64, f64); 2] = [(800.0, 480.0), (854.0, 480.0)];

/// Moves and resizes items drawn in `src` (the 1280 x 400 page) into `dst`; text and corners
/// by `font`. Bound positions and sizes follow (a place off the screen stays off it).
fn fit(items: Vec<Value>, src: [f64; 4], dst: [f64; 4], font: f64) -> Vec<Value> {
    let (kx, ky) = (dst[2] / src[2], dst[3] / src[3]);
    let k = kx.min(ky);
    fn walk(v: &mut Value, src: [f64; 4], dst: [f64; 4], kx: f64, ky: f64, k: f64, font: f64) {
        if let Some(c) = v.get_mut("Childrens").and_then(Value::as_array_mut) {
            for i in c {
                walk(i, src, dst, kx, ky, k, font);
            }
        }
        let num = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64);
        if let Some(l) = num(v, "Left") {
            v["Left"] = json!(dst[0] + (l - src[0]) * kx);
        }
        if let Some(t) = num(v, "Top") {
            v["Top"] = json!(dst[1] + (t - src[1]) * ky);
        }
        if let Some(w) = num(v, "Width") {
            v["Width"] = json!(w * kx);
        }
        if let Some(h) = num(v, "Height") {
            v["Height"] = json!(h * ky);
        }
        if let Some(f) = num(v, "FontSize") {
            v["FontSize"] = json!(f * font);
        }
        if let Some(b) = num(v, "ShadowBlur") {
            v["ShadowBlur"] = json!(b * font);
        }
        if let Some(b) = num(v, "BlurRadius") {
            v["BlurRadius"] = json!(b * k);
        }
        if let Some(bs) = v.get_mut("BorderStyle").and_then(Value::as_object_mut) {
            for (_, x) in bs.iter_mut() {
                if let Some(n) = x.as_f64() {
                    *x = json!(n * k);
                }
            }
        }
        if let Some(b) = v.get_mut("Bindings").and_then(Value::as_object_mut) {
            let wrap = |b: &mut serde_json::Map<String, Value>, key: &str, f: &dyn Fn(&str) -> String| {
                if let Some(e) = b.get_mut(key).and_then(|x| x["Formula"]["Expression"].as_str().map(String::from)) {
                    b[key]["Formula"]["Expression"] = json!(f(&format!("(function() {{ {e} }})()")));
                }
            };
            wrap(b, "Left", &|e| format!("var v = {e}; if (v < -50) return -1000; return {} + (v - {}) * {kx};", dst[0], src[0]));
            wrap(b, "Top", &|e| format!("var v = {e}; if (v < -50) return -1000; return {} + (v - {}) * {ky};", dst[1], src[1]));
            wrap(b, "Width", &|e| format!("return {e} * {kx};"));
            wrap(b, "Height", &|e| format!("return {e} * {ky};"));
            wrap(b, "FontSize", &|e| format!("return {e} * {font};"));
        }
    }
    items
        .into_iter()
        .map(|mut v| {
            walk(&mut v, src, dst, kx, ky, k, font);
            v
        })
        .collect()
}

/// The main page on a screen `w` by `h` (one of `SIZES`): its parts laid out for it. No other
/// pages here: they are on the 1280 x 400 dashboard.
pub fn compact(w: f64, h: f64) -> Vec<Value> {
    let portrait = h > w;
    // Where each part goes: the revs, the gear box, the boxes (None: not shown), the chips.
    let gear_src = [470.0, 80.0, 340.0, 264.0];
    let (top_dst, top_font, gear_dst, left_dst, right_dst, chips): Layout = if portrait {
        // Revs; the gear box; the two boxes one above the other; the chips in two rows.
        (
            [0.0, 0.0, w, 66.0],
            0.62,
            [104.0, 70.0, 272.0, 211.2],
            [35.0, 285.0, 410.0, 244.0],
            Some([35.0, 533.0, 410.0, 244.0]),
            ([10.0, 783.0], 33.0, 0.75, 4.0),
        )
    } else {
        // Revs; the left box beside the gear box (both centred); the chips in two rows.
        let x = ((w - 780.0) / 2.0).max(10.0);
        ([0.0, 0.0, w, 64.0], 0.7, [x + 417.0, 68.0, 363.0, 282.0], [x, 87.0, 410.0, 244.0], None, ([10.0, 356.0], 56.0, 1.1, 6.0))
    };
    let main = "true";
    let mut items = vec![];
    // The accent's glow behind the chips.
    let glow_y = chips.0[1] - 10.0;
    items.push(bind(
        blur(rc("AccentGlow", [w * 0.2, glow_y, w * 0.6, (h - glow_y).min(140.0)], "#30A855F7"), 60.0 * w / W),
        "BackgroundColor",
        format!("return {};", accent("30")),
    ));
    let mut top_items = vec![];
    top(&mut top_items);
    items.extend(fit(top_items, [0.0, 0.0, W, 96.0], top_dst, top_font));
    // The boxes: frame, views and the tap.
    for (side, dst) in [("Left", Some(left_dst)), ("Right", right_dst)] {
        let Some(dst) = dst else { continue };
        let b = if side == "Left" { BOX_L } else { BOX_R };
        let mut f = vec![];
        frame(&mut f, &format!("Box{}", &side[..1]), b, 14.0);
        items.extend(fit(f, b, dst, 1.0));
        items.extend(fit(side_layers(side, main), b, dst, 1.0));
    }
    let font = gear_dst[2] / gear_src[2];
    items.extend(fit(gear_layers_when(main), gear_src, gear_dst, font));
    items.extend(fit(gear_over(), gear_src, gear_dst, font));
    for (side, dst) in [("Left", Some(left_dst)), ("Right", right_dst)] {
        if let Some(dst) = dst {
            let b = if side == "Left" { BOX_L } else { BOX_R };
            items.extend(fit(vec![tap(&format!("Tap{side}"), b, &format!("dash{side}Next"))], b, dst, 1.0));
        }
    }
    // The chips, four to a row.
    let mut all = vec![];
    bottom(&mut all);
    let (gap, ch, cfont, rgap) = (6.0, chips.1, chips.2, chips.3);
    let cw = (w - 2.0 * chips.0[0] - 3.0 * gap) / 4.0;
    let (y, cw0, last) = (346.0, 138.0, W - 40.0 - 7.0 * (138.0 + 9.0));
    for k in 0..crate::topics::SimhubDashChips::N {
        let src = [20.0 + k as f64 * (cw0 + 9.0), y, if k == 7 { last } else { cw0 }, 44.0];
        let dst = [chips.0[0] + (k % 4) as f64 * (cw + gap), chips.0[1] + (k / 4) as f64 * (ch + rgap), cw, ch];
        let name = format!("Chip{k}");
        let mine: Vec<Value> = all
            .iter()
            .filter(|v| v["Name"].as_str().is_some_and(|n| n.starts_with(&name) && !n[name.len()..].starts_with(char::is_numeric)))
            .cloned()
            .collect();
        items.extend(fit(mine, src, dst, cfont));
    }
    items
}
