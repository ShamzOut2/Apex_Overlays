//! The SimHub race dashboard's track map: the outline drawn as one smooth line in the colour of
//! each sector (your best, the lap under way, the rest), and the start line, as a picture the
//! dashboard shows from a file (it reloads it when it changes).

use std::path::PathBuf;

/// The outline's points (in lap order, a loop) scaled into their own box: each x and y 0..1
/// across it, and the box's width over its height. None with too few points.
pub fn fit(pts: &[[f32; 2]]) -> Option<(f32, Vec<[f32; 2]>)> {
    if pts.len() < 10 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    let (w, h) = ((x1 - x0).max(1e-6), (y1 - y0).max(1e-6));
    Some((w / h, pts.iter().map(|p| [(p[0] - x0) / w, (p[1] - y0) / h]).collect()))
}

/// The picture's largest size, and the room round the line (px).
const MAX_W: f32 = 484.0;
const MAX_H: f32 = 356.0;
const PAD: f32 = 12.0;
const LINE: f32 = 9.0;

#[derive(Debug, Default)]
pub struct DashMap {
    dir: Option<PathBuf>,
    key: u64,
    n: u32,
    /// The picture written last, its width over its height, and the room round the outline as
    /// a share of its width and height.
    pub path: Option<PathBuf>,
    pub aspect: f32,
    pub pad: [f32; 2],
}

impl DashMap {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self { dir, ..Default::default() }
    }

    /// The folder the dashboard's pictures are written to.
    pub fn dir(&self) -> Option<&std::path::Path> {
        self.dir.as_deref()
    }

    /// Draws the picture again when the outline or a sector's colour changed. `pts` fitted
    /// (see `fit`), `aspect` theirs, `color(i)` the colour at point `i`.
    pub fn update(&mut self, pts: &[[f32; 2]], aspect: f32, color: &dyn Fn(usize) -> [u8; 3]) {
        let Some(dir) = &self.dir else { return };
        if pts.len() < 10 {
            return;
        }
        let colors: Vec<[u8; 3]> = (0..pts.len()).map(color).collect();
        let mut key: u64 = 1469598103934665603;
        let mut mix = |v: u64| key = (key ^ v).wrapping_mul(1099511628211);
        mix(pts.len() as u64);
        for (p, c) in pts.iter().zip(&colors).step_by(1) {
            mix(((p[0] * 1e4) as u64) << 20 | (p[1] * 1e4) as u64);
            mix(u64::from(c[0]) << 16 | u64::from(c[1]) << 8 | u64::from(c[2]));
        }
        if key == self.key && self.path.is_some() {
            return;
        }
        self.key = key;
        // The size: the outline as big as fits, the room round it.
        let (iw, ih) = (MAX_W - 2.0 * PAD, MAX_H - 2.0 * PAD);
        let (tw, th) = if aspect > iw / ih { (iw, iw / aspect) } else { (ih * aspect, ih) };
        let (w, h) = ((tw + 2.0 * PAD).round() as u32, (th + 2.0 * PAD).round() as u32);
        let at = |p: [f32; 2]| [PAD + p[0] * tw, PAD + p[1] * th];
        let mut img = Canvas::new(w, h);
        let n = pts.len();
        for i in 0..n {
            let c = colors[i];
            img.line(at(pts[i]), at(pts[(i + 1) % n]), LINE, c);
        }
        // The start line, across the track at the first point.
        let (a, b) = (at(pts[n - 1]), at(pts[1]));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (nx, ny) = (-dy / l * 11.0, dx / l * 11.0);
        let s = at(pts[0]);
        img.line([s[0] - nx, s[1] - ny], [s[0] + nx, s[1] + ny], 4.0, [255, 255, 255]);
        let Some(png) = img.png() else { return };
        // A new name each time, written whole: the dashboard never reads half a picture.
        self.n = self.n.wrapping_add(1);
        let _ = std::fs::create_dir_all(dir);
        let path = dir.join(format!("trackmap-{}.png", self.n % 2));
        let tmp = dir.join("trackmap.tmp");
        if std::fs::write(&tmp, png).is_ok() && std::fs::rename(&tmp, &path).is_ok() {
            self.path = Some(path);
            self.aspect = w as f32 / h as f32;
            self.pad = [PAD / w as f32, PAD / h as f32];
        }
    }
}

/// Your row's highlight in the standings and relative boxes (the accent fading out to the
/// right), with slanted holes the number badge shows through: the badge alone, or the badge and
/// its secondary class tab. One picture per box, row background and badge, redrawn when the
/// accent changes: `me-<std|rel>-<panel|stripe>-<1|2>.png`.
pub fn me_rows(dir: &std::path::Path, accent: [u8; 3]) -> std::io::Result<()> {
    // The row (dashboard px) and the badge's left in it, per box (see racemain::row_bg).
    const ROW_W: f32 = 386.0;
    const ROW_H: f32 = 24.0;
    const K: f32 = 2.0;
    std::fs::create_dir_all(dir)?;
    for (table, bx) in [("std", 34.0_f32), ("rel", 44.0)] {
        for (over, bg) in [("panel", [18u8, 19, 24]), ("stripe", [22, 24, 29])] {
            for tab in [false, true] {
                // The holes: parallelograms leaning 4 over the badge's 18 (from 3 px down).
                let polys: Vec<[[f32; 2]; 4]> = if tab {
                    vec![[[4.0, 0.0], [26.0, 0.0], [22.0, 18.0], [0.0, 18.0]], [[30.0, 0.0], [36.0, 0.0], [32.0, 18.0], [26.0, 18.0]]]
                } else {
                    vec![[[4.0, 0.0], [36.0, 0.0], [32.0, 18.0], [0.0, 18.0]]]
                };
                let inside = |x: f32, y: f32| {
                    let (u, v) = (x - bx, y - 3.0);
                    polys.iter().any(|p| {
                        // Convex, clockwise on screen: inside every edge (with a hair of room).
                        (0..4).all(|i| {
                            let (a, b) = (p[i], p[(i + 1) % 4]);
                            (b[0] - a[0]) * (v - a[1]) - (b[1] - a[1]) * (u - a[0]) >= -0.6 * ((b[0] - a[0]).hypot(b[1] - a[1]))
                        })
                    })
                };
                let (w, h) = ((ROW_W * K) as u32, (ROW_H * K) as u32);
                let mut data = Vec::with_capacity((w * h * 4) as usize);
                for py in 0..h {
                    for px in 0..w {
                        // How much of the pixel is a hole (3 x 3 samples).
                        let mut hole = 0.0_f32;
                        for sy in 0..3 {
                            for sx in 0..3 {
                                let (x, y) = ((px as f32 + (sx as f32 + 0.5) / 3.0) / K, (py as f32 + (sy as f32 + 0.5) / 3.0) / K);
                                if inside(x, y) {
                                    hole += 1.0 / 9.0;
                                }
                            }
                        }
                        let t = (px as f32 / K) / (ROW_W * 0.9);
                        let a = if t < 1.0 { 92.0 / 255.0 * (1.0 - t).powf(1.7) } else { 0.0 };
                        let c: Vec<u8> = (0..3).map(|i| (f32::from(bg[i]) * (1.0 - a) + f32::from(accent[i]) * a).round() as u8).collect();
                        data.extend_from_slice(&[c[0], c[1], c[2], ((1.0 - hole) * 255.0).round() as u8]);
                    }
                }
                let mut out = vec![];
                {
                    let mut enc = png::Encoder::new(&mut out, w, h);
                    enc.set_color(png::ColorType::Rgba);
                    enc.set_depth(png::BitDepth::Eight);
                    let mut wr = enc.write_header().map_err(std::io::Error::other)?;
                    wr.write_image_data(&data).map_err(std::io::Error::other)?;
                }
                let name = format!("me-{table}-{over}-{}.png", if tab { 2 } else { 1 });
                let tmp = dir.join(format!("{name}.tmp"));
                std::fs::write(&tmp, out)?;
                std::fs::rename(&tmp, dir.join(name))?;
            }
        }
    }
    Ok(())
}

/// A picture to draw smooth lines on: colour and how much of each pixel is covered.
struct Canvas {
    w: u32,
    h: u32,
    rgb: Vec<[u8; 3]>,
    cover: Vec<f32>,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Self {
        Self { w, h, rgb: vec![[0, 0, 0]; (w * h) as usize], cover: vec![0.0; (w * h) as usize] }
    }

    /// A line `width` px wide with round ends, its edges smoothed; drawn over what is there.
    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, c: [u8; 3]) {
        let r = width / 2.0;
        let (x0, x1) = ((a[0].min(b[0]) - r - 1.0).max(0.0) as u32, ((a[0].max(b[0]) + r + 1.0) as u32).min(self.w - 1));
        let (y0, y1) = ((a[1].min(b[1]) - r - 1.0).max(0.0) as u32, ((a[1].max(b[1]) + r + 1.0) as u32).min(self.h - 1));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len2 = (dx * dx + dy * dy).max(1e-9);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - a[0]) * dx + (py - a[1]) * dy) / len2).clamp(0.0, 1.0);
                let (qx, qy) = (a[0] + t * dx - px, a[1] + t * dy - py);
                let d = (qx * qx + qy * qy).sqrt();
                let cov = (r - d + 0.5).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let k = (y * self.w + x) as usize;
                // Over another colour: blend by this line's cover; the cover only grows.
                let old = self.rgb[k];
                let mixc = |o: u8, n: u8| (f32::from(o) * (1.0 - cov) + f32::from(n) * cov).round() as u8;
                self.rgb[k] = if self.cover[k] <= 0.0 { c } else { [mixc(old[0], c[0]), mixc(old[1], c[1]), mixc(old[2], c[2])] };
                self.cover[k] = self.cover[k].max(cov);
            }
        }
    }

    fn png(&self) -> Option<Vec<u8>> {
        let mut out = vec![];
        {
            let mut enc = png::Encoder::new(&mut out, self.w, self.h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().ok()?;
            let data: Vec<u8> = self.rgb.iter().zip(&self.cover).flat_map(|(c, a)| [c[0], c[1], c[2], (a * 255.0).round() as u8]).collect();
            wr.write_image_data(&data).ok()?;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_your_rows_highlights() {
        let dir = std::env::temp_dir().join(format!("apex-merows-{}", std::process::id()));
        me_rows(&dir, [168, 85, 247]).unwrap();
        for f in ["me-std-panel-1.png", "me-std-stripe-2.png", "me-rel-panel-2.png", "me-rel-stripe-1.png"] {
            assert!(std::fs::read(dir.join(f)).unwrap().starts_with(b"\x89PNG"), "{f}");
        }
        if let Ok(out) = std::env::var("APEX_DASH_OUT") {
            let _ = me_rows(std::path::Path::new(&out), [168, 85, 247]);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn draws_a_loop_and_names_a_new_file_when_it_changes() {
        let dir = std::env::temp_dir().join(format!("apex-dashmap-{}", std::process::id()));
        let pts: Vec<[f32; 2]> = (0..200).map(|i| i as f32 / 200.0 * std::f32::consts::TAU).map(|a| [a.cos() * 2.0, a.sin()]).collect();
        let (aspect, fitted) = fit(&pts).unwrap();
        assert!((aspect - 2.0).abs() < 0.05);
        let mut m = DashMap::new(Some(dir.clone()));
        m.update(&fitted, aspect, &|i| if i < 100 { [200, 100, 250] } else { [60, 60, 70] });
        let first = m.path.clone().unwrap();
        assert!(std::fs::read(&first).unwrap().starts_with(b"\x89PNG"));
        m.update(&fitted, aspect, &|i| if i < 100 { [200, 100, 250] } else { [60, 60, 70] });
        assert_eq!(m.path.as_ref(), Some(&first));
        m.update(&fitted, aspect, &|_| [60, 60, 70]);
        assert_ne!(m.path.as_ref(), Some(&first));
        if let Ok(out) = std::env::var("APEX_DASH_OUT") {
            let _ = std::fs::copy(m.path.as_ref().unwrap(), std::path::Path::new(&out).join("trackmap-test.png"));
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
