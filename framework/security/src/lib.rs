//! # Aether Security Crate

pub mod auth;
pub mod constant_time;
pub mod csp;
pub mod jwt;
pub mod smuggling;

pub use auth::{BearerAuth, BearerError, Principal};
pub use constant_time::constant_time_eq;
pub use csp::{CspNonce, InvalidNonce, NONCE_BYTES, csp_hash_sha256};
pub use jwt::{JwtValidationOptions, JwtValidator, VerifiedJwt};
pub use smuggling::audit_request_desync;
