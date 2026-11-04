use crate::diagnostic::{Diagnostic, ErrorCode};
use std::fmt;

#[derive(Debug)]
pub enum AetherError {
    HeaderTooLarge,
    BodyLimitExceeded,
    MalformedRequest,
    /// `Expect` named an expectation-extension this server cannot meet (RFC 9110 §10.1.1).
    /// Answered `417`, never `400`: the request grammar is fine, the promise is not.
    UnsupportedExpectation,
    RouteNotFound,
    MethodNotAllowed,
    ValidationFailed(String),
    DependencyCycleDetected(String),
    Timeout,
    Io(std::io::Error),
    Serialization(String),
    Custom(String),
}

impl AetherError {
    /// The diagnostic code per variant. `aether`'s `IntoResponseError for AetherError` answers the
    /// wire status and delegates the code here, so each arm's class must match the status that
    /// impl picks for the same variant: `E5xxx` only where the answer is 5xx.
    pub fn error_code(&self) -> ErrorCode {
        match self {
            AetherError::HeaderTooLarge | AetherError::BodyLimitExceeded => {
                ErrorCode::E3002PayloadLimitExceeded
            }
            AetherError::MalformedRequest => ErrorCode::E3001MalformedRequest,
            AetherError::UnsupportedExpectation => ErrorCode::E3003UnsupportedExpectation,
            AetherError::RouteNotFound => ErrorCode::E2002RouteNotFound,
            AetherError::MethodNotAllowed => ErrorCode::E2003MethodNotAllowed,
            AetherError::ValidationFailed(_) => ErrorCode::E4002ValidationFailed,
            AetherError::DependencyCycleDetected(_) => ErrorCode::E5001DependencyCycle,
            AetherError::Timeout => ErrorCode::E5002InternalServerError,
            // `E1001` means *server startup failed* (see its own doc in `diagnostic.rs`) and is
            // built explicitly where a bind fails (`aether/src/app.rs`); an I/O error from a
            // running handler is an internal failure, which is what `aether` now answers 500 for.
            AetherError::Io(_) => ErrorCode::E5002InternalServerError,
            AetherError::Serialization(_) => ErrorCode::E4001DeserializationFailed,
            // `Custom`'s `Display` is the caller's own message and `aether` sends it on a 400, so
            // this code has to be the 4xx one — `E5002` here was the same contradiction PROB-0009
            // closed in the blanket response.
            AetherError::Custom(_) => ErrorCode::E4003HandlerReturnedError,
        }
    }

    pub fn to_diagnostic(&self) -> Diagnostic {
        let code = self.error_code();
        let reason = self.to_string();
        let diag = Diagnostic::new(code, reason);

        match self {
            AetherError::Io(_err) => diag
                .with_hint(
                    "Check if the network address/port is already occupied by another service.",
                )
                .with_suggestion("Change the listening port via AETHER_PORT environment variable.")
                .with_suggestion("Stop conflicting background processes listening on the port."),
            AetherError::MalformedRequest => diag
                .with_hint(
                    "The request violates RFC 9112 HTTP grammar or contains illegal headers.",
                )
                .with_suggestion("Ensure HTTP clients send valid HTTP/1.1 or HTTP/2 frames."),
            AetherError::BodyLimitExceeded => diag
                .with_hint("Payload size exceeded the configured max_body_bytes limit.")
                .with_suggestion("Increase ServerLimits::max_body_bytes if uploading large files."),
            AetherError::UnsupportedExpectation => diag
                .with_hint(
                    "The Expect field promised an expectation-extension this server does not implement.",
                )
                .with_suggestion("Send `Expect: 100-continue`, the one token this server answers.")
                .with_suggestion("Drop Expect when the client has no expectation to make."),
            AetherError::Serialization(msg) => diag
                .with_context("Field Validation", msg.clone())
                .with_hint("JSON structure does not match the target Rust struct DTO.")
                .with_suggestion("Inspect client payload keys and expected data types."),
            _ => diag,
        }
    }
}

impl fmt::Display for AetherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AetherError::HeaderTooLarge => {
                write!(f, "HTTP Header section exceeded maximum allowed budget")
            }
            AetherError::BodyLimitExceeded => write!(f, "Request body exceeded payload limit"),
            AetherError::MalformedRequest => write!(f, "Malformed HTTP request syntax"),
            AetherError::UnsupportedExpectation => {
                write!(f, "Expect field names an unsupported expectation")
            }
            AetherError::RouteNotFound => write!(f, "Route not found"),
            AetherError::MethodNotAllowed => write!(f, "HTTP method not allowed for route"),
            AetherError::ValidationFailed(msg) => write!(f, "Validation failure: {}", msg),
            AetherError::DependencyCycleDetected(msg) => {
                write!(f, "Circular dependency in DI graph: {}", msg)
            }
            AetherError::Timeout => write!(f, "Connection timeout"),
            AetherError::Io(err) => write!(f, "I/O Error: {}", err),
            AetherError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            AetherError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AetherError {}

impl From<std::io::Error> for AetherError {
    fn from(err: std::io::Error) -> Self {
        AetherError::Io(err)
    }
}
