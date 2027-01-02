//! Shared HTTP agent (Windows uses the OS TLS stack).

use std::time::Duration;

pub fn agent() -> ureq::Agent {
    builder().timeout(Duration::from_secs(20)).build()
}

/// An HTTP agent builder ready for secure (https) addresses: on Windows ureq has no TLS of its
/// own (it is built with Windows' TLS, which has to be handed to it, else every https request
/// fails with "no TLS backend is configured"). Every agent the app makes starts from this.
pub fn builder() -> ureq::AgentBuilder {
    let builder = ureq::AgentBuilder::new().user_agent(concat!("ApexOverlays/", env!("CARGO_PKG_VERSION")));
    #[cfg(windows)]
    let builder = match native_tls::TlsConnector::new() {
        Ok(c) => builder.tls_connector(std::sync::Arc::new(c)),
        Err(e) => {
            log::warn!("net: Windows' TLS could not be set up ({e}): https requests will fail");
            builder
        }
    };
    builder
}
