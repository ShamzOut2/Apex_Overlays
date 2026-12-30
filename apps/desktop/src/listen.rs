//! The race engineer's push to talk: Windows' speech recognition, listening for one of the
//! questions (`apex_core::actions::QUESTIONS`) when the "ask by voice" button is pressed.
//! Offline: a list of phrases needs no online speech service. One recogniser, made and
//! compiled once on its own thread at start-up, so listening starts the moment it is asked.

use apex_core::hub::Hub;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, OnceLock};

static LISTEN: OnceLock<Sender<()>> = OnceLock::new();

/// Starts the listener thread (once).
pub fn start(hub: Arc<Hub>) {
    let (tx, rx) = channel::<()>();
    if LISTEN.set(tx).is_err() {
        return;
    }
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            // Windows' runtime on this thread (as for VR's capture), before any of its objects.
            if let Err(e) = unsafe { windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED) } {
                log::warn!("engineer: could not start Windows' runtime for speech ({e})");
            }
            let rec = match make() {
                Ok(r) => r,
                Err(e) => {
                    log::warn!("engineer: speech recognition not available ({e}); questions by button still work");
                    for () in rx {
                        apex_core::actions::ask(&hub, "noVoice", "voice");
                    }
                    return;
                }
            };
            while let Ok(()) = rx.recv() {
                match rec.RecognizeAsync().and_then(|op| op.join()) {
                    Ok(r) => {
                        use windows::Media::SpeechRecognition::{SpeechRecognitionConfidence, SpeechRecognitionResultStatus};
                        let text = r.Text().map(|t| t.to_string()).unwrap_or_default();
                        // Only a phrase it is fairly sure of: better "say again?" than the wrong answer.
                        let sure = r.Confidence().is_ok_and(|c| c == SpeechRecognitionConfidence::High || c == SpeechRecognitionConfidence::Medium);
                        let ok = r.Status().is_ok_and(|s| s == SpeechRecognitionResultStatus::Success);
                        match apex_core::actions::question_for(&text).filter(|_| ok && sure) {
                            Some(q) => {
                                log::info!("engineer: heard \"{text}\"");
                                apex_core::actions::ask(&hub, q, "voice");
                            }
                            None => apex_core::actions::ask(&hub, "unheard", "voice"),
                        }
                    }
                    Err(e) => {
                        // Most often the microphone is off for desktop apps (Windows Settings →
                        // Privacy & security → Microphone).
                        log::warn!("engineer: listening failed: {e} (is the microphone allowed for desktop apps in Windows' privacy settings?)");
                        apex_core::actions::ask(&hub, "unheard", "voice");
                    }
                }
                // Presses while it was listening were for this question, not more to listen for.
                while rx.try_recv().is_ok() {}
            }
        }
        #[cfg(not(windows))]
        for () in rx {
            apex_core::actions::ask(&hub, "noVoice", "voice");
        }
    });
}

/// Listen for one question now.
pub fn listen() {
    if let Some(tx) = LISTEN.get() {
        let _ = tx.send(());
    }
}

#[cfg(windows)]
fn make() -> windows::core::Result<windows::Media::SpeechRecognition::SpeechRecognizer> {
    use windows::core::HSTRING;
    use windows::Media::SpeechRecognition::{SpeechRecognitionListConstraint, SpeechRecognitionResultStatus, SpeechRecognizer};
    // An English recogniser for the English questions (UK, US, any English), else the system's.
    let english = SpeechRecognizer::SupportedGrammarLanguages().ok().and_then(|langs| {
        let tags: Vec<_> = langs.into_iter().collect();
        ["en-GB", "en-US"]
            .iter()
            .find_map(|want| tags.iter().find(|l| l.LanguageTag().is_ok_and(|t| t.to_string().eq_ignore_ascii_case(want))).cloned())
            .or_else(|| tags.iter().find(|l| l.LanguageTag().is_ok_and(|t| t.to_string().to_lowercase().starts_with("en"))).cloned())
    });
    let rec = match &english {
        Some(lang) => SpeechRecognizer::Create(lang)?,
        None => SpeechRecognizer::new()?,
    };
    let phrases: Vec<HSTRING> = apex_core::actions::QUESTIONS.iter().flat_map(|(_, _, p)| p.iter().map(|x| HSTRING::from(*x))).collect();
    let list: windows_collections::IIterable<HSTRING> = phrases.into();
    let constraint = SpeechRecognitionListConstraint::Create(&list)?;
    rec.Constraints()?.Append(&constraint)?;
    let compiled = rec.CompileConstraintsAsync()?.join()?;
    if compiled.Status()? != SpeechRecognitionResultStatus::Success {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x8004_5509u32 as i32)));
    }
    // Speak within five seconds of pressing; the question ends at a short pause.
    let t = rec.Timeouts()?;
    t.SetInitialSilenceTimeout(windows::Foundation::TimeSpan { Duration: 50_000_000 })?;
    t.SetEndSilenceTimeout(windows::Foundation::TimeSpan { Duration: 6_000_000 })?;
    log::info!("engineer: listening for {} phrases (push to talk)", apex_core::actions::QUESTIONS.iter().map(|q| q.2.len()).sum::<usize>());
    Ok(rec)
}
