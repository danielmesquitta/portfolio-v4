//! Limits on how many questions the Ask AI endpoint accepts.
//!
//! Each question costs money at `OpenAI`, and the endpoint is public. So one
//! visitor gets a small budget, and the whole site gets a daily budget.
//!
//! The counts live in one of two places:
//!
//! - `memory`: in this server process. A restart resets them, and two servers
//!   would each count alone. This is right for one server and for development.
//! - `redis`: in a Redis store that all servers share. The setting `REDIS_URL`
//!   turns it on.

use std::net::{IpAddr, Ipv6Addr};
use std::time::{Duration, Instant};

mod memory;
mod redis;

pub(crate) use memory::MemoryLimiter;
pub(crate) use redis::RedisLimiter;

/// Questions one visitor may ask in one [`VISITOR_WINDOW`].
pub(crate) const VISITOR_LIMIT: u32 = 20;

/// The time one visitor budget lasts. It starts at the visitor's first question.
pub(crate) const VISITOR_WINDOW: Duration = Duration::from_mins(10);

/// Questions the whole site accepts in one [`DAY`]. This bounds the cost when
/// many addresses ask at once.
pub(crate) const DAILY_LIMIT: u32 = 300;

/// The time the site budget lasts. It starts at the first question, not at
/// midnight.
pub(crate) const DAY: Duration = Duration::from_hours(24);

/// The bits of an IPv6 address that name the network: the first 64. An
/// internet provider gives one customer a whole /64 network, so the other 64
/// bits are free for the customer to choose.
const IPV6_NETWORK_BITS: u128 = !0 << 64;

/// What the limiter decided for one question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The question may go to the model. It was counted.
    Allowed,
    /// This visitor used the budget for the current window.
    VisitorLimit,
    /// The site used its budget for the current day.
    DailyLimit,
    /// The store that holds the counts did not answer, so nothing was counted.
    /// The question must not go to the model: no server knows the budget.
    Unavailable,
}

/// Counts questions per visitor and for the whole site.
#[derive(Debug)]
pub(crate) enum Limiter {
    /// The counts live in this server process.
    Memory(MemoryLimiter),
    /// The counts live in a Redis store that all servers share.
    Redis(RedisLimiter),
}

impl Limiter {
    /// Decides whether the visitor at `ip` may ask a question now, and counts
    /// it if so. A refused question counts against no budget.
    pub(crate) async fn check(&self, ip: IpAddr) -> Verdict {
        let network = network(ip);
        match self {
            Self::Memory(limiter) => limiter.check(network, Instant::now()),
            Self::Redis(limiter) => limiter.check(network).await,
        }
    }
}

/// The address that the visitor budget counts for `ip`.
///
/// An IPv4 address counts as it is. An IPv6 address counts as its /64 network:
/// one visitor can pick any address in that network, and each address would
/// otherwise get a fresh budget. An IPv4 address written in IPv6 form
/// (`::ffff:203.0.113.7`) counts as the IPv4 address.
fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V4(address) => IpAddr::V4(address),
        IpAddr::V6(address) => {
            IpAddr::V6(Ipv6Addr::from_bits(address.to_bits() & IPV6_NETWORK_BITS))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(address: &str) -> IpAddr {
        address.parse().expect("the test address is valid")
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

    #[tokio::test]
    async fn the_memory_limiter_counts_one_ipv6_network_together() {
        let limiter = Limiter::Memory(MemoryLimiter::new());
        for host in 0..VISITOR_LIMIT {
            let ip = parse(&format!("2001:db8:1:2::{host:x}"));
            assert_eq!(limiter.check(ip).await, Verdict::Allowed, "host {host}");
        }
        assert_eq!(
            limiter.check(parse("2001:db8:1:2::ffff")).await,
            Verdict::VisitorLimit
        );
    }
}
