//! Apex Overlays desktop host: runs the core in-process and shows every enabled overlay
//! as its own transparent, always-on-top, click-through window. In edit mode the
//! windows accept the mouse so they can be dragged and resized; their geometry
//! is written back to the config.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod listen;
mod vr;

use apex_core::config::{Config, ConfigStore};
use apex_core::hub::{HostEvent, Hub};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const SETTINGS: &str = "settings";
const UPDATE_PROMPT: &str = "update-prompt";
const CLOSE_PROMPT: &str = "close-prompt";
const SPLASH: &str = "splash";
const PREFIX: &str = "ov-";
/// One window for all the overlays on a monitor (`Config::overlay_windows` "single").
const HOST_PREFIX: &str = "host-";

/// Pending (position, size) of an overlay window, in logical pixels.
type Geometry = (Option<(i32, i32)>, Option<(u32, u32)>);

/// The browser options every WebView2 window of this run is made with (they must all match),
/// fixed as the app starts.
static BROWSER_ARGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// wry's own default (Edge's pop-ups and SmartScreen off), and sound without a click first: the
/// overlays are never clicked, and the race engineer speaks from them (WebView2's autoplay
/// rule would otherwise hold its voice and the radio sound back).
fn browser_args() -> &'static str {
    BROWSER_ARGS.get().map(String::as_str).unwrap_or(DEFAULT_BROWSER_ARGS)
}
const DEFAULT_BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

struct Core {
    /// The settings window was opened while driving on track: it stays open until you next
    /// drive out of the pits (rather than going to the tray as you leave the pits).
    opened_on_track: AtomicBool,
    hub: Arc<Hub>,
    config: ConfigStore,
    url: String,
    port: u16,
    /// Window geometry changes waiting to be written to the config (debounced), per overlay
    /// and whether they were made while in VR (they then change only the VR position).
    pending: Mutex<HashMap<(String, bool), Geometry>>,
    /// The overlays are showing in the headset: windows sit at their VR positions, and moving
    /// or resizing one changes only its VR position, so the screen layout stays as it was.
    vr_active: AtomicBool,
    /// Overlays that size their window to their content (label -> (width, height), 0 = user-set).
    auto_size: Mutex<HashMap<String, (f64, f64)>>,
    /// Overlays that take mouse clicks right now (e.g. the incident list's replay buttons).
    interactive: Mutex<HashSet<String>>,
    /// One window for all: where each host window takes clicks (logical pixels), and whether it
    /// takes them now (the cursor over one of those places).
    host_regions: Mutex<HashMap<String, Vec<[f64; 4]>>>,
    host_clickable: Mutex<HashMap<String, bool>>,
    /// One window for all: where each host window's overlays are drawn (from its page), and
    /// the area each window covers now (logical pixels).
    host_need: Mutex<HashMap<String, [f64; 4]>>,
    host_area: Mutex<HashMap<String, [f64; 4]>>,
    /// "Move all together": the overlay being dragged, its start position and every other
    /// overlay's start position (logical pixels).
    group_drag: Mutex<Option<GroupDrag>>,
    /// Update found by the last check, ready to install.
    update: tokio::sync::Mutex<Option<tauri_plugin_updater::Update>>,
    /// Overlay id -> its window's native handle, for VR capture (Windows).
    hwnds: Mutex<HashMap<String, isize>>,
}

struct GroupDrag {
    leader: String,
    start: (f64, f64),
    others: Vec<(String, f64, f64)>,
}

fn logical_pos(w: &WebviewWindow) -> Option<(f64, f64)> {
    let s = w.scale_factor().unwrap_or(1.0);
    let p: LogicalPosition<f64> = w.outer_position().ok()?.to_logical(s);
    Some((p.x, p.y))
}

fn label_for(id: &str) -> String {
    let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    format!("{PREFIX}{safe}")
}

fn id_for(cfg: &Config, label: &str) -> Option<String> {
    cfg.overlays.iter().find(|o| label_for(&o.id) == label).map(|o| o.id.clone())
}

/// Closes the settings window and leaves Apex Overlays in the tray. Its window is closed, not
/// hidden: a hidden one keeps its web page running (about a fifth of a CPU core and some
/// 200 MB measured with it open, a quarter of that hidden), a closed one costs nothing. The
/// overlays keep running; the tray icon opens the settings again.
fn settings_to_tray(app: &AppHandle, why: &str) {
    if let Some(w) = app.get_webview_window(SETTINGS) {
        log::info!("settings window closed to the tray ({why})");
        let _ = w.destroy();
    }
}

fn show_settings(app: &AppHandle) {
    let core = app.state::<Core>();
    // Opened while driving: it stays open as you drive (see LeftPits).
    core.opened_on_track.store(core.hub.on_track.load(Ordering::Relaxed), Ordering::Relaxed);
    if let Some(w) = app.get_webview_window(SETTINGS) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    let url = core.url.parse().expect("valid url");
    let _ = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::External(url))
        .additional_browser_args(browser_args())
        .title("Apex Overlays")
        .inner_size(1240.0, 860.0)
        .min_inner_size(900.0, 600.0)
        // Tauri's file-drop handler swallows drag & drop on Windows; the page needs it to
        // reorder columns.
        .disable_drag_drop_handler()
        .build();
}

/// The small "update available" window (the settings page in pop-up mode).
fn show_update_prompt(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(UPDATE_PROMPT) {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let url = format!("{}?prompt=update", app.state::<Core>().url).parse().expect("valid url");
    let _ = WebviewWindowBuilder::new(app, UPDATE_PROMPT, WebviewUrl::External(url))
        .additional_browser_args(browser_args())
        .title("Apex Overlays – update available")
        .inner_size(560.0, 560.0)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .center()
        .focused(true)
        .build();
}

/// The start-up screen as the app starts from closed: the logo and start lights (red one by
/// one, then all green, green until the settings window opens in its place). Not when the
/// window is opened again later (tray, second launch).
fn show_splash_then_settings(app: &AppHandle) {
    let url = format!("http://127.0.0.1:{}/splash.html", app.state::<Core>().port).parse().expect("valid url");
    let built = WebviewWindowBuilder::new(app, SPLASH, WebviewUrl::External(url))
        .additional_browser_args(browser_args())
        .title("Apex Overlays")
        .inner_size(520.0, 320.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .center()
        .focused(true)
        .build();
    if built.is_err() {
        show_settings(app);
        return;
    }
    let h = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(3100)).await;
        show_settings(&h);
        if let Some(w) = h.get_webview_window(SPLASH) {
            let _ = w.destroy();
        }
    });
}

/// "Close the overlays too, or keep them running?" — asked when the settings window closes.
fn show_close_prompt(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(CLOSE_PROMPT) {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let url = format!("{}?prompt=close", app.state::<Core>().url).parse().expect("valid url");
    let _ = WebviewWindowBuilder::new(app, CLOSE_PROMPT, WebviewUrl::External(url))
        .additional_browser_args(browser_args())
        .title("Close Apex Overlays")
        .inner_size(460.0, 250.0)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .center()
        .focused(true)
        .build();
}

fn quit_all(app: &AppHandle) {
    flush_geometry(app);
    app.exit(0);
}

/// Make the set of overlay windows match the config.
fn reconcile(app: &AppHandle) {
    let core = app.state::<Core>();
    let cfg = core.config.get();
    let edit = core.hub.edit_mode.load(Ordering::Relaxed);
    let visible = core.hub.visible.load(Ordering::Relaxed);
    let in_vr = core.vr_active.load(Ordering::Relaxed);
    // One window for all (not in VR: the headset takes each overlay's own window).
    if cfg.overlay_windows != "separate" && !in_vr {
        for (label, w) in app.webview_windows() {
            if label.starts_with(PREFIX) {
                log::info!("overlay window closed: {} (one window for all)", label.trim_start_matches(PREFIX));
                let _ = w.close();
            }
        }
        core.hwnds.lock().unwrap().clear();
        reconcile_hosts(app, &cfg, visible || edit);
        return;
    }
    close_hosts(app, &[]);
    let mut wanted = Vec::new();
    let mut hwnds = HashMap::new();
    for o in cfg.overlays.iter().filter(|o| o.enabled && !apex_core::config::HIDDEN_KINDS.contains(&o.kind.as_str())) {
        let label = label_for(&o.id);
        wanted.push(label.clone());
        // In VR the windows sit at their VR positions (the screen ones when not set).
        let g = o.geometry(in_vr);
        let win = match app.get_webview_window(&label) {
            Some(w) => {
                // A position typed in settings ends a "move all together" drag of this overlay.
                let mut group = core.group_drag.lock().unwrap();
                if group.as_ref().is_some_and(|g| g.leader == label)
                    && logical_pos(&w).is_some_and(|(x, y)| (x - g.x as f64).abs() > 1.0 || (y - g.y as f64).abs() > 1.0)
                {
                    *group = None;
                }
                drop(group);
                // Auto-sized overlays keep the size their content asked for.
                let (aw, ah) = core.auto_size.lock().unwrap().get(&label).copied().unwrap_or_default();
                let pick = |auto: f64, set: u32| if auto > 0.0 { auto.round() as u32 } else { set };
                sync_geometry(&w, g.x, g.y, pick(aw, g.width), pick(ah, g.height));
                w
            }
            None => {
                let url = format!("http://127.0.0.1:{}/o/{}", core.port, o.id).parse().expect("valid url");
                match WebviewWindowBuilder::new(app, &label, WebviewUrl::External(url))
                    .additional_browser_args(browser_args())
                    .title(if o.name.is_empty() { &o.kind } else { &o.name })
                    .transparent(true)
                    .decorations(false)
                    .shadow(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(true)
                    .focused(false)
                    .visible(visible || edit)
                    .position(g.x as f64, g.y as f64)
                    .inner_size(g.width.max(40) as f64, g.height.max(20) as f64)
                    .build()
                {
                    Ok(w) => {
                        log::info!("overlay window opened: {} ({}x{} at {},{})", o.id, g.width, g.height, g.x, g.y);
                        w
                    }
                    Err(e) => {
                        log::error!("could not open overlay {}: {e}", o.id);
                        continue;
                    }
                }
            }
        };
        #[cfg(windows)]
        if let Ok(h) = win.hwnd() {
            hwnds.insert(o.id.clone(), h.0 as isize);
        }
        let clickable = edit || core.interactive.lock().unwrap().contains(&label);
        let _ = win.set_ignore_cursor_events(!clickable);
        let _ = if visible || edit { win.show() } else { win.hide() };
    }
    for (label, w) in app.webview_windows() {
        if label.starts_with(PREFIX) && !wanted.contains(&label) {
            log::info!("overlay window closed: {}", label.trim_start_matches(PREFIX));
            let _ = w.close();
        }
    }
    *core.hwnds.lock().unwrap() = hwnds;
}

/// A monitor as the host windows use it: its name for the window, its place in physical pixels,
/// and in the logical pixels overlay positions use (each monitor's own scaling).
struct Screen {
    label: String,
    phys: (i32, i32, u32, u32),
    logical: [f64; 4],
}

fn screens(app: &AppHandle) -> Vec<Screen> {
    let list = app.available_monitors().unwrap_or_default();
    list.iter()
        .enumerate()
        .map(|(i, m)| {
            let (pos, size, scale) = (m.position(), m.size(), m.scale_factor().max(0.1));
            Screen {
                label: format!("{HOST_PREFIX}{}", i + 1),
                phys: (pos.x, pos.y, size.width, size.height),
                logical: [pos.x as f64 / scale, pos.y as f64 / scale, size.width as f64 / scale, size.height as f64 / scale],
            }
        })
        .collect()
}

/// The monitor an overlay is on: the one holding its top-left corner (a little in), else the
/// nearest, as its own window would have been.
fn screen_for(list: &[Screen], x: f64, y: f64) -> Option<usize> {
    let (px, py) = (x + 8.0, y + 8.0);
    list.iter().position(|s| px >= s.logical[0] && py >= s.logical[1] && px < s.logical[0] + s.logical[2] && py < s.logical[1] + s.logical[3]).or_else(|| {
        list.iter()
            .enumerate()
            .map(|(i, s)| {
                let cx = px.clamp(s.logical[0], s.logical[0] + s.logical[2]);
                let cy = py.clamp(s.logical[1], s.logical[1] + s.logical[3]);
                (i, (cx - px).powi(2) + (cy - py).powi(2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    })
}

/// One window for all: a window over each monitor with overlays on it, the overlays in it as
/// frames at their places (the page asks the `hosts` topic which, and where it is).
fn reconcile_hosts(app: &AppHandle, cfg: &Config, show: bool) {
    let core = app.state::<Core>();
    let list = screens(app);
    let mut ids: Vec<Vec<String>> = vec![vec![]; list.len()];
    for o in cfg.overlays.iter().filter(|o| o.enabled && !apex_core::config::HIDDEN_KINDS.contains(&o.kind.as_str())) {
        if let Some(i) = screen_for(&list, o.x as f64, o.y as f64) {
            ids[i].push(o.id.clone());
        }
    }
    // Each window's area: where its overlays are (as drawn, or as set until the page says),
    // with a margin; the whole monitor while overlays are being moved.
    let edit = core.hub.edit_mode.load(Ordering::Relaxed);
    let mut areas: HashMap<String, [f64; 4]> = HashMap::new();
    for (s, ids) in list.iter().zip(&ids).filter(|(_, ids)| !ids.is_empty()) {
        let set = cfg.overlays.iter().filter(|o| ids.contains(&o.id)).map(|o| [o.x as f64, o.y as f64, o.width as f64, o.height as f64]).reduce(apex_core::config::rect_union);
        let need = core.host_need.lock().unwrap().get(&s.label).copied();
        let current = core.host_area.lock().unwrap().get(&s.label).copied();
        areas.insert(s.label.clone(), apex_core::config::host_area(s.logical, need.or(set), current, edit));
    }
    *core.host_area.lock().unwrap() = areas.clone();
    let hosts: serde_json::Map<String, serde_json::Value> = list
        .iter()
        .zip(&ids)
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(s, ids)| {
            let a = areas[&s.label];
            (s.label.clone(), serde_json::json!({ "x": a[0], "y": a[1], "width": a[2], "height": a[3], "ids": ids }))
        })
        .collect();
    core.hub.publish("hosts", &serde_json::Value::Object(hosts.clone()).to_string());
    let wanted: Vec<String> = hosts.keys().cloned().collect();
    for s in list.iter().filter(|s| wanted.contains(&s.label)) {
        let win = match app.get_webview_window(&s.label) {
            Some(w) => w,
            None => {
                let url = format!("http://127.0.0.1:{}/host?host={}", core.port, s.label).parse().expect("valid url");
                match WebviewWindowBuilder::new(app, &s.label, WebviewUrl::External(url))
                    .additional_browser_args(browser_args())
                    .title("Apex Overlays")
                    .transparent(true)
                    .decorations(false)
                    .shadow(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(false)
                    .focused(false)
                    .visible(false)
                    .build()
                {
                    Ok(w) => {
                        log::info!("overlay window opened for {} overlays on monitor {} ({}x{} at {},{})", ids[list.iter().position(|x| x.label == s.label).unwrap_or(0)].len(), s.label.trim_start_matches(HOST_PREFIX), s.phys.2, s.phys.3, s.phys.0, s.phys.1);
                        let _ = w.set_ignore_cursor_events(true);
                        core.host_clickable.lock().unwrap().insert(s.label.clone(), false);
                        w
                    }
                    Err(e) => {
                        log::error!("could not open the overlay window for {}: {e}", s.label);
                        continue;
                    }
                }
            }
        };
        // Over its area, in the monitor's own pixels. A pixel short of the monitor's height at
        // most: a window covering a whole monitor reads to Windows as a full-screen program (the
        // taskbar hidden, notifications held back).
        let a = areas[&s.label];
        let scale = s.phys.2 as f64 / s.logical[2].max(1.0);
        let x = s.phys.0 + ((a[0] - s.logical[0]) * scale).round() as i32;
        let y = s.phys.1 + ((a[1] - s.logical[1]) * scale).round() as i32;
        let w = ((a[2] * scale).round() as u32).clamp(1, s.phys.2);
        let h = ((a[3] * scale).round() as u32).clamp(1, s.phys.3.saturating_sub(1).max(1));
        if win.outer_position().ok().map(|p| (p.x, p.y)) != Some((x, y)) {
            let _ = win.set_position(tauri::PhysicalPosition::new(x, y));
        }
        if win.inner_size().ok().map(|z| (z.width, z.height)) != Some((w, h)) {
            let _ = win.set_size(tauri::PhysicalSize::new(w, h));
        }
        let _ = if show { win.show() } else { win.hide() };
    }
    close_hosts(app, &wanted);
}

/// The host windows other than `keep` closed.
fn close_hosts(app: &AppHandle, keep: &[String]) {
    let core = app.state::<Core>();
    for (label, w) in app.webview_windows() {
        if label.starts_with(HOST_PREFIX) && !keep.contains(&label) {
            log::info!("overlay window closed for monitor {}", label.trim_start_matches(HOST_PREFIX));
            let _ = w.close();
            core.host_regions.lock().unwrap().remove(&label);
            core.host_clickable.lock().unwrap().remove(&label);
            core.host_need.lock().unwrap().remove(&label);
            core.host_area.lock().unwrap().remove(&label);
        }
    }
    if keep.is_empty() {
        core.hub.publish("hosts", "{}");
    }
}

/// One window for all: each host window takes clicks only with the cursor over one of its
/// places for them (overlays being edited, ones with buttons), click-through elsewhere.
fn follow_cursor(app: &AppHandle) {
    let core = app.state::<Core>();
    let regions = core.host_regions.lock().unwrap().clone();
    // Nowhere to take clicks and none taken (racing): nothing to follow.
    if regions.values().all(|r| r.is_empty()) && !core.host_clickable.lock().unwrap().values().any(|c| *c) {
        return;
    }
    let cursor = app.cursor_position().ok();
    for (label, rects) in regions {
        let Some(w) = app.get_webview_window(&label) else { continue };
        let want = !rects.is_empty()
            && cursor.is_some_and(|c| {
                // In the logical pixels of the monitor the window is on, as the places are.
                let scale = w.scale_factor().unwrap_or(1.0).max(0.1);
                let (x, y) = (c.x / scale, c.y / scale);
                rects.iter().any(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])
            });
        let mut now = core.host_clickable.lock().unwrap();
        if now.get(&label) != Some(&want) {
            now.insert(label.clone(), want);
            let _ = w.set_ignore_cursor_events(!want);
        }
    }
}

fn sync_geometry(w: &WebviewWindow, x: i32, y: i32, width: u32, height: u32) {
    let scale = w.scale_factor().unwrap_or(1.0);
    if let Ok(p) = w.outer_position() {
        let p: LogicalPosition<f64> = p.to_logical(scale);
        if (p.x - x as f64).abs() > 1.0 || (p.y - y as f64).abs() > 1.0 {
            let _ = w.set_position(LogicalPosition::new(x as f64, y as f64));
        }
    }
    if let Ok(s) = w.inner_size() {
        let s: LogicalSize<f64> = s.to_logical(scale);
        if (s.width - width as f64).abs() > 1.0 || (s.height - height as f64).abs() > 1.0 {
            let _ = w.set_size(LogicalSize::new(width as f64, height as f64));
        }
    }
}

fn handle_host_event(app: &AppHandle, ev: HostEvent) {
    match ev {
        HostEvent::Drag { id } => {
            let label = label_for(&id);
            if let Some(w) = app.get_webview_window(&label) {
                let core = app.state::<Core>();
                let group = core.config.read(|c| c.move_all_together);
                *core.group_drag.lock().unwrap() = if group {
                    logical_pos(&w).map(|start| GroupDrag {
                        leader: label.clone(),
                        start,
                        others: app
                            .webview_windows()
                            .into_iter()
                            .filter(|(l, _)| l.starts_with(PREFIX) && *l != label)
                            .filter_map(|(l, ow)| logical_pos(&ow).map(|(x, y)| (l, x, y)))
                            .collect(),
                    })
                } else {
                    None
                };
                let _ = w.start_dragging();
            }
        }
        HostEvent::Resize { id, dir } => {
            if let Some(w) = app.get_webview_window(&label_for(&id)) {
                use tauri_runtime::ResizeDirection as D;
                let d = match dir.as_str() {
                    "East" => D::East,
                    "South" => D::South,
                    "SouthWest" => D::SouthWest,
                    "West" => D::West,
                    "North" => D::North,
                    _ => D::SouthEast,
                };
                let _ = w.as_ref().window().start_resize_dragging(d);
            }
        }
        HostEvent::VrRecenter => vr::RECENTER.store(true, Ordering::Relaxed),
        HostEvent::VrActive { value } => {
            let core = app.state::<Core>();
            // Moves made before the switch are saved where they belong first.
            flush_geometry(app);
            *core.group_drag.lock().unwrap() = None;
            if core.vr_active.swap(value, Ordering::Relaxed) != value {
                reconcile(app);
            }
        }
        HostEvent::EditMode { .. } | HostEvent::Visible { .. } => {
            *app.state::<Core>().group_drag.lock().unwrap() = None;
            reconcile(app);
        }
        HostEvent::OpenSettings => show_settings(app),
        HostEvent::OpenFolder { path } => {
            #[cfg(windows)]
            let r = std::process::Command::new("explorer").arg(&path).spawn();
            #[cfg(not(windows))]
            let r = std::process::Command::new("xdg-open").arg(&path).spawn();
            if let Err(e) = r {
                log::warn!("could not open {}: {e}", path.display());
            }
        }
        HostEvent::OpenUrl { url } => {
            // The default browser. (The core only passes the app's own repository pages.)
            #[cfg(windows)]
            let r = std::process::Command::new("rundll32").arg("url.dll,FileProtocolHandler").arg(&url).spawn();
            #[cfg(not(windows))]
            let r = std::process::Command::new("xdg-open").arg(&url).spawn();
            if let Err(e) = r {
                log::warn!("could not open {url}: {e}");
            }
        }
        HostEvent::AutoSize { id, width, height } => {
            let label = label_for(&id);
            let core = app.state::<Core>();
            if width <= 0.0 && height <= 0.0 {
                core.auto_size.lock().unwrap().remove(&label);
                return;
            }
            core.auto_size.lock().unwrap().insert(label.clone(), (width, height));
            if let Some(w) = app.get_webview_window(&label) {
                let scale = w.scale_factor().unwrap_or(1.0);
                if let Ok(size) = w.inner_size() {
                    let size: LogicalSize<f64> = size.to_logical(scale);
                    let nw = if width > 0.0 { width.max(40.0) } else { size.width };
                    let nh = if height > 0.0 { height.max(20.0) } else { size.height };
                    if (size.width - nw).abs() > 1.0 || (size.height - nh).abs() > 1.0 {
                        let _ = w.set_size(LogicalSize::new(nw, nh));
                    }
                }
            }
        }
        HostEvent::Interactive { id, value } => {
            let label = label_for(&id);
            let core = app.state::<Core>();
            let changed = if value { core.interactive.lock().unwrap().insert(label.clone()) } else { core.interactive.lock().unwrap().remove(&label) };
            if changed {
                if let Some(w) = app.get_webview_window(&label) {
                    let edit = core.hub.edit_mode.load(Ordering::Relaxed);
                    let _ = w.set_ignore_cursor_events(!(edit || value));
                }
            }
        }
        HostEvent::Listen => listen::listen(),
        HostEvent::HostBounds { host, rect } => {
            if !host.starts_with(HOST_PREFIX) {
                return;
            }
            let core = app.state::<Core>();
            let changed = core.host_need.lock().unwrap().insert(host, rect) != Some(rect);
            if changed {
                reconcile(app);
            }
        }
        HostEvent::HostRegions { host, rects } => {
            let core = app.state::<Core>();
            if !host.starts_with(HOST_PREFIX) {
                return;
            }
            core.host_regions.lock().unwrap().insert(host, rects);
            follow_cursor(app);
        }
        HostEvent::LeftPits => {
            let core = app.state::<Core>();
            if app.get_webview_window(SETTINGS).is_none() || !core.config.read(|c| c.tray_on_pit_exit) {
                return;
            }
            if core.opened_on_track.swap(false, Ordering::Relaxed) {
                // Opened from the tray while driving: left open; the next time you leave the
                // pits it goes to the tray.
                log::info!("left the pits: settings window kept open (it was opened on track)");
            } else {
                settings_to_tray(app, "you left the pits");
            }
        }
        HostEvent::CheckUpdate => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { check_update(app, false).await });
        }
        HostEvent::ClosePrompt => {
            for label in [UPDATE_PROMPT, CLOSE_PROMPT] {
                if let Some(w) = app.get_webview_window(label) {
                    let _ = w.close();
                }
            }
        }
        HostEvent::CloseApp { quit: everything } => {
            if let Some(w) = app.get_webview_window(CLOSE_PROMPT) {
                let _ = w.close();
            }
            if everything {
                quit_all(app);
            } else {
                settings_to_tray(app, "chosen when closing");
            }
        }
        HostEvent::InstallUpdate => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { install_update(app).await });
        }
    }
}

/// The monitors, for picking the one the overlays go on: each one's place and size on the
/// desktop in the logical pixels overlay positions use, its resolution and scaling, and which
/// is the main one. Published as the `monitors` topic (sent only when it changes).
/// True when they changed (a monitor plugged in, taken away or rearranged).
fn publish_monitors(app: &AppHandle) -> bool {
    let Ok(list) = app.available_monitors() else { return false };
    let primary = app.primary_monitor().ok().flatten().map(|m| (*m.position(), *m.size()));
    let monitors: Vec<serde_json::Value> = list
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let (pos, size, scale) = (m.position(), m.size(), m.scale_factor().max(0.1));
            // Windows names monitors like \\.\DISPLAY1: the plain part reads better.
            let name = m.name().map(|n| n.trim_start_matches(r"\\.\").to_string()).unwrap_or_default();
            serde_json::json!({
                "index": i + 1,
                "name": name,
                "x": (pos.x as f64 / scale).round(),
                "y": (pos.y as f64 / scale).round(),
                "width": (size.width as f64 / scale).round(),
                "height": (size.height as f64 / scale).round(),
                "resolution": [size.width, size.height],
                "scale": (scale * 100.0).round() / 100.0,
                "primary": primary.is_some_and(|(p, s)| p == *pos && s == *size),
            })
        })
        .collect();
    app.state::<Core>().hub.publish("monitors", &serde_json::Value::Array(monitors).to_string())
}

fn publish_update(app: &AppHandle, v: serde_json::Value) {
    let mut v = v;
    v["current"] = env!("CARGO_PKG_VERSION").into();
    app.state::<Core>().hub.publish("update", &v.to_string());
}

/// Ask GitHub Releases (via the signed `latest.json`) whether a newer version exists.
/// `prompt`: pop up the update window when one is found, unless the user postponed that version.
/// False when the check failed (no answer).
async fn check_update(app: AppHandle, prompt: bool) -> bool {
    use tauri_plugin_updater::UpdaterExt;
    publish_update(&app, serde_json::json!({ "status": "checking" }));
    let result = match app.updater() {
        Ok(u) => u.check().await.map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    match result {
        Ok(Some(update)) => {
            // Everything since the installed version (the release puts CHANGELOG.md in
            // latest.json), newest first; just this release's notes if it is not there.
            let notes = update.body.clone().unwrap_or_default();
            let changelog = update.raw_json.get("changelog").and_then(|c| c.as_str()).unwrap_or("");
            let mut releases = apex_core::changelog::since(changelog, env!("CARGO_PKG_VERSION"), &update.version);
            if releases.is_empty() {
                releases.push((update.version.clone(), notes.clone()));
            }
            let releases: Vec<_> = releases.into_iter().map(|(version, notes)| serde_json::json!({ "version": version, "notes": notes })).collect();
            publish_update(&app, serde_json::json!({ "status": "available", "version": update.version, "notes": notes, "releases": releases }));
            let version = update.version.clone();
            *app.state::<Core>().update.lock().await = Some(update);
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
            let postponed = app.state::<Core>().config.read(|c| c.update_postpone.as_ref().is_some_and(|p| p.holds(&version, now)));
            if prompt && !postponed {
                show_update_prompt(&app);
            }
            true
        }
        Ok(None) => {
            publish_update(&app, serde_json::json!({ "status": "none" }));
            true
        }
        Err(e) => {
            log::warn!("update check failed (tried again later): {e}");
            publish_update(&app, serde_json::json!({ "status": "error", "message": e }));
            false
        }
    }
}

/// Download the update, verify its signature and run the installer (the app closes and restarts).
async fn install_update(app: AppHandle) {
    let Some(update) = app.state::<Core>().update.lock().await.take() else {
        check_update(app, false).await;
        return;
    };
    let version = update.version.clone();
    let mut done: usize = 0;
    let progress_app = app.clone();
    let mut last = 0u64;
    let result = update
        .download_and_install(
            move |chunk, total| {
                done += chunk;
                let pct = total.map(|t| done as f64 / t as f64 * 100.0).unwrap_or(0.0);
                if pct as u64 != last {
                    last = pct as u64;
                    publish_update(&progress_app, serde_json::json!({ "status": "downloading", "version": version, "progress": pct.round() }));
                }
            },
            || {},
        )
        .await;
    match result {
        Ok(()) => {
            publish_update(&app, serde_json::json!({ "status": "installing" }));
            flush_geometry(&app);
            app.restart();
        }
        Err(e) => {
            log::error!("update install failed: {e}");
            publish_update(&app, serde_json::json!({ "status": "error", "message": e.to_string() }))
        }
    }
}

/// Remember where the user put an overlay (flushed to disk by `flush_geometry`).
fn record_geometry(app: &AppHandle, label: &str, pos: Option<(i32, i32)>, size: Option<(u32, u32)>) {
    let core = app.state::<Core>();
    let Some(id) = core.config.read(|c| id_for(c, label)) else { return };
    let in_vr = core.vr_active.load(Ordering::Relaxed);
    let mut pending = core.pending.lock().unwrap();
    let e = pending.entry((id, in_vr)).or_default();
    if pos.is_some() {
        e.0 = pos;
    }
    if size.is_some() {
        e.1 = size;
    }
}

fn flush_geometry(app: &AppHandle) {
    let core = app.state::<Core>();
    let pending: Vec<_> = core.pending.lock().unwrap().drain().collect();
    if pending.is_empty() {
        return;
    }
    core.config.update(|c| {
        for ((id, in_vr), (pos, size)) in pending {
            if let Some(o) = c.overlays.iter_mut().find(|o| o.id == id) {
                // Changed in VR: the VR position (starting from the screen one), else the screen one.
                let mut g = o.geometry(in_vr);
                if let Some((x, y)) = pos {
                    g.x = x;
                    g.y = y;
                }
                if let Some((w, h)) = size {
                    g.width = w;
                    g.height = h;
                }
                if in_vr {
                    // Windows put in place on entering VR report their (unchanged) screen
                    // position: that is no VR position of its own yet.
                    if o.vr_rect.is_some() || g != o.geometry(false) {
                        o.vr_rect = Some(g);
                    }
                } else {
                    (o.x, o.y, o.width, o.height) = (g.x, g.y, g.width, g.height);
                }
            }
        }
    });
}

/// (Re-)register every global hotkey; called at start-up and whenever the bindings change.
fn register_hotkeys(app: &AppHandle) {
    let core = app.state::<Core>();
    let bindings = core.config.read(apex_core::actions::keys);
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    for (key, action) in bindings {
        let (hub, config) = (core.hub.clone(), core.config.clone());
        let result = gs.on_shortcut(key.trim(), move |_, _, ev| {
            if ev.state != ShortcutState::Pressed {
                return;
            }
            // Logged: a hotkey also used in the game would switch things on and off while driving.
            apex_core::actions::run(&hub, &config, &action, "hotkey");
        });
        if let Err(e) = result {
            log::warn!("hotkey {key}: {e}");
        }
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let edit = MenuItem::with_id(app, "edit", "Toggle edit mode", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "visible", "Show / hide overlays", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &edit, &hide, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut builder = TrayIconBuilder::with_id("main").tooltip("Apex Overlays").menu(&menu).on_menu_event(|app, ev| {
        let hub = app.state::<Core>().hub.clone();
        match ev.id.as_ref() {
            "settings" => show_settings(app),
            "edit" => hub.set_edit_mode(!hub.edit_mode.load(Ordering::Relaxed)),
            "visible" => hub.set_visible(!hub.visible.load(Ordering::Relaxed)),
            "quit" => quit_all(app),
            _ => {}
        }
    });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn main() {
    let mock = std::env::args().any(|a| a == "--mock");
    let data_dir = apex_core::config::default_data_dir();

    tauri::Builder::default()
        // First: a second copy started while one runs only brings up the running one's
        // settings and exits, before it touches the log or connects to the game.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_settings(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            apex_core::logging::init(&data_dir, false);
            let opts = |port| apex_core::Options { data_dir: data_dir.clone(), mock, ui_dir: None, port };
            // If the configured port is taken, fall back to any free port so the app still works.
            let core = apex_core::start(opts(None))
                .or_else(|e| {
                    log::warn!("the configured port is not free ({e}): using another");
                    apex_core::start(opts(Some(0)))
                })
                .unwrap_or_else(|e| {
                    log::error!("could not start: {e}");
                    panic!("failed to start Apex Overlays: {e}")
                });
            // WebView2 draws as it chooses: forcing GPU rasterization and zero-copy (2.1.1) made
            // the drawing cost more on a measured PC, not less.
            let _ = BROWSER_ARGS.set(DEFAULT_BROWSER_ARGS.to_string());
            app.manage(Core {
                opened_on_track: AtomicBool::new(false),
                hub: core.hub.clone(),
                config: core.config.clone(),
                url: core.url(),
                port: core.addr.port(),
                pending: Mutex::new(HashMap::new()),
                vr_active: AtomicBool::new(false),
                auto_size: Mutex::new(HashMap::new()),
                interactive: Mutex::new(HashSet::new()),
                host_regions: Mutex::new(HashMap::new()),
                host_clickable: Mutex::new(HashMap::new()),
                host_need: Mutex::new(HashMap::new()),
                host_area: Mutex::new(HashMap::new()),
                group_drag: Mutex::new(None),
                update: tokio::sync::Mutex::new(None),
                hwnds: Mutex::new(HashMap::new()),
            });
            let handle = app.handle().clone();
            tray(&handle)?;
            register_hotkeys(&handle);
            handle.state::<Core>().hub.updates_supported.store(true, Ordering::Relaxed);
            publish_update(&handle, serde_json::json!({ "status": "idle" }));
            if handle.state::<Core>().config.read(|c| c.auto_check_updates) {
                let h = handle.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(8)).await;
                    // Tried again a few times if the network is not up yet (just after
                    // Windows starts) or GitHub did not answer.
                    for wait in [60, 300, 1800] {
                        if check_update(h.clone(), true).await {
                            break;
                        }
                        tokio::time::sleep(Duration::from_secs(wait)).await;
                    }
                });
            }
            reconcile(&handle);
            vr::spawn(handle.clone());
            listen::start(handle.state::<Core>().hub.clone());
            // Start with the settings window unless launched to the tray (e.g. at Windows start-up).
            if !std::env::args().any(|a| a == "--tray") {
                if handle.state::<Core>().config.read(|c| c.startup_splash) {
                    show_splash_then_settings(&handle);
                } else {
                    show_settings(&handle);
                }
            }
            // React to config edits and requests coming from the overlay/settings pages.
            let (hub, config) = {
                let c = handle.state::<Core>();
                (c.hub.clone(), c.config.clone())
            };
            let h = handle.clone();
            tauri::async_runtime::spawn(async move {
                let mut host = hub.host_events();
                let mut cfg = config.subscribe();
                let mut tick = tokio_interval();
                // One window for all: the cursor followed while a host window takes clicks
                // somewhere (about 30 times a second; nothing to do otherwise).
                let mut cursor_tick = tokio::time::interval(Duration::from_millis(33));
                cursor_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                // The monitors now, then every few seconds (one plugged in or rearranged).
                publish_monitors(&h);
                let mut ticks = 0u32;
                // Hotkeys are re-registered only when their bindings change.
                let binding_key = |c: &Config| format!("{:?}", apex_core::actions::keys(c));
                let mut bound = config.read(binding_key);
                loop {
                    tokio::select! {
                        ev = host.recv() => match ev {
                            Ok(ev) => handle_host_event(&h, ev),
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                            Err(_) => break,
                        },
                        r = cfg.changed() => {
                            if r.is_err() { break; }
                            reconcile(&h);
                            let now = config.read(binding_key);
                            if now != bound {
                                bound = now;
                                register_hotkeys(&h);
                            }
                        }
                        _ = cursor_tick.tick() => follow_cursor(&h),
                        _ = tick.tick() => {
                            flush_geometry(&h);
                            ticks += 1;
                            // The monitors changed: the windows (one for all) go where they now are.
                            if ticks.is_multiple_of(12) && publish_monitors(&h) {
                                reconcile(&h);
                            }
                        }
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            let label = window.label().to_string();
            match event {
                WindowEvent::CloseRequested { api, .. } if label == SETTINGS => {
                    // Ask whether the overlays should close too (unless the answer was
                    // remembered). In a session it always asks, suggesting the tray, unless
                    // the tray is the remembered answer.
                    api.prevent_close();
                    let in_session = app.state::<Core>().hub.connected.load(Ordering::Relaxed);
                    match app.state::<Core>().config.read(|c| c.close_action.clone()).as_str() {
                        "keep" => settings_to_tray(app, "closed"),
                        "quit" if !in_session => quit_all(app),
                        _ => show_close_prompt(app),
                    }
                }
                WindowEvent::Moved(p) if label.starts_with(PREFIX) => {
                    let s = window.scale_factor().unwrap_or(1.0);
                    let l: LogicalPosition<f64> = p.to_logical(s);
                    record_geometry(app, &label, Some((l.x.round() as i32, l.y.round() as i32)), None);
                    // Move all together: the others follow the overlay being dragged.
                    let core = app.state::<Core>();
                    let group = core.group_drag.lock().unwrap();
                    if let Some(g) = group.as_ref().filter(|g| g.leader == label) {
                        let (dx, dy) = (l.x - g.start.0, l.y - g.start.1);
                        for (other, x, y) in &g.others {
                            if let Some(w) = app.get_webview_window(other) {
                                let _ = w.set_position(LogicalPosition::new(x + dx, y + dy));
                            }
                        }
                    }
                }
                WindowEvent::Resized(sz) if label.starts_with(PREFIX) => {
                    let s = window.scale_factor().unwrap_or(1.0);
                    let l: LogicalSize<f64> = sz.to_logical(s);
                    // Auto-sized overlays only remember the dimensions the user sets.
                    let (aw, ah) = app.state::<Core>().auto_size.lock().unwrap().get(&label).copied().unwrap_or_default();
                    let in_vr = app.state::<Core>().vr_active.load(Ordering::Relaxed);
                    let set = app
                        .state::<Core>()
                        .config
                        .read(|c| {
                            id_for(c, &label).and_then(|id| c.overlays.iter().find(|o| o.id == id).map(|o| o.geometry(in_vr)).map(|g| (g.width, g.height)))
                        })
                        .unwrap_or((0, 0));
                    let w = if aw > 0.0 { set.0 } else { l.width.round() as u32 };
                    let h = if ah > 0.0 { set.1 } else { l.height.round() as u32 };
                    record_geometry(app, &label, None, Some((w, h)));
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Apex Overlays")
        .run(|_, event| {
            if let RunEvent::ExitRequested { api, code, .. } = event {
                // Keep running in the tray when the last window closes; only "Quit" exits.
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

fn tokio_interval() -> tokio::time::Interval {
    let mut i = tokio::time::interval(Duration::from_millis(400));
    i.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    i
}
