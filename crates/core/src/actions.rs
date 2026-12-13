//! Everything a hotkey, a wheel or button box button, SimHub or the web API can do, by id:
//! "toggleEdit", "layout:<id>", "overlay:<id>", the pit stop actions ("fuelAdd"...).

use crate::config::{Config, ConfigStore};
use crate::engine::pitcontrol;
use crate::hub::{Command, HostEvent, Hub};
use std::sync::atomic::Ordering;

/// The fixed actions: id and name.
pub const GENERAL: &[(&str, &str)] = &[
    ("toggleEdit", "Edit mode (move & resize)"),
    ("toggleVisibility", "Show / hide all overlays"),
    ("nextLayout", "Next layout"),
    ("vrRecenter", "Recentre VR"),
    ("bookmark", "Bookmark this moment"),
    ("rival", "Rival: the car ahead"),
    ("dashLeftNext", "SimHub dashboard: left box, next view"),
    ("dashLeftPrevious", "SimHub dashboard: left box, view before"),
    ("dashRightNext", "SimHub dashboard: right box, next view"),
    ("dashRightPrevious", "SimHub dashboard: right box, view before"),
    ("dashEvoToggle", "SimHub Evo dashboard: timing / car"),
    ("dashSwitch", "SimHub all-in-one dashboard: pit stop / race / Evo"),
    ("standingsMode", "Standings: overall / by class"),
    ("standingsClassHeaders", "Standings: class headers across / down the side"),
];

/// Actions that can have a hotkey beside the fixed ones (kept with the pit stop ones).
pub fn takes_hotkey(id: &str) -> bool {
    pitcontrol::is_pit_action(id) || id.starts_with("dash") || id.starts_with("standings")
}

/// Every action there is now (with this config's layouts and overlays): id and name.
pub fn all(c: &Config) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = GENERAL.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    out.extend(pitcontrol::ACTIONS.iter().map(|(a, b, _)| (a.to_string(), b.to_string())));
    out.extend(c.layouts.iter().map(|l| (format!("layout:{}", l.id), format!("Switch to layout {}", l.name))));
    out.extend(c.overlays.iter().map(|o| (format!("overlay:{}", o.id), format!("Show / hide {}", if o.name.is_empty() { &o.kind } else { &o.name }))));
    out
}

/// The keyboard hotkeys: (key, action id).
pub fn keys(c: &Config) -> Vec<(String, String)> {
    let k = &c.hotkeys;
    let mut out = vec![
        (k.toggle_edit.clone(), "toggleEdit".to_string()),
        (k.toggle_visibility.clone(), "toggleVisibility".into()),
        (k.next_layout.clone(), "nextLayout".into()),
        (k.vr_recenter.clone(), "vrRecenter".into()),
        (k.bookmark.clone(), "bookmark".into()),
        (k.rival.clone(), "rival".into()),
    ];
    for l in &c.layouts {
        if let Some(key) = k.layouts.get(&l.id) {
            out.push((key.clone(), format!("layout:{}", l.id)));
        }
    }
    for o in &c.overlays {
        if let Some(key) = k.overlays.get(&o.id) {
            out.push((key.clone(), format!("overlay:{}", o.id)));
        }
    }
    for (a, key) in &k.pit {
        if takes_hotkey(a) {
            out.push((key.clone(), a.clone()));
        }
    }
    out.retain(|(key, _)| !key.trim().is_empty());
    out
}

/// The wheel and button box buttons: (button, action id).
pub fn buttons(c: &Config) -> Vec<(String, String)> {
    c.hotkeys.buttons.iter().filter(|(_, b)| !b.trim().is_empty()).map(|(a, b)| (b.clone(), a.clone())).collect()
}

/// Does what the action says. False: no such action.
pub fn run(hub: &Hub, config: &ConfigStore, id: &str, from: &str) -> bool {
    let known = match id {
        "toggleEdit" => {
            hub.set_edit_mode(!hub.edit_mode.load(Ordering::Relaxed));
            true
        }
        "toggleVisibility" => {
            hub.set_visible(!hub.visible.load(Ordering::Relaxed));
            true
        }
        "nextLayout" => {
            config.update(|c| {
                if let Some(id) = c.next_layout() {
                    c.apply_layout(&id);
                }
            });
            true
        }
        "vrRecenter" => {
            hub.host(HostEvent::VrRecenter);
            true
        }
        "bookmark" => {
            hub.command(Command::Bookmark);
            true
        }
        "rival" => {
            hub.command(Command::RivalAhead);
            true
        }
        "dashSwitch" => {
            config.update(|c| {
                let v = &mut c.simhub_dash.which;
                *v = match v.as_str() {
                    "PIT" => "RACE",
                    "RACE" => "EVO",
                    _ => "PIT",
                }
                .into();
            });
            true
        }
        "standingsMode" | "standingsClassHeaders" => {
            config.update(|c| {
                for o in c.overlays.iter_mut().filter(|o| o.kind == "standings") {
                    if !o.settings.is_object() {
                        o.settings = serde_json::json!({});
                    }
                    let s = &mut o.settings;
                    if id == "standingsMode" {
                        // One overall list, or back to by class (all classes).
                        let overall = s["mode"].as_str() == Some("overall");
                        s["mode"] = (if overall { "multiclass" } else { "overall" }).into();
                    } else {
                        let vertical = s["classHeaderStyle"].as_str() == Some("vertical");
                        s["classHeaderStyle"] = (if vertical { "horizontal" } else { "vertical" }).into();
                    }
                }
            });
            true
        }
        "dashEvoToggle" => {
            config.update(|c| {
                let v = &mut c.simhub_dash.evo_view;
                *v = if v == "CAR" { "TIMING".into() } else { "CAR".into() };
            });
            true
        }
        "dashLeftNext" | "dashLeftPrevious" | "dashRightNext" | "dashRightPrevious" => {
            let left = id.starts_with("dashLeft");
            let next = id.ends_with("Next");
            config.update(|c| {
                let d = &mut c.simhub_dash;
                // The views picked for the tap (all, when none are), in the dashboard's order.
                let all = crate::simhubdash::WIDGETS;
                let mut views: Vec<&str> = all.iter().copied().filter(|w| d.views.iter().any(|v| v == w)).collect();
                if views.is_empty() {
                    views = all.to_vec();
                }
                let now = if left { &mut d.left } else { &mut d.right };
                let n = views.len();
                // From where it is (or where it would be among them), one on or one back.
                let at = views.iter().position(|w| *w == now.as_str());
                let to = match at {
                    Some(i) if next => (i + 1) % n,
                    Some(i) => (i + n - 1) % n,
                    None => {
                        let k = all.iter().position(|w| *w == now.as_str()).unwrap_or(0);
                        let later = views.iter().position(|w| all.iter().position(|x| x == w).unwrap_or(0) > k);
                        if next {
                            later.unwrap_or(0)
                        } else {
                            later.map_or(n - 1, |l| (l + n - 1) % n)
                        }
                    }
                };
                *now = views[to].to_string();
            });
            true
        }
        a if pitcontrol::is_pit_action(a) => {
            hub.command(Command::Pit(a.to_string()));
            true
        }
        a => {
            if let Some(l) = a.strip_prefix("layout:") {
                let l = l.to_string();
                config.update(|c| {
                    c.apply_layout(&l);
                });
                true
            } else if let Some(o) = a.strip_prefix("overlay:") {
                let o = o.to_string();
                config.update(|c| c.toggle_overlay(&o));
                true
            } else {
                false
            }
        }
    };
    if known {
        log::info!("{from}: {id}");
    } else {
        log::warn!("{from}: no action called {id:?}");
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_buttons() {
        let mut c = Config::default();
        c.hotkeys.pit.insert("fuelAdd".into(), "Ctrl+F1".into());
        c.hotkeys.pit.insert("notAnAction".into(), "Ctrl+F2".into());
        c.hotkeys.buttons.insert("fuelAdd".into(), "joy:abc:b3".into());
        c.hotkeys.buttons.insert("toggleEdit".into(), "".into());
        let k = keys(&c);
        assert!(k.contains(&("Ctrl+F1".into(), "fuelAdd".into())));
        assert!(!k.iter().any(|x| x.1 == "notAnAction"));
        assert!(k.contains(&("CmdOrCtrl+Shift+E".into(), "toggleEdit".into())));
        assert_eq!(buttons(&c), vec![("joy:abc:b3".to_string(), "fuelAdd".to_string())]);
        let a = all(&c);
        assert!(a.iter().any(|x| x.0 == "pressureUp") && a.iter().any(|x| x.0 == "toggleEdit"));
    }

    #[test]
    fn run_pit_and_general() {
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        hub.set_command_sender(tx);
        let dir = std::env::temp_dir().join(format!("apex-actions-{}", std::process::id()));
        let config = ConfigStore::load(&dir);
        assert!(run(&hub, &config, "fuelPlan", "test"));
        assert!(matches!(rx.try_recv(), Ok(Command::Pit(a)) if a == "fuelPlan"));
        assert!(run(&hub, &config, "toggleEdit", "test"));
        assert!(hub.edit_mode.load(Ordering::Relaxed));
        assert!(!run(&hub, &config, "launchRockets", "test"));
        // The SimHub dashboard's boxes cycle through their views, both ways.
        let left = || config.read(|c| c.simhub_dash.left.clone());
        assert_eq!(left(), "STANDINGS");
        assert!(run(&hub, &config, "dashLeftNext", "test"));
        assert_eq!(left(), crate::simhubdash::WIDGETS[1]);
        assert!(run(&hub, &config, "dashLeftPrevious", "test"));
        assert!(run(&hub, &config, "dashLeftPrevious", "test"));
        assert_eq!(left(), *crate::simhubdash::WIDGETS.last().unwrap());
        // Only the views picked: from one not among them, on to the next picked.
        config.update(|c| c.simhub_dash.views = vec!["MAP".into(), "STANDINGS".into()]);
        assert!(run(&hub, &config, "dashLeftNext", "test"));
        assert_eq!(left(), "STANDINGS");
        assert!(run(&hub, &config, "dashLeftNext", "test"));
        assert_eq!(left(), "MAP");
        assert!(run(&hub, &config, "dashLeftNext", "test"));
        assert_eq!(left(), "STANDINGS");
        assert!(run(&hub, &config, "dashLeftPrevious", "test"));
        assert_eq!(left(), "MAP");
        // The Evo dashboard's view, back and forth.
        let evo = || config.read(|c| c.simhub_dash.evo_view.clone());
        assert_eq!(evo(), "TIMING");
        assert!(run(&hub, &config, "dashEvoToggle", "test"));
        assert_eq!(evo(), "CAR");
        assert!(run(&hub, &config, "dashEvoToggle", "test"));
        assert_eq!(evo(), "TIMING");
        // The all-in-one dashboard: pit stop, race, Evo, round again.
        // The standings: overall / by class, and their class headers.
        config.update(|c| c.overlays.push(crate::config::OverlayInstance { id: "st".into(), kind: "standings".into(), ..Default::default() }));
        let st = |k: &str| config.read(|c| c.overlays.iter().find(|o| o.id == "st").and_then(|o| o.settings[k].as_str().map(String::from)));
        assert!(run(&hub, &config, "standingsMode", "test"));
        assert_eq!(st("mode").as_deref(), Some("overall"));
        assert!(run(&hub, &config, "standingsMode", "test"));
        assert_eq!(st("mode").as_deref(), Some("multiclass"));
        assert!(run(&hub, &config, "standingsClassHeaders", "test"));
        assert_eq!(st("classHeaderStyle").as_deref(), Some("vertical"));
        assert!(run(&hub, &config, "standingsClassHeaders", "test"));
        assert_eq!(st("classHeaderStyle").as_deref(), Some("horizontal"));
        let which = || config.read(|c| c.simhub_dash.which.clone());
        assert_eq!(which(), "RACE");
        for want in ["EVO", "PIT", "RACE"] {
            assert!(run(&hub, &config, "dashSwitch", "test"));
            assert_eq!(which(), want);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
