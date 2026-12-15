//! "Connect Garage 61": OAuth2 sign-in (https://garage61.net/developer/authentication), so a
//! user connects their own account with a click instead of making a token. Authorization code
//! with PKCE: the app opens Garage 61's sign-in page in the browser, Garage 61 sends the user
//! back to the app's own address (127.0.0.1, so no client secret is needed) with a code, and the
//! app trades it for an access token and a refresh token. The access token is renewed with the
//! refresh token when it runs out. The user's password never reaches the app.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// The Apex Overlays application's client id on Garage 61 (garage61.net → Developer → My
/// applications): not a secret.
pub const CLIENT_ID: &str = "01M9WQBTZXXADGJWTGMV4YF662";
pub const AUTH_URL: &str = "https://garage61.net/app/account/oauth";
pub const TOKEN_URL: &str = "https://garage61.net/api/oauth/token";
/// What is asked for: driving data (laps and their telemetry), your analyses and your teams'
/// data packs (setups). Garage 61 approves each for an application; when it turns down the
/// extra ones the sign-in starts again with [`SCOPE_BASIC`].
pub const SCOPE: &str = "driving_data analyses team_datapacks_read";
pub const SCOPE_BASIC: &str = "driving_data";
/// Where Garage 61 sends the user back to, on the app's own address.
pub const CALLBACK_PATH: &str = "/garage61/callback";

/// A sign-in under way: its state (checked on the way back), PKCE verifier and redirect address.
struct Pending {
    state: String,
    verifier: String,
    redirect: String,
    at: Instant,
    /// Asked for more than driving data ([`SCOPE`]).
    full: bool,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

/// Tokens from Garage 61.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    pub access: String,
    /// Empty when Garage 61 sent no new one (keep the old).
    pub refresh: String,
    /// Unix seconds the access token runs out at.
    pub expires_at: u64,
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Unguessable text: 32 random bytes, URL-safe.
fn random() -> Result<String, String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|e| e.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}

/// PKCE: the challenge sent with the sign-in for a verifier sent with the code.
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The sign-in page to open, for an app listening at `origin` ("http://127.0.0.1:8182").
pub fn start(origin: &str) -> Result<String, String> {
    if CLIENT_ID.is_empty() {
        return Err("Connecting with a Garage 61 sign-in is not set up in this version yet: use a personal access token for now".into());
    }
    begin(format!("{origin}{CALLBACK_PATH}"), true)
}

/// The sign-in again with driving data only, when Garage 61 turned down the extra permissions
/// of the one under way (None: it already asked for driving data only, or none is under way).
pub fn retry_basic() -> Option<String> {
    let redirect = PENDING.lock().unwrap().as_ref().filter(|p| p.full).map(|p| p.redirect.clone())?;
    begin(redirect, false).ok()
}

fn begin(redirect: String, full: bool) -> Result<String, String> {
    let (state, verifier) = (random()?, random()?);
    let url = format!(
        "{AUTH_URL}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
        enc(CLIENT_ID),
        enc(&redirect),
        enc(if full { SCOPE } else { SCOPE_BASIC }),
        enc(&state),
        enc(&challenge(&verifier))
    );
    *PENDING.lock().unwrap() = Some(Pending { state, verifier, redirect, at: Instant::now(), full });
    Ok(url)
}

fn token_call(form: &[(&str, &str)]) -> Result<Tokens, String> {
    let r = crate::net::agent().post(TOKEN_URL).send_form(form).map_err(|e| match e {
        ureq::Error::Status(code, r) => format!("Garage 61 said no ({code}): {}", r.into_string().unwrap_or_default().chars().take(200).collect::<String>()),
        e => e.to_string(),
    })?;
    let t: TokenReply = r.into_json().map_err(|e| e.to_string())?;
    Ok(Tokens { access: t.access_token, refresh: t.refresh_token.unwrap_or_default(), expires_at: now_secs() + t.expires_in.unwrap_or(3600) })
}

/// Back from the sign-in: the code traded for tokens (when `state` is the one sent).
pub fn finish(code: &str, state: &str) -> Result<Tokens, String> {
    let p = PENDING.lock().unwrap().take().ok_or("No Garage 61 sign-in was started from Apex Overlays (or it was already finished)")?;
    if p.state != state {
        return Err("This sign-in was not the one Apex Overlays started: try Connect again".into());
    }
    if p.at.elapsed() > Duration::from_secs(900) {
        return Err("The sign-in took too long: try Connect again".into());
    }
    token_call(&[("grant_type", "authorization_code"), ("code", code), ("redirect_uri", &p.redirect), ("client_id", CLIENT_ID), ("code_verifier", &p.verifier)])
}

/// A new access token for the refresh token.
pub fn refresh(refresh_token: &str) -> Result<Tokens, String> {
    token_call(&[("grant_type", "refresh_token"), ("refresh_token", refresh_token), ("client_id", CLIENT_ID)])
}

/// Whether the access token running out at `expires_at` is due to be renewed (a minute early).
pub fn due(expires_at: u64) -> bool {
    now_secs() + 60 >= expires_at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_the_s256_of_the_verifier() {
        // base64url(SHA-256(verifier)), unpadded (worked out separately with Python's hashlib).
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r7wW1gFWZo2N3o"), "uSjDy2lLESeFw8Y70e2RgNhk3N6I3KDnLGIZ3HC-YS0");
    }

    #[test]
    fn not_offered_without_a_client_id() {
        if CLIENT_ID.is_empty() {
            assert!(start("http://127.0.0.1:8182").is_err());
        }
        assert_eq!(enc("http://127.0.0.1:8182/x y"), "http%3A%2F%2F127.0.0.1%3A8182%2Fx%20y");
    }
}
