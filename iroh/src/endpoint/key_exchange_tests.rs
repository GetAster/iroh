//! The TLS key exchange policy of peer and infrastructure connections.
//!
//! Peers negotiate only `X25519MLKEM768`; infrastructure prefers it and falls
//! back to X25519. Every wait below is on a handshake outcome. The timeouts
//! are hang guards: a handshake that is refused must produce an error, not
//! run into one.

use std::{io, net::TcpStream, sync::Arc, time::Duration};

use n0_error::{Result, StdResultExt};
use n0_future::time;
use n0_tracing_test::traced_test;
use noq::ConnectionError;
use rustls::{
    AlertDescription, NamedGroup,
    crypto::{CryptoProvider, aws_lc_rs},
};

use crate::{
    Endpoint, RelayMode,
    endpoint::{ConnectError, ConnectingError, Connection, presets},
    test_utils::run_relay_server_with_tls,
    tls::{CaTlsConfig, pq_only_provider, pq_preferred_provider},
};

const ALPN: &[u8] = b"n0/iroh/kx-test";

/// Hang guard only: every handshake below ends by itself.
const HANG_GUARD: Duration = Duration::from_secs(30);

fn provider_with(groups: &[NamedGroup]) -> Arc<CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    let all = [
        aws_lc_rs::kx_group::X25519MLKEM768,
        aws_lc_rs::kx_group::SECP256R1MLKEM768,
        aws_lc_rs::kx_group::X25519,
    ];
    provider.kx_groups = groups
        .iter()
        .map(|name| {
            *all.iter()
                .find(|group| group.name() == *name)
                .expect("known group")
        })
        .collect();
    Arc::new(provider)
}

async fn bind(peer_provider: Option<Arc<CryptoProvider>>) -> Result<Endpoint> {
    let mut builder = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .alpns(vec![ALPN.to_vec()]);
    if let Some(provider) = peer_provider {
        builder = builder.crypto_provider(provider);
    }
    Ok(builder.bind().await?)
}

/// Accepts one connection and returns the server side's handshake outcome.
fn accept_one(server: &Endpoint) -> tokio::task::JoinHandle<Result<Connection, ConnectingError>> {
    let server = server.clone();
    tokio::spawn(async move {
        let incoming = server.accept().await.expect("endpoint open");
        incoming.await
    })
}

/// Dials `server` and returns both sides' handshake outcomes.
async fn dial(
    client: &Endpoint,
    server: &Endpoint,
) -> (
    Result<Connection, ConnectError>,
    Result<Connection, ConnectingError>,
) {
    let accepted = accept_one(server);
    let dialed = time::timeout(HANG_GUARD, client.connect(server.addr(), ALPN))
        .await
        .expect("dial must finish with a result, not hang");
    let accepted = time::timeout(HANG_GUARD, accepted)
        .await
        .expect("accept must finish with a result, not hang")
        .expect("accept task panicked");
    (dialed, accepted)
}

/// The TLS alert a refused handshake failed with, found in the error's source chain.
fn crypto_alert(err: &(dyn std::error::Error + 'static)) -> Option<u8> {
    let mut current = Some(err);
    while let Some(err) = current {
        let code = match err.downcast_ref::<ConnectionError>() {
            // Detected locally.
            Some(ConnectionError::TransportError(err)) => Some(u64::from(err.code)),
            // Sent by the peer as a connection close.
            Some(ConnectionError::ConnectionClosed(close)) => Some(u64::from(close.error_code)),
            _ => None,
        };
        if let Some(code) = code.filter(|code| (0x100..0x200).contains(code)) {
            return Some((code - 0x100) as u8);
        }
        current = err.source();
    }
    None
}

fn alert_code(alert: AlertDescription) -> u8 {
    u8::from(alert)
}

#[tokio::test]
#[traced_test]
async fn default_peers_negotiate_the_hybrid() -> Result {
    let server = bind(None).await?;
    let client = bind(None).await?;
    let (dialed, accepted) = dial(&client, &server).await;
    let dialed = dialed.anyerr()?;
    let accepted = accepted.anyerr()?;
    assert_eq!(
        dialed.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        accepted.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    Ok(())
}

/// A client whose first group is X25519 sends only an X25519 key share, and the
/// server must ask again for the hybrid: the group order released builds used.
#[tokio::test]
#[traced_test]
async fn x25519_first_client_reaches_the_hybrid_through_a_retry() -> Result {
    let server = bind(None).await?;
    let client = bind(Some(provider_with(&[
        NamedGroup::X25519,
        NamedGroup::X25519MLKEM768,
    ])))
    .await?;
    let (dialed, accepted) = dial(&client, &server).await;
    let dialed = dialed.anyerr()?;
    let accepted = accepted.anyerr()?;
    assert_eq!(
        dialed.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        accepted.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    Ok(())
}

/// The first group the server also supports is picked even when the client's
/// key share is for another group.
#[tokio::test]
#[traced_test]
async fn unsupported_first_share_is_retried_for_the_hybrid() -> Result {
    let server = bind(None).await?;
    let client = bind(Some(provider_with(&[
        NamedGroup::secp256r1MLKEM768,
        NamedGroup::X25519MLKEM768,
    ])))
    .await?;
    let (dialed, accepted) = dial(&client, &server).await;
    assert_eq!(
        dialed.anyerr()?.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        accepted.anyerr()?.negotiated_key_exchange_group(),
        Some(NamedGroup::X25519MLKEM768)
    );
    Ok(())
}

/// An X25519-only client against a default server: the ClientHello fits one
/// Initial, and the server's `handshake_failure` reaches both sides.
#[tokio::test]
#[traced_test]
async fn x25519_only_client_is_refused_by_a_default_server() -> Result {
    let server = bind(None).await?;
    let client = bind(Some(provider_with(&[NamedGroup::X25519]))).await?;
    let (dialed, accepted) = dial(&client, &server).await;
    let dialed = dialed.expect_err("a classical-only client must be refused");
    let accepted = accepted.expect_err("the server must refuse a classical-only client");
    assert_eq!(
        crypto_alert(&dialed),
        Some(alert_code(AlertDescription::HandshakeFailure)),
        "{dialed:?}"
    );
    assert_eq!(
        crypto_alert(&accepted),
        Some(alert_code(AlertDescription::HandshakeFailure)),
        "{accepted:?}"
    );
    Ok(())
}

/// A default client against an X25519-only server: the pq-only ClientHello is
/// split across Initial packets, and the refusal still reaches the dialer.
#[tokio::test]
#[traced_test]
async fn default_client_is_refused_by_an_x25519_only_server() -> Result {
    let server = bind(Some(provider_with(&[NamedGroup::X25519]))).await?;
    let client = bind(None).await?;
    let (dialed, accepted) = dial(&client, &server).await;
    let dialed = dialed.expect_err("a pq-only client must be refused by a classical-only server");
    let accepted = accepted.expect_err("the server must refuse a pq-only client");
    assert_eq!(
        crypto_alert(&dialed),
        Some(alert_code(AlertDescription::HandshakeFailure)),
        "{dialed:?}"
    );
    assert_eq!(
        crypto_alert(&accepted),
        Some(alert_code(AlertDescription::HandshakeFailure)),
        "{accepted:?}"
    );
    Ok(())
}

/// The preset's infrastructure provider is the one the endpoint's TLS config uses.
#[tokio::test]
#[traced_test]
async fn presets_split_peer_and_infrastructure_providers() -> Result {
    let ep = bind(None).await?;
    let names: Vec<_> = ep
        .tls_config()
        .crypto_provider()
        .kx_groups
        .iter()
        .map(|group| group.name())
        .collect();
    assert_eq!(names, [NamedGroup::X25519MLKEM768, NamedGroup::X25519]);

    let ep = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .infrastructure_crypto_provider(Arc::new(pq_only_provider()))
        .bind()
        .await?;
    let names: Vec<_> = ep
        .tls_config()
        .crypto_provider()
        .kx_groups
        .iter()
        .map(|group| group.name())
        .collect();
    assert_eq!(names, [NamedGroup::X25519MLKEM768]);
    Ok(())
}

/// Completes a TLS handshake with `addr` using `config`, on a blocking thread.
async fn tls_handshake(
    config: Arc<rustls::ClientConfig>,
    addr: std::net::SocketAddr,
) -> io::Result<Option<NamedGroup>> {
    tokio::task::spawn_blocking(move || {
        let mut sock = TcpStream::connect(addr)?;
        let mut conn =
            rustls::ClientConnection::new(config, "localhost".try_into().expect("valid name"))
                .map_err(io::Error::other)?;
        while conn.is_handshaking() {
            conn.complete_io(&mut sock)?;
        }
        Ok(conn
            .negotiated_key_exchange_group()
            .map(|group| group.name()))
    })
    .await
    .expect("handshake thread panicked")
}

fn is_handshake_failure_alert(err: &io::Error) -> bool {
    err.get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
        .is_some_and(|err| {
            matches!(
                err,
                rustls::Error::AlertReceived(AlertDescription::HandshakeFailure)
            )
        })
}

async fn x25519_only_relay() -> Result<(
    crate::RelayMap,
    std::net::SocketAddr,
    iroh_relay::server::Server,
)> {
    let (_certs, server_config) =
        iroh_relay::server::testing::self_signed_tls_certs_and_config_with_provider(provider_with(
            &[NamedGroup::X25519],
        ));
    let (map, _url, server) =
        run_relay_server_with_tls(false, Arc::new(iroh_relay::server::AllowAll), server_config)
            .await?;
    let addr = server.https_addr().expect("https configured");
    Ok((map, addr, server))
}

/// The default infrastructure provider falls back to X25519 against a relay
/// that cannot do the hybrid, and a pq-only one is refused.
#[tokio::test]
#[traced_test]
async fn infrastructure_prefers_the_hybrid_and_falls_back_to_x25519() -> Result {
    let (relay_map, relay_addr, _relay) = x25519_only_relay().await?;

    // The endpoint reaches the relay through the same config `tls_config` returns.
    let ep = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Custom(relay_map.clone()))
        .ca_tls_config(CaTlsConfig::insecure_skip_verify())
        .bind()
        .await?;
    time::timeout(HANG_GUARD, ep.online())
        .await
        .expect("an endpoint with the default infrastructure provider reaches the relay");
    let group = time::timeout(
        HANG_GUARD,
        tls_handshake(Arc::new(ep.tls_config().clone()), relay_addr),
    )
    .await
    .expect("handshake finishes")?;
    assert_eq!(group, Some(NamedGroup::X25519));

    let strict = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .ca_tls_config(CaTlsConfig::insecure_skip_verify())
        .infrastructure_crypto_provider(Arc::new(pq_only_provider()))
        .bind()
        .await?;
    let err = time::timeout(
        HANG_GUARD,
        tls_handshake(Arc::new(strict.tls_config().clone()), relay_addr),
    )
    .await
    .expect("handshake finishes")
    .expect_err("a pq-only infrastructure provider must be refused by an X25519-only relay");
    assert!(is_handshake_failure_alert(&err), "{err:?}");
    Ok(())
}

/// A default-provider client config against a server offering the hybrid
/// negotiates it without a retry-dependent fallback.
#[tokio::test]
#[traced_test]
async fn infrastructure_negotiates_the_hybrid_with_a_capable_relay() -> Result {
    let (_certs, server_config) =
        iroh_relay::server::testing::self_signed_tls_certs_and_config_with_provider(Arc::new(
            pq_preferred_provider(),
        ));
    let (_map, _url, relay) =
        run_relay_server_with_tls(false, Arc::new(iroh_relay::server::AllowAll), server_config)
            .await?;
    let addr = relay.https_addr().expect("https configured");
    let ep = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .ca_tls_config(CaTlsConfig::insecure_skip_verify())
        .bind()
        .await?;
    let group = time::timeout(
        HANG_GUARD,
        tls_handshake(Arc::new(ep.tls_config().clone()), addr),
    )
    .await
    .expect("handshake finishes")?;
    assert_eq!(group, Some(NamedGroup::X25519MLKEM768));
    Ok(())
}
