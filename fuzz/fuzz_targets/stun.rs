#![no_main]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use korsosql_server::{stun_binding_reply, STUN_MAGIC};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 19 {
        return;
    }
    let (address, request) = data.split_at(19);
    let port = u16::from_be_bytes([address[0], address[1]]);
    let ip = if address[2] % 2 == 0 {
        IpAddr::V4(Ipv4Addr::new(address[3], address[4], address[5], address[6]))
    } else {
        let mut octets = [0u8; 16];
        octets.copy_from_slice(&address[3..19]);
        IpAddr::V6(Ipv6Addr::from(octets))
    };
    let from = SocketAddr::new(ip, port);
    let Some(reply) = stun_binding_reply(request, from) else {
        return;
    };
    assert!(request.len() >= 20 && request[0..2] == [0x00, 0x01]);
    assert!(reply.len() <= request.len() + 24);
    assert_eq!(&reply[4..8], &STUN_MAGIC.to_be_bytes());
    assert_eq!(&reply[8..20], &request[8..20]);
    let declared = u16::from_be_bytes([reply[2], reply[3]]) as usize;
    assert_eq!(declared + 20, reply.len());
});
