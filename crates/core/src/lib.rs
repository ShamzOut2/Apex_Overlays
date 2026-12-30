//! Apex Overlays core: reads telemetry (live iRacing or the built-in mock),
//! derives race information at the simulator's 60 Hz, and serves it to
//! overlays over a local WebSocket.

pub mod actions;
pub mod changelog;
pub mod config;
pub mod controllers;
pub mod corners;
pub mod countries;
pub mod engine;
pub mod g61auth;
pub mod garage61;
pub mod hub;
pub mod iracing_api;
pub mod irbest;
pub mod lapfiles;
pub mod league;
pub mod licence;
pub mod logging;
pub mod lookup;
pub mod market;
pub mod model;
pub mod monitor;
pub mod net;
pub mod pitshare;
pub mod safety;
pub mod server;
pub mod shiftshare;
pub mod simhub;
pub mod simhubdash;
pub mod source;
pub mod svgmap;
pub mod topics;
pub mod tts;
pub mod trackdata;
pub mod vr;

use config::ConfigStore;
use engine::Engine;
use hub::{Command, Hub};
use model::SessionInfo;
use source::{Poll, Source};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex};
use topics::Topic;

pub struct Options {
    pub data_dir: PathBuf,
    /// Use the built-in simulator instead of iRacing.
    pub mock: bool,
    /// Serve UI files from this directory first (development / custom overlays).
    pub ui_dir: Option<PathBuf>,
    /// Override the configured port.
    pub port: Option<u16>,
}

pub struct App {
    pub hub: Arc<Hub>,
    pub config: ConfigStore,
    pub addr: SocketAddr,
    pub data_dir: PathBuf,
}

impl App {
    /// URL of the control panel / settings page.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.addr.port())
    }

    /// URL of a single overlay (also usable as an OBS browser source).
    pub fn overlay_url(&self, id: &str) -> String {
        format!("http://127.0.0.1:{}/o/{id}", self.addr.port())
    }
}

/// Start the telemetry thread, the Garage 61 worker and the HTTP server.
pub fn start(opts: Options) -> std::io::Result<App> {
    std::fs::create_dir_all(&opts.data_dir)?;
    let config = ConfigStore::load(&opts.data_dir);
    let hub = Hub::new();
    let (port, lan) = config.read(|c| (opts.port.unwrap_or(c.server.port), c.server.lan_access));
    let ip = if lan { [0, 0, 0, 0] } else { [127, 0, 0, 1] };
    let listener = std::net::TcpListener::bind(SocketAddr::from((ip, port)))?;
    listener.set_nonblocking(true)?;
    let addr = listener.local_addr()?;
    // Where other apps on this PC find the web address (the SimHub plugin).
    let _ = std::fs::write(opts.data_dir.join(simhub::PORT_FILE), addr.port().to_string());

    // The optional Apex Labs key (General → Licence): checked at start and once a day.
    let licence = std::sync::Arc::new(licence::Licence::new(&opts.data_dir));
    licence::spawn(licence.clone());
    let state = server::AppState { hub: hub.clone(), config: config.clone(), ui_dir: opts.ui_dir.clone(), data_dir: opts.data_dir.clone(), licence };
    std::thread::Builder::new().name("http".into()).spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
        rt.block_on(async move {
            // Mirror config changes to clients (overlays apply settings live).
            let (hub2, cfg2) = (state.hub.clone(), state.config.clone());
            tokio::spawn(async move {
                let mut rx = cfg2.subscribe();
                loop {
                    hub2.publish("config", &cfg2.read(server::redacted).to_string());
                    if rx.changed().await.is_err() {
                        break;
                    }
                }
            });
            let listener = tokio::net::TcpListener::from_std(listener).expect("listener");
            if let Err(e) = axum::serve(listener, server::router(state)).await {
                log::error!("server stopped: {e}");
            }
        });
    })?;

    monitor::spawn(hub.clone());
    let combo = Arc::new(Mutex::new(garage61::Combo::default()));
    garage61::spawn(hub.clone(), config.clone(), combo.clone(), opts.data_dir.clone());
    let track = Arc::new(Mutex::new(svgmap::MapTrack::default()));
    if !opts.mock {
        svgmap::spawn(hub.clone(), config.clone(), opts.data_dir.clone(), track.clone());
    }

    let (cmd_tx, cmd_rx) = mpsc::channel();
    hub.set_command_sender(cmd_tx);
    controllers::spawn(hub.clone(), config.clone());
    let wanted = Arc::new(Mutex::new(Vec::new()));
    countries::spawn(hub.clone(), config.clone(), opts.data_dir.clone(), wanted.clone());
    // Files from the community track and car data this app no longer uses: removed so nothing
    // reads them again.
    for old in ["lovely", "corners"] {
        let _ = std::fs::remove_dir_all(opts.data_dir.join(old));
    }
    // Le Mans Ultimate's forecast, track data and shared map, for the LMU track being driven.
    let lmu_track = Arc::new(Mutex::new((0i64, String::new())));
    if !opts.mock {
        source::lmu::extras::spawn(hub.clone(), opts.data_dir.clone(), lmu_track.clone());
    }
    // The shared pool of pit stop times (sending only with the opt-in on).
    let pit_link = Arc::new(Mutex::new(pitshare::Link::default()));
    // The shared engine pull curves (the best change-up point), iRacing's and LMU's apart.
    let shift_link = Arc::new(Mutex::new(shiftshare::Link::default()));
    // Your iRacing best lap for the car and track (delta bar), with the iRacing login set up.
    let ir_combo = Arc::new(Mutex::new((0i64, 0i64)));
    // Your best and optimal laps from iRacing's lap files (on this PC).
    let lap_files: lapfiles::Wanted = Arc::new(Mutex::new((String::new(), String::new(), 0)));
    if !opts.mock {
        lapfiles::spawn(hub.clone(), lap_files.clone());
        pitshare::spawn(config.clone(), opts.data_dir.clone(), pit_link.clone());
        shiftshare::spawn(config.clone(), opts.data_dir.clone(), shift_link.clone());
        irbest::spawn(hub.clone(), config.clone(), opts.data_dir.clone(), ir_combo.clone());
    }
    let mut source: Box<dyn Source> = if opts.mock { Box::new(source::mock::Mock::new()) } else { Box::new(source::games::Games::new()) };
    source.set_game(&config.read(|c| c.game.clone()));
    *hub.source.lock().unwrap() = source.active();
    hub.publish_status();
    hub.publish("update", &serde_json::json!({ "status": "unsupported", "current": env!("CARGO_PKG_VERSION") }).to_string());
    let (h, c, d) = (hub.clone(), config.clone(), opts.data_dir.clone());
    let mock = opts.mock;
    std::thread::Builder::new()
        .name("telemetry".into())
        .spawn(move || run(source, h, c, combo, track, lmu_track, wanted, cmd_rx, d, mock, (pit_link, shift_link), ir_combo, lap_files))?;

    Ok(App { hub, config, addr, data_dir: opts.data_dir })
}

#[allow(clippy::too_many_arguments)]
fn run(
    mut source: Box<dyn Source>,
    hub: Arc<Hub>,
    config: ConfigStore,
    combo: Arc<Mutex<garage61::Combo>>,
    track: Arc<Mutex<svgmap::MapTrack>>,
    lmu_track: Arc<Mutex<(i64, String)>>,
    wanted_countries: Arc<Mutex<Vec<i64>>>,
    cmds: mpsc::Receiver<Command>,
    data_dir: PathBuf,
    mock: bool,
    (pit_link, shift_link): (Arc<Mutex<pitshare::Link>>, Arc<Mutex<shiftshare::Link>>),
    ir_combo: Arc<Mutex<(i64, i64)>>,
    lap_files: lapfiles::Wanted,
) {
    log::info!("overlays: {}", config.read(|c| c.overlay_summary()));
    // Now and then, a line saying what the app is doing, so a log shows it was running.
    let mut heartbeat = std::time::Instant::now();
    let mut pits = PitExit::default();
    let mut e = Engine::new(config.get(), Some(data_dir));
    e.source = source.active();
    if mock {
        // A forecast to try the weather forecast overlay with.
        e.lmu_forecast = Some(source::lmu::extras::Forecast { race: mock_forecast(), practice: mock_forecast(), qualify: mock_forecast() });
    }
    let mut cfg_rx = config.subscribe();
    let mut keys = Keys::default();
    let mut last_session_layout: (i64, i32, &'static str) = (0, -1, "");
    // The car (class, name) the layout was last picked for.
    let mut last_layout_car: (String, String) = Default::default();
    let mut logged_session: (i64, String) = (0, String::new());
    // What each log line says is going on: session and lap.
    let mut log_context: (String, i32) = (String::new(), i32::MIN);
    // Pit stop control messages, numbered so each one is sent.
    let mut pit_seq = 0u64;
    // When the numbers for other apps were last made without a game's telemetry.
    let mut external_at = std::time::Instant::now();
    loop {
        if cfg_rx.has_changed().unwrap_or(false) {
            cfg_rx.mark_unchanged();
            let cfg = config.get();
            source.set_game(&cfg.game);
            e.set_config(cfg);
        }
        // Pit stop times: your measured stops out (with sharing on), the pool's in.
        {
            let shared = &e.cfg.pit_rejoin;
            let (share, use_shared) = (shared.share, shared.use_shared);
            let car = usize::try_from(e.tel.player_idx).ok().filter(|_| e.source == "iracing").and_then(|i| e.static_of(i)).map_or(0, |s| s.car_id);
            *ir_combo.lock().unwrap() = (car, if car > 0 { e.info.track_id } else { 0 });
            let me = usize::try_from(e.tel.player_idx).ok().filter(|_| e.source == "iracing").and_then(|i| e.info.driver(i));
            *lap_files.lock().unwrap() = me.map_or_else(Default::default, |d| (d.car_path.clone(), e.info.track_name.clone(), d.user_id));
            let mut l = pit_link.lock().unwrap();
            l.car_id = car;
            if share {
                l.outbox.append(&mut e.pit_service.outbox);
                let n = l.outbox.len();
                if n > 100 {
                    l.outbox.drain(..n - 100);
                }
            } else {
                e.pit_service.outbox.clear();
            }
            for (c, m) in l.inbox.drain(..) {
                e.pit_service.community.insert(c, m);
            }
            if !use_shared {
                e.pit_service.community.clear();
            }
        }
        // The engine's pull curve: what you measured out (with sharing on), everyone's in.
        {
            let sp = e.cfg.shift_points.clone();
            let (game, car) = e.shift.car_now();
            let car = (game.to_string(), car.to_string());
            let readings = e.shift.take_unsent();
            let mut l = shift_link.lock().unwrap();
            if sp.share && (car.0 == "iracing" || car.0 == "lmu") {
                l.add(&car, readings);
            }
            l.car = if car.0 == "iracing" || car.0 == "lmu" { car } else { Default::default() };
            for (g, c, bins) in l.inbox.drain(..) {
                if sp.use_shared {
                    e.shift.set_shared(&g, &c, &bins);
                }
            }
            if !sp.use_shared && e.shift.has_shared() {
                let (g, c) = e.shift.car_now();
                let (g, c) = (g.to_string(), c.to_string());
                e.shift.set_shared(&g, &c, &[]);
            }
        }
        while let Ok(cmd) = cmds.try_recv() {
            match cmd {
                Command::Pit(action) => {
                    let (text, ok) = if !e.connected || !matches!(e.source, "iracing" | "mock") {
                        ("Pit stop controls work in iRacing (no game connected)".to_string(), false)
                    } else if !e.tel.is_on_track && e.source == "iracing" {
                        ("Pit stop controls: get in the car first".to_string(), false)
                    } else {
                        let st = topics::pit_state(&e);
                        let chat = e.cfg.pit_controls.method == "chat";
                        let compounds: Vec<i32> = st.compounds.iter().map(|c| c.0).collect();
                        match engine::pitcontrol::plan(&action, &st, &e.cfg.pit_controls) {
                            // Auto fuel: only iRacing's chat has it.
                            Some((_, text)) if action == "autoFuelToggle" => match source.pit_chat(&[engine::pitcontrol::AUTO_FUEL_CHAT.to_string()]) {
                                Ok(()) => (text, true),
                                Err(why) => (why, false),
                            },
                            Some((cmds, text)) if cmds.is_empty() => (text, false),
                            Some((cmds, text)) if chat && e.source == "iracing" => {
                                let lines: Vec<String> = cmds.iter().map(|c| c.chat(&compounds)).collect();
                                log::info!("pit stop: chat {}", lines.join(" | "));
                                match source.pit_chat(&lines) {
                                    Ok(()) => (text, true),
                                    Err(why) => (why, false),
                                }
                            }
                            Some((cmds, text)) => {
                                let sent = source.pit_command(&cmds);
                                (if sent { text } else { "Pit stop controls: the game did not take it".into() }, sent)
                            }
                            None => (format!("No pit stop action called {action}"), false),
                        }
                    };
                    log::info!("pit stop: {text}");
                    *hub.pit_message.lock().unwrap() = text.clone();
                    pit_seq += 1;
                    hub.publish("pitcmd", &serde_json::json!({ "text": text, "ok": ok, "action": action, "seq": pit_seq }).to_string());
                }
                Command::SetTrackData { track_id, data, source } => e.set_track_data(track_id, data, source),
                Command::SetCountries(c) => e.set_remote_countries(c),
                Command::Bookmark => e.bookmark(),
                Command::DeleteBookmark(id) => e.bookmarks.remove(id),
                Command::ClearBookmarks => e.bookmarks.clear(),
                Command::SetRival(r) => e.rival = r,
                Command::RivalAhead => e.rival_ahead(),
                Command::SetIracingBest(car, track, best) => e.iracing_best = best.map(|b| (car, track, b)),
                Command::SetGarage61(live) => {
                    e.garage61 = *live;
                    e.garage61_rev += 1;
                }
                Command::SetIracingLaps(laps) => {
                    e.iracing_laps = *laps;
                    e.iracing_laps_rev += 1;
                }
                Command::SetLmuForecast(f) => e.lmu_forecast = f,
                Command::SetOfficialMap(m) => e.set_official_map(m),
                Command::SetLibraryMap(m) => e.map.set_library(m),
                Command::Replay { session_num, session_time } => {
                    let me = e.info.driver(e.info.player_car_idx.max(0) as usize);
                    let car = me.map(|d| d.car_number_raw).filter(|n| *n >= 0);
                    source.replay(session_num, session_time, car, (e.tel.cam_group, e.tel.cam_camera));
                }
                Command::ResetTrackMap => {
                    e.map.clear();
                    source.reset_track_map();
                    if let Some(m) = source.track_map(e.info.track_id) {
                        e.map.set(m);
                    }
                }
            }
        }
        if heartbeat.elapsed() >= std::time::Duration::from_secs(600) {
            heartbeat = std::time::Instant::now();
            let session = e.session_def().map(|s| s.kind.clone()).unwrap_or_default();
            log::info!(
                "still running: {} {}, overlays {}, {} shown on screen",
                if e.connected { e.source } else { "no game" },
                if e.connected { format!("({session} at {})", e.info.track_display_name) } else { String::new() },
                if hub.visible.load(Ordering::Relaxed) { "shown" } else { "hidden (show / hide)" },
                config.read(|c| c.overlays.iter().filter(|o| o.enabled).count()),
            );
        }
        let polled = source.poll(&mut e.tel);
        // With no game the app reads (Assetto Corsa EVO, say) SimHub still reads the dashboard's
        // settings from here (its view, which dashboard): kept up to date without telemetry too.
        if !e.connected && external_at.elapsed() >= std::time::Duration::from_millis(100) {
            external_at = std::time::Instant::now();
            let asked = hub.external.lock().unwrap().1.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(10));
            if asked {
                let mut v = topics::external(&e);
                v["Pit.Message"] = hub.pit_message.lock().unwrap().clone().into();
                hub.external.lock().unwrap().0 = v.to_string();
            }
        }
        // A different game (switched by hand, or found running): start from a clean slate.
        let game = source.active();
        if game != e.source {
            if e.connected {
                e.reset();
                hub.connected.store(false, Ordering::Relaxed);
                publish(&e, &hub, &mut keys, true);
                *combo.lock().unwrap() = Default::default();
            }
            log::info!("game: {}", if game.is_empty() { "none (looking for a running game)" } else { game });
            e.source = game;
            *hub.source.lock().unwrap() = game;
            if game != "lmu" {
                *lmu_track.lock().unwrap() = (0, String::new());
                e.lmu_forecast = None;
            }
            hub.publish_status();
            // Each game has its own overlays and layouts.
            if config.read(|c| !game.is_empty() && game != "mock" && c.layout_game != game) {
                config.update(|c| {
                    c.switch_game(game);
                });
            }
        }
        match polled {
            Poll::Idle => continue,
            Poll::Disconnected => {
                if e.connected {
                    log::info!("{}: disconnected", e.source);
                    logging::set_context("");
                    log_context = (String::new(), i32::MIN);
                    hub.on_track.store(false, Ordering::Relaxed);
                    hub.publish("presence", &presence(false, false));
                    logged_session = (0, String::new());
                    e.reset();
                    hub.connected.store(false, Ordering::Relaxed);
                    hub.publish_status();
                    publish(&e, &hub, &mut keys, true);
                    *combo.lock().unwrap() = Default::default();
                }
            }
            Poll::Data { session_yaml } => {
                if !e.connected {
                    log::info!("{}: connected", e.source);
                    e.connected = true;
                    hub.connected.store(true, Ordering::Relaxed);
                    hub.publish_status();
                }
                if let Some(y) = session_yaml {
                    e.set_session(SessionInfo::parse(&y));
                    // What is being driven, once per session (for reading the log).
                    let kind = e.session_def().map(|s| s.kind.clone()).unwrap_or_default();
                    let key = (e.info.track_id, format!("{}|{kind}", e.tel.session_num));
                    if key != logged_session {
                        logged_session = key;
                        let cars = e.info.drivers.iter().filter(|d| !d.is_pace_car && !d.is_spectator).count();
                        logging::section(&format!(
                            "{}: {} session at {} ({cars} cars)",
                            e.source,
                            if kind.is_empty() { "a" } else { kind.as_str() },
                            e.info.track_display_name
                        ));
                    }
                    *hub.session_yaml.lock().unwrap() = y;
                    if e.map.map.is_none() {
                        if let Some(m) = source.track_map(e.info.track_id) {
                            e.map.set(m);
                        }
                    }
                    if let Some(c) = source.corners() {
                        let (pit_entry, pit_exit) = source.pit_lane().unzip();
                        let data = corners::TrackData { corners: c, straights: vec![], pit_entry, pit_exit };
                        e.set_track_data(e.info.track_id, data, "mock");
                    }
                    // iRacing's own track maps and track data, car data and member countries only
                    // exist for iRacing: other games' tracks record their outline as you drive.
                    let iracing = e.source != "lmu";
                    *lmu_track.lock().unwrap() = if iracing { (0, String::new()) } else { (e.info.track_id, e.info.track_display_name.clone()) };
                    *track.lock().unwrap() = if iracing && source::lmu::is_iracing_track(e.info.track_id) {
                        svgmap::MapTrack {
                            id: e.info.track_id,
                            name: e.info.track_name.clone(),
                            display: e.info.track_display_name.clone(),
                            config: e.info.track_config.clone(),
                        }
                    } else {
                        svgmap::MapTrack::default()
                    };
                    *wanted_countries.lock().unwrap() = if iracing {
                        e.info.drivers.iter().filter(|d| d.country.is_empty() && !d.is_ai && !d.is_pace_car && !d.is_spectator).map(|d| d.user_id).collect()
                    } else {
                        vec![]
                    };
                    let me = e.info.driver(e.info.player_car_idx.max(0) as usize);
                    let mut c = combo.lock().unwrap();
                    *c = garage61::Combo {
                        car_id: me.map(|d| d.car_id).unwrap_or(0),
                        car_name: me.map(|d| d.car_name.clone()).unwrap_or_default(),
                        track_id: e.info.track_id,
                        track_name: e.info.track_display_name.clone(),
                        track_config: e.info.track_config.clone(),
                        car_path: me.map(|d| d.car_path.clone()).unwrap_or_default(),
                        track_folder: e.info.track_name.clone(),
                        ..c.clone()
                    };
                }
                // Conditions for Garage 61's "similar conditions" lap search.
                let (temp, wet) = (e.tel.track_temp.round() as i32, e.tel.track_wetness >= 3);
                if e.tel.tick % 60 == 0 {
                    let usage = garage61::usage_pct(e.info.rubber_state(e.tel.session_num));
                    let mut c = combo.lock().unwrap();
                    if (c.track_temp, c.wet, c.track_usage) != (temp, wet, usage) {
                        (c.track_temp, c.wet, c.track_usage) = (temp, wet, usage);
                    }
                }
                // Session layouts: when a new event or a different kind of session starts, switch
                // to the layout set for it (once — the user can still pick another by hand).
                // Car layouts too: getting into another car (or class) switches to the layout set
                // for it, again once.
                let category = e.session_def().map(|s| crate::config::session_category(&s.kind)).unwrap_or("");
                let me = usize::try_from(e.info.player_car_idx).ok().and_then(|i| e.info.driver(i));
                let car = me.map(|d| (d.class_name.clone(), d.car_name.clone())).unwrap_or_default();
                let session_key = (e.info.subsession_id, e.tel.session_num, category);
                let car_changed = !car.1.is_empty() && car != last_layout_car;
                if (session_key != last_session_layout && !category.is_empty()) || car_changed {
                    if last_session_layout.0 != session_key.0 || last_session_layout.2 != category || car_changed {
                        config.update(|c| {
                            if let Some(id) = c.layout_for(category, &car.0, &car.1).filter(|id| *id != c.active_layout) {
                                let name = c.layouts.iter().find(|l| l.id == id).map(|l| l.name.clone()).unwrap_or_default();
                                log::info!("{} session in the {} ({}): switching to layout {name}", if category.is_empty() { "a" } else { category }, car.1, car.0);
                                c.apply_layout(&id);
                            }
                        });
                    }
                    last_session_layout = session_key;
                    if !car.1.is_empty() {
                        last_layout_car = car;
                    }
                }
                // Le Mans Ultimate builds its outline from the cars' positions (iRacing's is recorded
                // by the engine from the player's driving).
                if e.source == "lmu" {
                    if let Some(m) = source.take_track_map().filter(|m| m.track_id == e.info.track_id && e.map.map.is_none()) {
                        e.map.install(m);
                    }
                    e.map.building = if e.map.map.is_none() { source.track_map_progress() } else { None };
                }
                // Driving out of the pit lane, and whether you are on track now (for the desktop
                // app: the settings window can go to the tray as you leave the pits).
                let driving = e.tel.driving();
                if pits.update(driving, e.tel.on_pit_road) {
                    log::info!("left the pits");
                    hub.host(crate::hub::HostEvent::LeftPits);
                }
                hub.on_track.store(driving && !e.tel.on_pit_road, Ordering::Relaxed);
                // In the car and on pit road, sent only when it changes: what overlays hide by
                // (instead of each taking the 60 Hz player topic just for that).
                hub.publish("presence", &presence(e.tel.is_on_track, e.tel.on_pit_road));
                let t0 = std::time::Instant::now();
                e.tick();
                // The numbers for other apps, a few times a second while something reads them.
                if hub.stats.ticks.load(Ordering::Relaxed).is_multiple_of(15) {
                    let asked = hub.external.lock().unwrap().1.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(10));
                    if asked {
                        let mut v = topics::external(&e);
                        v["Pit.Message"] = hub.pit_message.lock().unwrap().clone().into();
                        hub.external.lock().unwrap().0 = v.to_string();
                    }
                }
                let kind = e.session_def().map(|s| s.kind.as_str()).unwrap_or_default();
                if log_context.0 != kind || log_context.1 != e.tel.lap {
                    log_context = (kind.to_string(), e.tel.lap);
                    let lap = if e.tel.lap > 0 { format!(" L{}", e.tel.lap) } else { String::new() };
                    logging::set_context(&format!("{kind}{lap}"));
                }
                publish(&e, &hub, &mut keys, false);
                hub.stats.ticks.fetch_add(1, Ordering::Relaxed);
                hub.stats.tick_ns.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
            }
        }
    }
}

/// Notices you driving out of the pit lane: in the car on pit road, then off it. Leaving the
/// car in the pits (to the garage, say) keeps it waiting for the drive out.
#[derive(Default)]
struct PitExit {
    in_pits: bool,
}

impl PitExit {
    /// One telemetry update; true when you have just left the pits.
    fn update(&mut self, driving: bool, on_pit_road: bool) -> bool {
        let left = self.in_pits && driving && !on_pit_road;
        self.in_pits = (driving && on_pit_road) || (self.in_pits && !driving);
        left
    }
}

#[cfg(test)]
mod pit_exit_tests {
    use super::PitExit;

    #[test]
    fn notices_driving_out_of_the_pits_once() {
        let mut p = PitExit::default();
        // On track from the start (a race from the grid): not leaving the pits.
        assert!(!p.update(true, false));
        // Into the pit lane, stopped, out again: once.
        assert!(!p.update(true, true));
        assert!(!p.update(true, true));
        assert!(p.update(true, false));
        assert!(!p.update(true, false));
        // In the pits, to the garage (not driving), then Drive from the pit box and out.
        assert!(!p.update(true, true));
        assert!(!p.update(false, false));
        assert!(!p.update(true, true));
        assert!(p.update(true, false));
        // Watching a replay or spectating (not driving): never.
        let mut q = PitExit::default();
        assert!(!q.update(false, true));
        assert!(!q.update(false, false));
    }
}

/// The mock sim's forecast: cloud building to rain mid-session, then clearing.
fn mock_forecast() -> Vec<source::lmu::extras::Node> {
    use source::lmu::extras::Node;
    vec![
        Node { frac: 0.0, sky: 1, temp: 24.0, rain: 0.0 },
        Node { frac: 0.2, sky: 3, temp: 22.5, rain: 0.15 },
        Node { frac: 0.4, sky: 8, temp: 19.0, rain: 0.8 },
        Node { frac: 0.6, sky: 6, temp: 19.5, rain: 0.55 },
        Node { frac: 0.8, sky: 2, temp: 21.0, rain: 0.1 },
    ]
}

/// Last state of the topics that are only re-sent when they change.
#[derive(Default)]
struct Keys {
    map: Option<(u64, i32, i64)>,
    car: Option<(i64, i32, i32)>,
    delta: Option<u64>,
    corners: Option<(u64, usize, u64, i64, u64)>,
    bookmarks: Option<u64>,
    drivers: Option<u64>,
    /// Ticks published, for topics sent at a lower rate.
    tick: u64,
}

fn publish(e: &Engine, hub: &Hub, keys: &mut Keys, force: bool) {
    keys.tick += 1;
    let rate = e.cfg.update_rate.as_str();
    for (i, t) in Topic::ALL.into_iter().enumerate() {
        if !force && !hub.has_subscribers(t.name()) {
            continue;
        }
        // Spread the slower topics over different ticks.
        let every = match rate {
            "full" => t.every_full(),
            "fast" => t.every_fast(),
            _ => t.every(),
        };
        if !force && !(keys.tick + i as u64).is_multiple_of(every) {
            continue;
        }
        if t == Topic::TrackMap {
            // The outline is large and rarely changes: rebuild only when it does.
            let key = (e.map.revision, (e.map.progress() * 100.0) as i32, e.info.track_id);
            if keys.map == Some(key) && !force {
                continue;
            }
            keys.map = Some(key);
        }
        if t == Topic::Delta {
            let key = e
                .laps
                .revision
                .wrapping_mul(31)
                .wrapping_add(e.iracing_best.map_or(0, |b| (b.2 * 1000.0) as u64 ^ b.0 as u64 ^ (b.1 as u64) << 20))
                .wrapping_add(e.iracing_laps_rev.wrapping_mul(7919))
                .wrapping_add(e.garage61_rev.wrapping_mul(104_729));
            if keys.delta == Some(key) && !force {
                continue;
            }
            keys.delta = Some(key);
        }
        if t == Topic::CornerTimes {
            // A new lap, or the track's corners or map changing.
            let key = (e.laps.last_rev, e.corners.len(), e.map.revision, e.info.track_id, e.garage61_rev);
            if keys.corners == Some(key) && !force {
                continue;
            }
            keys.corners = Some(key);
        }
        if t == Topic::Bookmarks {
            if keys.bookmarks == Some(e.bookmarks.revision) && !force {
                continue;
            }
            keys.bookmarks = Some(e.bookmarks.revision);
        }
        if t == Topic::Drivers {
            // Rebuilt only when the drivers' details are (each session info update).
            if keys.drivers == Some(e.statics_rev) && !force {
                continue;
            }
            keys.drivers = Some(e.statics_rev);
        }
        if t == Topic::Car {
            let key = (e.info.subsession_id, e.info.player_car_idx, e.tel.session_num);
            if keys.car == Some(key) && !force {
                continue;
            }
            keys.car = Some(key);
        }
        hub.publish(t.name(), &t.build(e));
    }
}

/// The `presence` topic: in the car, and on pit road.
fn presence(on_track: bool, on_pit_road: bool) -> String {
    format!(r#"{{"onTrack":{on_track},"onPitRoad":{on_pit_road}}}"#)
}
