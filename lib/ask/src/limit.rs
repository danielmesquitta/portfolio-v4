//! Limits on how many questions the Ask AI endpoint accepts.
//!
//! Each question costs money at `OpenAI`, and the endpoint is public. So one
//! visitor gets a small budget, and the whole site gets a daily budget.
//!
//! This module holds the rules. The counts live in the Durable Object of the
//! Worker (`worker/src/ask_ai/limiter.rs`), which calls [`check`] with the counts it
//! stored and saves the new ones.

use std::fmt::Write as _;
use std::net::{IpAddr, Ipv6Addr};
use std::time::Duration;

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// Questions one visitor may ask in one [`VISITOR_WINDOW`].
pub const VISITOR_LIMIT: u32 = 20;

/// The time one visitor budget lasts. It starts at the visitor's first question.
pub const VISITOR_WINDOW: Duration = Duration::from_mins(10);

/// Questions the whole site accepts in one [`DAY`]. This bounds the cost when
/// many addresses ask at once.
pub const DAILY_LIMIT: u32 = 300;

/// The time the site budget lasts. It starts at the first question, not at
/// midnight.
pub const DAY: Duration = Duration::from_hours(24);

/// The bits of an IPv6 address that name the network: the first 64. An
/// internet provider gives one customer a whole /64 network, so the other 64
/// bits are free for the customer to choose.
const IPV6_NETWORK_BITS: u128 = !0 << 64;

/// What the limiter decided for one question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Verdict {
    /// The question may go to the model. It was counted.
    Allowed,
    /// This visitor used the budget for the current window.
    VisitorLimit,
    /// The site used its budget for the current day.
    DailyLimit,
    /// The store that holds the counts did not answer, so nothing was counted.
    /// The question must not go to the model: nobody knows the budget.
    Unavailable,
}

/// A count of questions since a start time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    /// When the first question of this window came, in milliseconds since 1970.
    pub start_ms: u64,
    /// The questions counted in this window.
    pub count: u32,
}

impl Window {
    /// True when a window of `length` that started at `start_ms` is over at
    /// `now_ms`.
    fn ended(self, length: Duration, now_ms: u64) -> bool {
        now_ms.saturating_sub(self.start_ms) >= milliseconds(length)
    }
}

/// The two counts after a question was allowed. The store must save both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counted {
    /// The count of the whole site.
    pub day: Window,
    /// The count of the visitor who asked.
    pub visitor: Window,
}

/// Decides whether a visitor may ask a question at `now_ms`.
///
/// `day` and `visitor` are the counts in the store, or `None` when the store
/// has none. A window that ended counts as none.
///
/// Returns [`Verdict::Allowed`] with the counts to save, or one of the two
/// limits with nothing to save: a refused question counts against no budget.
pub fn check(
    day: Option<Window>,
    visitor: Option<Window>,
    now_ms: u64,
) -> (Verdict, Option<Counted>) {
    let fresh = Window {
        start_ms: now_ms,
        count: 0,
    };
    let day = day.filter(|day| !day.ended(DAY, now_ms)).unwrap_or(fresh);
    if day.count >= DAILY_LIMIT {
        return (Verdict::DailyLimit, None);
    }
    let visitor = visitor
        .filter(|visitor| !visitor.ended(VISITOR_WINDOW, now_ms))
        .unwrap_or(fresh);
    if visitor.count >= VISITOR_LIMIT {
        return (Verdict::VisitorLimit, None);
    }
    let counted = Counted {
        day: Window {
            count: day.count + 1,
            ..day
        },
        visitor: Window {
            count: visitor.count + 1,
            ..visitor
        },
    };
    (Verdict::Allowed, Some(counted))
}

/// The latest start time of a visitor window that is over at `now_ms`. The
/// store removes every visitor count that started at this time or earlier.
/// `None` when no window can be over yet.
pub fn last_ended_visitor_start(now_ms: u64) -> Option<u64> {
    now_ms.checked_sub(milliseconds(VISITOR_WINDOW))
}

/// A time as whole milliseconds.
fn milliseconds(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

/// The address that the visitor budget counts for `ip`.
///
/// An IPv4 address counts as it is. An IPv6 address counts as its /64 network:
/// one visitor can pick any address in that network, and each address would
/// otherwise get a fresh budget. An IPv4 address written in IPv6 form
/// (`::ffff:203.0.113.7`) counts as the IPv4 address.
pub fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V4(address) => IpAddr::V4(address),
        IpAddr::V6(address) => {
            IpAddr::V6(Ipv6Addr::from_bits(address.to_bits() & IPV6_NETWORK_BITS))
        }
    }
}

/// The name of a visitor in the store: a hash of the network of `ip`, made
/// with the secret key `secret`, as hexadecimal digits.
///
/// The store never holds an address. Without the secret, nobody who reads the
/// store can find the address again.
///
/// # Panics
///
/// Never: HMAC accepts a key of any length.
pub fn visitor_key(secret: &str, ip: IpAddr) -> String {
    let mut hash = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .expect("HMAC accepts a key of any length");
    match network(ip) {
        IpAddr::V4(address) => hash.update(&address.octets()),
        IpAddr::V6(address) => hash.update(&address.octets()),
    }
    let mut key = String::with_capacity(64);
    for byte in hash.finalize().into_bytes() {
        write!(key, "{byte:02x}").expect("a write to a String cannot fail");
    }
    key
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::net::Ipv4Addr;

    use super::*;

    fn parse(address: &str) -> IpAddr {
        address.parse().expect("the test address is valid")
    }

    fn ip(last: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, last))
    }

    /// A store in memory that uses [`check`] the way the Worker does.
    #[derive(Default)]
    struct Store {
        day: Option<Window>,
        visitors: HashMap<IpAddr, Window>,
    }

    impl Store {
        fn ask(&mut self, ip: IpAddr, now_ms: u64) -> Verdict {
            if let Some(ended) = last_ended_visitor_start(now_ms) {
                self.visitors.retain(|_, window| window.start_ms > ended);
            }
            let visitor = self.visitors.get(&ip).copied();
            let (verdict, counted) = check(self.day, visitor, now_ms);
            if let Some(counted) = counted {
                self.day = Some(counted.day);
                self.visitors.insert(ip, counted.visitor);
            }
            verdict
        }
    }

    const WINDOW_MS: u64 = 10 * 60 * 1000;
    const DAY_MS: u64 = 24 * 60 * 60 * 1000;

    #[test]
    fn a_visitor_gets_the_limit_and_no_more() {
        let mut store = Store::default();
        for question in 1..=VISITOR_LIMIT {
            assert_eq!(store.ask(ip(1), 0), Verdict::Allowed, "question {question}");
        }
        assert_eq!(store.ask(ip(1), 0), Verdict::VisitorLimit);
        assert_eq!(
            store.ask(ip(2), 0),
            Verdict::Allowed,
            "another visitor has an own budget"
        );
    }

    #[test]
    fn a_visitor_can_ask_again_when_the_window_ends() {
        let mut store = Store::default();
        for _ in 0..VISITOR_LIMIT {
            store.ask(ip(1), 0);
        }
        assert_eq!(store.ask(ip(1), WINDOW_MS - 1000), Verdict::VisitorLimit);
        assert_eq!(store.ask(ip(1), WINDOW_MS), Verdict::Allowed);
    }

    /// Asks `DAILY_LIMIT` questions at `now_ms`, each from an own address.
    fn use_the_day(store: &mut Store, now_ms: u64) {
        for question in 0..DAILY_LIMIT {
            let address = IpAddr::V4(Ipv4Addr::from(0x0A00_0000 + question));
            assert_eq!(
                store.ask(address, now_ms),
                Verdict::Allowed,
                "question {question}"
            );
        }
    }

    #[test]
    fn the_site_stops_at_the_daily_limit() {
        let mut store = Store::default();
        use_the_day(&mut store, 0);
        assert_eq!(store.ask(ip(1), 0), Verdict::DailyLimit);
        // The visitor windows ended long ago, but the day did not.
        assert_eq!(store.ask(ip(1), DAY_MS - 1000), Verdict::DailyLimit);
        assert_eq!(store.ask(ip(1), DAY_MS), Verdict::Allowed);
    }

    #[test]
    fn a_refused_question_is_not_counted() {
        let mut store = Store::default();
        for _ in 0..VISITOR_LIMIT + 50 {
            store.ask(ip(1), 0);
        }
        // Only the allowed questions of the first visitor count against the day.
        let mut allowed = 0;
        for question in 0..DAILY_LIMIT {
            let address = IpAddr::V4(Ipv4Addr::from(0x0A00_0000 + question));
            if store.ask(address, 0) == Verdict::Allowed {
                allowed += 1;
            }
        }
        assert_eq!(allowed, DAILY_LIMIT - VISITOR_LIMIT);
    }

    #[test]
    fn the_store_can_remove_the_windows_that_ended() {
        let mut store = Store::default();
        for last in 0..10 {
            store.ask(ip(last), 1);
        }
        store.ask(ip(200), 1 + WINDOW_MS);
        assert_eq!(
            store.visitors.len(),
            1,
            "only the visitor of the new window stays"
        );
    }

    #[test]
    fn an_allowed_question_keeps_the_start_of_its_windows() {
        let (_, first) = check(None, None, 5_000);
        let first = first.expect("the first question is allowed");
        let (verdict, second) = check(Some(first.day), Some(first.visitor), 9_000);
        assert_eq!(verdict, Verdict::Allowed);
        let window = Window {
            start_ms: 5_000,
            count: 2,
        };
        assert_eq!(
            second,
            Some(Counted {
                day: window,
                visitor: window
            })
        );
    }

    #[test]
    fn an_ipv4_address_counts_as_it_is() {
        assert_eq!(network(parse("203.0.113.7")), parse("203.0.113.7"));
    }

    #[test]
    fn an_ipv6_address_counts_as_its_network() {
        let first = network(parse("2001:db8:1:2:aaaa:bbbb:cccc:dddd"));
        let second = network(parse("2001:db8:1:2::1"));
        assert_eq!(first, parse("2001:db8:1:2::"));
        assert_eq!(first, second, "two addresses of one /64 share a budget");

        let neighbor = network(parse("2001:db8:1:3::1"));
        assert_ne!(first, neighbor, "another /64 has an own budget");
    }

    #[test]
    fn an_ipv4_address_in_ipv6_form_counts_as_ipv4() {
        assert_eq!(network(parse("::ffff:203.0.113.7")), parse("203.0.113.7"));
    }

    #[test]
    fn the_visitor_key_hides_the_address_and_follows_the_network() {
        let key = visitor_key("a secret", parse("203.0.113.7"));
        assert_eq!(key.len(), 64, "a SHA-256 hash as hexadecimal digits");
        assert!(key.chars().all(|c| c.is_ascii_hexdigit()), "{key}");
        assert!(!key.contains("203"), "the address is in the key: {key}");

        assert_eq!(key, visitor_key("a secret", parse("::ffff:203.0.113.7")));
        assert_ne!(key, visitor_key("a secret", parse("203.0.113.8")));
        assert_ne!(key, visitor_key("another secret", parse("203.0.113.7")));
        assert_eq!(
            visitor_key("a secret", parse("2001:db8:1:2::1")),
            visitor_key("a secret", parse("2001:db8:1:2::ffff")),
            "two addresses of one /64 are one visitor"
        );
    }
}
