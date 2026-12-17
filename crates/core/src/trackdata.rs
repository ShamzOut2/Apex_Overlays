//! The app's own track data, made without any outside track database: the corners are the
//! turns iRacing's own track map numbers (their places on the lap), named from Apex
//! Overlays' own list (`data/corner-names.json`), and the named straights run between two of
//! them. Pit entry and exit are learned from the cars crossing them (`engine::pit`).

use crate::config::Corner;
use serde_json::Value;
use std::sync::OnceLock;

const NAMES: &str = include_str!("../../../data/corner-names.json");

/// Half the width of a single-turn corner, as a share of the lap (narrowed where turns are close).
const HALF: f32 = 0.006;

/// Names for one layout: (first turn, last turn, name) and (straight name, from turn, to turn).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    pub corners: Vec<(i32, i32, String)>,
    pub straights: Vec<(String, i32, i32)>,
}

fn list() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(NAMES).unwrap_or_default())
}

/// The words of a track's folder name without years: "spa 2024 up" → "spa up".
pub fn track_key(name: &str) -> String {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .map(|w| w.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The names for a layout (iRacing's TrackName), when the list has them for a map with this
/// many turns.
pub fn names_for(track_name: &str, turns: usize) -> Option<Names> {
    let tracks = list().get("tracks")?;
    let mut t = tracks.get(track_key(track_name))?;
    for _ in 0..3 {
        match t.get("same").and_then(|s| s.as_str()) {
            Some(other) => t = tracks.get(other)?,
            None => break,
        }
    }
    if t.get("turns").and_then(|n| n.as_u64()) != Some(turns as u64) {
        return None;
    }
    let corners = t
        .get("corners")
        .and_then(|c| c.as_object())
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| {
            let (a, b) = match k.split_once('-') {
                Some((a, b)) => (a.trim().parse().ok()?, b.trim().parse().ok()?),
                None => {
                    let n = k.trim().parse().ok()?;
                    (n, n)
                }
            };
            Some((a, b, v.as_str()?.to_string()))
        })
        .collect();
    let straights = t
        .get("straights")
        .and_then(|s| s.as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s.get("name")?.as_str()?.to_string(), s.get("from")?.as_i64()? as i32, s.get("to")?.as_i64()? as i32)))
        .collect();
    Some(Names { corners, straights })
}

/// The corners of a lap from the map's turns (`[number, lap fraction]`, the fractions where the
/// car really is): each turn a corner, or a run of turns one named corner ("Variante Ascari",
/// T8-10). A corner spans a little either side of its turns, never into its neighbours.
pub fn corners_from_turns(turns: &[[f32; 2]], names: Option<&Names>) -> Vec<Corner> {
    // Each turn by its key (10 for "10", 10.1 for "10a": see `svgmap::turn_key`).
    let mut t: Vec<(f32, f32)> = turns.iter().filter(|x| x[0] >= 1.0).map(|x| ((x[0] * 10.0).round() / 10.0, x[1].rem_euclid(1.0))).collect();
    t.sort_by(|a, b| a.0.total_cmp(&b.0));
    t.dedup_by(|a, b| a.0 == b.0);
    let whole = |k: f32| k.floor() as i32;
    let named = |k: f32| names.and_then(|ns| ns.corners.iter().find(|(a, b, _)| (*a..=*b).contains(&whole(k))));
    // Runs of turns that make one corner.
    let mut groups: Vec<Vec<(f32, f32)>> = vec![];
    for x in t {
        let same = groups.last().and_then(|g| g.last()).is_some_and(|l| named(l.0).is_some() && named(l.0) == named(x.0));
        if same {
            groups.last_mut().unwrap().push(x);
        } else {
            groups.push(vec![x]);
        }
    }
    let at = |g: &Vec<(f32, f32)>| g.iter().map(|x| x.1).fold((1.0f32, 0.0f32), |(a, b), p| (a.min(p), b.max(p)));
    let spans: Vec<(f32, f32)> = groups.iter().map(at).collect();
    let n = groups.len();
    groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let (a, b) = spans[i];
            // Half the gap to the corners either side, at most HALF.
            let gap = |x: f32, y: f32| (x - y).rem_euclid(1.0);
            let before = if n > 1 { gap(a, spans[(i + n - 1) % n].1) / 2.0 } else { HALF };
            let after = if n > 1 { gap(spans[(i + 1) % n].0, b) / 2.0 } else { HALF };
            let (first, last) = (g[0].0, g[g.len() - 1].0);
            Corner {
                name: named(first).map(|(_, _, s)| s.clone()).unwrap_or_default(),
                number: whole(first),
                last: if whole(last) > whole(first) { whole(last) } else { 0 },
                label: turn_label(first, last),
                start: (a - before.min(HALF)).rem_euclid(1.0),
                end: (b + after.min(HALF)).rem_euclid(1.0),
            }
        })
        .collect()
}

/// A corner's turn numbers as written, when one has a letter ("10a", "10a-10b", "11-11b");
/// empty otherwise (the numbers say it all).
pub fn turn_label(first: f32, last: f32) -> String {
    let lettered = |k: f32| k.fract().abs() > 0.01;
    if !lettered(first) && !lettered(last) {
        return String::new();
    }
    let (a, b) = (crate::svgmap::turn_text(first), crate::svgmap::turn_text(last));
    if (last - first).abs() < 0.01 {
        a
    } else {
        format!("{a}-{b}")
    }
}

/// The named straights of a layout, between the turns they run from and to.
pub fn straights(turns: &[[f32; 2]], names: Option<&Names>) -> Vec<Corner> {
    let Some(names) = names else { return vec![] };
    let at = |n: i32| turns.iter().find(|x| x[0].round() as i32 == n).map(|x| x[1].rem_euclid(1.0));
    names
        .straights
        .iter()
        .filter_map(|(name, from, to)| {
            let (a, b) = (at(*from)?, at(*to)?);
            Some(Corner { name: name.clone(), number: 0, last: 0, start: (a + HALF).rem_euclid(1.0), end: (b - HALF).rem_euclid(1.0), ..Default::default() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_for_a_layout_with_the_right_number_of_turns() {
        let n = names_for("spa 2024 up", 19).unwrap();
        assert!(n.corners.contains(&(1, 1, "La Source".into())));
        assert!(n.corners.contains(&(18, 19, "Bus Stop".into())));
        assert_eq!(n.straights, vec![("Kemmel Straight".into(), 3, 5)]);
        // The same names for another layout of it, through "same".
        assert_eq!(names_for("spa combined", 19), Some(n));
        // A version of the track numbered differently: no names.
        assert!(names_for("spa up", 20).is_none());
        assert!(names_for("nowhere gp", 10).is_none());
        // The whole list reads.
        let tracks = list()["tracks"].as_object().unwrap();
        for (k, v) in tracks {
            let turns =
                v.get("turns").or_else(|| tracks.get(v["same"].as_str().unwrap())?.get("turns")).and_then(|t| t.as_u64()).unwrap_or_else(|| panic!("{k}"));
            assert!(names_for(k, turns as usize).is_some_and(|n| !n.corners.is_empty()), "{k}");
        }
    }

    #[test]
    fn lettered_turns_keep_their_letters() {
        // Road Atlanta's built-in map: turns 1 to 9, then 10a and 10b (the esses' chicane), 11, 12.
        let outlines: serde_json::Value = serde_json::from_str(include_str!("../../../data/iracing-track-outlines.json")).unwrap();
        let m = crate::svgmap::bundled_outline(&outlines, 127, "Road Atlanta").unwrap();
        let keys: Vec<String> = m.turns.iter().map(|t| crate::svgmap::turn_text(t[0])).collect();
        assert!(keys.contains(&"10a".to_string()) && keys.contains(&"10b".to_string()), "{keys:?}");
        // In order round the lap.
        let mut by_place = m.turns.clone();
        by_place.sort_by(|a, b| a[1].total_cmp(&b[1]));
        let order: Vec<f32> = by_place.iter().map(|t| t[0]).collect();
        assert!(order.windows(2).filter(|w| w[1] < w[0]).count() <= 1, "{order:?}");
        let c = corners_from_turns(&m.turns, None);
        let labels: Vec<&str> = c.iter().map(|c| c.label.as_str()).filter(|l| !l.is_empty()).collect();
        assert_eq!(labels, vec!["10a", "10b"]);
        assert_eq!(turn_label(10.1, 10.2), "10a-10b");
        assert_eq!(turn_label(9.0, 11.0), "");
    }

    #[test]
    fn corners_from_the_map_turns() {
        // Monza: eleven turns, the chicanes and Ascari named as one corner each.
        let turns: Vec<[f32; 2]> =
            [0.08, 0.09, 0.2, 0.3, 0.31, 0.4, 0.45, 0.6, 0.61, 0.62, 0.85].iter().enumerate().map(|(i, p)| [(i + 1) as f32, *p]).collect();
        let names = names_for("monza full", 11);
        let c = corners_from_turns(&turns, names.as_ref());
        let got: Vec<(i32, i32, &str)> = c.iter().map(|c| (c.number, c.last, c.name.as_str())).collect();
        assert_eq!(
            got,
            vec![
                (1, 2, "Variante del Rettifilo"),
                (3, 0, "Curva Grande"),
                (4, 5, "Variante della Roggia"),
                (6, 0, "Lesmo 1"),
                (7, 0, "Lesmo 2"),
                (8, 10, "Variante Ascari"),
                (11, 0, "Parabolica")
            ]
        );
        // Spans round each, not into the next.
        assert!(c[0].start < 0.08 && c[0].end > 0.09 && c[0].end < 0.2);
        assert!(c.windows(2).all(|w| w[0].end <= w[1].start));
        // Unnamed track: each turn a numbered corner.
        let plain = corners_from_turns(&turns, None);
        assert_eq!(plain.len(), 11);
        assert!(plain.iter().all(|c| c.name.is_empty() && c.last == 0));
    }

    #[test]
    fn straights_between_turns() {
        let turns: Vec<[f32; 2]> = (1..=19).map(|n| [n as f32, n as f32 / 20.0]).collect();
        let s = straights(&turns, names_for("spa up", 19).as_ref());
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].name, "Kemmel Straight");
        assert!((s[0].start - 0.156).abs() < 1e-3 && (s[0].end - 0.244).abs() < 1e-3);
    }
}
