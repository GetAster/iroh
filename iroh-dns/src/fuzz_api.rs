//! Entry points for the fuzz harnesses in `fuzz/`. Compiled only under `--cfg fuzzing`.

use iroh_base::SecretKey;

use crate::{
    endpoint_info::EndpointInfo,
    pkarr::{SignedPacket, fuzz_sign_raw},
};

/// A discovery record a publisher signed with its own key: arbitrary DNS payload, valid signature.
/// Runs the full receive path: verify, parse, extract TXT records, build `EndpointInfo`.
pub fn signed_packet_with_valid_signature(seed: [u8; 32], timestamp: u64, dns: &[u8]) {
    let key = SecretKey::from_bytes(&seed);
    let bytes = fuzz_sign_raw(&key, timestamp, dns);
    if let Ok(packet) = SignedPacket::from_bytes(&bytes) {
        let _ = packet.all_txt_records();
        let _ = packet.txt_records("_iroh");
        let _ = packet.timestamp();
        let _ = EndpointInfo::from_pkarr_signed_packet(&packet);
    }
}
