//! The race engineer's natural voices: Piper (an open-source, offline voice engine) and eight
//! English voices whose licences allow it. Nothing ships with the app: the engine and a voice
//! are downloaded the first time that voice is chosen, from pinned versions, and checked
//! against their SHA-256 before use. The engine runs as its own process with the voice kept
//! loaded, so a callout is ready in a fraction of a second.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

/// One voice: where it comes from and its licence.
pub struct Voice {
    pub id: &'static str,
    pub name: &'static str,
    pub accent: &'static str,
    pub gender: &'static str,
    /// The voice's licence, and the credit it asks for (shown in the app).
    pub licence: &'static str,
    pub credit: &'static str,
    /// Path in the Piper voices library, and the library version (git revision) it is taken from.
    path: &'static str,
    rev: &'static str,
    onnx_sha: &'static str,
    json_sha: &'static str,
    /// Download size, MB.
    pub size_mb: u32,
}

/// Piper's voice library at the version the voices were checked at (and at its first release,
/// for the two voices whose newer versions need a newer engine than the standalone one).
const LIB: &str = "https://huggingface.co/rhasspy/piper-voices/resolve";
const REV: &str = "b35e8d70c72a6e090b48d2886a80bce91d8a9593";
const REV_V1: &str = "375a0fe641dea077c2a47b4e9a056d6da521eed3";

pub const VOICES: [Voice; 8] = [
    Voice {
        id: "cori",
        name: "Cori",
        accent: "British",
        gender: "female",
        licence: "Public domain",
        credit: "Cori: Bryce Beattie, from LibriVox recordings (public domain)",
        path: "en/en_GB/cori/high/en_GB-cori-high",
        rev: REV,
        onnx_sha: "470b4dd634c98f8a4850d7626ffc3dfc90774628eeef6605a6dd8f88f30a5903",
        json_sha: "9e7fb5b5671612c22f3c81cbe46c1ae87b031a4632bcb509e499dad6f1e2adec",
        size_mb: 114,
    },
    Voice {
        id: "jenny",
        name: "Jenny",
        accent: "British and Irish",
        gender: "female",
        licence: "Jenny (Dioco) licence: commercial use allowed with credit",
        credit: "Jenny (Dioco): voice from the Jenny TTS dataset by Dioco",
        path: "en/en_GB/jenny_dioco/medium/en_GB-jenny_dioco-medium",
        rev: REV_V1,
        onnx_sha: "469c630d209e139dd392a66bf4abde4ab86390a0269c1e47b4e5d7ce81526b01",
        json_sha: "a9a7a93a317c9a3cb6563e37eb057df9ef09c06188a8a4341b0fcb58cba54dd4",
        size_mb: 63,
    },
    Voice {
        id: "southern",
        name: "Southern English",
        accent: "British",
        gender: "female",
        licence: "CC BY-SA 4.0",
        credit: "Southern English female: OpenSLR 83 (Google), CC BY-SA 4.0",
        path: "en/en_GB/southern_english_female/low/en_GB-southern_english_female-low",
        rev: REV,
        onnx_sha: "f2f37aed1b3a093476f719d1379ba0c0b1b1cf6f1ef99288e2ebf502971a07c3",
        json_sha: "a1af43310f8756161506e849a2863d342a98b0853af9e2437581d39e9922d0e5",
        size_mb: 63,
    },
    Voice {
        id: "northern",
        name: "Northern English",
        accent: "British",
        gender: "male",
        licence: "CC BY-SA 4.0",
        credit: "Northern English male: OpenSLR 83 (Google), CC BY-SA 4.0",
        path: "en/en_GB/northern_english_male/medium/en_GB-northern_english_male-medium",
        rev: REV_V1,
        onnx_sha: "57a219ae8e638873db7d18893304be5069c42868f392bb95c3ff17f0690d0689",
        json_sha: "69557ed3d974463453e9b0c09dd99a7ed0e52b8b87b64b357dbeeb2540a97d47",
        size_mb: 63,
    },
    Voice {
        id: "kristin",
        name: "Kristin",
        accent: "American",
        gender: "female",
        licence: "Public domain",
        credit: "Kristin: Bryce Beattie, from LibriVox recordings (public domain)",
        path: "en/en_US/kristin/medium/en_US-kristin-medium",
        rev: REV,
        onnx_sha: "5849957f929cbf720c258f8458692d6103fff2f0e3d3b19c8259474bb06a18d4",
        json_sha: "5681426d4aead22195de70531eeeeddb46493cfaffc5764b2ea3db73428b651c",
        size_mb: 64,
    },
    Voice {
        id: "norman",
        name: "Norman",
        accent: "American",
        gender: "male",
        licence: "Public domain",
        credit: "Norman: Bryce Beattie, from LibriVox recordings (public domain)",
        path: "en/en_US/norman/medium/en_US-norman-medium",
        rev: REV,
        onnx_sha: "b9739443232a80a59c7d18810dd856899bf16a7964725f5ab81ea49b1351cb71",
        json_sha: "6c2db7f558a4a8deb9fe822583c1c5105f6c4e834dd0f9de8ad17a888ee9fe1d",
        size_mb: 64,
    },
    Voice {
        id: "bryce",
        name: "Bryce",
        accent: "American",
        gender: "male",
        licence: "Public domain",
        credit: "Bryce: Bryce Beattie, from LibriVox recordings (public domain)",
        path: "en/en_US/bryce/medium/en_US-bryce-medium",
        rev: REV,
        onnx_sha: "dc9caa6c313199ffb5ac698b6e542fa6cba388aeaf2731e25262e33b9810aef1",
        json_sha: "7ceb1bc4af6d4e41b6d1edbb86c67e91e01eaa71f66db4cd0ae92ac704d415be",
        size_mb: 64,
    },
    Voice {
        id: "john",
        name: "John",
        accent: "American",
        gender: "male",
        licence: "Public domain",
        credit: "John: Bryce Beattie, from LibriVox recordings (public domain)",
        path: "en/en_US/john/medium/en_US-john-medium",
        rev: REV,
        onnx_sha: "789c6c875726e627ddee93d51d8727859abe9c091c3d141591f4b83c2072e988",
        json_sha: "af60f177b6b550f3d7a302720c0fb89e7f94a82b5dca464775ef63b1c69ba09a",
        size_mb: 64,
    },
];

/// The engine: Piper's last standalone release (MIT licence), for this system.
struct Engine {
    url: &'static str,
    sha: &'static str,
    exe: &'static str,
}

#[cfg(windows)]
const ENGINE: Option<Engine> = Some(Engine {
    url: "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip",
    sha: "f3c58906402b24f3a96d92145f58acba6d86c9b5db896d207f78dc80811efcea",
    exe: "piper/piper.exe",
});
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const ENGINE: Option<Engine> = Some(Engine {
    url: "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_linux_x86_64.tar.gz",
    sha: "a50cb45f355b7af1f6d758c1b360717877ba0a398cc8cbe6d2a7a3a26e225992",
    exe: "piper/piper",
});
#[cfg(not(any(windows, all(target_os = "linux", target_arch = "x86_64"))))]
const ENGINE: Option<Engine> = None;

pub const ENGINE_MB: u32 = 22;
pub const ENGINE_CREDIT: &str = "Piper voice engine by Michael Hansen (MIT licence), with eSpeak NG (GPL v3) and ONNX Runtime (MIT)";

pub fn voice(id: &str) -> Option<&'static Voice> {
    VOICES.iter().find(|v| v.id == id)
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    Missing,
    /// 0–1 of the download.
    Downloading(f32),
    Ready,
    /// Why, and when (a failed download is tried again on its own only after a while).
    Failed(String, std::time::Instant),
}

/// How a voice speaks: how much its pitch and tone vary (noise scale), how much its rhythm
/// varies (noise width), and the pause after each sentence. Piper's defaults (0.667, 0.8, 0.2 s)
/// are flat; a little more variation sounds less like a machine.
pub fn style(name: &str) -> (&'static str, f32, f32, f32) {
    match name {
        "calm" => ("calm", 0.6, 0.7, 0.2),
        "lively" => ("lively", 0.8, 1.0, 0.12),
        _ => ("natural", 0.72, 0.9, 0.15),
    }
}

/// A running engine with one voice loaded.
struct Loaded {
    voice: &'static str,
    style: &'static str,
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Drop for Loaded {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Piper {
    dir: PathBuf,
    states: Mutex<HashMap<&'static str, State>>,
    loaded: Mutex<Option<Loaded>>,
    /// A count for the output files (one per callout).
    seq: std::sync::atomic::AtomicU64,
}

static PIPER: OnceLock<Arc<Piper>> = OnceLock::new();

/// The app's voices, kept in `<data>/piper`.
pub fn piper(data_dir: &Path) -> Arc<Piper> {
    PIPER.get_or_init(|| Arc::new(Piper::new(data_dir.join("piper")))).clone()
}

impl Piper {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, states: Mutex::new(HashMap::new()), loaded: Mutex::new(None), seq: Default::default() }
    }

    fn engine_exe(&self) -> Option<PathBuf> {
        ENGINE.as_ref().map(|e| self.dir.join("engine").join(e.exe))
    }

    fn voice_files(&self, v: &Voice) -> (PathBuf, PathBuf) {
        let d = self.dir.join("voices");
        (d.join(format!("{}.onnx", v.id)), d.join(format!("{}.onnx.json", v.id)))
    }

    fn state(&self, key: &'static str) -> State {
        if let Some(s) = self.states.lock().unwrap_or_else(|e| e.into_inner()).get(key) {
            if !matches!(s, State::Missing) {
                return s.clone();
            }
        }
        // Not touched this run: on disk or not (the files are checked when downloaded).
        let on_disk = if key == "engine" { self.engine_exe().is_some_and(|p| p.is_file()) } else { voice(key).is_some_and(|v| self.voice_files(v).0.is_file() && self.voice_files(v).1.is_file()) };
        if on_disk {
            State::Ready
        } else {
            State::Missing
        }
    }

    fn set(&self, key: &'static str, s: State) {
        self.states.lock().unwrap_or_else(|e| e.into_inner()).insert(key, s);
    }

    pub fn supported() -> bool {
        ENGINE.is_some()
    }

    /// Everything about the voices for the app: each one, whether it is ready, its download.
    pub fn status(&self) -> serde_json::Value {
        let st = |s: State| match s {
            State::Missing => serde_json::json!({ "state": "missing" }),
            State::Downloading(p) => serde_json::json!({ "state": "downloading", "progress": (p * 100.0).round() / 100.0 }),
            State::Ready => serde_json::json!({ "state": "ready" }),
            State::Failed(e, _) => serde_json::json!({ "state": "failed", "error": e }),
        };
        serde_json::json!({
            "supported": Self::supported(),
            "engine": st(self.state("engine")),
            "engineMb": ENGINE_MB,
            "engineCredit": ENGINE_CREDIT,
            "voices": VOICES.iter().map(|v| {
                let mut o = st(self.state(v.id));
                o["id"] = v.id.into();
                o["name"] = v.name.into();
                o["accent"] = v.accent.into();
                o["gender"] = v.gender.into();
                o["licence"] = v.licence.into();
                o["credit"] = v.credit.into();
                o["sizeMb"] = v.size_mb.into();
                o
            }).collect::<Vec<_>>(),
        })
    }

    /// Whether the engine and this voice are ready to speak.
    pub fn ready(&self, id: &str) -> bool {
        voice(id).is_some_and(|v| self.state("engine") == State::Ready && self.state(v.id) == State::Ready)
    }

    /// Downloads what this voice needs (the engine too), in the background; nothing if it is
    /// there or already coming. `now`: asked for (the Download button), so a recent failure is
    /// tried again at once; else (a callout wanting the voice) not within two minutes of one.
    pub fn ensure(self: &Arc<Self>, id: &str, now: bool) {
        let Some(v) = voice(id) else { return };
        if !Self::supported() || self.ready(id) {
            return;
        }
        // One download of each at a time.
        {
            let mut m = self.states.lock().unwrap_or_else(|e| e.into_inner());
            let busy = |k: &str| matches!(m.get(k), Some(State::Downloading(_)));
            let failed_lately = |k: &str| matches!(m.get(k), Some(State::Failed(_, at)) if at.elapsed().as_secs() < 120);
            if busy(v.id) || busy("engine") || (!now && (failed_lately(v.id) || failed_lately("engine"))) {
                return;
            }
            m.insert(v.id, State::Downloading(0.0));
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let r = me.fetch_engine().and_then(|()| me.fetch_voice(v));
            match r {
                Ok(()) => {
                    log::info!("piper: voice {} ready", v.name);
                    me.set(v.id, State::Ready);
                }
                Err(e) => {
                    log::warn!("piper: could not get voice {}: {e}", v.name);
                    me.set(v.id, State::Failed(e, std::time::Instant::now()));
                }
            }
        });
    }

    fn fetch_engine(&self) -> Result<(), String> {
        if self.state("engine") == State::Ready {
            return Ok(());
        }
        let e = ENGINE.as_ref().ok_or("no voice engine for this system")?;
        self.set("engine", State::Downloading(0.0));
        let r: Result<(), String> = (|| {
            let dir = self.dir.join("engine");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let name = e.url.rsplit('/').next().unwrap_or("engine");
            let archive = self.dir.join(name);
            download(e.url, e.sha, &archive, |p| self.set("engine", State::Downloading(p)))?;
            extract(&archive, &dir)?;
            let _ = std::fs::remove_file(&archive);
            if !dir.join(e.exe).is_file() {
                return Err("the engine archive did not hold the engine".into());
            }
            Ok(())
        })();
        self.set("engine", match &r {
            Ok(()) => State::Ready,
            Err(e) => State::Failed(e.clone(), std::time::Instant::now()),
        });
        r
    }

    fn fetch_voice(&self, v: &'static Voice) -> Result<(), String> {
        let (onnx, json) = self.voice_files(v);
        if onnx.is_file() && json.is_file() {
            return Ok(());
        }
        let _ = std::fs::create_dir_all(onnx.parent().unwrap_or(&self.dir));
        let base = format!("{LIB}/{}/{}", v.rev, v.path);
        download(&format!("{base}.onnx.json"), v.json_sha, &json, |_| {})?;
        download(&format!("{base}.onnx"), v.onnx_sha, &onnx, |p| self.set(v.id, State::Downloading(p))).inspect_err(|_| {
            let _ = std::fs::remove_file(&json);
        })
    }

    /// Says `text` in voice `id`: a WAV file's bytes (the speed is the player's: the engine
    /// takes one speed per voice loaded, not per line).
    pub fn speak(&self, id: &str, text: &str, style_name: &str) -> Result<Vec<u8>, String> {
        let v = voice(id).ok_or("no such voice")?;
        if !self.ready(id) {
            return Err("voice not downloaded".into());
        }
        let text: String = text.chars().filter(|c| !c.is_control()).take(600).collect();
        if text.trim().is_empty() {
            return Err("nothing to say".into());
        }
        let mut loaded = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        // The engine with this voice (a different voice: the old one is closed, freeing its memory).
        let st = style(style_name);
        if loaded.as_ref().is_none_or(|l| l.voice != v.id || l.style != st.0) {
            *loaded = None;
            *loaded = Some(self.start(v, st)?);
        }
        let out = self.dir.join("out").join(format!("{}.wav", self.seq.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 8));
        let _ = std::fs::create_dir_all(out.parent().unwrap_or(&self.dir));
        let _ = std::fs::remove_file(&out);
        let line = serde_json::json!({ "text": text, "output_file": out.to_string_lossy() }).to_string();
        let l = loaded.as_mut().expect("just started");
        let said = (|| -> Result<(), String> {
            writeln!(l.stdin, "{line}").and_then(|()| l.stdin.flush()).map_err(|e| e.to_string())?;
            // The engine answers each line with the file it wrote.
            let mut reply = String::new();
            if l.stdout.read_line(&mut reply).map_err(|e| e.to_string())? == 0 {
                return Err("the voice engine stopped".into());
            }
            Ok(())
        })();
        if let Err(e) = said {
            *loaded = None;
            return Err(e);
        }
        let wav = std::fs::read(&out).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&out);
        Ok(wav)
    }

    fn start(&self, v: &Voice, st: (&'static str, f32, f32, f32)) -> Result<Loaded, String> {
        let exe = self.engine_exe().ok_or("no voice engine for this system")?;
        let (onnx, json) = self.voice_files(v);
        let mut cmd = Command::new(&exe);
        cmd.arg("--model").arg(&onnx).arg("--config").arg(&json).arg("--json-input").arg("--quiet");
        cmd.arg("--noise_scale").arg(st.1.to_string()).arg("--noise_w").arg(st.2.to_string()).arg("--sentence_silence").arg(st.3.to_string());
        cmd.current_dir(exe.parent().unwrap_or(&self.dir)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window.
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("could not start the voice engine: {e}"))?;
        let stdin = child.stdin.take().ok_or("no input to the voice engine")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("no output from the voice engine")?);
        log::info!("piper: voice {} loaded", v.name);
        Ok(Loaded { voice: v.id, style: st.0, child, stdin, stdout })
    }
}

/// Where a file comes from: its own address, or the same path on a mirror (APEX_PIPER_MIRROR,
/// e.g. `http://192.168.1.5:8000`, holding `<host>/<path>` copies) for PCs that cannot reach
/// GitHub or Hugging Face. The checksums are checked either way.
fn source(url: &str) -> String {
    match std::env::var("APEX_PIPER_MIRROR") {
        Ok(m) if !m.trim().is_empty() => format!("{}/{}", m.trim().trim_end_matches('/'), url.split_once("://").map_or(url, |x| x.1)),
        _ => url.to_string(),
    }
}

/// Downloads `url` to `to`, checking its SHA-256; `progress` gets 0–1 as it comes.
fn download(url: &str, sha: &str, to: &Path, progress: impl Fn(f32)) -> Result<(), String> {
    let url = &source(url);
    // From the app's agent builder: Windows' TLS is handed to it there (a bare one cannot
    // make https requests on Windows at all).
    let r = crate::net::builder()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(60))
        .build()
        .get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let total = r.header("Content-Length").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    let part = to.with_extension("part");
    let mut f = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut rd = r.into_reader();
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0u64;
    let mut shown = 0u64;
    loop {
        let n = rd.read(&mut buf).map_err(|e| format!("download failed: {e}"))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        got += n as u64;
        if total > 0 && got - shown > total / 100 {
            shown = got;
            progress(got as f32 / total as f32);
        }
    }
    drop(f);
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if hex != sha {
        let _ = std::fs::remove_file(&part);
        return Err("the download was not the expected file (checksum differs)".into());
    }
    std::fs::rename(&part, to).map_err(|e| e.to_string())
}

/// Unpacks the engine with the system's own tar (Windows 10 and later have it, and it reads zip).
fn extract(archive: &Path, dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let tar = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32").join("tar.exe")).unwrap_or_else(|| "tar".into());
    #[cfg(not(windows))]
    let tar = PathBuf::from("tar");
    let mut cmd = Command::new(tar);
    cmd.arg("-xf").arg(archive).arg("-C").arg(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("could not unpack the engine ({s})")),
        Err(e) => Err(format!("could not unpack the engine: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voices_are_complete_and_distinct() {
        let mut ids: Vec<_> = VOICES.iter().map(|v| v.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 8);
        for v in &VOICES {
            assert_eq!(v.onnx_sha.len(), 64, "{}", v.id);
            assert_eq!(v.json_sha.len(), 64, "{}", v.id);
            assert!(!v.credit.is_empty() && !v.licence.is_empty());
        }
    }

    /// With the engine and a voice on disk (set PIPER_TEST_DIR to a folder holding
    /// engine/piper/... and voices/<id>.onnx[.json]): two callouts from one loaded voice.
    #[test]
    #[ignore]
    fn speaks_with_a_real_engine() {
        let dir = PathBuf::from(std::env::var("PIPER_TEST_DIR").expect("PIPER_TEST_DIR"));
        let p = Piper::new(dir);
        for (i, text) in ["Box this lap.", "Contact with Kovalchik at turn 5."].iter().enumerate() {
            let t = std::time::Instant::now();
            let wav = p.speak("norman", text, "natural").unwrap();
            assert!(wav.starts_with(b"RIFF") && wav.len() > 20_000, "a WAV");
            eprintln!("callout {i}: {:?}, {} bytes", t.elapsed(), wav.len());
        }
    }
}
