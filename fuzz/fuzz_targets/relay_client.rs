#![no_main]
//! Relay protocol, client side, hostile relay. First byte selects the sub-target.
use iroh_relay::{fuzz_api, http::ProtocolVersion};
use libfuzzer_sys::fuzz_target;

fn version(b: u8) -> ProtocolVersion {
    match b % 3 {
        0 => ProtocolVersion::V1,
        1 => ProtocolVersion::V2,
        _ => ProtocolVersion::V3,
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((sel, rest)) = data.split_first() else {
        return;
    };
    match sel % 3 {
        // One websocket binary message, decoded as the client does.
        0 => {
            let Some((v, frame)) = rest.split_first() else {
                return;
            };
            fuzz_api::relay_to_client(frame, version(*v));
        }
        // Datagram frame, then the re-batching the relay transport applies to it.
        1 => {
            let Some((v, rest)) = rest.split_first() else {
                return;
            };
            let Some((n, rest)) = rest.split_first() else {
                return;
            };
            let n = (*n as usize).min(rest.len());
            fuzz_api::relay_to_client_datagrams(&rest[n..], version(*v), &rest[..n]);
        }
        // Handshake: up to three server frames, each prefixed by a length byte.
        _ => {
            let Some((u, mut rest)) = rest.split_first() else {
                return;
            };
            let mut frames = Vec::new();
            while frames.len() < 3 && !rest.is_empty() {
                let (len, tail) = rest.split_first().expect("non-empty");
                let n = if frames.len() == 2 {
                    tail.len()
                } else {
                    (*len as usize).min(tail.len())
                };
                frames.push(tail[..n].to_vec());
                rest = &tail[n..];
            }
            let url = if u & 1 == 0 {
                None
            } else {
                Some("https://relay.example.com")
            };
            fuzz_api::handshake_client(frames, url);
        }
    }
});
