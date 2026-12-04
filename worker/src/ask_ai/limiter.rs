//! The store that counts the Ask AI questions: a Durable Object.
//!
//! A Durable Object is one small program with its own storage that Cloudflare
//! runs in one place. Every Worker in the world that calls it by the same
//! name reaches the same object, so all visitors share one count.
//!
//! The rules are in `ask::limit`. This module only loads the counts, asks the
//! rules, and saves the new counts.

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use ask::limit::visitor_key;
use ask::limit::{Counted, Verdict, Window, check as check_limits, last_ended_visitor_start};
use serde::Deserialize;
use wasm_bindgen::JsValue;
use worker::{
    Date, DurableObject, Env, Method, Request, RequestInit, Response, Result, SqlStorage,
    SqlStorageValue, State, durable_object,
};

use crate::{setting, within};

/// The name of the Durable Object binding in `wrangler.jsonc`.
const BINDING: &str = "ASK_LIMITER";

/// The name of the one object that counts for the whole site.
const SITE_OBJECT: &str = "site";

/// How long one check may take. After this time the question is refused, so
/// a slow store never makes a visitor wait longer.
const CHECK_TIMEOUT: Duration = Duration::from_secs(1);

/// The key of the row that counts the questions of the whole site. A visitor
/// row has a hash as its key, which is never this word.
const DAY_KEY: &str = "day";

/// Decides whether the visitor who sent `request` may ask a question now, and
/// counts it if so.
///
/// Answers [`Verdict::Unavailable`] when the store gives no answer in
/// [`CHECK_TIMEOUT`], or fails. The question is then not counted.
pub(crate) async fn check(env: &Env, request: &Request) -> Verdict {
    match within(CHECK_TIMEOUT, ask_store(env, request)).await {
        Some(Ok(verdict)) => verdict,
        Some(Err(error)) => {
            worker::console_error!("Ask AI: the limit store failed: {error}");
            Verdict::Unavailable
        }
        None => {
            worker::console_error!("Ask AI: the limit store did not answer in {CHECK_TIMEOUT:?}");
            Verdict::Unavailable
        }
    }
}

async fn ask_store(env: &Env, request: &Request) -> Result<Verdict> {
    let secret = setting(env, "ASK_LIMIT_SECRET").ok_or("ASK_LIMIT_SECRET is not set")?;
    // The store gets a hash of the address, never the address.
    let visitor = visitor_key(&secret, visitor_ip(request));

    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(JsValue::from_str(&visitor)));
    // A Durable Object takes a request with an address, but only the object
    // reads it. It has one job, so the address has no meaning.
    let check = Request::new_with_init("https://ask-limiter/check", &init)?;
    let store = env.durable_object(BINDING)?.get_by_name(SITE_OBJECT)?;
    let mut response = store.fetch_with_request(check).await?;
    response.json::<Verdict>().await
}

/// The address the limits count for this request.
///
/// Cloudflare writes the visitor's address into `CF-Connecting-IP` and removes
/// a value that the visitor sent, so nobody can forge it. Without the header
/// all such requests share one budget.
fn visitor_ip(request: &Request) -> IpAddr {
    request
        .headers()
        .get("cf-connecting-ip")
        .ok()
        .flatten()
        .and_then(|address| address.trim().parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

/// Counts questions per visitor and for the whole site, in its own `SQLite`
/// storage.
///
/// Cloudflare runs one request of an object at a time, and [`Self::count`]
/// never waits between its reads and its writes. So two Workers can never
/// both take the last free question, and a question counts against both
/// budgets or against neither.
#[durable_object]
#[derive(Debug)]
pub struct AskLimiter {
    state: State,
}

/// One row of the table: a count since a start time.
#[derive(Deserialize)]
struct Row {
    key: String,
    start_ms: u64,
    count: u32,
}

impl DurableObject for AskLimiter {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    /// The body of the request is the key of a visitor. The answer is the
    /// verdict, as JSON.
    async fn fetch(&self, mut request: Request) -> Result<Response> {
        let visitor = request.text().await?;
        let verdict = self.count(&visitor, Date::now().as_millis())?;
        Response::from_json(&verdict)
    }
}

impl AskLimiter {
    /// Checks both budgets for the visitor `visitor` at `now_ms`, and counts
    /// the question against both when it is allowed.
    fn count(&self, visitor: &str, now_ms: u64) -> Result<Verdict> {
        let sql = self.state.storage().sql();
        sql.exec(
            "CREATE TABLE IF NOT EXISTS windows (
                key TEXT PRIMARY KEY,
                start_ms INTEGER NOT NULL,
                count INTEGER NOT NULL
            )",
            None,
        )?;
        // Forget windows that ended, so the table holds only recent visitors.
        if let Some(ended) = last_ended_visitor_start(now_ms) {
            sql.exec(
                "DELETE FROM windows WHERE key != ? AND start_ms <= ?",
                vec![DAY_KEY.into(), integer(ended)?],
            )?;
        }

        let rows: Vec<Row> = sql
            .exec(
                "SELECT key, start_ms, count FROM windows WHERE key IN (?, ?)",
                vec![DAY_KEY.into(), visitor.into()],
            )?
            .to_array()?;
        let window = |key: &str| {
            rows.iter().find(|row| row.key == key).map(|row| Window {
                start_ms: row.start_ms,
                count: row.count,
            })
        };

        let (verdict, counted) = check_limits(window(DAY_KEY), window(visitor), now_ms);
        if let Some(Counted {
            day,
            visitor: asked,
        }) = counted
        {
            save(&sql, DAY_KEY, day)?;
            save(&sql, visitor, asked)?;
        }
        Ok(verdict)
    }
}

/// Writes the count of `key`, in place of an older one.
fn save(sql: &SqlStorage, key: &str, window: Window) -> Result<()> {
    sql.exec(
        "INSERT INTO windows (key, start_ms, count) VALUES (?, ?, ?)
         ON CONFLICT (key) DO UPDATE SET start_ms = excluded.start_ms, count = excluded.count",
        vec![
            key.into(),
            integer(window.start_ms)?,
            integer(u64::from(window.count))?,
        ],
    )?;
    Ok(())
}

/// A number as an `SQLite` integer. It fails for a number that JavaScript
/// cannot hold exactly, which no time and no count reaches.
fn integer(value: u64) -> Result<SqlStorageValue> {
    let value = i64::try_from(value).map_err(|_| "the number is too large for the store")?;
    SqlStorageValue::try_from_i64(value)
}
