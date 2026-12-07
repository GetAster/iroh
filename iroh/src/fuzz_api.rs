//! Entry points for the fuzz harnesses in `fuzz/`. Compiled only under `--cfg fuzzing`.
//!
//! Disco is gone at this pin: peers hole-punch with QUIC NAT traversal inside the QUIC
//! connection. What an unauthenticated peer can still send before a connection exists is the
//! QUIC handshake, so these drive iroh's TLS configuration (raw public keys) with attacker bytes.

use std::sync::Arc;

use iroh_base::SecretKey;
use noq_proto::{
    Side,
    crypto::{ClientConfig as _, ServerConfig as _, Session},
    fuzzing::TransportParameters,
};
use rustls::{
    client::danger::ServerCertVerifier,
    pki_types::{CertificateDer, ServerName, UnixTime},
    server::danger::ClientCertVerifier,
};

use crate::tls::{TlsConfig, default_provider};

fn tls() -> TlsConfig {
    TlsConfig::new(SecretKey::from_bytes(&[5u8; 32]), 8, default_provider())
}

fn params(side: Side) -> TransportParameters {
    // Empty parameter blob decodes to the protocol defaults.
    TransportParameters::read(side, &mut &[][..]).expect("default params")
}

/// Server session: `data` arrives as the client's CRYPTO stream (ClientHello).
pub fn server_reads_client_hello(data: &[u8]) {
    let Ok(cfg) = tls().make_server_config(false) else {
        return;
    };
    let mut session: Box<dyn Session> = cfg.start_session(1, &params(Side::Server));
    let _ = session.read_handshake(data);
    let mut out = Vec::new();
    let _ = session.write_handshake(&mut out);
}

/// Client session: `data` arrives as the hostile server's CRYPTO stream (ServerHello).
pub fn client_reads_server_hello(data: &[u8], peer: [u8; 32]) {
    let Ok(cfg) = tls().make_client_config(false) else {
        return;
    };
    let Ok(peer_id) = iroh_base::EndpointId::from_bytes(&peer) else {
        return;
    };
    let name = crate::tls::name::encode(peer_id);
    let Ok(mut session) = cfg.start_session(1, &name, &params(Side::Client)) else {
        return;
    };
    let mut out = Vec::new();
    let _ = session.write_handshake(&mut out);
    let _ = session.read_handshake(data);
    let _ = session.write_handshake(&mut out);
}

/// Calls iroh's certificate verifiers directly with a peer-chosen certificate chain.
pub fn verify_certs(end_entity: &[u8], intermediate: &[u8], name: &str, peer: [u8; 32]) {
    let server = crate::tls::verifier_for_fuzz_server();
    let client = crate::tls::verifier_for_fuzz_client();
    let ee = CertificateDer::from(end_entity.to_vec());
    let inter = [CertificateDer::from(intermediate.to_vec())];
    let now = UnixTime::now();
    let sn = ServerName::try_from(name.to_string());
    if let Ok(sn) = sn {
        let _ = server.verify_server_cert(&ee, &[], &sn, &[], now);
        let _ = server.verify_server_cert(&ee, &inter, &sn, &[], now);
    }
    if let Ok(id) = iroh_base::EndpointId::from_bytes(&peer) {
        let n = crate::tls::name::encode(id);
        if let Ok(sn) = ServerName::try_from(n) {
            let _ = server.verify_server_cert(&ee, &[], &sn, &[], now);
        }
    }
    let _ = client.verify_client_cert(&ee, &[], now);
    let _ = client.verify_client_cert(&ee, &inter, now);
    let _ = Arc::new(());
}

/// Real ClientHello bytes (client CRYPTO stream) and ServerHello flight (server CRYPTO stream)
/// from an in-memory handshake, used as corpus seeds.
pub fn dump_seed_flights() -> (Vec<u8>, Vec<u8>) {
    let client_cfg = tls().make_client_config(false).expect("client cfg");
    let server_cfg = tls().make_server_config(false).expect("server cfg");
    let peer = SecretKey::from_bytes(&[5u8; 32]).public();
    let name = crate::tls::name::encode(peer);
    let mut c = client_cfg
        .start_session(1, &name, &params(Side::Client))
        .expect("client session");
    let mut s = server_cfg.start_session(1, &params(Side::Server));
    let mut hello = Vec::new();
    let _ = c.write_handshake(&mut hello);
    let _ = s.read_handshake(&hello);
    let mut flight = Vec::new();
    let _ = s.write_handshake(&mut flight);
    (hello, flight)
}
