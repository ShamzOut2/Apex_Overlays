//! The shared engine pull curves (see engine::shiftpoints and services/shift-data): with sharing
//! on, what the app measured of the car's engine is sent (the game, the car's path and, per rpm
//! band, the sum and count of the readings: nothing about you, your session or your track; no
//! name, customer id, key or install id). With "use shared" on, everyone's curve for the car you
//! are in is downloaded, so the shift lights know where to change up before you have driven
//! every gear flat out. iRacing's and Le Mans Ultimate's cars are kept apart.

use crate::config::ConfigStore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// The service (see services/shift-data in the repository).
pub const SERVICE: &str = "https://apex-shift-data.shamzout.workers.dev";

/// A curve: (rpm band, mean or sum, readings) per band.
pub type Bands = Vec<(u32, f32, u32)>;
/// A car: (game, car path).
pub type CarKey = (String, String);

/// What the telemetry thread and the uploader share.
#[derive(Debug, Default)]
pub struct Link {
    /// The car you are in: (game, car path); empty for none.
    pub car: (String, String),
    /// Readings waiting to be sent, per car: rpm band → (sum, readings).
    pub outbox: BTreeMap<CarKey, BTreeMap<u32, (f32, u32)>>,
    /// Downloaded curves: (game, car path, [(band, mean, readings)]), taken by the telemetry thread.
    pub inbox: Vec<(String, String, Bands)>,
}

impl Link {
    /// Readings measured in `car`, added to what waits to be sent.
    pub fn add(&mut self, car: &(String, String), readings: Vec<(u32, f32, u32)>) {
        if readings.is_empty() || car.1.is_empty() {
            return;
        }
        let bins = self.outbox.entry(car.clone()).or_default();
        for (b, s, n) in readings {
            let e = bins.entry(b).or_insert((0.0, 0));
            e.0 += s;
            e.1 += n;
        }
    }
}

#[derive(Serialize)]
struct Upload<'a> {
    game: &'a str,
    car: &'a str,
    bins: Vec<(u32, f32, u32)>,
}

#[derive(Deserialize)]
struct Curve {
    bins: Vec<(u32, f32, u32)>,
}

/// Downloaded curves, kept a day per car.
#[derive(Default, Serialize, Deserialize)]
struct Cache {
    cars: BTreeMap<String, (u64, Bands)>,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn query(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn spawn(config: ConfigStore, data_dir: PathBuf, link: Arc<Mutex<Link>>) {
    let _ = std::thread::Builder::new().name("shiftshare".into()).spawn(move || {
        let agent = crate::net::agent();
        let cache_file = data_dir.join("shift-community.json");
        let mut cache: Cache = std::fs::read_to_string(&cache_file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut asked: Option<(String, Instant)> = None;
        let mut send_at = Instant::now() + Duration::from_secs(120);
        let mut retry_at = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(5));
            let cfg = config.read(|c| c.shift_points.clone());
            let (game, car) = link.lock().unwrap().car.clone();
            // What you measured, every few minutes (and when you change car), with sharing on.
            let changed_car = { link.lock().unwrap().outbox.keys().any(|k| *k != (game.clone(), car.clone())) };
            if cfg.share && (Instant::now() >= send_at || changed_car) {
                send_at = Instant::now() + Duration::from_secs(300);
                let batches = std::mem::take(&mut link.lock().unwrap().outbox);
                for ((g, c), bins) in batches {
                    // Bands with only a few readings wait for more.
                    let (ready, wait): (Vec<_>, Vec<_>) = bins.into_iter().partition(|(_, (_, n))| *n >= 5);
                    if !wait.is_empty() {
                        let mut l = link.lock().unwrap();
                        let back = l.outbox.entry((g.clone(), c.clone())).or_default();
                        back.extend(wait);
                    }
                    if ready.is_empty() {
                        continue;
                    }
                    let body = Upload { game: &g, car: &c, bins: ready.iter().map(|(b, (s, n))| (*b, *s, *n)).collect() };
                    match agent.post(&format!("{SERVICE}/v1/pull")).send_json(serde_json::to_value(&body).unwrap_or_default()) {
                        Ok(_) => log::info!("shift points: shared {} rpm band(s) of {g} {c}", ready.len()),
                        Err(e) => {
                            log::warn!("shift points: could not share ({e}); trying again later");
                            let mut l = link.lock().unwrap();
                            let back = l.outbox.entry((g, c)).or_default();
                            for (b, (s, n)) in ready {
                                let e = back.entry(b).or_insert((0.0, 0));
                                e.0 += s;
                                e.1 += n;
                            }
                            send_at = Instant::now() + Duration::from_secs(900);
                        }
                    }
                }
            } else if !cfg.share {
                link.lock().unwrap().outbox.clear();
            }
            // Everyone's curve for your car: from the cache when fresh, else downloaded.
            if !cfg.use_shared || car.is_empty() || game.is_empty() {
                continue;
            }
            let key = format!("{game}:{car}");
            if let Some(bins) = cache.cars.get(&key).filter(|(at, _)| now_secs().saturating_sub(*at) < 86_400).map(|(_, b)| b.clone()) {
                if asked.as_ref().is_none_or(|(k, _)| *k != key) {
                    asked = Some((key, Instant::now()));
                    link.lock().unwrap().inbox.push((game, car, bins));
                }
                continue;
            }
            if asked.as_ref().is_some_and(|(k, at)| *k == key && at.elapsed() < Duration::from_secs(3600)) || Instant::now() < retry_at {
                continue;
            }
            asked = Some((key.clone(), Instant::now()));
            let url = format!("{SERVICE}/v1/pull?game={}&car={}", query(&game), query(&car));
            match agent.get(&url).call().map_err(|e| e.to_string()).and_then(|r| r.into_json::<Curve>().map_err(|e| e.to_string())) {
                Ok(curve) => {
                    log::info!("shift points: shared curve for {game} {car}: {} rpm band(s)", curve.bins.len());
                    cache.cars.insert(key, (now_secs(), curve.bins.clone()));
                    let _ = std::fs::write(&cache_file, serde_json::to_string(&cache).unwrap_or_default());
                    link.lock().unwrap().inbox.push((game, car, curve.bins));
                }
                Err(e) => {
                    log::warn!("shift points: shared curves not reachable ({e}); trying again in 5 minutes");
                    asked = None;
                    retry_at = Instant::now() + Duration::from_secs(300);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_add_up_per_car() {
        let mut l = Link::default();
        let car = ("iracing".to_string(), "mx5 mx52016".to_string());
        l.add(&car, vec![(60, 1.0, 10), (61, 2.0, 10)]);
        l.add(&car, vec![(60, 1.0, 10)]);
        l.add(&("lmu".to_string(), "mx5 mx52016".to_string()), vec![(60, 5.0, 10)]);
        assert_eq!(l.outbox[&car][&60], (2.0, 20));
        assert_eq!(l.outbox.len(), 2, "iRacing's and LMU's cars apart");
        assert_eq!(query("mx5 mx52016"), "mx5%20mx52016");
    }
}
