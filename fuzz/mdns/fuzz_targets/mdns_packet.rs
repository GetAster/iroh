#![no_main]
//! Multicast DNS datagram as received by iroh-mdns-address-lookup 0.4.0 (via swarm-discovery's
//! receiver), then the same peer-to-EndpointInfo conversion it applies. Byte 0 picks the
//! source address family; the service name is the one iroh uses by default.
use iroh_dns::endpoint_info::{EndpointData, EndpointInfo, UserData};
use iroh_base::{RelayUrl, SecretKey};
use libfuzzer_sys::fuzz_target;
use std::{collections::BTreeSet, net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr}};

fuzz_target!(|data: &[u8]| {
    let Some((sel, buf)) = data.split_first() else {
        return;
    };
    // Datagrams are read into a 1472-byte buffer.
    let buf = &buf[..buf.len().min(1472)];
    let from = if sel & 1 == 0 {
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 9))
    } else {
        IpAddr::V6(Ipv6Addr::LOCALHOST)
    };
    let Some(peers) = swarm_discovery::fuzz_api::handle_datagram(buf, "_irohv1._udp.local.", from) else {
        return;
    };
    let id = SecretKey::from_bytes(&[9u8; 32]).public();
    for (_peer_id, peer) in peers {
        let ip_addrs: BTreeSet<SocketAddr> = peer
            .addrs()
            .iter()
            .map(|(ip, port)| SocketAddr::new(*ip, *port))
            .collect();
        let mut d = EndpointData::from(ip_addrs);
        if let Some(Some(u)) = peer.txt_attribute("relay") {
            if let Ok(url) = u.parse::<RelayUrl>() {
                d.add_relay_url(url);
            }
        }
        if let Some(Some(u)) = peer.txt_attribute("user-data") {
            d.set_user_data(u.parse::<UserData>().ok());
        }
        let _ = EndpointInfo::from_parts(id, d);
    }
});
