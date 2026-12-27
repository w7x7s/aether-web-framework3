//! The type-erased middleware chain: the continuation, the entry, and the wrapper that
//! builds one route's chain.
//!
//! Split out of `app.rs` as part of ARCH-001; `app` re-exports every name, so the public
//! paths and the prelude are unchanged.

use aether_http::response::Response;
#[cfg(feature = "websocket")]
use aether_websocket::WebSocket;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::app::AppStateContainer;
use crate::handler::HandlerEntry;
use crate::request::RequestContext;
use crate::responder::IntoResponse;

pub type BoxFutureResponse = Pin<Box<dyn Future<Output = Response> + Send + 'static>>;
pub type AsyncHandlerFn = Arc<dyn Fn(RequestContext) -> BoxFutureResponse + Send + Sync + 'static>;
#[cfg(feature = "websocket")]
pub type WsHandlerFn = Arc<
    dyn Fn(
            RequestContext,
            WebSocket<crate::transport::Stream>,
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
        + Send
        + Sync
        + 'static,
>;

/// The continuation passed to user middleware: calling it runs the next middleware in the
/// chain, or the route handler when the chain is exhausted.
pub type Next = Arc<dyn Fn(RequestContext) -> BoxFutureResponse + Send + Sync + 'static>;

/// Type-erased user middleware: receives the request plus the continuation, and produces the
/// response (by calling `next`, by short-circuiting, or both).
pub type MiddlewareEntry =
    Arc<dyn Fn(RequestContext, Next) -> BoxFutureResponse + Send + Sync + 'static>;

/// Type-erase one user middleware closure into a chain entry, mapping whatever it returns into
/// the chain's response type. Shared by the app-wide stack, a group's stack and a single route's.
pub(crate) fn middleware_entry<M, Fut, R>(middleware: M) -> MiddlewareEntry
where
    M: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
{
    Arc::new(move |ctx, next| {
        let fut = middleware(ctx, next);
        Box::pin(async move { fut.await.into_response() })
    })
}

/// The chain entry that hands a scope's state container to the request.
///
/// It is a middleware rather than a field the frontend fills in because the scope is known at
/// *registration*, and the request is not: this way the per-request path stays exactly what it
/// was — one `Option` that is `None` for every route without a scope — and the container reaches
/// the scope's own middleware as well as its handler, since the entry sits in front of them.
pub(crate) fn attach_state_entry(overlay: Arc<AppStateContainer>) -> MiddlewareEntry {
    middleware_entry(move |mut ctx, next| {
        ctx.attach_scoped_state(Arc::clone(&overlay));
        async move { next(ctx).await }
    })
}

/// Build the dispatch chain for one route: wrap `handler` with `middleware` so that the
/// first middleware in the list runs first on the request path.
pub(crate) fn wrap_with_middleware(
    handler: HandlerEntry,
    middleware: &[MiddlewareEntry],
) -> HandlerEntry {
    let mut next = handler;
    for mw in middleware.iter().rev() {
        let mw = Arc::clone(mw);
        let inner = next.into_async();
        next = HandlerEntry::Async(Arc::new(move |ctx| {
            let mw = Arc::clone(&mw);
            let inner = Arc::clone(&inner);
            mw(ctx, inner)
        }));
    }
    next
}
