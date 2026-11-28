//! Your fastest lap in the car you are in at the track you are at, from iRacing's Data API
//! (with the iRacing login set up: League builder → Import from iRacing), for the delta bar.
//! Asked once a day per car and track; kept on disk.

use crate::config::ConfigStore;
use crate::hub::{Command, Hub};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Your best lap (seconds) at `track_id` in the Data API's member bests for one car: the
/// fastest over every kind of session and layout entry for that track.
pub fn best_at(bests: &Value, track_id: i64) -> Option<f32> {
    bests
        .get("bests")?
        .as_array()?
        .iter()
        .filter(|b| b.pointer("/track/track_id").and_then(Value::as_i64) == Some(track_id))
        .filter_map(|b| b.get("best_lap_time").and_then(Value::as_i64))
        .filter(|&t| t > 0)
        .min()
        .map(|t| t as f32 / 10_000.0)
}

/// `combo`: (car id, track id) you are in now (0s: none).
pub fn spawn(hub: Arc<Hub>, config: ConfigStore, data_dir: PathBuf, combo: Arc<Mutex<(i64, i64)>>) {
    let _ = std::thread::Builder::new().name("irbest".into()).spawn(move || {
        let file = data_dir.join("iracing").join("bests.json");
        let mut cache: BTreeMap<String, (u64, Option<f32>)> =
            std::fs::read_to_string(&file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut client: Option<crate::iracing_api::Client> = None;
        let mut sent: Option<(i64, i64)> = None;
        let mut retry_at = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(5));
            let (car, track) = *combo.lock().unwrap();
            if car <= 0 || track <= 0 || sent == Some((car, track)) {
                continue;
            }
            let key = format!("{car}-{track}");
            let fresh = cache.get(&key).filter(|(at, _)| now_secs().saturating_sub(*at) < 86_400).map(|(_, b)| *b);
            let best = match fresh {
                Some(b) => b,
                None => {
                    let api = config.read(|c| c.iracing_api.clone());
                    if !api.configured() || Instant::now() < retry_at {
                        continue;
                    }
                    let c = client.get_or_insert_with(|| crate::iracing_api::Client::new(api));
                    match c.get("stats/member_bests", &[("car_id", car.to_string())]) {
                        Ok(v) => {
                            let b = best_at(&v, track);
                            log::info!("iRacing best for car {car} at track {track}: {b:?}");
                            cache.insert(key, (now_secs(), b));
                            if let Some(d) = file.parent() {
                                let _ = std::fs::create_dir_all(d);
                            }
                            let _ = std::fs::write(&file, serde_json::to_string(&cache).unwrap_or_default());
                            b
                        }
                        Err(e) => {
                            log::warn!("iRacing best laps: {e}");
                            client = None;
                            retry_at = Instant::now() + Duration::from_secs(600);
                            continue;
                        }
                    }
                }
            };
            sent = Some((car, track));
            hub.command(Command::SetIracingBest(car, track, best));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_lap_at_a_track() {
        let v = serde_json::json!({ "car_id": 132, "bests": [
            { "track": { "track_id": 145, "track_name": "Brands Hatch" }, "event_type": "Race", "best_lap_time": 845123 },
            { "track": { "track_id": 145, "track_name": "Brands Hatch" }, "event_type": "Practice", "best_lap_time": 843901 },
            { "track": { "track_id": 9, "track_name": "Road Atlanta" }, "event_type": "Race", "best_lap_time": 801000 }
        ]});
        assert_eq!(best_at(&v, 145), Some(84.3901));
        assert_eq!(best_at(&v, 1), None);
    }
}
