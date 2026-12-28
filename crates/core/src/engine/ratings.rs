//! Live estimates of iRating change, safety-rating change and league points.
//!
//! iRacing publishes neither formula. The iRating estimate is the widely used
//! community model (the "SOF iRating calculator" spreadsheet), which is usually
//! within a few points. The SR estimate follows iRacing's beginners' guide: the corners per
//! incident each licence class needs for 2.00, 3.00, 4.00 and 4.99 SR, and SR as an average
//! over your recent corners. It is close, not exact: iRacing does not publish the formula.

use crate::config::PointsConfig;
use std::f32::consts::LN_2;

const IR_DEFAULT: f32 = 1350.0;

fn chance(a: f32, b: f32) -> f32 {
    let k = 1600.0 / LN_2;
    let (ea, eb) = ((-a / k).exp(), (-b / k).exp());
    (1.0 - ea) * eb / ((1.0 - eb) * ea + (1.0 - ea) * eb)
}

/// Expected score of each driver against the whole group (same iRacing class).
pub fn expected_scores(irs: &[i32]) -> Vec<f32> {
    let r: Vec<f32> = irs.iter().map(|&i| if i > 0 { i as f32 } else { IR_DEFAULT }).collect();
    r.iter().map(|&a| r.iter().map(|&b| chance(a, b)).sum::<f32>() - 0.5).collect()
}

/// iRating change for finishing at `pos` (1-based) among `n` starters.
pub fn ir_change(n: usize, pos: usize, expected: f32) -> f32 {
    let (n, p) = (n as f32, pos as f32);
    let fudge = (n / 2.0 - p) / 100.0;
    (n - p - expected - fudge) * 200.0 / n
}

/// iRating changes for a whole class in finishing order (`expected[i]` and `started[i]` of the
/// driver finishing in position i + 1), as in the community calculator: every registered driver
/// counts towards the field size; drivers who never started share the starters' net change in
/// proportion to their expected score.
pub fn ir_changes(expected: &[f32], started: &[bool]) -> Vec<f32> {
    let n = expected.len() as f32;
    let starters = started.iter().filter(|s| **s).count() as f32;
    let non = n - starters;
    if starters == 0.0 {
        return vec![0.0; expected.len()];
    }
    let mut out: Vec<f32> = expected
        .iter()
        .zip(started)
        .enumerate()
        .map(|(i, (&e, &s))| {
            if !s {
                return 0.0;
            }
            let p = (i + 1) as f32;
            let fudge = ((n - non / 2.0) / 2.0 - p) / 100.0;
            (n - p - e - fudge) * 200.0 / starters
        })
        .collect();
    if non > 0.0 {
        let sum: f32 = out.iter().sum();
        let exp_non: Vec<f32> = expected.iter().zip(started).filter(|(_, s)| !**s).map(|(e, _)| *e).collect();
        let avg = exp_non.iter().sum::<f32>() / non;
        for (i, (&e, &s)) in expected.iter().zip(started).enumerate() {
            if !s && avg > 0.0 {
                out[i] = -sum / non * e / avg;
            }
        }
    }
    out
}

/// Corners per incident (CPI) that bring a licence class's safety rating to 2.00, 3.00, 4.00
/// and 4.99 (iRacing's beginners' guide, page 23). Each class needs half as many again as the
/// one below: an incident costs more the higher the licence.
fn cpi_table(class: char) -> [f32; 4] {
    match class.to_ascii_uppercase() {
        'R' => [7.5, 15.0, 22.5, 33.8],
        'D' => [11.25, 22.5, 33.8, 50.5],
        'C' => [16.9, 33.8, 50.5, 76.0],
        'B' => [25.25, 50.5, 76.0, 114.0],
        'A' => [38.0, 76.0, 114.0, 171.0],
        // Pro (and Pro/WC).
        _ => [57.0, 114.0, 171.0, 256.3],
    }
}

/// The safety rating a session at `cpi` corners per incident leads to, for a licence class:
/// between the guide's points as their ratios go (2.00 to 3.00 is double the CPI, each step
/// after half as many again), below 2.00 on the same slope, at most 4.99.
pub fn sr_for_cpi(class: char, cpi: f32) -> f32 {
    let [c2, c3, c4, c5] = cpi_table(class);
    if !cpi.is_finite() || cpi >= c5 {
        return 4.99;
    }
    let between = |from: f32, to: f32, at: f32, span: f32| at + span * (cpi.max(0.01) / from).ln() / (to / from).ln();
    let sr = if cpi >= c4 {
        between(c4, c5, 4.0, 0.99)
    } else if cpi >= c3 {
        between(c3, c4, 3.0, 1.0)
    } else {
        between(c2, c3, 2.0, 1.0)
    };
    sr.clamp(0.0, 4.99)
}

/// Corners your safety rating is averaged over: a session moves it towards the rating its CPI
/// leads to by its share of these (the guide's "last 2300 corners", about 10 to 15 races).
pub const SR_CORNERS: f32 = 2300.0;

/// The SR change this session so far: towards the rating the session's corners per incident
/// lead to, by the share of the averaged corners it has driven. `sr` is the rating now.
pub fn sr_change(class: char, sr: f32, corners: f32, incidents: i32) -> f32 {
    if corners <= 0.0 || sr <= 0.0 {
        return 0.0;
    }
    let cpi = if incidents > 0 { corners / incidents as f32 } else { f32::INFINITY };
    (sr_for_cpi(class, cpi) - sr) * (corners / SR_CORNERS).min(1.0)
}

/// Points for a finishing position (1-based) under a league points system.
pub fn points(cfg: &PointsConfig, pos: i32, fastest_lap: bool) -> Option<f32> {
    if cfg.table.is_empty() || pos <= 0 {
        return None;
    }
    let base = cfg.table.get(pos as usize - 1).copied().unwrap_or(cfg.default_points);
    Some(base + if fastest_lap { cfg.fastest_lap_bonus } else { 0.0 })
}

/// Pull a points table out of free text such as "25-18-15-12-10" or "1st 40, 2nd 35, 3rd 32".
pub fn parse_points_table(text: &str) -> Vec<f32> {
    let nums: Vec<f32> = text.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter_map(|t| t.parse::<f32>().ok()).collect();
    // Ordinal style: drop the position numbers (1, 2, 3 ...) that alternate with points.
    let ordinal = nums.len() >= 4 && nums.iter().step_by(2).enumerate().all(|(i, &v)| v == (i + 1) as f32);
    let v: Vec<f32> = if ordinal { nums.iter().skip(1).step_by(2).copied().collect() } else { nums };
    // A plausible table is non-increasing with at least three entries.
    let mut best: Vec<f32> = vec![];
    let mut cur: Vec<f32> = vec![];
    for x in v {
        if cur.last().is_some_and(|&l| x > l) {
            if cur.len() > best.len() {
                best = std::mem::take(&mut cur);
            }
            cur.clear();
        }
        cur.push(x);
    }
    if cur.len() > best.len() {
        best = cur;
    }
    if best.len() >= 3 {
        best
    } else {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irating_is_zero_sum_ish() {
        let irs = [3000, 2500, 2000, 1500, 1000];
        let e = expected_scores(&irs);
        let changes: Vec<f32> = (0..5).map(|i| ir_change(5, i + 1, e[i])).collect();
        assert!(changes[0] > 0.0 && changes[4] < 0.0, "{changes:?}");
        // Upset: lowest rated wins big.
        assert!(ir_change(5, 1, e[4]) > 100.0);
        assert!(changes.iter().sum::<f32>().abs() < 15.0, "{changes:?}");
        // Equal field: winner gains, last loses, roughly symmetric.
        let e = expected_scores(&[2000; 10]);
        assert!((ir_change(10, 1, e[0]) + ir_change(10, 10, e[9])).abs() < 10.0);
    }

    #[test]
    fn irating_for_a_whole_class() {
        // Equal 10-car field: winner about +89, last about -89, sums to ~0.
        let e = expected_scores(&[2000; 10]);
        let c = ir_changes(&e, &[true; 10]);
        assert!((c[0] - 89.2).abs() < 0.5 && (c[9] + 89.2).abs() < 0.5, "{c:?}");
        assert!(c.iter().sum::<f32>().abs() < 2.0);
        assert!(c.windows(2).all(|w| w[0] > w[1]));
        // Same as the single-driver formula when everyone starts.
        assert!((c[3] - ir_change(10, 4, e[3])).abs() < 1e-3);
        // A non-starter loses; field size counts them.
        let mut started = [true; 10];
        started[9] = false;
        let c = ir_changes(&e, &started);
        assert!(c[9] < 0.0 && c[0] > 80.0, "{c:?}");
    }

    #[test]
    fn safety_rating_from_the_guides_table() {
        // At the guide's points, the guide's ratings.
        for (class, cpis) in [('R', [7.5, 15.0, 22.5, 33.8]), ('C', [16.9, 33.8, 50.5, 76.0]), ('A', [38.0, 76.0, 114.0, 171.0])] {
            for (cpi, sr) in cpis.into_iter().zip([2.0, 3.0, 4.0, 4.99]) {
                assert!((sr_for_cpi(class, cpi) - sr).abs() < 0.01, "{class} {cpi}: {}", sr_for_cpi(class, cpi));
            }
        }
        // The same corners per incident is worth less the higher the licence.
        assert!(sr_for_cpi('D', 30.0) > sr_for_cpi('B', 30.0));
        // A clean 180-corner race at C 3.00: up, by its share of the 2300 corners.
        let clean = sr_change('C', 3.0, 180.0, 0);
        assert!((clean - (4.99 - 3.0) * 180.0 / 2300.0).abs() < 0.001, "{clean}");
        // Just holding 3.00 at C (33.8 corners per incident): no change.
        assert!(sr_change('C', 3.0, 169.0, 5).abs() < 0.01);
        // 8x in 240 corners at B 3.00 (30 per incident): down.
        assert!(sr_change('B', 3.0, 240.0, 8) < -0.05);
        // Early on, little either way; no licence (another game): nothing.
        assert!(sr_change('B', 3.0, 12.0, 0) < 0.02);
        assert_eq!(sr_change('B', 0.0, 200.0, 1), 0.0);
    }

    #[test]
    fn points_tables() {
        assert_eq!(parse_points_table("F1 style: 25-18-15-12-10-8-6-4-2-1"), vec![25., 18., 15., 12., 10., 8., 6., 4., 2., 1.]);
        assert_eq!(parse_points_table("1st 40, 2nd 35, 3rd 32, 4th 30"), vec![40., 35., 32., 30.]);
        assert!(parse_points_table("Season 2026 rules").is_empty());
        let cfg = PointsConfig { table: vec![25.0, 18.0], default_points: 1.0, fastest_lap_bonus: 1.0, ..Default::default() };
        assert_eq!(points(&cfg, 1, true), Some(26.0));
        assert_eq!(points(&cfg, 5, false), Some(1.0));
    }
}
