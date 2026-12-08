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
];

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
        if pitcontrol::is_pit_action(a) {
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
        let _ = std::fs::remove_dir_all(dir);
    }
}
