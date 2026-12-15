//! iRacing's own best lap and optimal lap for a car at a track, from the lap files it keeps
//! (Documents\iRacing\lapfiles\<track>\<customer id>_<car>.blap / .olap), for the delta bar:
//! the very lap iRacing's delta uses, with its time at every couple of metres.
//!
//! Format (read from the files; all little-endian): a fixed header with the car's folder name
//! at 0x4FE and the track's at 0x53E (64 bytes each, NUL-padded), the lap time (f32) at 0x5B4,
//! the number of sectors (u32) at 0x5B8; from 0x5C0 one 32-byte entry per sector (start and
//! end in metres, samples, metres per sample, two unused floats, the sector's time, a flag);
//! then 28-byte samples to the end of the file, each starting with the time (f32) into its
//! sector at that point, the samples evenly spaced through each sector.

use crate::garage61::{Reference, REF_STEPS};
use crate::hub::{Command, Hub};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const CAR_AT: usize = 0x4FE;
const TRACK_AT: usize = 0x53E;
const LAP_AT: usize = 0x5B4;
const SECTORS_AT: usize = 0x5B8;
const TABLE_AT: usize = 0x5C0;
const SECTOR_LEN: usize = 32;
const SAMPLE_LEN: usize = 28;

/// A lap from a lap file: the car and track it is for, its time, and the time at each point.
#[derive(Debug, Clone, PartialEq)]
pub struct LapFile {
    pub optimal: bool,
    pub car: String,
    pub track: String,
    pub lap_time: f32,
    /// The lap's length (metres).
    pub length: f32,
    /// (metres into the lap, seconds into the lap), in order.
    pub points: Vec<(f32, f32)>,
}

fn f32_at(b: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn text_at(b: &[u8], at: usize) -> Option<String> {
    let raw = b.get(at..at + 64)?;
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    std::str::from_utf8(&raw[..end]).ok().map(|s| s.trim().to_string())
}

/// Reads a .blap / .olap file; None for anything that does not hold together.
pub fn parse(b: &[u8]) -> Option<LapFile> {
    let optimal = match b.get(..4)? {
        b"BLAP" => false,
        b"OLAP" => true,
        _ => return None,
    };
    let lap_time = f32_at(b, LAP_AT)?;
    let sectors = u32_at(b, SECTORS_AT)? as usize;
    if !(1..=20).contains(&sectors) || !(5.0..3600.0).contains(&lap_time) {
        return None;
    }
    let mut points = vec![];
    let mut at = TABLE_AT + sectors * SECTOR_LEN;
    let mut elapsed = 0.0f32;
    let mut length = 0.0f32;
    for k in 0..sectors {
        let e = TABLE_AT + k * SECTOR_LEN;
        let (start, end, count, step, time) = (f32_at(b, e)?, f32_at(b, e + 4)?, u32_at(b, e + 8)? as usize, f32_at(b, e + 12)?, f32_at(b, e + 24)?);
        if !(end > start && count > 0 && count < 100_000 && step > 0.0 && time > 0.0) {
            return None;
        }
        for i in 0..count {
            let t = f32_at(b, at)?;
            points.push((start + i as f32 * step, elapsed + t));
            at += SAMPLE_LEN;
        }
        elapsed += time;
        length = end;
    }
    // The samples fill the file, and the sectors add up to the lap.
    if at != b.len() || (elapsed - lap_time).abs() > 0.05 || length <= 0.0 {
        return None;
    }
    points.push((length, lap_time));
    // Time only goes forward.
    for i in 1..points.len() {
        points[i].1 = points[i].1.max(points[i - 1].1);
    }
    Some(LapFile { optimal, car: text_at(b, CAR_AT)?, track: text_at(b, TRACK_AT)?, lap_time, length, points })
}

impl LapFile {
    /// As a reference lap for the delta: the time at each step of lap distance.
    pub fn reference(&self, driver: &str) -> Reference {
        let mut times = Vec::with_capacity(REF_STEPS + 1);
        let mut j = 0;
        for k in 0..=REF_STEPS {
            let d = self.length * k as f32 / REF_STEPS as f32;
            while j + 1 < self.points.len() - 1 && self.points[j + 1].0 < d {
                j += 1;
            }
            let (a, b) = (self.points[j], self.points[(j + 1).min(self.points.len() - 1)]);
            let t = if b.0 > a.0 { a.1 + (b.1 - a.1) * ((d - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { a.1 };
            times.push(t);
        }
        Reference {
            driver: driver.to_string(),
            lap_time: self.lap_time as f64,
            source: if self.optimal { "iracingOptimal" } else { "iracingFile" }.into(),
            times,
            ..Default::default()
        }
    }
}

/// Letters and digits only, lower case: "brandshatch\indy" and "brandshatch indy" match.
fn key(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase()
}

/// The Documents folder as Windows has it set (it can be moved: another drive, OneDrive, a
/// name in another language), from the registry; read once.
pub(crate) fn documents() -> Option<PathBuf> {
    static DOCS: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DOCS.get_or_init(|| {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const NO_WINDOW: u32 = 0x0800_0000;
            let out = std::process::Command::new("reg")
                .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders", "/v", "Personal"])
                .creation_flags(NO_WINDOW)
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&out.stdout);
            let line = text.lines().find(|l| l.trim_start().starts_with("Personal"))?;
            let value = line.split("REG_").nth(1)?.split_once(char::is_whitespace)?.1.trim();
            Some(PathBuf::from(expand(value)))
        }
        #[cfg(not(windows))]
        {
            None
        }
    })
    .clone()
}

/// "%USERPROFILE%\Documents" with the variables filled in.
#[cfg_attr(not(windows), allow(dead_code))]
fn expand(v: &str) -> String {
    let mut out = String::new();
    let mut rest = v;
    while let Some(a) = rest.find('%') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        match after.find('%') {
            Some(b) => {
                let name = &after[..b];
                out.push_str(&std::env::var(name).unwrap_or_else(|_| format!("%{name}%")));
                rest = &after[b + 1..];
            }
            None => {
                out.push_str(&rest[a..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Where iRacing keeps lap files: <Documents>\iRacing\lapfiles, with Documents wherever Windows
/// has it (and the usual places, in case).
pub fn roots() -> Vec<PathBuf> {
    let mut out = vec![];
    if let Some(d) = documents() {
        out.push(d.join("iRacing").join("lapfiles"));
    }
    for var in ["USERPROFILE", "HOME"] {
        if let Ok(home) = std::env::var(var) {
            out.push(Path::new(&home).join("Documents").join("iRacing").join("lapfiles"));
            out.push(Path::new(&home).join("OneDrive").join("Documents").join("iRacing").join("lapfiles"));
        }
    }
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Ok(od) = std::env::var(var) {
            out.push(Path::new(&od).join("Documents").join("iRacing").join("lapfiles"));
        }
    }
    out.retain(|p| p.is_dir());
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(std::fs::canonicalize(p).unwrap_or_else(|_| p.clone())));
    out
}

/// The car and track a lap file is for, from its header (the first bytes only).
fn header(path: &Path) -> Option<(String, String)> {
    use std::io::Read;
    let mut b = vec![0u8; TABLE_AT];
    std::fs::File::open(path).ok()?.read_exact(&mut b).ok()?;
    if &b[..4] != b"BLAP" && &b[..4] != b"OLAP" {
        return None;
    }
    Some((text_at(&b, CAR_AT)?, text_at(&b, TRACK_AT)?))
}

/// Every lap file under the lap files folders (the track folders, and a folder per layout,
/// through junctions and links; three levels deep at most, so a link loop ends), with when it
/// was last changed.
fn lap_files() -> Vec<(PathBuf, SystemTime)> {
    fn walk(dir: &Path, depth: u32, out: &mut Vec<(PathBuf, SystemTime)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            // Followed through links: a folder can be a junction or a symbolic link to one
            // elsewhere (another drive), which the entry's own details would not show as a
            // folder.
            let Ok(meta) = std::fs::metadata(&p) else { continue };
            if meta.is_dir() {
                if depth < 3 {
                    walk(&p, depth + 1, out);
                }
            } else if matches!(p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).as_deref(), Some("blap" | "olap")) {
                out.push((p, meta.modified().unwrap_or(SystemTime::UNIX_EPOCH)));
            }
        }
    }
    let mut out = vec![];
    for root in roots() {
        walk(&root, 0, &mut out);
    }
    out
}

/// A lap file and when it was last changed.
pub type Found = (PathBuf, SystemTime);

/// Your lap files for a car (its folder name, iRacing's CarPath) at a track (iRacing's
/// TrackName): the best lap and the optimal lap, with the time each was last changed. Matched
/// by the car and track written in each file (so however the folders are named), else by the
/// file and folder names. `user_id` picks yours when there are others' (0: any).
pub fn find(car: &str, track: &str, user_id: i64) -> (Option<Found>, Option<Found>) {
    /// Each file's car and track, read once per change of the file.
    type Headers = std::collections::HashMap<PathBuf, (SystemTime, Option<(String, String)>)>;
    static HEADERS: Mutex<Option<Headers>> = Mutex::new(None);
    let (car_k, track_k) = (key(car), key(track));
    let mut best: Option<Found> = None;
    let mut optimal: Option<Found> = None;
    let mut cache = HEADERS.lock().unwrap();
    let cache = cache.get_or_insert_with(Default::default);
    for (p, when) in lap_files() {
        let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        // A Garage 61 lap put here by the app (`ghost_file`): not yours.
        if name.starts_with(GHOST_PREFIX) {
            continue;
        }
        let (who, what) = name.split_once('_').unwrap_or(("", name.as_str()));
        if user_id > 0 && who.parse::<i64>().is_ok_and(|w| w != user_id) {
            continue;
        }
        let head = match cache.get(&p) {
            Some((t, h)) if *t == when => h.clone(),
            _ => {
                let h = header(&p);
                cache.insert(p.clone(), (when, h.clone()));
                h
            }
        };
        let by_content = head.as_ref().is_some_and(|(c, t)| key(c) == car_k && key(t) == track_k);
        let by_name = key(what) == car_k && p.parent().is_some_and(|d| key(&d.to_string_lossy()).ends_with(&track_k));
        if !by_content && !by_name {
            continue;
        }
        let slot = if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("olap")) { &mut optimal } else { &mut best };
        // Several (another copy, an older layout): the newest.
        if slot.as_ref().is_none_or(|(_, t)| when > *t) {
            *slot = Some((p, when));
        }
    }
    (best, optimal)
}

/// Lap files the app puts in from Garage 61 start with this (so they are told from yours).
pub const GHOST_PREFIX: &str = "G61-";

/// Where a Garage 61 ghost lap goes for a car (iRacing's car folder name) at a track (iRacing's
/// TrackName): the folder your lap files for the track are in (else lapfiles\<track>), named
/// "G61-<driver>_<car>.blap" so iRacing lists it with the car's laps. The ghost laps the app put
/// there before for the car are removed (one at a time).
pub fn ghost_file(car: &str, track: &str, driver: &str) -> Option<PathBuf> {
    if car.is_empty() || track.is_empty() {
        return None;
    }
    let track_k = key(track);
    let dir = lap_files()
        .into_iter()
        .filter_map(|(p, _)| {
            let d = p.parent()?.to_path_buf();
            let by_content = header(&p).is_some_and(|(_, t)| key(&t) == track_k);
            (by_content || key(&d.to_string_lossy()).ends_with(&track_k)).then_some(d)
        })
        .next()
        .or_else(|| roots().into_iter().next().map(|r| r.join(track)))
        .or_else(|| documents().map(|d| d.join("iRacing").join("lapfiles").join(track)))?;
    let safe = |s: &str| s.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-').collect::<String>().trim().to_string();
    let suffix = format!("_{}.", car.to_lowercase());
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.starts_with(&GHOST_PREFIX.to_lowercase()) && n.contains(&suffix) && (n.ends_with(".blap") || n.ends_with(".olap")) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let who = safe(driver);
    Some(dir.join(format!("{GHOST_PREFIX}{}_{car}.blap", if who.is_empty() { "Garage 61".into() } else { who })))
}

/// What the telemetry thread tells the reader: the car folder, iRacing's TrackName, your id.
pub type Wanted = Arc<Mutex<(String, String, i64)>>;

/// Watches your lap files for the car and track you are at (and reads them again when iRacing
/// saves a new best), handing them to the engine.
pub fn spawn(hub: Arc<Hub>, wanted: Wanted) {
    let _ = std::thread::Builder::new().name("lapfiles".into()).spawn(move || {
        type Stamp = ((String, String, i64), Option<SystemTime>, Option<SystemTime>);
        let mut last: Option<Stamp> = None;
        loop {
            std::thread::sleep(Duration::from_secs(10));
            let w = wanted.lock().unwrap().clone();
            if w.0.is_empty() || w.1.is_empty() {
                continue;
            }
            let (best, optimal) = find(&w.0, &w.1, w.2);
            let stamp = (w.clone(), best.as_ref().map(|b| b.1), optimal.as_ref().map(|o| o.1));
            if last.as_ref() == Some(&stamp) {
                continue;
            }
            last = Some(stamp);
            let read = |p: Option<(PathBuf, SystemTime)>| p.and_then(|(p, _)| std::fs::read(&p).ok()).and_then(|b| parse(&b));
            let (b, o) = (read(best), read(optimal));
            log::info!(
                "iRacing lap files for {} at {} (driver {}): best {:?}, optimal {:?}; looked in {:?}",
                w.0,
                w.1,
                w.2,
                b.as_ref().map(|l| l.lap_time),
                o.as_ref().map(|l| l.lap_time),
                roots()
            );
            hub.command(Command::SetIracingLaps(Box::new((b.map(|l| l.reference("iRacing best lap")), o.map(|l| l.reference("iRacing optimal lap"))))));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lap file built the way iRacing writes them: two sectors of 100 m and 50 m, 2 m apart.
    fn file(magic: &[u8; 4], t1: f32, t2: f32) -> Vec<u8> {
        let mut b = vec![0u8; TABLE_AT];
        b[..4].copy_from_slice(magic);
        b[CAR_AT..CAR_AT + 6].copy_from_slice(b"mycar1");
        b[TRACK_AT..TRACK_AT + 10].copy_from_slice(b"track\\full");
        b[LAP_AT..LAP_AT + 4].copy_from_slice(&(t1 + t2).to_le_bytes());
        b[SECTORS_AT..SECTORS_AT + 4].copy_from_slice(&2u32.to_le_bytes());
        for (start, end, time) in [(0.0f32, 100.0f32, t1), (100.0, 150.0, t2)] {
            let mut e = vec![];
            e.extend(start.to_le_bytes());
            e.extend(end.to_le_bytes());
            e.extend((((end - start) / 2.0) as u32).to_le_bytes());
            e.extend(2.0f32.to_le_bytes());
            e.extend([0u8; 8]);
            e.extend(time.to_le_bytes());
            e.extend(3u32.to_le_bytes());
            b.extend(e);
        }
        for (count, time) in [(50, t1), (25, t2)] {
            for i in 0..count {
                let mut s = (time * i as f32 / count as f32).to_le_bytes().to_vec();
                s.extend([0u8; 24]);
                b.extend(s);
            }
        }
        b
    }

    #[test]
    fn documents_folder_with_variables() {
        std::env::set_var("APEX_TEST_PROFILE", r"C:\Users\Max");
        assert_eq!(expand(r"%APEX_TEST_PROFILE%\OneDrive\Dokumente"), r"C:\Users\Max\OneDrive\Dokumente");
        assert_eq!(expand(r"D:\Docs"), r"D:\Docs");
        assert_eq!(expand(r"%NOT_SET_APEX%\x"), r"%NOT_SET_APEX%\x");
    }

    #[test]
    fn reads_a_lap_file() {
        let l = parse(&file(b"BLAP", 10.0, 6.0)).unwrap();
        assert_eq!((l.optimal, l.car.as_str(), l.track.as_str(), l.length), (false, "mycar1", "track\\full", 150.0));
        assert!((l.lap_time - 16.0).abs() < 1e-4);
        let r = l.reference("x");
        assert_eq!(r.times.len(), REF_STEPS + 1);
        // Halfway through the first sector (50 m, a third of the lap): 5 s.
        let third = r.times[REF_STEPS / 3];
        assert!((third - 5.0).abs() < 0.1, "{third}");
        assert!((r.times[REF_STEPS] - 16.0).abs() < 1e-3);
        assert!(parse(&file(b"OLAP", 9.0, 6.0)).unwrap().optimal);
        // Anything else: nothing.
        assert!(parse(b"BLAP and some").is_none());
        let mut cut = file(b"BLAP", 10.0, 6.0);
        cut.truncate(cut.len() - 5);
        assert!(parse(&cut).is_none());
        assert_eq!(key("brandshatch\\indy"), key("brandshatch indy"));
    }
}
