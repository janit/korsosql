use std::net::{IpAddr, SocketAddr};
use std::time::Instant;

use korsosql_translate::Action;

pub const APP_TABLES: &[(&str, &[Action])] = &[
    ("steissin_piikki", &[Action::Insert, Action::Update]),
    ("asukkaat", &[Action::Insert, Action::Delete]),
];

pub const STUN_MAGIC: u32 = 0x2112_A442;

pub fn refusal(changes: &[(Action, Option<String>)], writer: bool) -> Option<&'static str> {
    if changes.is_empty() {
        return Some("Tää ei muuta mitään, ei oo mitään jaettavaa.");
    }
    if writer {
        return None;
    }
    let allowed = changes
        .iter()
        .all(|(action, table)| visitor_may(*action, table.as_deref()));
    (!allowed).then_some(
        "Ei lupaa: vieraat saa vaan sen mitä Piikki Pro tekee: lisätä ja muuttaa taulua steissin_piikki, ja avata ja sulkea oman piikin taulussa asukkaat. Muuhun tarvii kirjottajan avaimen.",
    )
}

pub fn visitor_may(action: Action, table: Option<&str>) -> bool {
    APP_TABLES
        .iter()
        .any(|(name, actions)| table == Some(*name) && actions.contains(&action))
}

pub fn same_secret(expected: &[u8], given: &[u8]) -> bool {
    if expected.len() != given.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in expected.iter().zip(given) {
        difference |= a ^ b;
    }
    difference == 0
}

pub struct Bucket {
    allowance: Allowance,
    last: Instant,
}

impl Bucket {
    pub fn full(burst: f64) -> Self {
        Bucket {
            allowance: Allowance::full(burst),
            last: Instant::now(),
        }
    }

    pub fn take(&mut self, burst: f64, per_second: f64) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        self.allowance.take_after(elapsed, burst, per_second)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allowance {
    value: f64,
}

impl Allowance {
    pub fn full(burst: f64) -> Self {
        Allowance { value: burst }
    }

    pub fn value(self) -> f64 {
        self.value
    }

    pub fn take_after(&mut self, elapsed_seconds: f64, burst: f64, per_second: f64) -> bool {
        let refill = if elapsed_seconds.is_finite() && elapsed_seconds > 0.0 {
            elapsed_seconds * per_second
        } else {
            0.0
        };
        self.value = (self.value + refill).min(burst);
        if self.value < 1.0 {
            return false;
        }
        self.value -= 1.0;
        true
    }
}

pub fn stun_binding_reply(request: &[u8], from: SocketAddr) -> Option<Vec<u8>> {
    if request.len() < 20
        || request[0..2] != [0x00, 0x01]
        || request[4..8] != STUN_MAGIC.to_be_bytes()
    {
        return None;
    }
    let body_len = u16::from_be_bytes([request[2], request[3]]) as usize;
    if !body_len.is_multiple_of(4) || 20 + body_len != request.len() {
        return None;
    }
    let transaction = &request[8..20];
    let port = from.port() ^ (STUN_MAGIC >> 16) as u16;
    let ip = match from.ip() {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        v4 => v4,
    };
    let mut value = vec![0x00];
    match ip {
        IpAddr::V4(v4) => {
            value.push(0x01);
            value.extend_from_slice(&port.to_be_bytes());
            let xored = u32::from_be_bytes(v4.octets()) ^ STUN_MAGIC;
            value.extend_from_slice(&xored.to_be_bytes());
        }
        IpAddr::V6(v6) => {
            value.push(0x02);
            value.extend_from_slice(&port.to_be_bytes());
            let mut key = STUN_MAGIC.to_be_bytes().to_vec();
            key.extend_from_slice(transaction);
            value.extend(v6.octets().iter().zip(key).map(|(a, b)| a ^ b));
        }
    }
    let mut reply = Vec::with_capacity(20 + 4 + value.len());
    reply.extend_from_slice(&[0x01, 0x01]);
    reply.extend_from_slice(&((4 + value.len()) as u16).to_be_bytes());
    reply.extend_from_slice(&STUN_MAGIC.to_be_bytes());
    reply.extend_from_slice(transaction);
    reply.extend_from_slice(&[0x00, 0x20]);
    reply.extend_from_slice(&(value.len() as u16).to_be_bytes());
    reply.extend_from_slice(&value);
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stun_reply_carries_the_xored_ipv4_address_and_port() {
        let mut request = vec![0x00, 0x01, 0x00, 0x00];
        request.extend_from_slice(&STUN_MAGIC.to_be_bytes());
        request.extend_from_slice(&[7u8; 12]);
        let from: SocketAddr = "203.0.113.5:54321".parse().unwrap();
        let reply = stun_binding_reply(&request, from).unwrap();
        assert_eq!(&reply[0..2], &[0x01, 0x01]);
        assert_eq!(&reply[8..20], &[7u8; 12]);
        assert_eq!(&reply[20..22], &[0x00, 0x20]);
        let port = u16::from_be_bytes([reply[26], reply[27]]) ^ (STUN_MAGIC >> 16) as u16;
        let ip = u32::from_be_bytes([reply[28], reply[29], reply[30], reply[31]]) ^ STUN_MAGIC;
        assert_eq!(port, 54321);
        assert_eq!(
            std::net::Ipv4Addr::from(ip),
            std::net::Ipv4Addr::new(203, 0, 113, 5)
        );
    }

    #[test]
    fn stun_ignores_anything_that_is_not_a_binding_request() {
        let from: SocketAddr = "203.0.113.5:1".parse().unwrap();
        assert!(stun_binding_reply(b"hello", from).is_none());
        let mut wrong_type = vec![0x01, 0x01, 0x00, 0x00];
        wrong_type.extend_from_slice(&STUN_MAGIC.to_be_bytes());
        wrong_type.extend_from_slice(&[0u8; 12]);
        assert!(stun_binding_reply(&wrong_type, from).is_none());
    }

    #[test]
    fn visitors_may_only_make_the_changes_the_app_makes() {
        let insert = |t: &str| vec![(Action::Insert, Some(t.to_string()))];
        assert_eq!(refusal(&insert("steissin_piikki"), false), None);
        assert_eq!(refusal(&insert("asukkaat"), false), None);
        assert!(refusal(&[(Action::Update, Some("asukkaat".to_string()))], false).is_some());
        assert!(refusal(&insert("mestat"), false).is_some());
        assert!(refusal(
            &[(Action::Delete, Some("steissin_piikki".to_string()))],
            false
        )
        .is_some());
        assert_eq!(
            refusal(&[(Action::Delete, Some("asukkaat".to_string()))], false),
            None
        );
        assert_eq!(
            refusal(
                &[(Action::Delete, Some("steissin_piikki".to_string()))],
                true
            ),
            None
        );
        assert!(refusal(&[], true).is_some());
    }

    #[test]
    fn an_allowance_refuses_once_its_burst_is_spent() {
        let mut allowance = Allowance::full(3.0);
        assert!(allowance.take_after(0.0, 3.0, 1.0));
        assert!(allowance.take_after(0.0, 3.0, 1.0));
        assert!(allowance.take_after(0.0, 3.0, 1.0));
        assert!(!allowance.take_after(0.0, 3.0, 1.0));
        assert!(allowance.take_after(1.0, 3.0, 1.0));
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;
    use std::net::{Ipv4Addr, SocketAddrV4};

    const ACTIONS: [Action; 10] = [
        Action::Read,
        Action::Transaction,
        Action::Insert,
        Action::Update,
        Action::Delete,
        Action::Create,
        Action::Alter,
        Action::Drop,
        Action::Truncate,
        Action::Rename,
    ];
    const TABLES: [Option<&str>; 6] = [
        None,
        Some("steissin_piikki"),
        Some("asukkaat"),
        Some("mestat"),
        Some("korso_tekija"),
        Some("alkot"),
    ];

    #[kani::proof]
    #[kani::unwind(17)]
    fn visitors_only_get_the_operations_piikki_pro_uses() {
        for action in ACTIONS {
            for table in TABLES {
                let expected = matches!(
                    (action, table),
                    (Action::Insert | Action::Update, Some("steissin_piikki"))
                        | (Action::Insert | Action::Delete, Some("asukkaat"))
                );
                assert_eq!(visitor_may(action, table), expected);
            }
        }
    }

    #[kani::proof]
    #[kani::unwind(6)]
    fn same_secret_is_plain_equality() {
        let expected: [u8; 4] = kani::any();
        let given: [u8; 4] = kani::any();
        let given_len: usize = kani::any_where(|n: &usize| *n <= 4);
        assert_eq!(
            same_secret(&expected, &given[..given_len]),
            expected[..] == given[..given_len]
        );
    }

    #[kani::proof]
    fn an_allowance_stays_between_zero_and_its_burst() {
        let burst: f64 = kani::any_where(|b: &f64| *b >= 1.0 && *b <= 1000.0);
        let rate: f64 = kani::any_where(|r: &f64| *r >= 0.0 && *r <= 1000.0);
        let start: f64 = kani::any_where(|v: &f64| *v >= 0.0 && *v <= burst);
        let elapsed: f64 = kani::any();
        let mut allowance = Allowance { value: start };
        let granted = allowance.take_after(elapsed, burst, rate);
        assert!(allowance.value() >= 0.0);
        assert!(allowance.value() <= burst);
        if !granted {
            assert!(allowance.value() < 1.0);
        }
    }

    #[kani::proof]
    #[kani::unwind(30)]
    fn stun_never_panics_and_never_amplifies_more_than_twelve_bytes() {
        let len: usize = kani::any_where(|n: &usize| *n <= 28);
        let bytes: [u8; 28] = kani::any();
        let request = &bytes[..len];
        let from = SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::from(kani::any::<u32>()),
            kani::any(),
        ));
        if let Some(reply) = stun_binding_reply(request, from) {
            assert!(request.len() >= 20);
            assert_eq!(&request[0..2], &[0x00, 0x01]);
            assert!(reply.len() <= request.len() + 12);
            assert_eq!(&reply[8..20], &request[8..20]);
        }
    }
}
