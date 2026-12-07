//! The app's log file: `<data dir>/logs/apex.log`, with the previous run kept as
//! `apex.previous.log` (so the log of a run that crashed survives the restart).
//!
//! Errors and warnings from everywhere are written, plus what the app is doing (game found,
//! session, overlays opened, updates). Crashes (panics) are written with where they happened.
//! The same line repeated is written once with a count, so a failure that repeats every tick
//! cannot fill the disk. Overlay pages report their script errors here too (see server.rs).
//!
//! Made to be read: each line is `time [what was going on] LEVEL where: what`, with the level
//! in capitals only for problems (`ERROR`, `WARN `; `info ` otherwise). Each game session starts
//! a section with a `====` heading, and a section with problems ends with a list of them
//! (each once, with how often). The top of the file says how the last run went.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Past this size the file starts again (the full one kept as apex.part.log).
const MAX_BYTES: u64 = 8 * 1024 * 1024;

pub const FILE_NAME: &str = "apex.log";
pub const PREVIOUS_NAME: &str = "apex.previous.log";

/// The folder the log files are in.
pub fn dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

struct Out {
    file: Option<File>,
    path: PathBuf,
    written: u64,
    /// The last line (without its time) and how many times it came again since.
    last: String,
    repeats: u32,
    /// Problems in this section: each distinct one (level and text) and how often.
    problems: Vec<(String, u32)>,
}

/// Distinct problems listed at the end of a section (at most).
const PROBLEMS_LISTED: usize = 12;

/// What is going on (session and lap), shown on each line.
static CONTEXT: Mutex<String> = Mutex::new(String::new());

/// Sets what is going on, shown on each line from now on ("Race L14"; empty for nothing).
pub fn set_context(ctx: &str) {
    if let Ok(mut c) = CONTEXT.lock() {
        if *c != ctx {
            *c = ctx.to_string();
        }
    }
}

/// Starts a section of the log (a new game session): the problems of the one before listed,
/// then a heading.
pub fn section(title: &str) {
    if let Some(l) = LOGGER.get() {
        l.section(title);
    }
}

/// Errors, warnings and crashes in a log's text.
pub fn count_problems(text: &str) -> (usize, usize, usize) {
    // Lines that start with their time (not the lists of problems, which repeat them).
    let level = |l: &str, w: &str| l.starts_with(|c: char| c.is_ascii_digit()) && l.split_whitespace().take(5).any(|x| x == w);
    let errors = text.lines().filter(|l| level(l, "ERROR")).count();
    let warns = text.lines().filter(|l| level(l, "WARN")).count();
    let crashes = text.lines().filter(|l| l.contains("apex::crash:")).count();
    (errors, warns, crashes)
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

struct Logger {
    out: Mutex<Out>,
    echo: bool,
}

static LOGGER: std::sync::OnceLock<Logger> = std::sync::OnceLock::new();

/// Starts logging to the data folder (once; later calls do nothing). `echo` also prints each
/// line to stderr (the headless server). Returns the log file's path.
pub fn init(data_dir: &Path, echo: bool) -> Option<PathBuf> {
    let dir = dir(data_dir);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(FILE_NAME);
    if LOGGER.get().is_some() {
        return Some(path);
    }
    // The last run's log is kept beside this one.
    let mut last_run = None;
    if path.exists() {
        let previous = dir.join(PREVIOUS_NAME);
        let _ = std::fs::rename(&path, &previous);
        last_run = std::fs::read(&previous).ok().map(|b| count_problems(&String::from_utf8_lossy(&b)));
    }
    let file = OpenOptions::new().create(true).append(true).open(&path).ok();
    let logger = LOGGER
        .get_or_init(|| Logger { out: Mutex::new(Out { file, path: path.clone(), written: 0, last: String::new(), repeats: 0, problems: vec![] }), echo });
    if log::set_logger(logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    install_panic_hook();
    logger.raw(&format!("==== Apex Overlays log, {} (times are UTC) ====", &timestamp()[..10]));
    logger.raw("Each line: time [session lap] LEVEL where: what. Problems are ERROR and WARN; each session ends with a list of its problems.");
    if let Some((e, w, c)) = last_run {
        let crashed = if c > 0 { format!(", {} (CRASHED)", plural(c, "crash")) } else { String::new() };
        logger.raw(&format!("The last run (apex.previous.log): {}, {}{crashed}", plural(e, "error"), plural(w, "warning")));
    }
    log::info!(
        target: "apex_overlays_desktop",
        "Apex Overlays {} on {} ({} cores, {} MB memory); data in {}",
        env!("CARGO_PKG_VERSION"),
        sysinfo::System::long_os_version().unwrap_or_else(|| std::env::consts::OS.into()),
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        {
            let mut s = sysinfo::System::new();
            s.refresh_memory();
            s.total_memory() / 1_048_576
        },
        data_dir.display()
    );
    Some(path)
}

impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        // Ours: from information up. Libraries (the web server, TLS, the window toolkit...):
        // only their warnings and errors.
        let ours = m.target().starts_with("apex") || m.target() == "ui";
        m.level() <= if ours { log::Level::Info } else { log::Level::Warn }
    }

    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        // Short names: "core", "app", "garage61", "source::lmu"...
        let target = match r.target() {
            "apex_core" => "core",
            "apex_overlays_desktop" | "apex_overlays_server" => "app",
            t => t.strip_prefix("apex_core::").or_else(|| t.strip_prefix("apex_overlays_desktop::")).unwrap_or(t),
        };
        let level = match r.level() {
            log::Level::Error => "ERROR",
            log::Level::Warn => "WARN ",
            _ => "info ",
        };
        let body = format!("{level} {target}: {}", r.args());
        if r.level() <= log::Level::Warn {
            if let Ok(mut o) = self.out.lock() {
                // The first line only (a crash's backtrace follows it).
                let key = body.lines().next().unwrap_or_default().to_string();
                match o.problems.iter_mut().find(|p| p.0 == key) {
                    Some(p) => p.1 += 1,
                    None => o.problems.push((key, 1)),
                }
            }
        }
        self.write(body);
    }

    fn flush(&self) {
        if let Ok(mut o) = self.out.lock() {
            if let Some(f) = o.file.as_mut() {
                let _ = f.flush();
            }
        }
    }
}

impl Logger {
    /// A line as it is, with no time or level (headings).
    fn raw(&self, line: &str) {
        let Ok(mut o) = self.out.lock() else { return };
        let text = self.folded(&mut o) + line + "\n";
        o.last.clear();
        self.put(&mut o, text);
    }

    /// "(the line above came 3 more times)", if it did.
    fn folded(&self, o: &mut Out) -> String {
        let n = std::mem::take(&mut o.repeats);
        if n == 0 {
            return String::new();
        }
        format!("{} (the line above came {n} more time{})\n", clock(), if n == 1 { "" } else { "s" })
    }

    fn section(&self, title: &str) {
        let problems = self.out.lock().map(|mut o| std::mem::take(&mut o.problems)).unwrap_or_default();
        if !problems.is_empty() {
            let total = |w: &str| problems.iter().filter(|p| p.0.starts_with(w)).map(|p| p.1 as usize).sum::<usize>();
            self.raw(&format!("---- problems in that session: {}, {} ----", plural(total("ERROR"), "error"), plural(total("WARN"), "warning")));
            for (p, n) in problems.iter().take(PROBLEMS_LISTED) {
                self.raw(&format!("  {n:>4}x  {p}"));
            }
            if problems.len() > PROBLEMS_LISTED {
                self.raw(&format!("  and {} more (search for ERROR and WARN)", problems.len() - PROBLEMS_LISTED));
            }
        }
        self.raw("");
        self.raw(&format!("==== {} UTC  {title} ====", &timestamp()[..19]));
    }

    fn write(&self, body: String) {
        let Ok(mut o) = self.out.lock() else { return };
        if body == o.last {
            o.repeats += 1;
            return;
        }
        let ctx = CONTEXT.lock().map(|c| c.clone()).unwrap_or_default();
        let ctx = if ctx.is_empty() { String::new() } else { format!("[{ctx}] ") };
        // Lines after the first (a backtrace) indented under it.
        let shown = body.replace('\n', "\n        | ");
        let mut text = self.folded(&mut o);
        text += &format!("{} {ctx}{shown}\n", clock());
        o.last = body;
        self.put(&mut o, text);
    }

    fn put(&self, o: &mut Out, text: String) {
        if self.echo {
            eprint!("{text}");
        }
        o.written += text.len() as u64;
        if o.written > MAX_BYTES {
            // Full: keep it as apex.part.log and carry on in a fresh file.
            o.file = None;
            let part = o.path.with_file_name("apex.part.log");
            let _ = std::fs::rename(&o.path, part);
            o.file = OpenOptions::new().create(true).append(true).open(&o.path).ok();
            o.written = text.len() as u64;
        }
        if let Some(f) = o.file.as_mut() {
            let _ = f.write_all(text.as_bytes());
            let _ = f.flush();
        }
    }
}

/// Crashes are written to the log (with the thread, the place and a backtrace) before the
/// usual report.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".into());
        // The same on every system: Windows gives the file as crates\core\src\logging.rs.
        let place = info.location().map(|l| format!("{}:{}", l.file().replace('\\', "/"), l.line())).unwrap_or_default();
        let bt = std::backtrace::Backtrace::force_capture();
        log::error!(target: "apex::crash", "thread '{thread}' crashed at {place}: {msg}\n{bt}");
        previous(info);
    }));
}

/// "09:31:31.123" (UTC; the date is in the headings).
fn clock() -> String {
    timestamp()[11..23].to_string()
}

/// "2026-11-16 09:31:31.123Z" (UTC).
fn timestamp() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = d.as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, dd) = civil(days);
    format!("{y:04}-{m:02}-{dd:02} {:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem % 3600 / 60, rem % 60, d.subsec_millis())
}

/// Days since 1970-01-01 to (year, month, day) (Howard Hinnant's civil_from_days).
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

/// The end of the log file (at most `max` bytes, from a line start), for showing in Settings.
pub fn tail(data_dir: &Path, max: usize) -> String {
    let Ok(text) = std::fs::read(dir(data_dir).join(FILE_NAME)) else { return String::new() };
    let start = text.len().saturating_sub(max);
    let s = String::from_utf8_lossy(&text[start..]).into_owned();
    if start > 0 {
        s.split_once('\n').map(|(_, rest)| rest.to_string()).unwrap_or(s)
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_773), (2026, 11, 16));
        assert_eq!(civil(11_016), (2000, 2, 29));
        assert_eq!(timestamp().len(), 24);
    }

    #[test]
    fn writes_errors_keeps_the_last_run_and_folds_repeats() {
        let dir = std::env::temp_dir().join(format!("apex-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(super::dir(&dir)).unwrap();
        std::fs::write(super::dir(&dir).join(FILE_NAME), "last run\n").unwrap();
        let path = init(&dir, false).unwrap();
        assert_eq!(std::fs::read_to_string(super::dir(&dir).join(PREVIOUS_NAME)).unwrap(), "last run\n", "previous run kept");
        log::error!("garage61: fetch failed: timed out");
        for _ in 0..500 {
            log::warn!(target: "ui", "relative: TypeError: x is undefined");
        }
        log::info!("game: lmu");
        // Libraries' chatter is left out; their warnings are not.
        log::info!(target: "hyper::proto", "noise");
        log::warn!(target: "tao::platform", "window problem");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("Apex Overlays "), "header: {text}");
        assert!(text.contains("ERROR logging::tests: garage61: fetch failed: timed out"), "{text}");
        assert_eq!(text.matches("TypeError").count(), 1, "repeats folded: {text}");
        assert!(text.contains("came 499 more times"), "{text}");
        assert!(!text.contains("noise") && text.contains("window problem"), "{text}");
        assert!(tail(&dir, 300).lines().count() >= 2, "the end of the log, from a line start");
        // The top says how the last run went and how to read it.
        assert!(text.contains("The last run (apex.previous.log): 0 errors, 0 warnings"), "{text}");
        assert!(text.contains("info  logging::tests: game: lmu"), "{text}");
        // What was going on, on each line; a new session lists the problems of the one before.
        set_context("Race L14");
        log::warn!("pit: odd stop");
        section("iracing: Race session at Monza (45 cars)");
        set_context("");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("[Race L14] WARN  logging::tests: pit: odd stop"), "{text}");
        assert!(text.contains("---- problems in that session: 1 error, 502 warnings ----"), "{text}");
        assert!(text.contains(" 500x  WARN  ui: relative: TypeError: x is undefined"), "{text}");
        assert!(text.contains("UTC  iracing: Race session at Monza (45 cars) ===="), "{text}");
        assert_eq!(count_problems(&text), (1, 3, 0), "{text}");
        // A crash in any thread is written with where it happened.
        let _ = std::thread::Builder::new().name("telemetry".into()).spawn(|| panic!("index out of range")).unwrap().join();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("ERROR apex::crash: thread 'telemetry' crashed at crates/core/src/logging.rs:"), "{text}");
        assert!(text.contains("index out of range"), "{text}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
