//! Router-answer ownership and handler panic mapping.
//!
//! Split out of `serve/mod.rs` as part of ARCH-001. Both items are used by the
//! serving core; only their location changed.

use std::pin::Pin;
use std::task::{Context, Poll};

use aether_http::url::percent_decode;
use aether_router::HandlerId;

use super::*;

/// Poll a handler future one step, turning an unwind into `Err` so a handler panic costs one
/// response instead of the connection task.
///
/// The caller drops the future as soon as this returns `Err`: a future that panicked is never
/// polled again, and its `Drop` is what releases the handler guard and the request's state.
pub(super) fn poll_catching_unwind<F: std::future::Future>(
    fut: Pin<&mut F>,
    cx: &mut Context<'_>,
) -> Poll<Result<F::Output, Box<dyn std::any::Any + Send>>> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fut.poll(cx))) {
        Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
        Ok(Poll::Pending) => Poll::Pending,
        Err(payload) => Poll::Ready(Err(payload)),
    }
}

/// A router answer whose captures have been copied out of the request path.
///
/// [`MatchResult`] borrows the path it matched, and that borrow would otherwise stay live until
/// the end of the serving scope - through the point where the request parts move into the
/// dispatch. Building this map here ends the borrow before the move, so the path does not need
/// a second copy.
pub(super) enum OwnedRoute {
    Found {
        handler_id: HandlerId,
        params: Vec<(&'static str, String)>,
    },
    MethodNotAllowed {
        allowed_bitmask: u64,
    },
    NotFound,
}

impl OwnedRoute {
    pub(super) fn from_match(result: MatchResult<'_>) -> Self {
        match result {
            MatchResult::Found { handler_id, params } => {
                let mut param_map = Vec::with_capacity(params.len());
                for p in params {
                    // Routing stays on the raw path so `%2F` cannot change segment
                    // boundaries; only the captured value is decoded.
                    param_map.push((p.key, percent_decode(p.value)));
                }
                OwnedRoute::Found {
                    handler_id,
                    params: param_map,
                }
            }
            MatchResult::MethodNotAllowed { allowed_bitmask } => {
                OwnedRoute::MethodNotAllowed { allowed_bitmask }
            }
            MatchResult::NotFound => OwnedRoute::NotFound,
        }
    }
}
