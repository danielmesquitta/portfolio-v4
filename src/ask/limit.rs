//! Limits on how many questions the Ask AI endpoint accepts.
//!
//! Each question costs money at `OpenAI`, and the endpoint is public. So one
//! visitor gets a small budget, and the whole site gets a daily budget. The
//! counts live in memory: a restart resets them, and two servers would each
//! count alone.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Questions one IP address may ask in one [`VISITOR_WINDOW`].
pub(crate) const VISITOR_LIMIT: u32 = 20;

/// The time one visitor budget lasts. It starts at the visitor's first question.
pub(crate) const VISITOR_WINDOW: Duration = Duration::from_mins(10);

/// Questions the whole site accepts in one [`DAY`]. This bounds the cost when
/// many addresses ask at once.
pub(crate) const DAILY_LIMIT: u32 = 300;

/// The time the site budget lasts. It starts at the first question, not at
/// midnight.
pub(crate) const DAY: Duration = Duration::from_hours(24);

/// What the limiter decided for one question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The question may go to the model. It was counted.
    Allowed,
    /// This address used its budget for the current window.
    VisitorLimit,
    /// The site used its budget for the current day.
    DailyLimit,
}

/// A count of questions since `start`.
#[derive(Clone, Copy, Debug)]
struct Window {
    start: Instant,
    count: u32,
}

#[derive(Debug)]
struct Counts {
    visitors: HashMap<IpAddr, Window>,
    day: Option<Window>,
}

/// Counts questions per IP address and for the whole site.
#[derive(Debug)]
pub(crate) struct Limiter {
    // One lock for both counts: a question must pass both limits or count
    // against neither.
    counts: Mutex<Counts>,
}

impl Limiter {
    pub(crate) fn new() -> Self {
        Self {
            counts: Mutex::new(Counts {
                visitors: HashMap::new(),
                day: None,
            }),
        }
    }

    /// Decides whether `ip` may ask a question at `now`, and counts it if so.
    ///
    /// A refused question counts against no budget. The caller passes `now`, so
    /// tests can move the clock.
    ///
    /// # Panics
    ///
    /// Panics when another thread panicked while it held the lock.
    pub(crate) fn check(&self, ip: IpAddr, now: Instant) -> Verdict {
        let mut counts = self.counts.lock().expect("the limiter lock is poisoned");

        // Forget windows that ended, so the map holds only recent visitors.
        counts
            .visitors
            .retain(|_, window| now.duration_since(window.start) < VISITOR_WINDOW);
        let day = match counts.day {
            Some(day) if now.duration_since(day.start) < DAY => day,
            _ => Window {
                start: now,
                count: 0,
            },
        };
        if day.count >= DAILY_LIMIT {
            return Verdict::DailyLimit;
        }

        let visitor = counts.visitors.entry(ip).or_insert(Window {
            start: now,
            count: 0,
        });
        if visitor.count >= VISITOR_LIMIT {
            return Verdict::VisitorLimit;
        }
        visitor.count += 1;
        counts.day = Some(Window {
            start: day.start,
            count: day.count + 1,
        });
        Verdict::Allowed
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    fn ip(last: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, last))
    }

    #[test]
    fn a_visitor_gets_the_limit_and_no_more() {
        let limiter = Limiter::new();
        let now = Instant::now();
        for question in 1..=VISITOR_LIMIT {
            assert_eq!(
                limiter.check(ip(1), now),
                Verdict::Allowed,
                "question {question}"
            );
        }
        assert_eq!(limiter.check(ip(1), now), Verdict::VisitorLimit);
        assert_eq!(
            limiter.check(ip(2), now),
            Verdict::Allowed,
            "another visitor has an own budget"
        );
    }

    #[test]
    fn a_visitor_can_ask_again_when_the_window_ends() {
        let limiter = Limiter::new();
        let start = Instant::now();
        for _ in 0..VISITOR_LIMIT {
            limiter.check(ip(1), start);
        }
        let almost = start + VISITOR_WINDOW.saturating_sub(Duration::from_secs(1));
        assert_eq!(limiter.check(ip(1), almost), Verdict::VisitorLimit);
        assert_eq!(
            limiter.check(ip(1), start + VISITOR_WINDOW),
            Verdict::Allowed
        );
    }

    /// Asks `DAILY_LIMIT` questions at `now`, each from an own address.
    fn use_the_day(limiter: &Limiter, now: Instant) {
        for question in 0..DAILY_LIMIT {
            let address = IpAddr::V4(Ipv4Addr::from(0x0A00_0000 + question));
            assert_eq!(
                limiter.check(address, now),
                Verdict::Allowed,
                "question {question}"
            );
        }
    }

    #[test]
    fn the_site_stops_at_the_daily_limit() {
        let limiter = Limiter::new();
        let start = Instant::now();
        use_the_day(&limiter, start);
        assert_eq!(limiter.check(ip(1), start), Verdict::DailyLimit);
        // The visitor windows ended long ago, but the day did not.
        let later = start + DAY.saturating_sub(Duration::from_secs(1));
        assert_eq!(limiter.check(ip(1), later), Verdict::DailyLimit);
        assert_eq!(limiter.check(ip(1), start + DAY), Verdict::Allowed);
    }

    #[test]
    fn a_refused_question_is_not_counted() {
        let limiter = Limiter::new();
        let start = Instant::now();
        for _ in 0..VISITOR_LIMIT + 50 {
            limiter.check(ip(1), start);
        }
        // Only the allowed questions of the first visitor count against the day.
        let mut allowed = 0;
        for question in 0..DAILY_LIMIT {
            let address = IpAddr::V4(Ipv4Addr::from(0x0A00_0000 + question));
            if limiter.check(address, start) == Verdict::Allowed {
                allowed += 1;
            }
        }
        assert_eq!(allowed, DAILY_LIMIT - VISITOR_LIMIT);
    }

    #[test]
    fn ended_windows_leave_the_map() {
        let limiter = Limiter::new();
        let start = Instant::now();
        for last in 0..10 {
            limiter.check(ip(last), start);
        }
        limiter.check(ip(200), start + VISITOR_WINDOW);
        let visitors = limiter.counts.lock().expect("lock").visitors.len();
        assert_eq!(visitors, 1, "only the visitor of the new window stays");
    }
}
