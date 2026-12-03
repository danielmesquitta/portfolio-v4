//! The limiter that counts in a Redis store, so all servers share one count.
//!
//! It works with any server that speaks the Redis protocol, such as Redis or
//! Valkey. The store never holds an address: the key of a visitor is a hash of
//! the address, made with a secret key.

use std::fmt;
use std::fmt::Write as _;
use std::net::IpAddr;
use std::time::Duration;

use hmac::{Hmac, Mac};
use leptos::logging::warn;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::{Client, RedisError, Script};
use sha2::Sha256;

use super::{DAILY_LIMIT, DAY, VISITOR_LIMIT, VISITOR_WINDOW, Verdict};

/// How long one check may take, with the connection to the store when there
/// is none yet. After this time the question is refused, so a slow store never
/// makes a visitor wait longer.
const CHECK_TIMEOUT: Duration = Duration::from_secs(1);

/// The start of every key. The part in braces is a Redis "hash tag": a Redis
/// Cluster stores all keys with the same tag on one node, and a script may
/// only use keys of one node.
const KEY_PREFIX: &str = "ask:{limit}";

/// Checks both budgets and counts the question against both, or against
/// neither. Redis runs a script as one step, so two servers can never both
/// take the last free question.
///
/// A count is a key that expires when its window ends. The window starts at
/// the first question, because only the first `INCR` sets the expiry.
///
/// - `KEYS`: the day key, the visitor key.
/// - `ARGV`: the daily limit, the day in milliseconds, the visitor limit, the
///   visitor window in milliseconds.
/// - Returns [`ALLOWED`], [`VISITOR_LIMIT_REACHED`], or [`DAILY_LIMIT_REACHED`].
const CHECK_SCRIPT: &str = r"
local day = tonumber(redis.call('GET', KEYS[1]) or '0')
if day >= tonumber(ARGV[1]) then
  return 2
end
local visitor = tonumber(redis.call('GET', KEYS[2]) or '0')
if visitor >= tonumber(ARGV[3]) then
  return 1
end
if redis.call('INCR', KEYS[1]) == 1 then
  redis.call('PEXPIRE', KEYS[1], ARGV[2])
end
if redis.call('INCR', KEYS[2]) == 1 then
  redis.call('PEXPIRE', KEYS[2], ARGV[4])
end
return 0
";

/// What [`CHECK_SCRIPT`] returns when it counted the question.
const ALLOWED: i64 = 0;
/// What [`CHECK_SCRIPT`] returns when the visitor has no budget left.
const VISITOR_LIMIT_REACHED: i64 = 1;
/// What [`CHECK_SCRIPT`] returns when the site has no budget left.
const DAILY_LIMIT_REACHED: i64 = 2;

/// The two budgets, and how long each one lasts.
#[derive(Clone, Copy, Debug)]
struct Limits {
    visitor: u32,
    visitor_window: Duration,
    daily: u32,
    day: Duration,
}

impl Limits {
    /// The budgets of the site.
    const SITE: Self = Self {
        visitor: VISITOR_LIMIT,
        visitor_window: VISITOR_WINDOW,
        daily: DAILY_LIMIT,
        day: DAY,
    };
}

/// Why the store gave no verdict.
#[derive(Debug)]
enum CheckError {
    /// The store did not answer, or it answered with an error.
    Store(RedisError),
    /// The script returned a number that is not a verdict.
    Reply(i64),
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // A Redis error never holds the address of the store, so it is
            // safe to log. The address holds the password.
            Self::Store(error) => write!(f, "{error}"),
            Self::Reply(reply) => write!(f, "the script returned {reply}"),
        }
    }
}

/// Counts questions per address and for the whole site, in a Redis store.
pub(crate) struct RedisLimiter {
    /// Connects at the first check, and again by itself after a failure.
    store: ConnectionManager,
    script: Script,
    /// The hash of a visitor key, with the secret already set.
    visitor_hash: Hmac<Sha256>,
    limits: Limits,
}

impl RedisLimiter {
    /// A limiter that counts in the store at `url`, such as
    /// `rediss://default:password@host:6379`. `secret` is the key of the hash
    /// that hides the visitor's address. All servers must use the same one.
    ///
    /// It does not connect: the first check does. So a store that is down
    /// never stops the server from starting. It must run inside a Tokio
    /// runtime.
    ///
    /// # Errors
    ///
    /// Returns an error when `url` is not the address of a Redis store.
    pub(crate) fn new(url: &str, secret: &str) -> Result<Self, RedisError> {
        Self::with_limits(url, secret, Limits::SITE)
    }

    fn with_limits(url: &str, secret: &str, limits: Limits) -> Result<Self, RedisError> {
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(CHECK_TIMEOUT))
            .set_response_timeout(Some(CHECK_TIMEOUT));
        let store = Client::open(url)?.get_connection_manager_lazy(config)?;
        let visitor_hash = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
            .expect("HMAC accepts a key of any length");
        Ok(Self {
            store,
            script: Script::new(CHECK_SCRIPT),
            visitor_hash,
            limits,
        })
    }

    /// Decides whether the visitor at `network` may ask a question now, and
    /// counts it if so.
    ///
    /// Answers [`Verdict::Unavailable`] when the store gives no answer in
    /// [`CHECK_TIMEOUT`]. The question is then not counted.
    pub(super) async fn check(&self, network: IpAddr) -> Verdict {
        match tokio::time::timeout(CHECK_TIMEOUT, self.ask_store(network)).await {
            Ok(Ok(verdict)) => verdict,
            Ok(Err(error)) => {
                warn!("Ask AI: the limit store failed: {error}");
                Verdict::Unavailable
            }
            Err(_) => {
                warn!("Ask AI: the limit store did not answer in {CHECK_TIMEOUT:?}");
                Verdict::Unavailable
            }
        }
    }

    async fn ask_store(&self, network: IpAddr) -> Result<Verdict, CheckError> {
        let reply = match self.run_script(network).await {
            // The connection was dead, which the client only learns when it
            // uses it. This is normal after a host paused the server for a
            // while. The client has started a new connection, so ask once
            // more. When the store ran the script before the connection died,
            // the question counts twice, which errs on the safe side.
            Err(error) if error.is_unrecoverable_error() => self.run_script(network).await,
            reply => reply,
        };
        match reply.map_err(CheckError::Store)? {
            ALLOWED => Ok(Verdict::Allowed),
            VISITOR_LIMIT_REACHED => Ok(Verdict::VisitorLimit),
            DAILY_LIMIT_REACHED => Ok(Verdict::DailyLimit),
            other => Err(CheckError::Reply(other)),
        }
    }

    /// Runs [`CHECK_SCRIPT`] once and returns the number it answers.
    async fn run_script(&self, network: IpAddr) -> Result<i64, RedisError> {
        // A clone is cheap and shares the one connection.
        let mut store = self.store.clone();
        self.script
            .key(Self::day_key())
            .key(self.visitor_key(network))
            .arg(self.limits.daily)
            .arg(milliseconds(self.limits.day))
            .arg(self.limits.visitor)
            .arg(milliseconds(self.limits.visitor_window))
            .invoke_async(&mut store)
            .await
    }

    fn day_key() -> String {
        format!("{KEY_PREFIX}:day")
    }

    /// The key of the visitor count: the prefix and the hash of the address,
    /// as hexadecimal digits. Without the secret, nobody who reads the store
    /// can find the address again.
    fn visitor_key(&self, network: IpAddr) -> String {
        let mut hash = self.visitor_hash.clone();
        match network {
            IpAddr::V4(address) => hash.update(&address.octets()),
            IpAddr::V6(address) => hash.update(&address.octets()),
        }
        let mut key = format!("{KEY_PREFIX}:visitor:");
        for byte in hash.finalize().into_bytes() {
            write!(key, "{byte:02x}").expect("a write to a String cannot fail");
        }
        key
    }
}

// Written by hand so the output can never hold the secret, or the address of
// the store with its password.
impl fmt::Debug for RedisLimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedisLimiter")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

/// A time as the whole milliseconds that `PEXPIRE` takes.
fn milliseconds(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, TcpListener};
    use std::time::Instant;

    use testcontainers::core::{IntoContainerPort, WaitFor};
    use testcontainers::runners::AsyncRunner;
    use testcontainers::{ContainerAsync, GenericImage};

    use super::*;

    const SECRET: &str = "a secret for tests";

    /// The Redis that the tests run against, as a Docker image name and tag.
    /// Keep it the same as in `compose.yaml`.
    const REDIS_IMAGE: (&str, &str) = ("redis", "8-alpine");

    /// The port that Redis listens on inside its container.
    const REDIS_PORT: u16 = 6379;

    fn ip(last: u8) -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, last))
    }

    fn limits(visitor: u32, daily: u32) -> Limits {
        Limits {
            visitor,
            visitor_window: Duration::from_mins(1),
            daily,
            day: Duration::from_mins(1),
        }
    }

    /// A Redis in a container of its own, for one test. So no test sees the
    /// counts of another, and the tests need no Redis on the machine.
    ///
    /// Dropping this value removes the container, so a test must hold it
    /// until its last check.
    struct Store {
        _container: ContainerAsync<GenericImage>,
        url: String,
    }

    impl Store {
        /// Starts the container and waits until Redis accepts connections.
        async fn start() -> Self {
            let (name, tag) = REDIS_IMAGE;
            let container = GenericImage::new(name, tag)
                .with_exposed_port(REDIS_PORT.tcp())
                .with_wait_for(WaitFor::message_on_stdout("Ready to accept connections"))
                .start()
                .await
                .expect("these tests need Docker: it must run and be able to start Redis");
            let host = container
                .get_host()
                .await
                .expect("Docker tells the host of the container");
            let port = container
                .get_host_port_ipv4(REDIS_PORT)
                .await
                .expect("Docker maps the Redis port to a port of this machine");
            Self {
                _container: container,
                url: format!("redis://{host}:{port}"),
            }
        }

        /// A limiter that counts in this store, like one server would.
        fn limiter(&self, limits: Limits) -> RedisLimiter {
            RedisLimiter::with_limits(&self.url, SECRET, limits)
                .expect("the address of the container is valid")
        }
    }

    /// A limiter that no test connects, to look at its keys.
    fn offline(secret: &str) -> RedisLimiter {
        RedisLimiter::new("redis://127.0.0.1:6379", secret).expect("the address is valid")
    }

    #[tokio::test]
    async fn a_visitor_key_hides_the_address() {
        let limiter = offline(SECRET);
        let key = limiter.visitor_key(ip(7));
        assert_eq!(key, limiter.visitor_key(ip(7)), "one address, one key");
        assert_ne!(key, limiter.visitor_key(ip(8)), "another address");
        assert_ne!(
            key,
            offline("another secret").visitor_key(ip(7)),
            "another secret"
        );
        assert!(!key.contains("203"), "the key holds the address: {key}");

        let hash = key
            .strip_prefix("ask:{limit}:visitor:")
            .expect("the key starts with the prefix");
        assert_eq!(hash.len(), 64, "a SHA-256 hash as hexadecimal: {hash}");
        assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()), "{hash}");
    }

    #[tokio::test]
    async fn a_store_that_is_down_gives_no_verdict() {
        // Bind a free port and close it again, so nothing listens there.
        let port = {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
            listener.local_addr().expect("the bound address").port()
        };
        let limiter = RedisLimiter::new(&format!("redis://127.0.0.1:{port}"), SECRET)
            .expect("the address is valid");

        let start = Instant::now();
        assert_eq!(limiter.check(ip(1)).await, Verdict::Unavailable);
        let waited = start.elapsed();
        assert!(
            waited < CHECK_TIMEOUT + Duration::from_millis(500),
            "the check took {waited:?}"
        );
    }

    #[tokio::test]
    async fn an_address_that_is_not_a_store_is_an_error() {
        assert!(
            RedisLimiter::new("https://example.com", SECRET).is_err(),
            "an https address is not a Redis store"
        );
    }

    #[tokio::test]
    async fn a_visitor_gets_the_limit_and_no_more() {
        let store = Store::start().await;
        let limiter = store.limiter(limits(3, 100));
        for question in 1..=3 {
            assert_eq!(
                limiter.check(ip(1)).await,
                Verdict::Allowed,
                "question {question}"
            );
        }
        assert_eq!(limiter.check(ip(1)).await, Verdict::VisitorLimit);
        assert_eq!(
            limiter.check(ip(2)).await,
            Verdict::Allowed,
            "another visitor has an own budget"
        );
    }

    #[tokio::test]
    async fn two_servers_share_one_count() {
        let store = Store::start().await;
        let first = store.limiter(limits(4, 100));
        let second = store.limiter(limits(4, 100));
        for question in 1..=2 {
            assert_eq!(
                first.check(ip(1)).await,
                Verdict::Allowed,
                "question {question} at the first server"
            );
            assert_eq!(
                second.check(ip(1)).await,
                Verdict::Allowed,
                "question {question} at the second server"
            );
        }
        assert_eq!(first.check(ip(1)).await, Verdict::VisitorLimit);
        assert_eq!(second.check(ip(1)).await, Verdict::VisitorLimit);
    }

    #[tokio::test]
    async fn a_dropped_connection_is_replaced() {
        let store = Store::start().await;
        let limiter = store.limiter(limits(100, 100));
        assert_eq!(limiter.check(ip(1)).await, Verdict::Allowed);

        // Another connection tells the store to close the one of the limiter.
        let id: i64 = redis::cmd("CLIENT")
            .arg("ID")
            .query_async(&mut limiter.store.clone())
            .await
            .expect("the store tells the id of the connection");
        let other = store.limiter(limits(100, 100));
        let closed: i64 = redis::cmd("CLIENT")
            .arg("KILL")
            .arg("ID")
            .arg(id)
            .query_async(&mut other.store.clone())
            .await
            .expect("the store closes the connection");
        assert_eq!(closed, 1, "one connection has the id {id}");

        assert_eq!(
            limiter.check(ip(1)).await,
            Verdict::Allowed,
            "the first question after the connection died"
        );
    }

    #[tokio::test]
    async fn the_site_stops_at_the_daily_limit() {
        let store = Store::start().await;
        let limiter = store.limiter(limits(100, 5));
        for last in 1..=5 {
            assert_eq!(
                limiter.check(ip(last)).await,
                Verdict::Allowed,
                "visitor {last}"
            );
        }
        assert_eq!(limiter.check(ip(6)).await, Verdict::DailyLimit);
    }

    #[tokio::test]
    async fn a_refused_question_is_not_counted() {
        let store = Store::start().await;
        let limiter = store.limiter(limits(2, 5));
        // Two questions pass, and the eight after them count against no budget.
        for _ in 0..10 {
            limiter.check(ip(1)).await;
        }
        let mut allowed = 0;
        for last in 2..=10 {
            if limiter.check(ip(last)).await == Verdict::Allowed {
                allowed += 1;
            }
        }
        assert_eq!(
            allowed, 3,
            "the day has 5 questions, and one visitor used 2"
        );
    }

    #[tokio::test]
    async fn a_visitor_can_ask_again_when_the_window_ends() {
        let window = Duration::from_millis(300);
        let limits = Limits {
            visitor: 1,
            visitor_window: window,
            daily: 100,
            day: Duration::from_mins(1),
        };
        let store = Store::start().await;
        let limiter = store.limiter(limits);
        assert_eq!(limiter.check(ip(1)).await, Verdict::Allowed);
        assert_eq!(limiter.check(ip(1)).await, Verdict::VisitorLimit);
        tokio::time::sleep(window + Duration::from_millis(100)).await;
        assert_eq!(limiter.check(ip(1)).await, Verdict::Allowed);
    }

    #[tokio::test]
    async fn the_day_ends_too() {
        let day = Duration::from_millis(300);
        let limits = Limits {
            visitor: 100,
            visitor_window: Duration::from_mins(1),
            daily: 1,
            day,
        };
        let store = Store::start().await;
        let limiter = store.limiter(limits);
        assert_eq!(limiter.check(ip(1)).await, Verdict::Allowed);
        assert_eq!(limiter.check(ip(2)).await, Verdict::DailyLimit);
        tokio::time::sleep(day + Duration::from_millis(100)).await;
        assert_eq!(limiter.check(ip(2)).await, Verdict::Allowed);
    }
}
