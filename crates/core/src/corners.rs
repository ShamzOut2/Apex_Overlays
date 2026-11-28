//! Track data for the track map — corner names / turn numbers, straights, pit entry and
//! exit — downloaded from the community Lovely Track Data project
//! (https://github.com/Lovely-Sim-Racing/lovely-track-data, CC BY-NC-SA 4.0) and cached per
//! TrackID. Users can override the corners in Settings → Track map.

use crate::config::Corner;
use crate::hub::{Command, Hub};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const BASE: &str = "https://raw.githubusercontent.com/Lovely-Sim-Racing/lovely-track-data/main/data/";

/// Everything the track map uses from a Lovely track file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrackData {
    pub corners: Vec<Corner>,
    /// Named straights (number unused).
    pub straights: Vec<Corner>,
    pub pit_entry: Option<f32>,
    pub pit_exit: Option<f32>,
}

pub fn parse_track(v: &Value) -> TrackData {
    let frac = |k: &str| v.get(k).and_then(|x| x.as_f64()).map(|x| x as f32).filter(|x| (0.0..=1.0).contains(x));
    let straights = v
        .get("straight")
        .and_then(|t| t.as_array())
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let start = t.get("start")?.as_f64()? as f32;
            let end = t.get("end").and_then(|e| e.as_f64()).map(|e| e as f32).unwrap_or(start);
            let name = t.get("name").and_then(|n| n.as_str()).unwrap_or("").trim().to_string();
            (!name.is_empty()).then_some(Corner { name, number: 0, last: 0, start: start.clamp(0.0, 1.0), end: end.clamp(0.0, 1.0) })
        })
        .collect();
    TrackData { corners: parse_lovely(v), straights, pit_entry: frac("pitentry"), pit_exit: frac("pitexit") }
}

/// Turn list from a Lovely track file.
pub fn parse_lovely(v: &Value) -> Vec<Corner> {
    let turns = v.get("turn").and_then(|t| t.as_array()).cloned().unwrap_or_default();
    turns
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let start = t.get("start")?.as_f64()? as f32;
            let end = t.get("end").and_then(|e| e.as_f64()).map(|e| e as f32).unwrap_or(start);
            let name = t.get("name").and_then(|n| n.as_str()).unwrap_or("").trim().to_string();
            // "Turn 3" / "T3" are just numbers.
            let lower = name.to_ascii_lowercase();
            let bare = lower
                .strip_prefix("turn")
                .or_else(|| lower.strip_prefix('t'))
                .map(str::trim)
                .filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()));
            let name = bare.map(String::from).unwrap_or(name);
            let digits: String = name.chars().filter(|c| c.is_ascii_digit()).collect();
            let number = t
                .get("number")
                .and_then(|n| n.as_i64())
                .map(|n| n as i32)
                .or_else(|| (name.len() <= 4 && !digits.is_empty()).then(|| digits.parse().ok()).flatten());
            let name = if name.len() <= 4 && !digits.is_empty() { String::new() } else { name };
            // A named corner without a number of its own gets none (0): the list is of named
            // corners, not of every turn, so counting them gives the wrong turn numbers (Spa's
            // Bus Stop would be "T15", not 18–19). The map shows its name instead. Only a corner
            // with neither is numbered by its place in the list.
            let number = number.unwrap_or(if name.is_empty() { i as i32 + 1 } else { 0 });
            Some(Corner { name, number, last: 0, start: start.clamp(0.0, 1.0), end: end.clamp(0.0, 1.0) })
        })
        .collect()
}

/// Distance between two lap fractions, either way round the lap.
fn lap_gap(a: f32, b: f32) -> f32 {
    let d = (a - b).abs().rem_euclid(1.0);
    d.min(1.0 - d)
}

/// How far a lap fraction is outside a corner (0 inside it), either way round the lap.
fn outside(c: &Corner, pct: f32) -> f32 {
    let inside = if c.start <= c.end { (c.start..=c.end).contains(&pct) } else { pct >= c.start || pct <= c.end };
    if inside {
        0.0
    } else {
        lap_gap(pct, c.start).min(lap_gap(pct, c.end))
    }
}

/// The corners numbered as iRacing's own map numbers its turns (`turns`: `[number, lap
/// fraction]` from the official map), plus the turns no corner covers, number only.
///
/// A turn goes to the corner it falls in (or just beside); a corner left without one takes
/// the nearest turn left over that still fits the order of the numbers round the lap (a label
/// drawn out beside a hairpin can land on the approach). A corner with several turns is
/// numbered from the first to the last (Skyline, T11–14), and a turn just beside a corner
/// whose numbers it continues joins it. Corners with no turn keep the
/// number they had.
pub fn number_from_map(corners: &[Corner], turns: &[[f32; 2]]) -> (Vec<Corner>, Vec<Corner>) {
    const NEAR: f32 = 0.008;
    const REACH: f32 = 0.035;
    let mut owner: Vec<Option<usize>> = turns
        .iter()
        .map(|t| corners.iter().enumerate().map(|(i, c)| (i, outside(c, t[1]))).filter(|(_, d)| *d <= NEAR).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i))
        .collect();
    let nums = |owner: &[Option<usize>], i: usize| -> Vec<u32> { turns.iter().zip(owner).filter(|(_, o)| **o == Some(i)).map(|(t, _)| t[0] as u32).collect() };
    // Corners in lap order, for the order check.
    let mut order: Vec<usize> = (0..corners.len()).collect();
    order.sort_by(|&a, &b| corners[a].start.total_cmp(&corners[b].start));
    for (k, &i) in order.iter().enumerate() {
        if !nums(&owner, i).is_empty() {
            continue;
        }
        // The numbers of the corners before and after it round the lap.
        let before = order[..k].iter().rev().find_map(|&j| nums(&owner, j).into_iter().max());
        let after = order[k + 1..].iter().find_map(|&j| nums(&owner, j).into_iter().min());
        let pick = turns
            .iter()
            .enumerate()
            .filter(|(t, _)| owner[*t].is_none())
            .filter(|(_, t)| before.is_none_or(|b| t[0] as u32 > b) && after.is_none_or(|a| (t[0] as u32) < a))
            .map(|(t, x)| (t, outside(&corners[i], x[1])))
            .filter(|(_, d)| *d <= REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((t, _)) = pick {
            owner[t] = Some(i);
        }
    }
    // A turn left over just beside a corner whose numbers it continues joins it (T21 drawn
    // a little before the Chase, which has T22).
    loop {
        let join = turns
            .iter()
            .enumerate()
            .filter(|(t, _)| owner[*t].is_none())
            .filter_map(|(t, x)| {
                let n = x[0] as u32;
                (0..corners.len())
                    .filter(|&i| nums(&owner, i).iter().any(|&m| m + 1 == n || m == n + 1))
                    .map(|i| (i, outside(&corners[i], x[1])))
                    .filter(|(_, d)| *d <= REACH)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, d)| (t, i, d))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((t, i, _)) = join else { break };
        owner[t] = Some(i);
    }
    let numbered = corners
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let n = nums(&owner, i);
            match (n.iter().min(), n.iter().max()) {
                (Some(&lo), Some(&hi)) => Corner { number: lo as i32, last: if hi > lo { hi as i32 } else { 0 }, ..c.clone() },
                _ => c.clone(),
            }
        })
        .collect();
    let rest = turns
        .iter()
        .zip(&owner)
        .filter(|(_, o)| o.is_none())
        .map(|(t, _)| Corner { name: String::new(), number: t[0] as i32, last: 0, start: t[1], end: t[1] })
        .collect();
    (numbered, rest)
}

/// How far round the lap iRacing's map drawing puts each point, against where it really is.
/// Some official maps are not drawn to scale along the lap (Circuit of the Americas: turn 1 at
/// 8.5% of the drawing, 12% of the real lap), so a car shown by its lap distance runs ahead of
/// itself on the straights. The real places of the corners (from the corner data) pin the
/// drawing back: `(real, drawing)` lap fractions, from 0 to 1, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct LapWarp(Vec<(f32, f32)>);

impl LapWarp {
    /// The pairs of corners numbered in both (the corner data's own numbers and the turn numbers
    /// on the map), when the drawing is clearly out (half the corners more than 1.5% of the lap
    /// away, six corners at least); None when it is close enough as it is, or too few corners say.
    pub fn from(corners: &[Corner], turns: &[[f32; 2]]) -> Option<LapWarp> {
        let mut pairs: Vec<(f32, f32)> = turns
            .iter()
            .filter_map(|t| {
                let c = corners.iter().find(|c| c.number == t[0] as i32 && c.number > 0)?;
                let span = (c.end - c.start).rem_euclid(1.0);
                Some(((c.start + span / 2.0).rem_euclid(1.0), t[1]))
            })
            .collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Keep them in order on both: a pair out of step with the rest is left out.
        let mut kept: Vec<(f32, f32)> = vec![];
        for p in pairs {
            if kept.last().is_none_or(|l| p.1 > l.1 && p.0 > l.0) {
                kept.push(p);
            }
        }
        // Enough corners agreeing that it is the drawing that is out, not the corner data.
        if kept.len() < 6 {
            return None;
        }
        let mut off: Vec<f32> = kept.iter().map(|(r, s)| (r - s).abs()).collect();
        off.sort_by(f32::total_cmp);
        if off[off.len() / 2] < 0.015 {
            return None;
        }
        let mut pts = vec![(0.0, 0.0)];
        pts.extend(kept);
        pts.push((1.0, 1.0));
        Some(LapWarp(pts))
    }

    fn map(pts: &[(f32, f32)], x: f32, from_real: bool) -> f32 {
        let x = x.rem_euclid(1.0);
        let key = |p: &(f32, f32)| if from_real { p.0 } else { p.1 };
        let val = |p: &(f32, f32)| if from_real { p.1 } else { p.0 };
        let k = pts.partition_point(|p| key(p) <= x).clamp(1, pts.len() - 1);
        let (a, b) = (&pts[k - 1], &pts[k]);
        let span = key(b) - key(a);
        let t = if span > 0.0 { (x - key(a)) / span } else { 0.0 };
        val(a) + (val(b) - val(a)) * t
    }

    /// Where a real lap fraction is on the drawing.
    pub fn to_drawing(&self, real: f32) -> f32 {
        Self::map(&self.0, real, true)
    }

    /// The real lap fraction of a point of the drawing.
    pub fn to_real(&self, drawing: f32) -> f32 {
        Self::map(&self.0, drawing, false)
    }
}

/// Words and numbers of a track name ("charlotte 2025 roval2019" → charlotte, roval / 2025, 2019).
fn tokens(s: &str) -> (Vec<String>, Vec<String>) {
    let (mut words, mut nums) = (vec![], vec![]);
    let mut cur = String::new();
    let flush = |cur: &mut String, words: &mut Vec<String>, nums: &mut Vec<String>| {
        if !cur.is_empty() {
            if cur.chars().all(|c| c.is_ascii_digit()) {
                nums.push(std::mem::take(cur))
            } else {
                words.push(std::mem::take(cur))
            }
        }
    };
    for c in s.to_lowercase().chars() {
        if !c.is_ascii_alphanumeric() || cur.chars().last().is_some_and(|p| p.is_ascii_digit() != c.is_ascii_digit()) {
            flush(&mut cur, &mut words, &mut nums);
        }
        if c.is_ascii_alphanumeric() {
            cur.push(c);
        }
    }
    flush(&mut cur, &mut words, &mut nums);
    (words, nums)
}

/// Lovely file path for an iRacing track (its `TrackName`, e.g. "spa combined"). iRacing adds
/// years to names as tracks are updated ("charlotte 2025 roval2019" vs Lovely's
/// "charlotte 2018 2019 roval"), so when there is no exact match the entry with the same words
/// and the most years in common is used.
fn find_path(manifest: &Value, track_name: &str) -> Option<String> {
    let list = manifest.pointer("/tracks/iracing")?.as_array()?;
    let clean = |s: &str| s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>();
    let id = |t: &Value| t.get("trackId").and_then(|i| i.as_str()).unwrap_or("").to_string();
    let path = |t: &Value| t.get("path").and_then(|p| p.as_str()).map(String::from);
    let want = clean(track_name);
    if let Some(t) = list.iter().find(|t| clean(&id(t)) == want) {
        return path(t);
    }
    let (words, nums) = tokens(track_name);
    let mut sorted = words.clone();
    sorted.sort();
    list.iter()
        .filter_map(|t| {
            let (w, n) = tokens(&id(t));
            let mut w2 = w.clone();
            w2.sort();
            (w2 == sorted && !w.is_empty()).then(|| (n.iter().filter(|x| nums.contains(x)).count() as i32 * 10 - n.len() as i32, t))
        })
        .max_by_key(|(score, _)| *score)
        .and_then(|(_, t)| path(t))
}

pub fn spawn(hub: Arc<Hub>, data_dir: PathBuf, track: Arc<Mutex<(i64, String)>>) {
    std::thread::Builder::new()
        .name("corners".into())
        .spawn(move || {
            let dir = data_dir.join("corners");
            let agent = crate::net::agent();
            let mut manifest: Option<Value> = None;
            let mut done: Option<i64> = None;
            let mut retry_at = Instant::now();
            loop {
                std::thread::sleep(Duration::from_secs(2));
                let (id, name) = track.lock().unwrap().clone();
                if id == 0 || done == Some(id) {
                    continue;
                }
                // v3: corners known only by name no longer get numbers from their place in the list.
                let cache = dir.join(format!("{id}.v3.json"));
                if let Some(data) = std::fs::read_to_string(&cache).ok().and_then(|s| serde_json::from_str::<TrackData>(&s).ok()) {
                    hub.command(Command::SetTrackData { track_id: id, data, source: "lovely" });
                    done = Some(id);
                    continue;
                }
                if Instant::now() < retry_at {
                    continue;
                }
                if manifest.is_none() {
                    manifest = agent.get(&format!("{BASE}manifest.json")).call().ok().and_then(|r| r.into_json().ok());
                }
                let Some(m) = &manifest else {
                    retry_at = Instant::now() + Duration::from_secs(600);
                    continue;
                };
                let Some(path) = find_path(m, &name) else {
                    log::info!("no Lovely track data for {name}");
                    done = Some(id);
                    continue;
                };
                match agent.get(&format!("{BASE}{path}")).call().ok().and_then(|r| r.into_json::<Value>().ok()) {
                    Some(v) => {
                        let data = parse_track(&v);
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&cache, serde_json::to_string(&data).unwrap_or_default());
                        hub.command(Command::SetTrackData { track_id: id, data, source: "lovely" });
                        done = Some(id);
                    }
                    None => retry_at = Instant::now() + Duration::from_secs(600),
                }
            }
        })
        .expect("spawn corners thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_drawn_out_of_scale_is_pinned_to_the_real_corners() {
        // Circuit of the Americas: iRacing's drawing against the corner data.
        let c = |n: i32, a: f32, b: f32| Corner { name: String::new(), number: n, last: 0, start: a, end: b };
        let corners = [c(1, 0.105, 0.14), c(3, 0.185, 0.22), c(7, 0.298, 0.328), c(11, 0.44, 0.5), c(12, 0.66, 0.708), c(20, 0.945, 0.99)];
        let turns = [[1.0, 0.085], [3.0, 0.165], [7.0, 0.268], [11.0, 0.43], [12.0, 0.619], [20.0, 0.914]];
        let w = LapWarp::from(&corners, &turns).unwrap();
        // Turn 12's real place (68.4%) is where the drawing has it (61.9%), and back.
        assert!((w.to_drawing(0.684) - 0.619).abs() < 1e-3);
        assert!((w.to_real(0.619) - 0.684).abs() < 1e-3);
        assert!((w.to_drawing(0.0)).abs() < 1e-6 && (w.to_drawing(0.9999) - 0.9999).abs() < 1e-2);
        // A drawing close to the corner data is left alone.
        let near = [[1.0, 0.12], [3.0, 0.2], [7.0, 0.31], [11.0, 0.47], [12.0, 0.68], [20.0, 0.965]];
        assert!(LapWarp::from(&corners, &near).is_none());
    }

    #[test]
    fn corners_take_the_official_turn_numbers() {
        let c = |name: &str, start: f32, end: f32| Corner { name: name.into(), number: 0, last: 0, start, end };
        // Bathurst, from Lovely Track Data and iRacing's map.
        let corners = [
            c("Hell Corner", 0.046, 0.075),
            c("The Cutting", 0.3, 0.33),
            c("Skyline", 0.517, 0.55),
            c("The Chase", 0.87, 0.926),
            c("Murray's Corner", 0.965, 0.993),
        ];
        let turns = [
            [1.0, 0.0502],
            [4.0, 0.3000],
            [5.0, 0.3257],
            [11.0, 0.5160],
            [12.0, 0.5224],
            [13.0, 0.5413],
            [14.0, 0.5367],
            [20.0, 0.8142],
            [21.0, 0.8589],
            [22.0, 0.8777],
            [23.0, 0.9395],
        ];
        let (n, rest) = number_from_map(&corners, &turns);
        let got: Vec<(i32, i32)> = n.iter().map(|c| (c.number, c.last)).collect();
        // Murray's label lands on the approach, but it is the turn left over after the Chase.
        assert_eq!(got, vec![(1, 0), (4, 5), (11, 14), (21, 22), (23, 0)]);
        assert_eq!(rest.iter().map(|c| c.number).collect::<Vec<_>>(), vec![20]);
        // No official map: nothing changes.
        assert_eq!(number_from_map(&corners, &[]).0, corners.to_vec());
    }
    use serde_json::json;

    #[test]
    fn parses_turns() {
        let v = json!({"turn": [
            {"start": 0.05, "end": 0.08, "name": "T1"},
            {"start": 0.1, "end": 0.12, "name": "Eau Rouge", "number": 2},
            {"start": 0.2, "end": 0.25, "name": "Kemmel"}
        ]});
        let c = parse_lovely(&v);
        assert_eq!(c[0], Corner { name: "".into(), number: 1, last: 0, start: 0.05, end: 0.08 });
        assert_eq!(c[1].name, "Eau Rouge");
        assert_eq!(c[1].number, 2);
        // Named without a number: no number made up from its place in the list.
        assert_eq!((c[2].number, c[2].name.as_str()), (0, "Kemmel"));
    }

    #[test]
    fn finds_track_in_manifest() {
        let m = json!({"tracks": {"iracing": [{"trackId": "spa combined", "path": "iracing/spa-combined.json"}]}});
        assert_eq!(find_path(&m, "spa combined").as_deref(), Some("iracing/spa-combined.json"));
        assert_eq!(find_path(&m, "monza full"), None);
        let m = json!({"tracks": {"iracing": [
            {"trackId": "charlotte 2018 2019 roval", "path": "iracing/charlotte-2018-2019-roval.json"},
            {"trackId": "charlotte oval", "path": "x"},
            {"trackId": "lemans full", "path": "lm"}
        ]}});
        assert_eq!(find_path(&m, "charlotte 2025 roval2019").as_deref(), Some("iracing/charlotte-2018-2019-roval.json"));
        assert_eq!(find_path(&m, "lemans nochicane"), None);
    }

    #[test]
    fn parses_straights_and_pits() {
        let v = json!({"pitentry": 0.91, "pitexit": 0.11, "turn": [{"start": 0.03, "end": 0.08, "name": "Turn 1"}],
            "straight": [{"start": 0.5, "end": 0.6, "name": "Mulsanne"}]});
        let d = parse_track(&v);
        assert_eq!((d.pit_entry, d.pit_exit), (Some(0.91), Some(0.11)));
        assert_eq!(d.straights[0].name, "Mulsanne");
        assert_eq!((d.corners[0].number, d.corners[0].name.as_str()), (1, ""));
    }
}
