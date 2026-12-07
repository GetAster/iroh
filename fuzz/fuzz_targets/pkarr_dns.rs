#![no_main]
//! pkarr signed packets and DNS TXT discovery records. First byte selects the sub-target.
use iroh_base::SecretKey;
use iroh_dns::{endpoint_info::EndpointInfo, fuzz_api, pkarr::SignedPacket};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((sel, rest)) = data.split_first() else {
        return;
    };
    match sel % 4 {
        // Raw bytes as a relay payload from an arbitrary (but fixed) key: mostly stops at the
        // signature check, exercising the length and key handling.
        0 => {
            let key = SecretKey::from_bytes(&[1u8; 32]).public();
            let _ = SignedPacket::from_relay_payload(&key, rest);
            let _ = SignedPacket::from_bytes(rest);
        }
        // Valid signature over fuzz-chosen DNS bytes, then the whole receive path.
        1 => {
            if rest.len() < 40 {
                return;
            }
            let seed: [u8; 32] = rest[..32].try_into().expect("32 bytes");
            let ts = u64::from_be_bytes(rest[32..40].try_into().expect("8 bytes"));
            fuzz_api::signed_packet_with_valid_signature(seed, ts, &rest[40..]);
        }
        // TXT lookup results: strings separated by 0 bytes, name from a valid key.
        2 => {
            let id = SecretKey::from_bytes(&[2u8; 32]).public();
            let name = format!("_iroh.{}.dns.iroh.link", data_encoding_z32(id.as_bytes()));
            let strings: Vec<String> = rest
                .split(|b| *b == 0)
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .collect();
            let _ = EndpointInfo::from_txt_lookup(name, strings.into_iter());
        }
        // Same, with the queried name under fuzz control too.
        _ => {
            let mut parts = rest.split(|b| *b == 0);
            let name = String::from_utf8_lossy(parts.next().unwrap_or(&[])).into_owned();
            let strings: Vec<String> = parts
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .collect();
            let _ = EndpointInfo::from_txt_lookup(name, strings.into_iter());
        }
    }
});

fn data_encoding_z32(bytes: &[u8]) -> String {
    // z-base-32 via the library's own encoder.
    iroh_base::PublicKey::from_bytes(bytes.try_into().expect("32 bytes"))
        .map(|k| k.to_z32())
        .unwrap_or_default()
}
