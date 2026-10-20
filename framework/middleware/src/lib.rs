//! # Aether Middleware Pipeline Crate

pub mod cors;
pub mod logger;
pub mod security;
pub mod compression;
pub mod host_validation;
pub mod rate_limit;

pub use cors::{CorsConfig, CorsMiddleware};
pub use host_validation::HostValidation;
pub use logger::LoggerMiddleware;
pub use rate_limit::{RateLimitConfig, RateLimitCounters, RateLimitDecision, RateLimiter};
pub use security::SecurityHeadersMiddleware;
pub use compression::{CompressionConfig, CompressionMiddleware};
