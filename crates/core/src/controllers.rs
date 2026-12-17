//! Wheel, button box and other game controller buttons as hotkeys (Windows, DirectInput: the
//! same devices the games read, read in the background while the game has the focus).
//!
//! A button is named `joy:<device>:b<n>` (button n, from 1) or `joy:<device>:pov<n><u|r|d|l>`
//! (a hat switch direction). `<device>` is the USB vendor and product ("046d-c24f"), with
//! "#2" for a second of the same: the same whatever USB port it is plugged into.
//!
//! Each press runs the action bound to it (`actions`) and is published on the `controller`
//! topic (the settings page records a button from it).

use crate::config::ConfigStore;
use crate::hub::Hub;
use serde::Serialize;
use std::sync::Arc;

/// A controller found.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// A button pressed: its name for bindings, and a readable one.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Press {
    pub button: String,
    pub label: String,
    pub device: String,
    pub seq: u64,
}

/// The device id from the product GUID DirectInput gives (its first part holds the USB
/// product and vendor ids).
pub fn device_id(product_data1: u32) -> String {
    format!("{:04x}-{:04x}", product_data1 & 0xffff, product_data1 >> 16)
}

/// The readable name of a button ("Fanatec Podium button 12", "... hat up").
pub fn label(device_name: &str, button: &str) -> String {
    let part = button.rsplit(':').next().unwrap_or_default();
    let what = if let Some(n) = part.strip_prefix('b') {
        format!("button {n}")
    } else if let Some(rest) = part.strip_prefix("pov") {
        let (n, d) = rest.split_at(rest.len().saturating_sub(1));
        let dir = match d {
            "u" => "up",
            "r" => "right",
            "d" => "down",
            "l" => "left",
            _ => d,
        };
        if n == "1" {
            format!("hat {dir}")
        } else {
            format!("hat {n} {dir}")
        }
    } else {
        part.to_string()
    };
    format!("{device_name} {what}")
}

/// A hat switch's direction from its reading (hundredths of a degree; centred: 0xffff...).
pub fn pov_dir(v: u32) -> Option<char> {
    if v & 0xffff == 0xffff {
        return None;
    }
    let deg = v % 36000;
    // The nearest of the four, diagonals to neither.
    match deg {
        0..=2250 | 33750..=35999 => Some('u'),
        6750..=11250 => Some('r'),
        15750..=20250 => Some('d'),
        24750..=29250 => Some('l'),
        _ => None,
    }
}

/// Presses from one reading against the one before: the buttons and hat directions that
/// have just come on.
pub fn edges(dev: &str, before: &([u32; 4], [u8; 128]), now: &([u32; 4], [u8; 128])) -> Vec<String> {
    let mut out = vec![];
    for i in 0..128 {
        if now.1[i] & 0x80 != 0 && before.1[i] & 0x80 == 0 {
            out.push(format!("joy:{dev}:b{}", i + 1));
        }
    }
    for i in 0..4 {
        let (a, b) = (pov_dir(before.0[i]), pov_dir(now.0[i]));
        if let Some(d) = b.filter(|d| Some(*d) != a) {
            out.push(format!("joy:{dev}:pov{}{d}", i + 1));
        }
    }
    out
}

/// Runs what a press is bound to and tells the settings page.
#[cfg_attr(not(windows), allow(dead_code))]
fn pressed(hub: &Hub, config: &ConfigStore, button: &str, device_name: &str, seq: u64) {
    let label = label(device_name, button);
    let p = Press { button: button.to_string(), label: label.clone(), device: device_name.to_string(), seq };
    hub.publish("controller", &serde_json::to_string(&p).unwrap_or_default());
    let bound: Vec<String> = config.read(|c| crate::actions::buttons(c).into_iter().filter(|(b, _)| b == button).map(|(_, a)| a).collect());
    for a in bound {
        crate::actions::run(hub, config, &a, &format!("button ({label})"));
    }
}

#[cfg(windows)]
pub fn spawn(hub: Arc<Hub>, config: ConfigStore) {
    let _ = std::thread::Builder::new().name("controllers".into()).spawn(move || imp::run(hub, config));
}

#[cfg(not(windows))]
pub fn spawn(_hub: Arc<Hub>, _config: ConfigStore) {}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::core::BOOL;
    use windows::core::{Interface, GUID};
    use windows::Win32::Devices::HumanInterfaceDevice::*;
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;

    const DIDFT_BUTTON: u32 = 0x0c;
    const DIDFT_POV: u32 = 0x10;
    const DIDFT_OPTIONAL: u32 = 0x8000_0000;
    const DIDFT_ANYINSTANCE: u32 = 0x00ff_ff00;

    /// What is read from each device: 4 hat switches, 128 buttons.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct State {
        pov: [u32; 4],
        buttons: [u8; 128],
    }

    struct Dev {
        device: IDirectInputDevice8W,
        id: String,
        name: String,
        last: ([u32; 4], [u8; 128]),
        instance: GUID,
    }

    struct Found {
        instance: GUID,
        product: u32,
        name: String,
    }

    unsafe extern "system" fn found(d: *mut DIDEVICEINSTANCEW, list: *mut core::ffi::c_void) -> BOOL {
        let (d, list) = unsafe { (&*d, &mut *(list as *mut Vec<Found>)) };
        let n = d.tszProductName.iter().position(|c| *c == 0).unwrap_or(d.tszProductName.len());
        list.push(Found { instance: d.guidInstance, product: d.guidProduct.data1, name: String::from_utf16_lossy(&d.tszProductName[..n]).trim().to_string() });
        BOOL(1)
    }

    pub fn run(hub: Arc<Hub>, config: ConfigStore) {
        let mut di: Option<IDirectInput8W> = None;
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else { return };
            let mut out: *mut core::ffi::c_void = std::ptr::null_mut();
            if DirectInput8Create(HINSTANCE(module.0), DIRECTINPUT_VERSION, &IDirectInput8W::IID, &mut out, None).is_ok() && !out.is_null() {
                di = Some(IDirectInput8W::from_raw(out));
            }
        }
        let Some(di) = di else {
            log::warn!("wheel buttons: DirectInput not available");
            return;
        };
        // The data format: hat switches then buttons, each optional (a device without them reads 0).
        let mut objs: Vec<DIOBJECTDATAFORMAT> = Vec::with_capacity(132);
        for i in 0..4u32 {
            objs.push(DIOBJECTDATAFORMAT { pguid: &GUID_POV, dwOfs: i * 4, dwType: DIDFT_POV | DIDFT_OPTIONAL | DIDFT_ANYINSTANCE, dwFlags: 0 });
        }
        for i in 0..128u32 {
            objs.push(DIOBJECTDATAFORMAT { pguid: std::ptr::null(), dwOfs: 16 + i, dwType: DIDFT_BUTTON | DIDFT_OPTIONAL | DIDFT_ANYINSTANCE, dwFlags: 0 });
        }
        let mut format = DIDATAFORMAT {
            dwSize: std::mem::size_of::<DIDATAFORMAT>() as u32,
            dwObjSize: std::mem::size_of::<DIOBJECTDATAFORMAT>() as u32,
            dwFlags: DIDF_ABSAXIS,
            dwDataSize: std::mem::size_of::<State>() as u32,
            dwNumObjs: objs.len() as u32,
            rgodf: objs.as_mut_ptr(),
        };
        let mut devs: Vec<Dev> = vec![];
        let mut listed: Vec<Device> = vec![];
        // Not `now - 60 s`: on Windows an Instant before the PC started panics.
        let mut looked = Instant::now().checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
        let mut seq = 0u64;
        loop {
            // New devices plugged in (and the list for the settings page) every few seconds.
            if looked.elapsed() >= Duration::from_secs(3) {
                looked = Instant::now();
                let mut found_list: Vec<Found> = vec![];
                let _ = unsafe { di.EnumDevices(DI8DEVCLASS_GAMECTRL, Some(found), &mut found_list as *mut _ as *mut _, DIEDFL_ATTACHEDONLY) };
                devs.retain(|d| found_list.iter().any(|f| f.instance == d.instance));
                let mut ids: Vec<String> = vec![];
                for f in &found_list {
                    // The same model twice: "#2".
                    let base = device_id(f.product);
                    let mut id = base.clone();
                    let mut n = 1;
                    while ids.contains(&id) {
                        n += 1;
                        id = format!("{base}#{n}");
                    }
                    ids.push(id.clone());
                    if devs.iter().any(|d| d.instance == f.instance) {
                        continue;
                    }
                    let mut dev: Option<IDirectInputDevice8W> = None;
                    let ok = unsafe { di.CreateDevice(&f.instance, &mut dev, None).is_ok() };
                    let Some(device) = dev.filter(|_| ok) else { continue };
                    if unsafe { device.SetDataFormat(&mut format) }.is_err() {
                        continue;
                    }
                    // Background, shared with the game (the default when no window is given).
                    let _ = unsafe { device.Acquire() };
                    log::info!("wheel buttons: {} ({id})", f.name);
                    devs.push(Dev { device, id, name: f.name.clone(), last: ([u32::MAX; 4], [0; 128]), instance: f.instance });
                }
                let now: Vec<Device> = devs.iter().map(|d| Device { id: d.id.clone(), name: d.name.clone() }).collect();
                if now != listed {
                    listed = now;
                    hub.publish("controllers", &serde_json::to_string(&listed).unwrap_or_default());
                }
            }
            for d in devs.iter_mut() {
                let mut st = State { pov: [u32::MAX; 4], buttons: [0; 128] };
                let read = unsafe {
                    let _ = d.device.Poll();
                    d.device.GetDeviceState(std::mem::size_of::<State>() as u32, &mut st as *mut _ as *mut _)
                };
                if read.is_err() {
                    // Lost (another program took it, or unplugged): acquired again, or dropped
                    // at the next look for devices.
                    let _ = unsafe { d.device.Acquire() };
                    continue;
                }
                let now = (st.pov, st.buttons);
                for b in edges(&d.id, &d.last, &now) {
                    seq += 1;
                    pressed(&hub, &config, &b, &d.name, seq);
                }
                d.last = now;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_presses() {
        assert_eq!(device_id(0xc24f_046d), "046d-c24f");
        assert_eq!(label("Podium", "joy:046d-c24f:b12"), "Podium button 12");
        assert_eq!(label("Box", "joy:1234-0001:pov1u"), "Box hat up");
        assert_eq!(label("Box", "joy:1234-0001:pov2l"), "Box hat 2 left");
        assert_eq!(pov_dir(u32::MAX), None);
        assert_eq!(pov_dir(0), Some('u'));
        assert_eq!(pov_dir(9000), Some('r'));
        assert_eq!(pov_dir(4500), None, "a diagonal");
        let mut before = ([u32::MAX; 4], [0u8; 128]);
        let mut now = before;
        now.1[2] = 0x80;
        now.0[0] = 18000;
        assert_eq!(edges("d", &before, &now), vec!["joy:d:b3".to_string(), "joy:d:pov1d".to_string()]);
        // Held: no new press.
        before = now;
        assert!(edges("d", &before, &now).is_empty());
    }

    #[test]
    fn a_press_runs_its_action() {
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        hub.set_command_sender(tx);
        let dir = std::env::temp_dir().join(format!("apex-ctl-{}", std::process::id()));
        let config = ConfigStore::load(&dir);
        config.update(|c| {
            c.hotkeys.buttons.insert("fuelAdd".into(), "joy:d:b3".into());
        });
        pressed(&hub, &config, "joy:d:b3", "Wheel", 1);
        assert!(matches!(rx.try_recv(), Ok(crate::hub::Command::Pit(a)) if a == "fuelAdd"));
        pressed(&hub, &config, "joy:d:b4", "Wheel", 2);
        assert!(rx.try_recv().is_err());
        assert!(hub.latest("controller").is_some_and(|m| m.contains("Wheel button 4")));
        let _ = std::fs::remove_dir_all(dir);
    }
}
