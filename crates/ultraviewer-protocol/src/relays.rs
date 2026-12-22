//! Fallback relays for when the assigned one cannot be trusted.
//!
//! The service offers relays to the controlled computer, which picks one; the
//! viewer only learns the result. The desktop's "Custom Relay Server IP"
//! option overrides that choice through the lookup's FixedPingList field, and
//! the service honours it for its own relays as well.

use std::time::Duration;

use tokio::net::TcpStream;
use tokio::task::JoinSet;

use crate::{tls, COMMAND_HOST};

/// Relays the service handed out in December 2026. An address that stops
/// being a relay fails the probe or the lookup and is skipped.
pub const FALLBACK_RELAYS: &[&str] = &[
    "103.107.183.233",
    "103.69.193.193",
    "103.153.75.178",
    "103.56.158.154",
    "123.30.48.134",
    "45.124.95.232",
];

/// For about five seconds after a lookup the service tells the controlled
/// computer to keep its relay, ignoring the one a new lookup asks for.
pub const CHANGE_DELAY: Duration = Duration::from_secs(8);

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// The first relay to complete a fully verified TLS handshake.
pub(crate) async fn fastest_trusted(relays: Vec<String>, port: u16) -> Option<String> {
    let mut probes = JoinSet::new();
    for relay in relays {
        probes.spawn(async move {
            let open = || async { Ok(TcpStream::connect((relay.as_str(), port)).await?) };
            tls::connect(open, "ultraviewer", COMMAND_HOST).await.is_ok().then_some(relay)
        });
    }
    let first = async {
        while let Some(result) = probes.join_next().await {
            if let Ok(Some(relay)) = result {
                return Some(relay);
            }
        }
        None
    };
    tokio::time::timeout(PROBE_TIMEOUT, first).await.ok().flatten()
}
