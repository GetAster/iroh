//! Fuzz entry point (vendored copy, `--cfg fuzzing` only). Calls the real receiver parser
//! on a multicast datagram and returns the peers it would hand to the discovery callback.
use std::{net::IpAddr, str::FromStr};

use hickory_proto::rr::Name;

use crate::{Peer, sender::MdnsMsg};

/// Parses `buf` exactly as the receive loop does. `Some(peers)` for a response, `None` otherwise.
pub fn handle_datagram(buf: &[u8], service: &str, from: IpAddr) -> Option<Vec<(String, Peer)>> {
    let service_name = Name::from_str(service).ok()?;
    match crate::receiver::handle_msg(buf, &service_name, from)? {
        MdnsMsg::Response(map) => Some(map.into_iter().collect()),
        _ => Some(Vec::new()),
    }
}
