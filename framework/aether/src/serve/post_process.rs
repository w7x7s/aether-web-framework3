//! Response post-processing: the last stage before bytes reach the wire.
//!
//! Split out of `serve/mod.rs` as part of ARCH-001. It runs inside `ServiceCore`, so it reads
//! the same private fields the parent module owns; only the method moved.

use std::borrow::Cow;

use super::*;

impl ServiceCore {
    /// The response post-processing every protocol applies, plus the close decision it can
    /// derive from the response itself. Emitting the HTTP/1 `Connection` header stays in
    /// that frontend.
    pub(super) fn post_process(
        &self,
        response: &mut Response,
        close_after_response: &mut bool,
        fix: PostFix<'_>,
    ) {
        let _scope = crate::fn_profile::enter(crate::fn_profile::Site::PostProcess);
        // One request has one identifier: the value here is the one the error reporter names,
        // so a handler or middleware that published its own must not leave a second value
        // beside it.
        if self.request_id {
            if response
                .headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("x-request-id"))
            {
                response
                    .headers
                    .retain(|(name, _)| !name.eq_ignore_ascii_case("x-request-id"));
            }
            response
                .headers
                .push(("X-Request-ID", Cow::Owned(fix.req_id.to_string())));
        }

        if !fix.is_preflight
            && let Some(ref c) = self.cors
        {
            c.apply_for_origin(response, fix.origin);
        }
        // A token is issued on a safe response that had none, and never on a refusal: the
        // refusal's job is to leave the browser with exactly what it had. Not `HttpOnly` by
        // design — a script on the page has to read the cookie to echo it in the header.
        #[cfg(feature = "security")]
        if !fix.is_preflight
            && response.status < 400
            && let (Some(token), Some(csrf)) = (fix.csrf, &self.csrf)
        {
            response.add_cookie(
                csrf.cookie_name(),
                token,
                false,
                csrf.secure(),
                csrf.same_site(),
                csrf.max_age(),
            );
        }
        if let Some(ref s) = self.security {
            s.apply_with_nonce(response, fix.csp_nonce);
        }
        #[cfg(feature = "compression")]
        if let Some(ref comp) = self.compression {
            comp.apply(response, fix.accept_encoding);
        }
        // A handler or framework error can advertise `Connection: close` itself (e.g. the
        // 504 that aborts a timed-out handler). The close decision above was computed from
        // the *request* alone, so without this the server would emit `Connection: close`
        // and then keep reading on a socket it just told the client to abandon — a framing
        // split. On HTTP/2 the field carries no meaning, so the response cannot close it.
        if !*close_after_response
            && fix.response_can_close
            && response.headers.iter().any(|(k, v)| {
                k.eq_ignore_ascii_case("connection")
                    && v.split(',')
                        .map(|t| t.trim_matches(|c| c == ' ' || c == '\t'))
                        .any(|t| t.eq_ignore_ascii_case("close"))
            })
        {
            *close_after_response = true;
        }

        if self.logger.enabled
            && let Some(path) = fix.path
        {
            self.logger
                .log(fix.method.as_str(), path, response.status, fix.logger_start);
        }
    }
}
