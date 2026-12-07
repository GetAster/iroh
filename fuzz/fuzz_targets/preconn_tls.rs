#![no_main]
//! Pre-connection input at 1.6: disco is gone, the QUIC handshake is what remains. Drives iroh's
//! TLS (raw public key) configuration. First byte selects the sub-target.
use iroh::fuzz_api;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((sel, rest)) = data.split_first() else {
        return;
    };
    match sel % 3 {
        0 => fuzz_api::server_reads_client_hello(rest),
        1 => {
            if rest.len() < 32 {
                return;
            }
            let peer: [u8; 32] = rest[..32].try_into().expect("32 bytes");
            fuzz_api::client_reads_server_hello(&rest[32..], peer);
        }
        _ => {
            if rest.len() < 34 {
                return;
            }
            let peer: [u8; 32] = rest[..32].try_into().expect("32 bytes");
            let ee_len = (rest[32] as usize).min(rest.len() - 34);
            let inter_len = rest[33] as usize;
            let body = &rest[34..];
            let (ee, tail) = body.split_at(ee_len);
            let inter = &tail[..inter_len.min(tail.len())];
            let name = String::from_utf8_lossy(&tail[inter.len()..]).into_owned();
            fuzz_api::verify_certs(ee, inter, &name, peer);
        }
    }
});
