//! Handler dispatch: admission, the execution envelope, and the mapping of
//! completion / deadline / peer departure / panic to a response.
//!
//! Split out of `serve/mod.rs` as part of ARCH-001. It runs inside `ServiceCore`, so it
//! reads the same private fields the parent module owns; only the method moved.

use std::sync::atomic::Ordering;
use std::task::Poll;

use crate::app::HandlerGuard;
use crate::serve::outcome::ConnectionWake;

use super::*;

impl ServiceCore {
    /// Run a handler with the same admission, timeout, disconnect and panic mapping on every
    /// protocol.
    ///
    /// `None` means the peer left first: the handler was aborted and there is no response to
    /// write, which the caller turns into [`ServeOutcome::ClientGone`].
    pub(super) async fn dispatch(
        &self,
        handler: &HandlerEntry,
        parts: RequestParts,
        state: &Arc<AppStateContainer>,
        watch: &mut dyn PeerWatch,
        #[cfg(feature = "security")] nonce: Option<&CspNonce>,
    ) -> Option<Response> {
        let _dispatch_scope = crate::fn_profile::enter(crate::fn_profile::Site::Dispatch);
        // Handler execution admission (opt-in scheduling): bounded concurrent handlers,
        // 503 on overflow. Handlers are indivisible — never preempted.
        #[cfg(feature = "scheduler")]
        let body_mem = parts.body.len() as u64 + 16_384;
        #[cfg(feature = "scheduler")]
        let guard: HandlerGuard = match &self.scheduling {
            Some(l) => {
                let _admission_scope = crate::fn_profile::enter(crate::fn_profile::Site::Admission);
                match l.admit(crate::scheduling::NewJob::handler(body_mem)).await {
                    Ok(g) => Some(g),
                    Err(_) => {
                        let mut r = Response::status(503, "Service Unavailable");
                        r.headers.push(("Retry-After", "1".into()));
                        return Some(r);
                    }
                }
            }
            None => None,
        };
        #[cfg(not(feature = "scheduler"))]
        let _guard: HandlerGuard = ();
        // Built after admission so the map can be pointed at this request's registration: a value
        // a middleware attaches is charged against the job that is live while the value is live,
        // and the charge disappears when the job is released.
        #[allow(unused_mut)]
        let mut ctx = crate::fn_profile::timed(crate::fn_profile::Site::BuildContext, || {
            RequestContext::from_parts(parts, state)
        });
        #[cfg(feature = "scheduler")]
        if let (Some(l), Some(g)) = (&self.scheduling, &guard) {
            ctx.attach_extension_charge(Arc::clone(l), g.id());
        }
        // After the charge is attached, so the entry is priced against this request's job. The
        // value is the same token the response header will carry — a handler that renders a
        // different one renders a value the policy does not allow.
        #[cfg(feature = "security")]
        if let Some(nonce) = nonce {
            ctx.extensions_mut().insert(nonce.clone());
        }
        let request_serial = ctx.request_serial();
        // The handler runs on this task rather than on a spawned one: a task box is a
        // per-request allocation and a scheduling hop, and nothing the spawn bought is lost
        // here. `poll_catching_unwind` catches a panic instead of letting it unwind through the
        // connection loop, the deadline and the peer's departure end the future where `abort`
        // used to, and the guard still completes on success and releases through `Drop` on every
        // other exit. The task-local scope fits exactly as it did inside the spawned task: it
        // follows this task, and the handler's error conversion runs inside it.
        let mut handler_run = std::pin::pin!(async move {
            // Success must count as completed so handler runs feed the adaptive baselines;
            // on panic or cancellation the guard still releases via Drop.
            let result = crate::diagnostics::within_request(request_serial, handler.run(ctx)).await;
            #[cfg(feature = "scheduler")]
            if let Some(g) = guard {
                g.complete();
            }
            result
        });
        // Covers both the fast path below and the pending select loop: the handler's
        // execution envelope is what this row means, not only its slow half.
        let _handler_scope = crate::fn_profile::enter(crate::fn_profile::Site::Handler);
        // Fast path: most handlers answer on the first poll (the benchmark shape and the
        // common static/JSON case). Poll once before arming the handler deadline timer and the
        // peer-watch/body select loop. A ready result skips timer registration and the
        // ReadAheadWatch poll_read entirely; a pending handler falls through to the unchanged
        // loop below, which arms its deadline a few microseconds later. Panic mapping is
        // identical (Some(Err) -> 500).
        let first =
            std::future::poll_fn(|cx| match poll_catching_unwind(handler_run.as_mut(), cx) {
                Poll::Ready(result) => Poll::Ready(Some(result)),
                Poll::Pending => {
                    Poll::Ready(Option::<Result<Response, Box<dyn std::any::Any + Send>>>::None)
                }
            })
            .await;
        if let Some(result) = first {
            return Some(match result {
                Ok(r) => r,
                Err(_) => Response::status(500, "Internal Server Error"),
            });
        }
        // The handler deadline is built once and reused: a body that streams in must not restart
        // the handler's budget on every pump step.
        let handler_deadline = tokio::time::sleep(self.limits.request_timeout);
        tokio::pin!(handler_deadline);
        // The body's own budget: `receive_timeout` counted from the head, the same one the
        // buffered path applies to a request that has not finished arriving. It fails the lane
        // rather than aborting the handler, because the handler is still the party that answers.
        let mut body_deadline: Option<std::pin::Pin<Box<tokio::time::Sleep>>> = watch
            .body_deadline()
            .map(|at| Box::pin(tokio::time::sleep_until(tokio::time::Instant::from_std(at))));
        let body_pending = std::sync::atomic::AtomicBool::new(watch.body_pending());
        // One future for the connection side: the peer's departure, the body's progress and the
        // body's deadline all borrow the watch, so they are polled together rather than as three
        // select arms competing for the same `&mut`.
        let outcome = loop {
            let connection = std::future::poll_fn(|cx| {
                if body_pending.load(Ordering::Relaxed)
                    && let Some(deadline) = body_deadline.as_mut()
                    && deadline.as_mut().poll(cx).is_ready()
                {
                    body_deadline = None;
                    body_pending.store(false, Ordering::Relaxed);
                    watch.expire_body();
                }
                // Gone first: once the peer has left, a body it is still owing can never arrive,
                // and a response would be written to a socket nobody is reading.
                if watch.poll_gone(cx).is_ready() {
                    return Poll::Ready(ConnectionWake::Gone);
                }
                if body_pending.load(Ordering::Relaxed) && watch.poll_body(cx).is_ready() {
                    body_pending.store(false, Ordering::Relaxed);
                    body_deadline = None;
                    return Poll::Ready(ConnectionWake::BodyHandedOver);
                }
                Poll::Pending
            });
            tokio::select! {
                biased;
                wake = connection => {
                    if wake == ConnectionWake::Gone {
                        return None;
                    }
                    // The body reached its terminal state (or its deadline fired) and the handler
                    // is still running: keep waiting for it under the handler deadline.
                }
                result = std::future::poll_fn(|cx| poll_catching_unwind(handler_run.as_mut(), cx)) => {
                    break Some(result);
                }
                _ = &mut handler_deadline => break None,
            }
        };
        match outcome {
            Some(Ok(r)) => Some(r),
            Some(Err(_)) => Some(Response::status(500, "Internal Server Error")),
            None => {
                let mut r = Response::status(504, "Gateway Timeout");
                r.headers.push(("Connection", "close".into()));
                Some(r)
            }
        }
    }
}
