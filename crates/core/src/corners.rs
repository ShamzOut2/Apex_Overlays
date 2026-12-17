//! Corners on the lap: the shapes the track map and corner times use, numbering corners by
//! iRacing's own map, and fitting an official map drawn out of scale to the real lap. The
//! corners themselves come from the app's own track data (`trackdata`), or the player's own
//! list (Settings → Track map).

use crate::config::Corner;
use serde::{Deserialize, Serialize};

/// Track data given to the engine from outside it (the built-in simulator's track).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrackData {
    pub corners: Vec<Corner>,
    /// Named straights (number unused).
    pub straights: Vec<Corner>,
    pub pit_entry: Option<f32>,
    pub pit_exit: Option<f32>,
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
    // Each turn by its key (10 for "10", 10.1 for "10a": see `svgmap::turn_key`).
    let key = |t: &[f32; 2]| (t[0] * 10.0).round() / 10.0;
    let nums = |owner: &[Option<usize>], i: usize| -> Vec<f32> { turns.iter().zip(owner).filter(|(_, o)| **o == Some(i)).map(|(t, _)| key(t)).collect() };
    let lowest = |v: Vec<f32>| v.into_iter().min_by(f32::total_cmp);
    let highest = |v: Vec<f32>| v.into_iter().max_by(f32::total_cmp);
    // Corners in lap order, for the order check.
    let mut order: Vec<usize> = (0..corners.len()).collect();
    order.sort_by(|&a, &b| corners[a].start.total_cmp(&corners[b].start));
    for (k, &i) in order.iter().enumerate() {
        if !nums(&owner, i).is_empty() {
            continue;
        }
        // The numbers of the corners before and after it round the lap.
        let before = order[..k].iter().rev().find_map(|&j| highest(nums(&owner, j)));
        let after = order[k + 1..].iter().find_map(|&j| lowest(nums(&owner, j)));
        let pick = turns
            .iter()
            .enumerate()
            .filter(|(t, _)| owner[*t].is_none())
            .filter(|(_, t)| before.is_none_or(|b| key(t) > b) && after.is_none_or(|a| key(t) < a))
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
                // The same turn number (10a beside 10b) or the next one either way.
                let n = key(x).floor();
                (0..corners.len())
                    .filter(|&i| nums(&owner, i).iter().any(|&m| (m.floor() - n).abs() <= 1.0))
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
            match (lowest(n.clone()), highest(n)) {
                (Some(lo), Some(hi)) => Corner {
                    number: lo.floor() as i32,
                    last: if hi.floor() > lo.floor() { hi.floor() as i32 } else { 0 },
                    label: crate::trackdata::turn_label(lo, hi),
                    ..c.clone()
                },
                _ => c.clone(),
            }
        })
        .collect();
    let rest = turns
        .iter()
        .zip(&owner)
        .filter(|(_, o)| o.is_none())
        .map(|(t, _)| Corner {
            name: String::new(),
            number: key(t).floor() as i32,
            last: 0,
            label: crate::trackdata::turn_label(key(t), key(t)),
            start: t[1],
            end: t[1],
        })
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
        let pairs: Vec<(f32, f32)> = turns
            .iter()
            .filter_map(|t| {
                let c = corners.iter().find(|c| c.number == t[0] as i32 && c.number > 0)?;
                let span = (c.end - c.start).rem_euclid(1.0);
                Some(((c.start + span / 2.0).rem_euclid(1.0), t[1]))
            })
            .collect();
        Self::from_pairs(pairs)
    }

    /// From the official outline and an outline of the same track recorded by driving it (yours,
    /// or the shared library's), whose points are where the car really is round the lap: the
    /// drawing is turned, scaled and mirrored onto the recording, and each of its turns takes the
    /// lap fraction of the recorded point it lands on.
    pub fn from_outlines(official: &[[f32; 2]], recorded: &[[f32; 2]], turns: &[[f32; 2]]) -> Option<LapWarp> {
        let pairs =
            turns.iter().map(|t| t[1]).zip(real_places(official, recorded, &turns.iter().map(|t| t[1]).collect::<Vec<_>>())?).map(|(d, r)| (r, d)).collect();
        Self::from_pairs(pairs)
    }

    /// From `(real, drawing)` pairs (see `from`).
    fn from_pairs(mut pairs: Vec<(f32, f32)>) -> Option<LapWarp> {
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

/// A point of an outline (points by lap fraction) at lap fraction `f`.
fn point_at(pts: &[[f32; 2]], f: f32) -> [f32; 2] {
    let n = pts.len();
    let x = f.rem_euclid(1.0) * n as f32;
    let k = (x as usize) % n;
    let (a, b) = (pts[k], pts[(k + 1) % n]);
    let t = x - x.floor();
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// An outline centred on its middle and scaled to a mean radius of 1, both measured along its
/// length (so how its points are spaced along the lap makes no difference).
fn centred(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let n = pts.len();
    let segs: Vec<([f32; 2], f32)> = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt())
        })
        .collect();
    let total = segs.iter().map(|s| s.1).sum::<f32>().max(1e-9);
    let (cx, cy) = segs.iter().fold((0.0, 0.0), |(x, y), (m, l)| (x + m[0] * l / total, y + m[1] * l / total));
    let r = (segs.iter().map(|(m, l)| ((m[0] - cx).powi(2) + (m[1] - cy).powi(2)) * l).sum::<f32>() / total).sqrt().max(1e-6);
    pts.iter().map(|p| [(p[0] - cx) / r, (p[1] - cy) / r]).collect()
}

/// Where on the real lap (recorded outline) each place `at` of the drawing (official outline)
/// is: the drawing turned (and mirrored, if that fits better) onto the recording, each place
/// taking the lap fraction of the recorded point nearest it. None when the two do not match.
fn real_places(official: &[[f32; 2]], recorded: &[[f32; 2]], at: &[f32]) -> Option<Vec<f32>> {
    if official.len() < 50 || recorded.len() < 50 || at.is_empty() {
        return None;
    }
    let a = centred(official);
    let b = centred(recorded);
    let place = |p: [f32; 2], mirror: bool, ang: f32| {
        let x = if mirror { -p[0] } else { p[0] };
        let (s, c) = ang.sin_cos();
        [x * c - p[1] * s, x * s + p[1] * c]
    };
    let nearest =
        |q: [f32; 2]| b.iter().enumerate().map(|(j, p)| (j, (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2))).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
    let sample: Vec<[f32; 2]> = (0..60).map(|k| point_at(&a, k as f32 / 60.0)).collect();
    // Both begin at the start/finish line: the drawing's line must land on the recording's (a
    // shape that fits turned half round, or mirrored, is not the same lap).
    let line = |mirror: bool, ang: f32| {
        let q = place(a[0], mirror, ang);
        ((q[0] - b[0][0]).powi(2) + (q[1] - b[0][1]).powi(2)).sqrt()
    };
    let cost =
        |mirror: bool, ang: f32| sample.iter().map(|&p| nearest(place(p, mirror, ang)).1.sqrt()).sum::<f32>() / sample.len() as f32 + 0.5 * line(mirror, ang);
    let mut best = (f32::MAX, false, 0.0f32);
    for mirror in [false, true] {
        for k in 0..120 {
            let ang = k as f32 * std::f32::consts::TAU / 120.0;
            let c = cost(mirror, ang);
            if c < best.0 {
                best = (c, mirror, ang);
            }
        }
    }
    // Finer, round the best.
    let (_, mirror, around) = best;
    for k in -12..=12 {
        let ang = around + k as f32 * std::f32::consts::TAU / 120.0 / 12.0;
        let c = cost(mirror, ang);
        if c < best.0 {
            best = (c, mirror, ang);
        }
    }
    // The same track: the drawing lies on the recording (within a few % of the track's size),
    // line on line.
    if best.0 > 0.06 || line(best.1, best.2) > 0.1 {
        return None;
    }
    Some(at.iter().map(|&f| nearest(place(point_at(&a, f), best.1, best.2)).0 as f32 / b.len() as f32).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_drawn_out_of_scale_is_pinned_to_the_real_corners() {
        // A drawing out of scale along the lap (as Circuit of the Americas' is): where the corners
        // really are against where the drawing has them.
        let c = |n: i32, a: f32, b: f32| Corner { name: String::new(), number: n, last: 0, start: a, end: b, ..Default::default() };
        let corners = [c(1, 0.10, 0.14), c(3, 0.18, 0.22), c(7, 0.30, 0.33), c(11, 0.45, 0.50), c(12, 0.66, 0.70), c(20, 0.94, 0.98)];
        let turns = [[1.0, 0.09], [3.0, 0.17], [7.0, 0.27], [11.0, 0.43], [12.0, 0.62], [20.0, 0.92]];
        let w = LapWarp::from(&corners, &turns).unwrap();
        // Turn 12's real place (68%) is where the drawing has it (62%), and back.
        assert!((w.to_drawing(0.68) - 0.62).abs() < 1e-3);
        assert!((w.to_real(0.62) - 0.68).abs() < 1e-3);
        assert!((w.to_drawing(0.0)).abs() < 1e-6 && (w.to_drawing(0.9999) - 0.9999).abs() < 1e-2);
        // A drawing close to the corners is left alone.
        let near = [[1.0, 0.12], [3.0, 0.2], [7.0, 0.31], [11.0, 0.47], [12.0, 0.68], [20.0, 0.955]];
        assert!(LapWarp::from(&corners, &near).is_none());
    }

    #[test]
    fn a_recorded_lap_pins_an_out_of_scale_drawing() {
        // The real track: a bean shape, points at equal steps of the real lap.
        let shape = |a: f32| [a.cos() * (1.0 + 0.3 * (2.0 * a).cos()), 0.6 * a.sin() + 0.2 * (3.0 * a).sin()];
        let n = 500;
        let real: Vec<[f32; 2]> = (0..n).map(|i| shape(i as f32 / n as f32 * std::f32::consts::TAU)).collect();
        // The drawing: the same shape, mirrored, turned 37°, made bigger, moved, and drawn out of
        // scale along the lap (real fraction r at drawing fraction d(r)).
        let d_of = |r: f32| r + 0.04 * (std::f32::consts::TAU * r).sin();
        let (sn, cs) = 37f32.to_radians().sin_cos();
        let drawn = |r: f32| {
            let p = shape(r * std::f32::consts::TAU);
            let (x, y) = (-p[0] * 2.5, p[1] * 2.5);
            [x * cs - y * sn + 7.0, x * sn + y * cs - 3.0]
        };
        // Drawing points at equal drawing fractions: invert d(r) numerically.
        let official: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let d = i as f32 / n as f32;
                let mut r = d;
                for _ in 0..20 {
                    r -= d_of(r) - d;
                }
                drawn(r)
            })
            .collect();
        let real_at = [0.05f32, 0.18, 0.3, 0.45, 0.6, 0.72, 0.85, 0.95];
        let turns: Vec<[f32; 2]> = real_at.iter().enumerate().map(|(k, r)| [(k + 1) as f32, d_of(*r)]).collect();
        let w = LapWarp::from_outlines(&official, &real, &turns).expect("fitted");
        for (t, r) in turns.iter().zip(real_at) {
            assert!((w.to_real(t[1]) - r).abs() < 0.006, "turn {} at {} → {} (real {r})", t[0], t[1], w.to_real(t[1]));
        }
        // Another track entirely: no fit.
        let other: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [a.cos() * (1.0 + 0.5 * (5.0 * a).sin()), a.sin()]
            })
            .collect();
        assert!(LapWarp::from_outlines(&official, &other, &turns).is_none());
    }

    #[test]
    fn corners_take_the_official_turn_numbers() {
        let c = |name: &str, start: f32, end: f32| Corner { name: name.into(), number: 0, last: 0, start, end, ..Default::default() };
        // Your own list of corners (by name) against the turns iRacing's map numbers.
        let corners = [c("First", 0.04, 0.07), c("Second", 0.30, 0.33), c("Hill", 0.51, 0.55), c("Esses", 0.87, 0.92), c("Last", 0.96, 0.99)];
        let turns = [
            [1.0, 0.05],
            [4.0, 0.30],
            [5.0, 0.325],
            [11.0, 0.515],
            [12.0, 0.522],
            [13.0, 0.541],
            [14.0, 0.536],
            [20.0, 0.81],
            [21.0, 0.858],
            [22.0, 0.877],
            [23.0, 0.94],
        ];
        let (n, rest) = number_from_map(&corners, &turns);
        let got: Vec<(i32, i32)> = n.iter().map(|c| (c.number, c.last)).collect();
        // The last corner's label lands on the approach, but it is the turn left over after the esses.
        assert_eq!(got, vec![(1, 0), (4, 5), (11, 14), (21, 22), (23, 0)]);
        assert_eq!(rest.iter().map(|c| c.number).collect::<Vec<_>>(), vec![20]);
        // No official map: nothing changes.
        assert_eq!(number_from_map(&corners, &[]).0, corners.to_vec());
    }
}
