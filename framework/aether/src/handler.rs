//! Handler dispatch for the typed extractor system.
//!
//! [`Handler`] is implemented for async closures of up to sixteen arguments. Every argument
//! before the last must implement [`FromRequestParts`]; the last one implements
//! [`FromRequest`]. The existing `|req: RequestContext| async { .. }` shape keeps working
//! because `RequestContext` itself implements [`FromRequest`].
//!
//! Handwritten impls cover the first four arities (rather than a blanket macro) to keep the
//! trait auditable: each arity extracts its parts in declaration order and short-circuits
//! with the rejection response on the first failure. Arities five through sixteen are generated
//! by `impl_handler_parts!`, which enforces the same rule.

use std::future::Future;
use std::sync::Arc;

use aether_http::response::Response;

use crate::app::{AsyncHandlerFn, BoxFutureResponse, IntoResponse, RequestContext};
use crate::extract::{FromRequest, FromRequestParts};

/// A route body registered from a synchronous closure: it answers in one call, with no await.
pub(crate) type SyncHandlerFn = Arc<dyn Fn(RequestContext) -> Response + Send + Sync + 'static>;

/// A registered route body, kept in the shape it was registered in.
///
/// A synchronous route is not erased into a boxed future at registration. The box would carry
/// the whole request context, and it buys nothing on the dispatch path: [`Self::run`] invokes
/// the closure on the first poll — the same point at which the erased shape's boxed future
/// calls it. Both arms therefore run inside the request scope and the panic guard, which exist
/// around the poll and around nothing else. A route whose chain has middleware is erased once
/// by [`Self::into_async`], because the continuation a middleware receives is a boxed future.
#[derive(Clone)]
pub(crate) enum HandlerEntry {
    Sync(SyncHandlerFn),
    Async(AsyncHandlerFn),
}

impl HandlerEntry {
    /// Answer one request.
    ///
    /// The sync arm calls its closure here, on the poll rather than when the future is built:
    /// a panic in a sync handler is the dispatch guard's to catch exactly like one in an async
    /// handler, and the handler deadline covers the call.
    pub(crate) async fn run(&self, ctx: RequestContext) -> Response {
        match self {
            HandlerEntry::Sync(handler) => handler(ctx),
            HandlerEntry::Async(handler) => handler(ctx).await,
        }
    }

    /// The erased shape, for a route whose chain has middleware: the chain's continuation is
    /// typed as a boxed future, so its terminal has to be one too.
    pub(crate) fn into_async(self) -> AsyncHandlerFn {
        match self {
            HandlerEntry::Async(handler) => handler,
            HandlerEntry::Sync(handler) => {
                Arc::new(move |ctx| Box::pin(std::future::ready(handler(ctx))))
            }
        }
    }
}

/// An async handler callable with an extracted argument tuple `Args`.
pub trait Handler<Args>: Send + Sync + 'static {
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse;
}

impl<F, Fut, R> Handler<()> for F
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
{
    fn call(&self, _ctx: RequestContext) -> BoxFutureResponse {
        let fut = self();
        Box::pin(async move { fut.await.into_response() })
    }
}

impl<F, Fut, R, E1> Handler<(E1,)> for F
where
    F: Fn(E1) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
    E1: FromRequest + Send,
{
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse {
        match E1::from_request(ctx) {
            Ok(e1) => {
                let fut = self(e1);
                Box::pin(async move { fut.await.into_response() })
            }
            Err(response) => Box::pin(async move { response }),
        }
    }
}

impl<F, Fut, R, P1, E2> Handler<(P1, E2)> for F
where
    F: Fn(P1, E2) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
    P1: FromRequestParts + Send,
    E2: FromRequest + Send,
{
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse {
        match P1::from_parts(&ctx) {
            Ok(p1) => match E2::from_request(ctx) {
                Ok(e2) => {
                    let fut = self(p1, e2);
                    Box::pin(async move { fut.await.into_response() })
                }
                Err(response) => Box::pin(async move { response }),
            },
            Err(response) => Box::pin(async move { response }),
        }
    }
}

impl<F, Fut, R, P1, P2, E3> Handler<(P1, P2, E3)> for F
where
    F: Fn(P1, P2, E3) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
    P1: FromRequestParts + Send,
    P2: FromRequestParts + Send,
    E3: FromRequest + Send,
{
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse {
        match P1::from_parts(&ctx) {
            Ok(p1) => match P2::from_parts(&ctx) {
                Ok(p2) => match E3::from_request(ctx) {
                    Ok(e3) => {
                        let fut = self(p1, p2, e3);
                        Box::pin(async move { fut.await.into_response() })
                    }
                    Err(response) => Box::pin(async move { response }),
                },
                Err(response) => Box::pin(async move { response }),
            },
            Err(response) => Box::pin(async move { response }),
        }
    }
}

impl<F, Fut, R, P1, P2, P3, E4> Handler<(P1, P2, P3, E4)> for F
where
    F: Fn(P1, P2, P3, E4) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
    R: IntoResponse + Send + 'static,
    P1: FromRequestParts + Send,
    P2: FromRequestParts + Send,
    P3: FromRequestParts + Send,
    E4: FromRequest + Send,
{
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse {
        match P1::from_parts(&ctx) {
            Ok(p1) => match P2::from_parts(&ctx) {
                Ok(p2) => match P3::from_parts(&ctx) {
                    Ok(p3) => match E4::from_request(ctx) {
                        Ok(e4) => {
                            let fut = self(p1, p2, p3, e4);
                            Box::pin(async move { fut.await.into_response() })
                        }
                        Err(response) => Box::pin(async move { response }),
                    },
                    Err(response) => Box::pin(async move { response }),
                },
                Err(response) => Box::pin(async move { response }),
            },
            Err(response) => Box::pin(async move { response }),
        }
    }
}

/// Generates the `Handler` impls for arities the handwritten set above does not cover.
///
/// The rule is identical at every arity: each argument before the last is a
/// `FromRequestParts`, the last is a `FromRequest`. Parts are extracted left to right and
/// the first failure short-circuits with its rejection response; only then does the last
/// extractor consume the context.
macro_rules! impl_handler_parts {
    ($($part:ident),+ ; $last:ident) => {
        impl<F, Fut, R, $($part,)+ $last> Handler<($($part,)+ $last,)> for F
        where
            F: Fn($($part),+, $last) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = R> + Send + 'static,
            R: IntoResponse + Send + 'static,
            $($part: FromRequestParts + Send,)+
            $last: FromRequest + Send,
        {
            #[allow(non_snake_case)]
            fn call(&self, ctx: RequestContext) -> BoxFutureResponse {
                let parts = (|| -> Result<($($part,)+), Response> {
                    Ok(($($part::from_parts(&ctx)?,)+))
                })();
                match parts {
                    Ok(($($part,)+)) => match $last::from_request(ctx) {
                        Ok($last) => {
                            let fut = self($($part,)+ $last);
                            Box::pin(async move { fut.await.into_response() })
                        }
                        Err(response) => Box::pin(async move { response }),
                    },
                    Err(response) => Box::pin(async move { response }),
                }
            }
        }
    };
}

impl_handler_parts!(P1, P2, P3, P4; E5);
impl_handler_parts!(P1, P2, P3, P4, P5; E6);
impl_handler_parts!(P1, P2, P3, P4, P5, P6; E7);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7; E8);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8; E9);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9; E10);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10; E11);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11; E12);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12; E13);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13; E14);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14; E15);
impl_handler_parts!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14, P15; E16);

/// Shared registration helper: type-erase a [`Handler`] into the app's stored dispatch
/// signature.
pub(crate) fn erase<Args, F>(handler: F) -> crate::app::AsyncHandlerFn
where
    F: Handler<Args>,
    Args: 'static,
{
    let handler = Arc::new(handler);
    Arc::new(move |ctx| {
        let h = Arc::clone(&handler);
        h.call(ctx)
    })
}
