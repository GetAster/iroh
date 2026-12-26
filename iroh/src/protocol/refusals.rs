//! Which refused connections the router logs.
//!
//! Anyone who can reach the endpoint can cause a refusal, and choose the source address of the
//! packets that do. So neither the lines nor the memory for them may grow with the attempts.

use std::{
    net::IpAddr,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use iroh_base::{CustomAddr, EndpointId};
use n0_future::time::Instant;

use crate::endpoint::IncomingAddr;

/// How long a remote that was logged is only counted.
const WINDOW: Duration = Duration::from_secs(60);
/// The most remotes logged in a window, for each reason.
const REMOTES: usize = 10;

/// Why a connection was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refusal {
    /// The first packet could not be accepted.
    Accepting,
    /// The handshake failed, a remote without a shared ALPN included.
    Handshake,
    /// The router has no handler for the ALPN.
    Alpn,
    /// The handler refused the connection before it was established.
    Handler,
}

impl Refusal {
    const COUNT: usize = 4;
}

/// A remote without what it can vary at no cost, such as its port.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Remote {
    Ip(IpAddr),
    /// The id is what the relay says. No handshake has proven it.
    Relay(EndpointId),
    Custom(CustomAddr),
}

impl From<&IncomingAddr> for Remote {
    fn from(addr: &IncomingAddr) -> Self {
        match addr {
            IncomingAddr::Ip(addr) => Self::Ip(addr.ip().to_canonical()),
            IncomingAddr::Relay { endpoint_id, .. } => Self::Relay(*endpoint_id),
            IncomingAddr::Custom(addr) => Self::Custom(addr.clone()),
        }
    }
}

#[derive(Debug, Default)]
struct Window {
    began: Option<Instant>,
    /// At most [`REMOTES`].
    logged: Vec<Remote>,
    unlogged: u64,
    total: u64,
}

/// What a line says besides its own refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counts {
    /// Refusals for the same reason since its last line, from any remote.
    pub(super) unlogged: u64,
    /// All refusals for the reason, this one included.
    pub(super) total: u64,
}

/// The refusals of one router.
#[derive(Debug, Default)]
pub(super) struct Refusals {
    windows: Mutex<[Window; Refusal::COUNT]>,
}

impl Refusals {
    /// Counts a refusal. It is to be logged if this gives the counts for the line.
    pub(super) fn count(&self, refusal: Refusal, remote: &IncomingAddr) -> Option<Counts> {
        self.count_at(refusal, remote.into(), Instant::now())
    }

    fn count_at(&self, refusal: Refusal, remote: Remote, now: Instant) -> Option<Counts> {
        let window = &mut self.lock()[refusal as usize];
        window.total += 1;
        if window
            .began
            .is_none_or(|began| now.saturating_duration_since(began) >= WINDOW)
        {
            window.began = Some(now);
            window.logged.clear();
        }
        if window.logged.len() == REMOTES || window.logged.contains(&remote) {
            window.unlogged += 1;
            return None;
        }
        window.logged.push(remote);
        Some(Counts {
            unlogged: std::mem::take(&mut window.unlogged),
            total: window.total,
        })
    }

    fn lock(&self) -> MutexGuard<'_, [Window; Refusal::COUNT]> {
        self.windows.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(last: u32) -> Remote {
        Remote::Ip(IpAddr::from(last.to_be_bytes()))
    }

    fn counts(unlogged: u64, total: u64) -> Option<Counts> {
        Some(Counts { unlogged, total })
    }

    #[test]
    fn a_remote_is_logged_once_in_a_window_and_the_rest_is_counted() {
        let refusals = Refusals::default();
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let count = |remote, secs| refusals.count_at(Refusal::Alpn, ip(remote), at(secs));
        assert_eq!(count(1, 0), counts(0, 1));
        assert_eq!(count(1, 1), None);
        assert_eq!(count(1, 59), None);
        assert_eq!(count(2, 59), counts(2, 4));
        assert_eq!(count(1, 60), counts(0, 5));
        assert_eq!(count(1, 61), None);
        assert_eq!(count(1, 500), counts(1, 7));
    }

    #[test]
    fn many_remotes_take_no_more_lines_or_memory_than_a_few() {
        let refusals = Refusals::default();
        let start = Instant::now();
        let logged = |from: u32, now| {
            (from..from + 100_000)
                .filter(|n| refusals.count_at(Refusal::Handshake, ip(*n), now).is_some())
                .count()
        };
        assert_eq!(logged(0, start), REMOTES);
        assert_eq!(logged(200_000, start + WINDOW / 2), 0);
        assert_eq!(logged(400_000, start + WINDOW), REMOTES);
        let window = &refusals.lock()[Refusal::Handshake as usize];
        assert_eq!((window.logged.len(), window.total), (REMOTES, 300_000));
    }

    #[test]
    fn one_reason_does_not_hide_another() {
        let refusals = Refusals::default();
        let now = Instant::now();
        for n in 0..100 {
            refusals.count_at(Refusal::Handshake, ip(n), now);
        }
        for refusal in [Refusal::Accepting, Refusal::Alpn, Refusal::Handler] {
            assert_eq!(refusals.count_at(refusal, ip(1), now), counts(0, 1));
        }
    }

    #[test]
    fn a_new_port_is_not_a_new_remote() {
        let refusals = Refusals::default();
        let remote = |addr: &str| IncomingAddr::Ip(addr.parse().unwrap());
        let count = |addr| refusals.count(Refusal::Accepting, &remote(addr));
        assert_eq!(count("192.0.2.1:1"), counts(0, 1));
        assert_eq!(count("192.0.2.1:2"), None);
        assert_eq!(count("[::ffff:192.0.2.1]:3"), None);
        assert_eq!(count("192.0.2.2:1"), counts(2, 4));
    }
}
