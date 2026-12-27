//! Response conversion: `IntoResponse` / `IntoResponseError` and the implementations
//! the framework's return-position types rely on.
//!
//! Split out of `app.rs` as part of ARCH-001; `app` re-exports both traits so
//! `aether::app::IntoResponse` keeps resolving.

use aether_core::diagnostic::ErrorCode;
use aether_core::error::AetherError;
use aether_http::response::Response;
use bytes::Bytes;

/// One rule governs the body: build it with `Bytes::from` (from a `Vec<u8>`, a `String`, or a
/// `&'static [u8]` via `Bytes::from_static`), not with `Bytes::from_owner`. HTTP/2 prices a stream
/// by the allocation its response body retains, and it recovers that allocation with
/// `Bytes::try_into_mut` — which `bytes` never allows for an owner-backed block, even for the sole
/// handle, because handing an owner's buffer back would require copying it. An `from_owner` body is
/// therefore served correctly but held unpriced, and the memory budget under-counts the stream by
/// exactly that heap. Every body this framework produces follows the rule;
/// `every_body_this_framework_produces_is_a_block_the_budget_can_name` keeps them on it.
pub trait IntoResponse: Send {
    fn into_response(self) -> Response;
}

impl IntoResponse for Response {
    fn into_response(self) -> Response {
        self
    }
}

impl IntoResponse for &'static str {
    fn into_response(self) -> Response {
        Response::text(self)
    }
}

impl IntoResponse for String {
    fn into_response(self) -> Response {
        let bytes = Bytes::from(self);
        Response::bytes(bytes, "text/plain; charset=utf-8")
    }
}

impl IntoResponse for (u16, &'static str) {
    fn into_response(self) -> Response {
        Response::status(self.0, self.1)
    }
}

impl IntoResponse for (u16, String) {
    fn into_response(self) -> Response {
        let mut res = Response::bytes(Bytes::from(self.1), "text/plain; charset=utf-8");
        res.status = self.0;
        res.status_text = aether_http::response::canonical_reason(self.0);
        res
    }
}

/// A handler error that decides the HTTP status its own response carries.
///
/// The blanket `Result` response used to bound `E: std::fmt::Display` and answer *every* `Err`
/// with 400, so it guessed a client mistake out of an internal failure and monitoring could not
/// trust a 4xx. This trait is how an error type joins that contract: it states the status, and
/// the framework stops guessing it.
///
/// Two omissions are deliberate and both are load-bearing:
/// * It is **not** [`IntoResponse`], and the blanket does not bound `E: IntoResponse`. `&'static
///   str` and `String` already implement `IntoResponse` as `text/plain` with status 200, so that
///   bound would answer `Ok` on an `Err` — `Err("database is unreachable")` would reach the caller
///   as a 200.
/// * There is **no** blanket impl over `Display`. Restoring one would put the guess back. A
///   foreign error type (`sqlx::Error` and friends) joins by wrapping it in a local type that
///   implements this trait; that is a compile-time error for whoever returns it unwrapped, never a
///   silently wrong status.
pub trait IntoResponseError: Send {
    /// The status the response carries.
    ///
    /// The blanket [`IntoResponse`] impl for `Result<T, E>` accepts only `400..=599`. A value
    /// outside that range answers `500` — with code `E5002`, the canonical phrase and no
    /// detail — rather than publishing a success or a status line a client cannot place.
    fn error_status(&self) -> u16;

    /// The `code` field of the JSON body. Defaults to the class of [`error_status`](Self::error_status)
    /// so a 5xx cannot answer with a 4xx code — the contradiction `E5002`-on-a-400 used to ship.
    fn error_code(&self) -> ErrorCode {
        let status = self.error_status();
        if status >= 500 {
            return ErrorCode::E5002InternalServerError;
        }
        match status {
            404 => ErrorCode::E2002RouteNotFound,
            405 => ErrorCode::E2003MethodNotAllowed,
            413 | 431 => ErrorCode::E3002PayloadLimitExceeded,
            417 => ErrorCode::E3003UnsupportedExpectation,
            _ => ErrorCode::E4003HandlerReturnedError,
        }
    }

    /// The `error` field of the JSON body. `None` redacts it and the status phrase is sent
    /// instead, because an internal message can name a table, a path or a port.
    ///
    /// A redacted message is not lost: a 5xx response hands [`Self::redacted_detail`] to the
    /// [error reporter](crate::diagnostics::set_error_reporter), if one is installed.
    fn error_detail(&self) -> Option<String> {
        None
    }

    /// The message to hand the [error reporter](crate::diagnostics::set_error_reporter) when a
    /// 5xx response redacts it, alongside the request's `X-Request-ID`.
    ///
    /// Defaults to `None`, so an error type that redacts also stays silent unless it opts in.
    /// This is a diagnostics channel, not a wire contract: whatever it returns never reaches the
    /// response body. It is read only when [`Self::error_detail`] returned `None` for a 5xx, so
    /// a 4xx — whose detail is already in the body — is never reported twice.
    fn redacted_detail(&self) -> Option<String> {
        None
    }
}

impl IntoResponseError for &'static str {
    fn error_status(&self) -> u16 {
        400
    }

    fn error_detail(&self) -> Option<String> {
        Some((*self).to_string())
    }
}

impl IntoResponseError for String {
    fn error_status(&self) -> u16 {
        400
    }

    fn error_detail(&self) -> Option<String> {
        Some(self.clone())
    }
}

impl IntoResponseError for AetherError {
    fn error_status(&self) -> u16 {
        match self {
            AetherError::RouteNotFound => 404,
            AetherError::MethodNotAllowed => 405,
            AetherError::UnsupportedExpectation => 417,
            AetherError::BodyLimitExceeded => 413,
            AetherError::HeaderTooLarge => 431,
            AetherError::Timeout => 504,
            AetherError::DependencyCycleDetected(_) | AetherError::Io(_) => 500,
            AetherError::MalformedRequest
            | AetherError::ValidationFailed(_)
            | AetherError::Serialization(_)
            | AetherError::Custom(_) => 400,
        }
    }

    fn error_code(&self) -> ErrorCode {
        AetherError::error_code(self)
    }

    fn error_detail(&self) -> Option<String> {
        if self.error_status() >= 500 {
            return None;
        }
        Some(self.to_string())
    }

    fn redacted_detail(&self) -> Option<String> {
        if self.error_status() >= 500 {
            return Some(self.to_string());
        }
        None
    }
}

impl<T, E> IntoResponse for Result<T, E>
where
    T: IntoResponse,
    E: IntoResponseError,
{
    fn into_response(self) -> Response {
        match self {
            Ok(val) => val.into_response(),
            Err(err) => {
                // The message is caller-supplied and frequently includes user input (a
                // rejected field, an unknown id). Writing it straight into a JSON template
                // produced malformed bodies for any message containing `"` or a newline, and
                // let the error text break out of the value. serde_json escapes it properly.
                let declared = err.error_status();
                let in_range = (400..=599).contains(&declared);
                let status = if in_range { declared } else { 500 };
                // A type that named a non-error status wrote its message for that status, so
                // neither the message nor its code class survives into the replacing 500.
                let code = if in_range {
                    err.error_code()
                } else {
                    ErrorCode::E5002InternalServerError
                };
                let reason = aether_http::response::canonical_reason(status);
                let detail = if in_range { err.error_detail() } else { None };
                if status >= 500
                    && detail.is_none()
                    && let Some(diagnostic) = err.redacted_detail()
                {
                    crate::diagnostics::report_redacted_error(status, code.code_str(), &diagnostic);
                }
                let detail = detail.unwrap_or_else(|| reason.to_string());
                let body = serde_json::json!({
                    "error": detail,
                    "code": code.code_str(),
                })
                .to_string();
                Response::json_status(status, reason, Bytes::from(body))
            }
        }
    }
}
