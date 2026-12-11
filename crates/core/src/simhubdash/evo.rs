//! The Apex Evo dashboard: an Assetto Corsa EVO road-car cluster (the design in
//! data/simhub/evo-kit), at 1280 x 400, 800 x 480 and 854 x 480, each a dashboard with two
//! screens (timing, and the car). Built from the kit's own pictures and positions
//! (tools/evo/extract.js and slice.py write data/simhub/evo), with the live parts over them.
//! Its numbers come from the game: the plugin reads AC EVO's raw data (`EVO_FIELDS`, as
//! ApexOverlays.Evo.<field>), with SimHub's own properties where the raw one is missing.

/// The fields of AC EVO's shared memory (as SPEC.md names them) the plugin reads.
pub const EVO_FIELDS: &[&str] = &[
    "rpm",
    "rpm_percent",
    "max_rpm",
    "is_rpm_limiter_on",
    "is_change_up_rpm",
    "is_change_down_rpm",
    "instrumentation.direction_light_left",
    "instrumentation.direction_light_right",
    "instrumentation.warning_lights",
    "instrumentation.main_light_stage",
    "instrumentation.rain_lights",
    "instrumentation.wiper_level",
    "tc_active",
    "abs_active",
    "esc_active",
    "launch_active",
    "electronics.is_pitlimiter_on",
    "electronics.active_performance_mode",
    "performance_mode_name",
    "electronics.engine_map_level",
    "electronics.tc_level",
    "electronics.tc_cut_level",
    "electronics.abs_level",
    "electronics.esc_level",
    "electronics.brake_bias",
    "electronics.ebb_level",
    "electronics.diff_power_level",
    "electronics.diff_coast_level",
    "display_speed_kmh",
    "display_speed_mph",
    "gear_int",
    "turbo_boost",
    "turbo_boost_perc",
    "max_turbo_boost",
    "oil_temperature_c",
    "water_temperature_c",
    "water_temperature_percent",
    "oil_pressure_bar",
    "exhaust_temperature_c",
    "tyre_lf.tyre_temperature_c",
    "tyre_rf.tyre_temperature_c",
    "tyre_lr.tyre_temperature_c",
    "tyre_rr.tyre_temperature_c",
    "tyre_lf.tyre_normalized_temperature_left",
    "tyre_lf.tyre_normalized_temperature_center",
    "tyre_lf.tyre_normalized_temperature_right",
    "tyre_rf.tyre_normalized_temperature_left",
    "tyre_rf.tyre_normalized_temperature_center",
    "tyre_rf.tyre_normalized_temperature_right",
    "tyre_lr.tyre_normalized_temperature_left",
    "tyre_lr.tyre_normalized_temperature_center",
    "tyre_lr.tyre_normalized_temperature_right",
    "tyre_rr.tyre_normalized_temperature_left",
    "tyre_rr.tyre_normalized_temperature_center",
    "tyre_rr.tyre_normalized_temperature_right",
    "tyre_lf.tyre_pressure",
    "tyre_rf.tyre_pressure",
    "tyre_lr.tyre_pressure",
    "tyre_rr.tyre_pressure",
    "tyre_lf.brake_temperature_c",
    "tyre_rf.brake_temperature_c",
    "tyre_lr.brake_temperature_c",
    "tyre_rr.brake_temperature_c",
    "fuel_liter_current_quantity",
    "fuel_liter_current_quantity_percent",
    "laps_possible_with_fuel",
    "current_lap_time_ms",
    "delta_time_ms",
    "best_laptime_ms",
    "current_pos",
    "total_drivers",
    "session_state.current_lap",
    "total_lap",
    "battery_voltage",
    "air_temperature_c",
    "car_damage.damage_front",
    "car_damage.damage_rear",
    "car_damage.damage_left",
    "car_damage.damage_right",
];

use serde_json::{json, Value};

use super::racemain::{bind, img, radius, rc, tx};
use super::{core, prop};

/// The sizes: (name, width, height).
pub const SIZES: [(&str, f64, f64); 3] = [("1280x400", 1280.0, 400.0), ("800x480", 800.0, 480.0), ("854x480", 854.0, 480.0)];

/// Where everything is, from the kit (tools/evo/slice.py).
const LAYOUT: &str = include_str!("../../../../data/simhub/evo/layout.json");

/// The type: Inter Display (bundled, `super::FONT_FILES`).
const FONT: &str = "Inter Display";
const TEXT: &str = "#FFF4F1EA";
const LABEL: &str = "#FF8E93A0";
const MUTED: &str = "#FF6E7380";
const SUB: &str = "#FFC9CCD3";
const GREEN: &str = "#FF2EE07F";
const AMBER: &str = "#FFFFB21E";
const RED: &str = "#FFFF3D3D";
const BLUE: &str = "#FF4FB3FF";
const PURPLE_TEXT: &str = "#FFE2B8FF";

/// JavaScript: AC EVO's field `f` (read by the plugin).
fn e(f: &str) -> String {
    prop(&format!("Evo.{f}"))
}

/// JavaScript: on (true, or a number above 0).
fn on(v: &str) -> String {
    format!("(function(v) {{ return v === true || v === 'True' || (typeof v == 'number' && v > 0); }})({v})")
}

/// JavaScript: the first of these that is there.
fn first(vs: &[String]) -> String {
    format!("(function() {{ var a = [{}]; for (var i = 0; i < a.length; i++) if (a[i] != null && a[i] !== '') return a[i]; return null; }})()", vs.join(", "))
}

/// JavaScript: the revs, the car's top and redline, and the revs as a share of the top.
fn revs() -> String {
    format!(
        "var r = {} || 0; var max = {} || 9000; var red = {} || max * 0.845; var f = Math.max(0, Math.min(1, r / max)); var redf = red / max;",
        first(&[e("rpm"), core("Rpms")]),
        first(&[e("max_rpm"), core("CarSettings_MaxRPM"), core("MaxRpm")]),
        core("CarSettings_RedLineRPM")
    )
}

/// Text in Inter Display.
fn t(name: &str, r: [f64; 4], size: f64, weight: &str, color: &str, align: i32) -> Value {
    let mut v = tx(name, r, size, weight, color, align, "");
    v["Font"] = json!(FONT);
    v
}

fn rect4(v: &Value) -> [f64; 4] {
    let a = v.as_array().expect("rect");
    [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap(), a[3].as_f64().unwrap()]
}

/// JavaScript: a time in ms as "1:58.304", "—" without one.
fn ms_time(v: &str) -> String {
    format!(
        "(function(t) {{ if (t == null || t <= 0) return '—'; t = t / 1000; var m = Math.floor(t / 60), s = t - m * 60; return m + ':' + (s < 10 ? '0' : '') + s.toFixed(3); }})({v})"
    )
}

/// JavaScript: a tyre's colour, from how warm it is against its compound's ideal as the game
/// gives it (`n`: 1 = ideal, across the tread), else from its temperature (`v`).
fn tyre_color(n: &str, v: &str) -> String {
    format!(
        "var n = {n}; if (n != null && n > 0) return n < 0.85 ? '{BLUE}' : n <= 1.08 ? '{GREEN}' : n <= 1.18 ? '{AMBER}' : '{RED}'; var c = {v}; if (c == null) return '{MUTED}'; return c < 60 ? '{BLUE}' : c <= 105 ? '{GREEN}' : c <= 115 ? '{AMBER}' : '{RED}';"
    )
}

/// The items of one screen (`variant`: "a-timing" or "b-car") at `size`.
fn screen(size: &str, w: f64, h: f64, variant: &str) -> Vec<Value> {
    let all: Value = serde_json::from_str(LAYOUT).expect("evo layout");
    let l = &all[size];
    let p = &l["place"];
    let a = &l[variant];
    let rv = revs();
    let mut items = vec![img("Background", if variant == "a-timing" { "bg_a" } else { "bg_b" }, [0.0, 0.0, w, h])];

    // The rev band: slices lit up to the revs (the leading one brighter), the redline zone dark
    // red past the car's redline; on the limiter it pulses red.
    let slices = p["band"]["slices"].as_array().unwrap();
    let mut prev = 0.0;
    for (k, s) in slices.iter().enumerate() {
        let f1 = s["f"].as_f64().unwrap();
        let f0 = prev;
        prev = f1;
        let r = rect4(&s["r"]);
        // How much of this slice the revs fill (0-1): the one at the revs grows with them, so
        // the band fills smoothly; its picture is the lit one with the bright leading edge.
        let fill = format!("{rv} var w = Math.max(0, Math.min(1, (f - {f0:.5}) / {:.5}));", (f1 - f0).max(1e-6));
        let state = format!(
            "{fill} var lim = {} && Math.floor(Date.now() / 150) % 2 == 0; if (w > 0) return lim ? 'bandr{k}' : (w < 1 || f < {:.5} ? 'bande{k}' : 'band{k}'); return {f1:.5} > redf ? 'bandr{k}' : '';",
            on(&e("is_rpm_limiter_on")),
            f1 + (f1 - f0) * 0.6
        );
        let v = img(&format!("Band{k}"), &format!("band{k}"), r);
        let v = bind(v, "Image", format!("var s = (function() {{ {state} }})(); return s || 'band{k}';"));
        let v = bind(v, "Width", format!("{fill} return w > 0 ? Math.max(1, w * {}) : {};", r[2], r[2]));
        items.push(bind(v, "Visible", format!("return (function() {{ {state} }})() != '';")));
    }
    // Its dots (lit as the revs pass them) and the numbers in thousands, to the car's top.
    let dots = a["dots"].as_array().unwrap();
    let nd = dots.len().max(2) - 1;
    for (i, d) in dots.iter().enumerate() {
        let r = rect4(&d["r"]);
        let v = radius(rc(&format!("Dot{i}"), r, TEXT), r[2] / 2.0);
        items.push(bind(v, "Visible", format!("{rv} return f >= {:.4};", i as f64 / nd as f64)));
    }
    let scale = a["scale"].as_array().unwrap();
    let xs: Vec<String> = scale.iter().map(|s| format!("{:.1}", rect4(&s["r"])[0] + rect4(&s["r"])[2] / 2.0)).collect();
    let ys: Vec<String> = scale.iter().map(|s| format!("{:.1}", rect4(&s["r"])[1] + rect4(&s["r"])[3] / 2.0)).collect();
    let n = scale.len() - 1;
    let size_s = scale[0]["size"].as_f64().unwrap_or(13.0);
    let pos = |axis: &[String]| {
        format!(
            "var A = [{}]; var q = Math.max(0, Math.min({n}, fk * {n})); var i = Math.min({}, Math.floor(q)); var v = A[i] + (A[i + 1] - A[i]) * (q - i);",
            axis.join(","),
            n - 1
        )
    };
    for k in 0..=20 {
        let fk = format!("{rv} var fk = {k} * 1000 / max;");
        let v = t(&format!("Scale{k}"), [0.0, 0.0, 24.0, size_s + 4.0], size_s, "Medium", MUTED, 1);
        let v = bind(v, "Text", format!("return '{k}';"));
        let v = bind(v, "Left", format!("{fk} {} return v - 12;", pos(&xs)));
        let v = bind(v, "Top", format!("{fk} {} return v - {};", pos(&ys), (size_s + 4.0) / 2.0));
        let v = bind(v, "TextColor", format!("{rv} return {k} * 1000 >= red ? '{RED}' : {k} * 1000 <= r ? '{TEXT}' : '{MUTED}';"));
        items.push(bind(v, "Visible", format!("{fk} return fk <= 1.0001 && (max <= 12000 || {k} % 2 == 0);")));
    }

    // Shift lights: filling from a little under the redline to it; all flashing at the shift.
    for (i, r) in p["pills"].as_array().unwrap().iter().enumerate() {
        let lit = format!(
            "{rv} var s0 = redf * 0.78; var n = (f - s0) / (redf - s0) * 11; var flash = f >= redf || {}; if (flash) return Math.floor(Date.now() / 120) % 2 == 0; return n > {i};",
            on(&e("is_change_up_rpm"))
        );
        items.push(bind(img(&format!("Pill{i}"), &format!("pill{i}"), rect4(r)), "Visible", lit));
    }
    // Indicators, blinking (both with the hazards).
    let blink = "Math.floor(Date.now() / 333) % 2 == 0";
    let haz = on(&e("instrumentation.warning_lights"));
    for (i, r) in p["indicators"].as_array().unwrap().iter().enumerate() {
        let (f, c) = if i == 0 {
            ("instrumentation.direction_light_left", "TurnIndicatorLeft")
        } else {
            ("instrumentation.direction_light_right", "TurnIndicatorRight")
        };
        let v = img(&format!("Ind{i}"), &format!("ind{i}"), rect4(r));
        items.push(bind(v, "Visible", format!("return ({} || {} || {haz}) && {blink};", on(&e(f)), on(&core(c)))));
    }

    // Centre: the drive mode and map, the speed, the gear with its shift chevrons.
    let mode = &a["mode"];
    let mr = rect4(&mode["r"]);
    let mut pill = radius(rc("Mode", mr, "#26B53DFF"), mr[3] / 2.0);
    pill["BorderStyle"]["BorderColor"] = json!("#88B53DFF");
    for s in ["BorderTop", "BorderBottom", "BorderLeft", "BorderRight"] {
        pill["BorderStyle"][s] = json!(1);
    }
    let mode_js = format!(
        "var m = {}; if (m == null || String(m).trim() === '') m = {}; if (m == null || m === '') return ''; if (typeof m == 'number') return 'MODE ' + m; return String(m).trim().toUpperCase();",
        e("performance_mode_name"),
        e("electronics.active_performance_mode")
    );
    let ms = mode["size"].as_f64().unwrap_or(11.0);
    let map = &a["map"];
    let mapr = rect4(&map["r"]);
    let msz = map["size"].as_f64().unwrap_or(10.0);
    let map_js = format!("var m = {}; return m == null || m === '' ? '' : 'MAP ' + m;", first(&[e("electronics.engine_map_level"), core("EngineMap")]));
    // The mode pill sized to its name and the map beside it, the two centred over the speed.
    let sr0 = rect4(&a["speed"]["r"]);
    let cx = sr0[0] + sr0[2] / 2.0;
    let pad = (mr[2] - 5.0 * ms).max(16.0);
    let group = format!(
        "var ms = (function() {{ {mode_js} }})(); var mp = (function() {{ {map_js} }})(); var pw = ms == '' ? 0 : ms.length * {ms:.2} + {pad:.2}; var mw = mp == '' ? 0 : mp.length * {:.2}; var gw = pw + mw + (pw > 0 && mw > 0 ? 8 : 0); var x0 = {cx:.2} - gw / 2;",
        msz * 0.82
    );
    let pill = bind(pill, "Left", format!("{group} return x0;"));
    let pill = bind(pill, "Width", format!("{group} return Math.max(1, pw);"));
    items.push(bind(pill, "Visible", format!("return (function() {{ {mode_js} }})() != '';")));
    let mt = t("ModeText", mr, ms, "Bold", "#FFD9A6FF", 1);
    let mt = bind(mt, "Left", format!("{group} return x0;"));
    let mt = bind(mt, "Width", format!("{group} return Math.max(1, pw);"));
    items.push(bind(mt, "Text", format!("var s = (function() {{ {mode_js} }})(); return s.split('').join('\\u200A');")));
    let mp = t("Map", [mapr[0], mapr[1], mapr[2] + 30.0, mapr[3]], msz, "SemiBold", LABEL, 0);
    let mp = bind(mp, "Left", format!("{group} return x0 + (pw > 0 ? pw + 8 : 0);"));
    items.push(bind(mp, "Text", map_js));
    let sp = &a["speed"];
    let sr = rect4(&sp["r"]);
    let speed = format!(
        "var k = {}, m = {}; var mph = {}; var v = mph ? m : k; return v == null ? '—' : String(Math.round(v));",
        first(&[e("display_speed_kmh"), core("SpeedKmh")]),
        first(&[e("display_speed_mph"), core("SpeedMph")]),
        prop("Imperial")
    );
    items.push(bind(t("Speed", [sr[0] - sr[2] * 0.4, sr[1], sr[2] * 1.8, sr[3]], sp["size"].as_f64().unwrap(), "Light", TEXT, 1), "Text", speed));
    let su = rect4(&a["speedUnit"]["r"]);
    items.push(bind(
        t("SpeedUnit", [su[0] - 10.0, su[1], su[2] + 20.0, su[3]], a["speedUnit"]["size"].as_f64().unwrap_or(11.0), "SemiBold", LABEL, 1),
        "Text",
        format!("return {} ? 'M\\u200AP\\u200AH' : 'K\\u200AM\\u200A/\\u200AH';", prop("Imperial")),
    ));
    let gb = rect4(&a["gear"]["box"]);
    // AC EVO counts 0 reverse, 1 neutral, 2 first; SimHub's own gear is "R", "N", "1".
    let gear = format!(
        "var g = {}; if (g != null && g !== '') return g == 0 ? 'R' : g == 1 ? 'N' : String(g - 1); g = {}; if (g == null || g === '') return '–'; if (typeof g == 'number') return g == 0 ? 'N' : g < 0 ? 'R' : String(g); return String(g);",
        e("gear_int"),
        core("Gear")
    );
    items.push(bind(t("Gear", gb, a["gear"]["size"].as_f64().unwrap(), "SemiBold", TEXT, 1), "Text", gear));
    let cr = rect4(&p["chevron"]);
    items.push(bind(img("ChevUp", "chev_up", cr), "Visible", format!("return {};", on(&e("is_change_up_rpm")))));
    let down = [cr[0], gb[1] + gb[3] - (cr[1] - gb[1]) - cr[3], cr[2], cr[3]];
    items.push(bind(img("ChevDown", "chev_down", down), "Visible", format!("return {} && !{};", on(&e("is_change_down_rpm")), on(&e("is_change_up_rpm")))));

    // Left: the boost gauge (greyed for a car without a turbo) and the engine readouts.
    let b = &a["boost"];
    // The boost in bar (a figure over 10 is kPa), and how far round the arc: the game's own share
    // of the maximum where it gives one (0-1 or 0-100), else the boost over the maximum.
    let boost = format!(
        "var b = {}; var bmr = {}; var bm = bmr || 0; if (b != null && b > 10) b = b / 100; if (bm > 10) bm = bm / 100; var pc = {}; if (pc != null && pc > 1.0001) pc = pc / 100; var turbo = bm > 0 || (bmr == null && pc != null); var bf = pc != null ? pc : (bm > 0 && b != null ? b / bm : null);",
        first(&[e("turbo_boost"), core("Turbo")]),
        first(&[e("max_turbo_boost"), core("MaxTurbo")]),
        e("turbo_boost_perc")
    );
    let wedges = p["boost"].as_array().unwrap();
    let nw = wedges.len() as f64;
    for (i, r) in wedges.iter().enumerate() {
        items.push(bind(
            img(&format!("Boost{i}"), &format!("boost{i}"), rect4(r)),
            "Visible",
            format!("{boost} return turbo && bf != null && bf >= {:.4};", (i as f64 + 0.5) / nw),
        ));
    }
    let bv = rect4(&b["value"]["r"]);
    items.push(bind(
        t("BoostValue", [bv[0] - 20.0, bv[1], bv[2] + 40.0, bv[3]], b["value"]["size"].as_f64().unwrap(), "SemiBold", TEXT, 1),
        "Text",
        format!("{boost} if (!turbo || b == null) return '—'; return Math.max(0, b).toFixed(2);"),
    ));
    let bmn = rect4(&b["min"]["r"]);
    items.push(bind(
        t("BoostMin", [bmn[0] - 8.0, bmn[1], bmn[2] + 16.0, bmn[3]], b["min"]["size"].as_f64().unwrap(), "Normal", MUTED, 1),
        "Text",
        format!("{boost} return bm > 0 ? '0' : '';"),
    ));
    let bmx = rect4(&b["max"]["r"]);
    items.push(bind(
        t("BoostMax", [bmx[0] - 10.0, bmx[1], bmx[2] + 20.0, bmx[3]], b["max"]["size"].as_f64().unwrap(), "Normal", MUTED, 1),
        "Text",
        format!("{boost} return bm > 0 ? bm.toFixed(1) : '';"),
    ));
    let readouts: [(&str, String, &str, String, String); 4] = [
        (
            "Oil",
            first(&[e("oil_temperature_c"), core("OilTemperature")]),
            "°C",
            "v / 150".into(),
            format!("return v > 125 ? '{RED}' : v > 115 ? '{AMBER}' : '{TEXT}';"),
        ),
        (
            "Water",
            first(&[e("water_temperature_c"), core("WaterTemperature")]),
            "°C",
            format!("(function(p) {{ return p == null ? v / 130 : (p > 1 ? p / 100 : p); }})({})", e("water_temperature_percent")),
            format!("return v > 108 ? '{RED}' : v > 100 ? '{AMBER}' : '{TEXT}';"),
        ),
        ("OilPress", first(&[e("oil_pressure_bar"), core("OilPressure")]), "bar", "v / 7".into(), format!("return v < 1 ? '{RED}' : '{TEXT}';")),
        ("Exhaust", e("exhaust_temperature_c"), "°C", "v / 900".into(), format!("return v > 850 ? '{RED}' : v > 650 ? '{AMBER}' : '{TEXT}';")),
    ];
    for ((name, val, unit, pct, color), r) in readouts.into_iter().zip(a["eng"].as_array().unwrap()) {
        let ev = rect4(&r["value"]);
        let ur = rect4(&r["unit"]);
        let size = r["size"].as_f64().unwrap();
        let get = format!("var v = {val};");
        let col = format!("{get} if (v == null) return '{TEXT}'; {color}");
        let digits = if name == "OilPress" { 1 } else { 0 };
        let v = t(&format!("{name}Value"), [ev[0] - 50.0, ev[1], ur[0] - 2.0 - (ev[0] - 50.0), ev[3]], size, "SemiBold", TEXT, 2);
        let v = bind(v, "Text", format!("{get} return v == null ? '—' : Number(v).toFixed({digits});"));
        items.push(bind(v, "TextColor", col.clone()));
        items.push(t(&format!("{name}Unit"), [ur[0], ur[1], ur[2] + 8.0, ur[3]], r["unitSize"].as_f64().unwrap_or(11.0), "Medium", LABEL, 0));
        let last = items.len() - 1;
        items[last]["Text"] = json!(unit);
        let br = rect4(&r["bar"]);
        let bar = radius(rc(&format!("{name}Bar"), br, TEXT), br[3] / 2.0);
        let bar = bind(bar, "Width", format!("{get} if (v == null) return 0; return Math.max(0, Math.min(1, {pct})) * {};", br[2]));
        items.push(bind(bar, "BackgroundColor", col));
    }

    // Right: the tyres (in their temperature's colour) under the car, their figures, the fuel.
    let car = &a["car"];
    let corners = ["lf", "rf", "lr", "rr"];
    let core_corner = ["FrontLeft", "FrontRight", "RearLeft", "RearRight"];
    let tr = car["radius"].as_f64().unwrap_or(5.0);
    let temp = |c: usize| first(&[e(&format!("tyre_{}.tyre_temperature_c", corners[c])), core(&format!("TyreTemperature{}", core_corner[c]))]);
    let norm = |c: usize| {
        let f = |z: &str| e(&format!("tyre_{}.tyre_normalized_temperature_{z}", corners[c]));
        format!(
            "(function(a) {{ var s = 0, k = 0; for (var i = 0; i < a.length; i++) if (a[i] != null && a[i] > 0) {{ s += a[i]; k++; }} return k ? s / k : null; }})([{}, {}, {}])",
            f("left"),
            f("center"),
            f("right")
        )
    };
    for (c, r) in car["tyres"].as_array().unwrap().iter().enumerate() {
        let v = radius(rc(&format!("Tyre{c}"), rect4(r), "#E62EE07F"), tr);
        items.push(bind(v, "BackgroundColor", format!("var col = (function() {{ {} }})(); return '#E6' + col.slice(3);", tyre_color(&norm(c), &temp(c)))));
    }
    items.push(img("Car", "car", rect4(&p["car"])));
    for (k, tx_) in car["texts"].as_array().unwrap().iter().enumerate() {
        let c = k / 3;
        let r = rect4(&tx_["r"]);
        let end = tx_["anchor"].as_str() == Some("end");
        let bw = 110.0;
        let rr = if end { [r[0] + r[2] - bw, r[1], bw, r[3]] } else { [r[0], r[1], bw, r[3]] };
        let size = tx_["size"].as_f64().unwrap();
        let (val, color, weight) = match k % 3 {
            0 => (format!("var v = {}; return v == null ? '—' : Math.round(v) + '°';", temp(c)), "", "SemiBold"),
            1 => (
                format!(
                    "var v = {}; if (v == null) return ''; if (v > 100) v = v * 0.145038; return v.toFixed(1) + ' psi';",
                    first(&[e(&format!("tyre_{}.tyre_pressure", corners[c])), core(&format!("TyrePressure{}", core_corner[c]))])
                ),
                SUB,
                "Medium",
            ),
            _ => (
                format!(
                    "var v = {}; return v == null ? '' : 'B\\u200AR\\u200AK ' + Math.round(v) + '°';",
                    first(&[e(&format!("tyre_{}.brake_temperature_c", corners[c])), core(&format!("BrakeTemperature{}", core_corner[c]))])
                ),
                MUTED,
                "SemiBold",
            ),
        };
        let v = bind(t(&format!("Tyre{c}T{}", k % 3), rr, size, weight, if color.is_empty() { GREEN } else { color }, if end { 2 } else { 0 }), "Text", val);
        items.push(if color.is_empty() { bind(v, "TextColor", tyre_color(&norm(c), &temp(c))) } else { v });
    }
    let fuel = &a["fuel"];
    let pct = format!(
        "var p = {}; if (p != null && p > 1) p = p / 100; if (p == null) {{ var l = {}, m = {}; p = (l != null && m) ? l / m : null; }}",
        e("fuel_liter_current_quantity_percent"),
        first(&[e("fuel_liter_current_quantity"), core("Fuel")]),
        core("MaxFuel")
    );
    let steps = p["fuel"].as_array().unwrap();
    for (i, r) in steps.iter().enumerate() {
        items.push(bind(
            img(&format!("Fuel{i}"), &format!("fuel{i}"), rect4(r)),
            "Visible",
            format!("{pct} return p != null && p >= {:.4};", (i as f64 + 0.5) / steps.len() as f64),
        ));
    }
    let litres = format!("var l = {}; return l == null ? '—' : Number(l).toFixed(1);", first(&[e("fuel_liter_current_quantity"), core("Fuel")]));
    let laps = format!(
        "var v = {}; return v == null ? '' : (Number(v).toFixed(1) + ' LAPS').split('').join('\\u200A');",
        first(&[e("laps_possible_with_fuel"), prop("Fuel.LapsInTank")])
    );
    let lr = rect4(&fuel["litres"]["r"]);
    let lapr = rect4(&fuel["laps"]["r"]);
    if let Some(u) = fuel.get("unit").filter(|u| !u.is_null()) {
        // In a row: litres, L, laps.
        let ur = rect4(&u["r"]);
        items.push(bind(t("FuelLitres", [ur[0] - 80.0, lr[1], 78.0, lr[3]], fuel["litres"]["size"].as_f64().unwrap(), "SemiBold", TEXT, 2), "Text", litres));
        let unit = t("FuelUnit", [ur[0], ur[1], ur[2] + 6.0, ur[3]], u["size"].as_f64().unwrap_or(11.0), "Medium", LABEL, 0);
        let mut unit = unit;
        unit["Text"] = json!("L");
        items.push(unit);
        items.push(bind(
            t("FuelLaps", [lapr[0] + lapr[2] - 100.0, lapr[1], 100.0, lapr[3]], fuel["laps"]["size"].as_f64().unwrap(), "Medium", LABEL, 2),
            "Text",
            laps,
        ));
    } else {
        items.push(bind(
            t("FuelLitres", [lr[0] - 20.0, lr[1], lr[2] + 40.0, lr[3]], fuel["litres"]["size"].as_f64().unwrap(), "SemiBold", TEXT, 1),
            "Text",
            litres,
        ));
        items.push(bind(
            t("FuelLaps", [lapr[0] - 20.0, lapr[1], lapr[2] + 40.0, lapr[3]], fuel["laps"]["size"].as_f64().unwrap(), "SemiBold", LABEL, 1),
            "Text",
            laps,
        ));
    }

    // Telltales.
    let tells: [String; 10] = [
        format!("return ({} || 0) >= 1;", e("instrumentation.main_light_stage")),
        format!("return ({} || 0) >= 2;", e("instrumentation.main_light_stage")),
        format!("return {};", on(&e("instrumentation.rain_lights"))),
        format!("return {haz} && {blink};"),
        format!("return ({} || 0) > 0;", e("instrumentation.wiper_level")),
        format!("return ({} || {}) && Math.floor(Date.now() / 90) % 2 == 0;", on(&e("tc_active")), on(&core("TCActive"))),
        format!("return {} || {};", on(&e("abs_active")), on(&core("ABSActive"))),
        format!("return {};", on(&e("esc_active"))),
        format!("return {} || {};", on(&e("electronics.is_pitlimiter_on")), on(&core("PitLimiterOn"))),
        format!("return {};", on(&e("launch_active"))),
    ];
    for ((i, r), lit) in p["tells"].as_array().unwrap().iter().enumerate().zip(tells) {
        items.push(bind(img(&format!("Tell{i}"), &format!("tell{i}"), rect4(r)), "Visible", lit));
    }

    // The chips along the bottom.
    let tc = first(&[e("electronics.tc_level"), core("TCLevel")]);
    let int = |v: &str| format!("var v = {v}; return v == null ? '—' : String(Math.round(v));");
    for (k, chip) in a["chips"].as_array().unwrap().iter().enumerate() {
        let label = chip["label"].as_str().unwrap_or("").to_lowercase();
        let r = rect4(&chip["r"]);
        let v = &chip["v"];
        let vr = rect4(&v["r"]);
        let size = v["size"].as_f64().unwrap();
        let small = chip.get("small").filter(|s| !s.is_null());
        let name = format!("Chip{k}");
        // (main figure, its colour, the small part after it)
        let (main, color, after): (String, String, Option<String>) = match (variant, label.as_str()) {
            (_, "lap") if k == 0 => (format!("return {};", ms_time(&e("current_lap_time_ms"))), TEXT.into(), None),
            (_, "delta") => (
                format!(
                    "var d = {}; if (d == null) return '—'; d = d / 1000; return (d > 0 ? '+' : d < 0 ? '-' : '') + Math.abs(d).toFixed(3);",
                    e("delta_time_ms")
                ),
                format!("var d = {}; return d == null ? '{TEXT}' : d > 0 ? '{RED}' : '{GREEN}';", e("delta_time_ms")),
                None,
            ),
            (_, "best") => (format!("return {};", ms_time(&e("best_laptime_ms"))), PURPLE_TEXT.into(), None),
            (_, "tc") => (int(&tc), AMBER.into(), Some(format!("var v = {}; return v == null ? '' : '/' + Math.round(v);", e("electronics.tc_cut_level")))),
            (_, "abs") => (int(&first(&[e("electronics.abs_level"), core("ABSLevel")])), TEXT.into(), None),
            (_, "bb") => (
                format!(
                    "var v = {}; if (v == null) return '—'; if (v <= 1) v = v * 100; return v.toFixed(1);",
                    first(&[e("electronics.brake_bias"), core("BrakeBias")])
                ),
                TEXT.into(),
                None,
            ),
            (_, "pos") => (
                format!("var v = {}; return v == null ? '—' : 'P' + Math.round(v);", first(&[e("current_pos"), core("Position")])),
                TEXT.into(),
                Some(format!("var v = {}; return v == null ? '' : '/' + Math.round(v);", first(&[e("total_drivers"), core("OpponentsCount")]))),
            ),
            (_, "lap") => (
                int(&first(&[e("session_state.current_lap"), core("CurrentLap")])),
                TEXT.into(),
                Some(format!("var v = {}; return v ? '/' + Math.round(v) : '';", first(&[e("total_lap"), core("TotalLaps")]))),
            ),
            (_, l) if l.starts_with("eng") => (int(&e("electronics.ebb_level")), TEXT.into(), None),
            (_, l) if l.starts_with("diff") => (
                int(&e("electronics.diff_power_level")),
                TEXT.into(),
                Some(format!("var v = {}; return v == null ? '' : ' / ' + Math.round(v);", e("electronics.diff_coast_level"))),
            ),
            (_, "battery") => {
                (format!("var v = {}; return v == null ? '—' : Number(v).toFixed(1);", e("battery_voltage")), TEXT.into(), Some("return ' V';".into()))
            }
            (_, "air") => (int(&first(&[e("air_temperature_c"), core("AirTemperature")])), TEXT.into(), Some("return '°C';".into())),
            (_, "esc") => (
                format!("var v = {}; if (v == null) return '—'; return v > 0 ? String(Math.round(v)) : 'OFF';", e("electronics.esc_level")),
                format!("var v = {}; return v > 0 ? '{TEXT}' : '{MUTED}';", e("electronics.esc_level")),
                None,
            ),
            _ => (String::new(), String::new(), None),
        };
        if label == "delta" {
            // The delta chip in the delta's colour.
            let mut bx = radius(rc(&format!("{name}Box"), r, "#142EE07F"), 8.0);
            bx["BorderStyle"]["BorderColor"] = json!("#662EE07F");
            for s in ["BorderTop", "BorderBottom", "BorderLeft", "BorderRight"] {
                bx["BorderStyle"][s] = json!(1);
            }
            let tint = |a: &str| format!("var d = {}; return '#{a}' + (d > 0 ? 'FF3D3D' : '2EE07F');", e("delta_time_ms"));
            let mut bx = bind(bx, "BackgroundColor", tint("14"));
            // The border's colour binds inside its BorderStyle (as SimHub reads it).
            bx["BorderStyle"]["Bindings"] = json!({ "BorderColor": super::js(tint("66")) });
            items.push(bx);
            let lr = rect4(&chip["lbl"]["r"]);
            let lbl = t(&format!("{name}Label"), [r[0], lr[1], r[2], lr[3]], chip["lbl"]["size"].as_f64().unwrap_or(9.0), "SemiBold", GREEN, 1);
            let mut lbl = bind(lbl, "TextColor", tint("FF"));
            lbl["Text"] = json!("D\u{200A}E\u{200A}L\u{200A}T\u{200A}A");
            items.push(lbl);
        }
        if label == "damage" {
            // Each zone in its state's colour, and the worst zone.
            let zones = ["front", "rear", "left", "right"];
            let lvl = |z: &str| {
                format!(
                    "(function(v) {{ if (v == null) return 0; if (v > 1) return v > 60 ? 2 : v > 5 ? 1 : 0; return v > 0.25 ? 2 : v > 0.02 ? 1 : 0; }})({})",
                    e(&format!("car_damage.damage_{z}"))
                )
            };
            // The kit's zones: front, rear, left, right.
            for (zi, zr) in chip["zones"].as_array().unwrap().iter().enumerate() {
                let zr = rect4(zr);
                let v = radius(rc(&format!("{name}Zone{zi}"), zr, GREEN), zr[2].min(zr[3]) / 2.0);
                items.push(bind(v, "BackgroundColor", format!("var l = {}; return l == 2 ? '{RED}' : l == 1 ? '{AMBER}' : '{GREEN}';", lvl(zones[zi]))));
            }
            let worst = format!(
                "var L = [{}]; var n = ['Front', 'Rear', 'Left', 'Right']; var w = 0, at = -1; for (var i = 0; i < 4; i++) if (L[i] > w) {{ w = L[i]; at = i; }}",
                zones.iter().map(|z| lvl(z)).collect::<Vec<_>>().join(", ")
            );
            let v = t(&format!("{name}Value"), [vr[0], vr[1], r[0] + r[2] - vr[0], vr[3]], size, "SemiBold", GREEN, 0);
            let v = bind(v, "Text", format!("{worst} return at < 0 ? 'OK' : n[at];"));
            items.push(bind(v, "TextColor", format!("{worst} return w == 2 ? '{RED}' : w == 1 ? '{AMBER}' : '{GREEN}';")));
            continue;
        }
        if main.is_empty() {
            continue;
        }
        let colored = |v: Value| if color.starts_with('#') { v } else { bind(v, "TextColor", color.clone()) };
        let main_color = if color.starts_with('#') { color.as_str() } else { TEXT };
        match (small, &after) {
            (Some(s), Some(after)) => {
                let sr = rect4(&s["r"]);
                let m = t(&format!("{name}Value"), [r[0], vr[1], sr[0] - r[0], vr[3]], size, "SemiBold", main_color, 2);
                items.push(colored(bind(m, "Text", main.clone())));
                let s2 = t(&format!("{name}Small"), [sr[0], vr[1], r[0] + r[2] - sr[0], vr[3]], s["size"].as_f64().unwrap_or(12.0), "SemiBold", LABEL, 0);
                items.push(bind(s2, "Text", after.clone()));
            }
            _ => {
                let m = t(&format!("{name}Value"), [r[0], vr[1], r[2], vr[3]], size, "SemiBold", main_color, 1);
                items.push(colored(bind(m, "Text", main.clone())));
            }
        }
    }
    // Every box inside the screen (text boxes were made roomy for longer figures).
    for v in &mut items {
        let g = |v: &Value, k: &str| v[k].as_f64().unwrap_or(0.0);
        let (l, t0, wd, ht) = (g(v, "Left").max(0.0), g(v, "Top").max(0.0), g(v, "Width"), g(v, "Height"));
        v["Width"] = json!((g(v, "Left") + wd).min(w) - l);
        v["Height"] = json!((g(v, "Top") + ht).min(h) - t0);
        v["Left"] = json!(l);
        v["Top"] = json!(t0);
    }
    items
}

/// An Evo dashboard: (name, width, height, screens: (name, items)).
pub type EvoDash = (String, f64, f64, Vec<(&'static str, Vec<Value>)>);

/// The Evo dashboards: one screen each, the timing view and the car view a layer each (the one
/// set in the app shows: its hotkey or wheel button, or a tap on the chips, swaps them).
pub fn dashboards() -> Vec<EvoDash> {
    SIZES
        .iter()
        .map(|(size, w, h)| {
            let name = if *size == "1280x400" { "Apex Evo".to_string() } else { format!("Apex Evo {size}") };
            (name, *w, *h, vec![("Main", items(size, *w, *h))])
        })
        .collect()
}

/// The Evo dashboard at `size` (w x h): its timing and car views, a layer each (the one set in
/// the app shows: its hotkey or wheel button, or a tap on the chips, swaps them).
pub fn items(size: &str, w: f64, h: f64) -> Vec<Value> {
    let view = prop("Dash.EvoView");
    let all: Value = serde_json::from_str(LAYOUT).expect("evo layout");
    let mut items = vec![];
    for (id, variant, car) in [("Timing", "a-timing", false), ("Car", "b-car", true)] {
        let mut layer = screen(size, w, h, variant);
        // A tap on the chips along the bottom: the other view.
        let top = all[size][variant]["chips"].as_array().unwrap().iter().map(|c| rect4(&c["r"])[1]).fold(f64::MAX, f64::min);
        layer.push(super::tap("SwapView", [0.0, top - 4.0, w, h - top + 4.0], "dashEvoToggle"));
        let shown = if car { format!("return {view} == 'CAR';") } else { format!("return {view} != 'CAR';") };
        items.push(super::layer_when(id, layer, shown, !car));
    }
    items
}
