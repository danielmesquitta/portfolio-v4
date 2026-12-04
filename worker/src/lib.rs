//! The Cloudflare Worker of the site.
//!
//! Cloudflare serves the pages and files of the site as static assets, with
//! no code. This Worker runs only for the addresses under `/api`
//! (`run_worker_first` in `wrangler.jsonc`). This file sends each address to
//! its endpoint, and each endpoint has a folder of its own:
//!
//! - `ask_ai/`: `POST /api/ask`, the Ask AI chat.
//!
//! A new endpoint is a new folder next to it, and a new arm in [`fetch`].
//!
//! Free Workers get 10 ms of CPU time for one request. Waiting for another
//! server does not count, so the work per request must stay small.

use std::future::Future;
use std::time::Duration;

use worker::{Context, Delay, Env, Method, Request, Response, Result, event};

mod ask_ai;

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> Result<Response> {
    match (request.path().as_str(), request.method()) {
        (ask_ai::PATH, Method::Post) => ask_ai::answer(request, &env).await,
        (ask_ai::PATH, _) => Response::error("Method not allowed", 405),
        _ => Response::error("Not found", 404),
    }
}

/// A variable or a secret of the Worker, or `None` when it is unset or empty.
///
/// `wrangler.jsonc` lists the variables. The secrets are `OPENAI_API_KEY` and
/// `ASK_LIMIT_SECRET`: Terraform sets them for the deployed Worker
/// (`infra/`), and `.dev.vars` on a developer machine.
pub(crate) fn setting(env: &Env, name: &str) -> Option<String> {
    let value = env.var(name).ok()?.to_string();
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Waits for `future`, but at most for `limit`. `None` means the time ran out.
pub(crate) async fn within<T>(limit: Duration, future: impl Future<Output = T>) -> Option<T> {
    use futures::future::{Either, select};

    let delay = Delay::from(limit);
    futures::pin_mut!(future);
    futures::pin_mut!(delay);
    match select(future, delay).await {
        Either::Left((value, _)) => Some(value),
        Either::Right(((), _)) => None,
    }
}
