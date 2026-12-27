//! # Aether Static Files Engine
//!
//! Low-level static-asset helpers and an in-memory serving API: MIME resolution,
//! entity-tag generation and comparison, hardened path resolution, single-range
//! parsing and conditional-request planning.
//!
//! Two callers share this module, with different jobs:
//! * [`crate::static_files::plan_file`] is the metadata-only planner used by the
//!   streaming filesystem path (`aether::static_dir`), which decides the answer
//!   from file metadata and then streams the body in bounded chunks.
//! * [`serve_static`] / [`serve_static_with_range`] build a complete response
//!   from bytes already in memory. They are intended for small assets; serving
//!   a file from disk should go through `aether::static_dir` so a large file
//!   costs one chunk of memory instead of its whole size.
//!
//! Both paths must make the same range/conditional decisions (304 / 206 / 416 /
//! 200). The `planner_and_in_memory_server_agree_on_range_decisions` test pins
//! that agreement.

use crate::response::Response;
use bytes::Bytes;
use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// MIME type for a file extension, case-insensitively.
///
/// A table rather than `match ext.to_ascii_lowercase()`: the lowercased `String` was one
/// heap allocation on every static-file answer, and a linear scan of a short table of
/// `&'static str` comparisons is cheaper than the allocation it removes.
pub fn mime_from_extension(ext: &str) -> &'static str {
    const MIME_BY_EXT: &[(&str, &str)] = &[
        ("html", "text/html; charset=utf-8"),
        ("htm", "text/html; charset=utf-8"),
        ("css", "text/css; charset=utf-8"),
        ("js", "application/javascript; charset=utf-8"),
        ("mjs", "application/javascript; charset=utf-8"),
        ("json", "application/json; charset=utf-8"),
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("jpeg", "image/jpeg"),
        ("gif", "image/gif"),
        ("svg", "image/svg+xml"),
        ("webp", "image/webp"),
        ("ico", "image/x-icon"),
        ("wasm", "application/wasm"),
        ("woff2", "font/woff2"),
        ("woff", "font/woff"),
        ("ttf", "font/ttf"),
        ("txt", "text/plain; charset=utf-8"),
        ("xml", "application/xml; charset=utf-8"),
        ("pdf", "application/pdf"),
        ("mp4", "video/mp4"),
    ];
    MIME_BY_EXT
        .iter()
        .find(|(known, _)| ext.eq_ignore_ascii_case(known))
        .map(|(_, mime)| *mime)
        .unwrap_or("application/octet-stream")
}

/// Computes a strong ETag from a content hash and length.
///
/// The result is a syntactically valid entity-tag per RFC 9110 §8.8.3: `"<len>-<hash>"`.
pub fn generate_etag(data: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("\"{:x}-{:x}\"", data.len(), hash)
}

/// Weak comparison of an `If-None-Match` field against a generated ETag (RFC 9110 §13.1.2).
/// The list form and `*` are supported; `W/` prefixes are ignored on both sides.
fn etag_matches(if_none_match: &str, etag: &str) -> bool {
    let target = etag.strip_prefix("W/").unwrap_or(etag);
    if_none_match.split(',').any(|candidate| {
        let candidate = candidate.trim();
        if candidate == "*" {
            return true;
        }
        candidate.strip_prefix("W/").unwrap_or(candidate) == target
    })
}

/// Securely resolves a relative file path against a root directory, strictly preventing
/// path traversal attacks (`../`, `%2e%2e/`, Windows backslash escapes, null bytes, symlink escapes).
#[expect(
    clippy::result_unit_err,
    reason = "public API: the callers only branch on Ok/Err, and giving this a named error type would break every one of them"
)]
pub fn safe_resolve_path(root_dir: &Path, request_path: &str) -> Result<PathBuf, ()> {
    // Reject null bytes immediately
    if request_path.contains('\0') {
        return Err(());
    }

    if request_path.contains('\\') {
        return Err(());
    }
    let lower = request_path.to_ascii_lowercase();
    if lower.contains("%2e") || lower.contains("%2f") || lower.contains("%5c") {
        return Err(());
    }

    // Reject absolute paths (starting with / on Unix or drive letters on Windows)
    if request_path.starts_with('/')
        || (request_path.len() >= 2 && request_path.as_bytes()[1] == b':')
    {
        return Err(());
    }

    let normalized = request_path.trim_start_matches('/');
    let target = Path::new(normalized);

    // Ensure no ParentDir (`..`) or Prefix/RootDir components exist
    for comp in target.components() {
        match comp {
            Component::Normal(_) | Component::CurDir => continue,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return Err(()),
        }
    }

    // Windows interprets `name:stream` as an alternate data stream and silently maps
    // reserved device names (CON, NUL, COM1, ...) to devices even under a directory.
    // Neither may be reachable through a static-file route.
    #[cfg(windows)]
    for comp in target.components() {
        if let Component::Normal(name) = comp {
            let name = name.to_string_lossy();
            if name.contains(':') {
                return Err(());
            }
            if name.ends_with('.') || name.ends_with(' ') {
                return Err(());
            }
            let stem = name.split('.').next().unwrap_or("");
            let upper = stem.to_ascii_uppercase();
            let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || (upper.len() == 4
                    && (upper.starts_with("COM") || upper.starts_with("LPT"))
                    && upper.as_bytes()[3].is_ascii_digit()
                    && upper.as_bytes()[3] != b'0');
            if reserved {
                return Err(());
            }
        }
    }

    let full_path = root_dir.join(target);

    // Canonicalize if file exists to verify it stays strictly inside root_dir, and
    // return the *canonical* path rather than the lexical join: the caller then opens
    // exactly the path that passed the containment test. Discarding the canonicalised
    // value (the previous behaviour) meant a symlink re-targeted between resolution and
    // open could redirect the validated-but-different path outside the root.
    let serve_path = match (root_dir.canonicalize(), full_path.canonicalize()) {
        (Ok(canonical_root), Ok(canonical_target)) => {
            if !canonical_target.starts_with(&canonical_root) {
                return Err(());
            }
            canonical_target
        }
        // Not on disk yet: containment cannot be checked against a real inode, and the
        // caller's own open will fail with NotFound.
        _ => full_path,
    };

    Ok(serve_path)
}

/// Decision for a `Range` request field (RFC 9110 §14.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeDecision {
    /// No usable range: serve the full representation.
    Ignore,
    /// A single satisfiable byte range, inclusive.
    Satisfiable { start: u64, end: u64 },
    /// Syntactically valid but outside the representation: answer 416.
    Unsatisfiable,
}

/// Parse a single-range `Range` header field.
///
/// Multiple ranges are deliberately ignored rather than answered with a
/// `multipart/byteranges` body: RFC 9110 permits ignoring `Range`, and a bounded single-range
/// implementation avoids a second, subtly different body framer inside static serving.
pub fn parse_range_header(value: &str, content_len: u64) -> RangeDecision {
    let value = value.trim();
    let Some((unit, spec)) = value.split_once('=') else {
        return RangeDecision::Ignore;
    };
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return RangeDecision::Ignore;
    }
    let spec = spec.trim();
    if spec.is_empty() || spec.contains(',') {
        return RangeDecision::Ignore;
    }
    let Some((first, last)) = spec.split_once('-') else {
        return RangeDecision::Ignore;
    };
    if last.contains('-') {
        return RangeDecision::Ignore;
    }

    if first.trim().is_empty() {
        // Suffix range: `bytes=-N` means the final N bytes.
        let Some(suffix) = parse_digits(last) else {
            return RangeDecision::Ignore;
        };
        if suffix == 0 || content_len == 0 {
            return RangeDecision::Unsatisfiable;
        }
        let suffix = suffix.min(content_len);
        return RangeDecision::Satisfiable {
            start: content_len - suffix,
            end: content_len - 1,
        };
    }

    let Some(start) = parse_digits(first) else {
        return RangeDecision::Ignore;
    };
    if start >= content_len {
        return RangeDecision::Unsatisfiable;
    }
    let end = if last.trim().is_empty() {
        content_len - 1
    } else {
        let Some(end) = parse_digits(last) else {
            return RangeDecision::Ignore;
        };
        if end < start {
            return RangeDecision::Ignore;
        }
        end.min(content_len - 1)
    };

    RangeDecision::Satisfiable { start, end }
}

fn parse_digits(value: &str) -> Option<u64> {
    let value = value.trim();
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok()
}

/// Strong `If-Range` comparison (RFC 9110 §13.1.5).
///
/// Only a strong entity-tag can match. Date validators are handled by
/// [`if_range_date_matches`], for files whose validator is the metadata one.
pub fn if_range_matches(value: &str, etag: &str) -> bool {
    let value = value.trim();
    !value.starts_with("W/") && value == etag
}

/// A weak validator for a file that is streamed rather than hashed: its length and modification
/// time (RFC 9110 §8.8.3.2).
///
/// A content hash cannot be published by a streamed answer — the validator has to be in the head,
/// and the head goes out before the first byte is read — so the honest validator for such a file
/// is a weak one over what the filesystem knows. It is labelled `W/` because size and mtime do not
/// *guarantee* byte identity: a same-size edit that restores the mtime would produce the same tag.
/// Weak comparison still revalidates correctly (`If-None-Match` matches it), and `If-Range` falls
/// back to [`if_range_date_matches`] with `Last-Modified` instead of silently trusting it.
pub fn file_etag(len: u64, modified: Option<SystemTime>) -> String {
    match modified.and_then(|time| time.duration_since(UNIX_EPOCH).ok()) {
        Some(age) => format!("W/\"{:x}-{:x}\"", len, age.as_nanos()),
        None => format!("W/\"{:x}\"", len),
    }
}

/// The `Last-Modified` value for a file, in IMF-fixdate form (RFC 9110 §8.8.2).
pub fn last_modified(modified: SystemTime) -> Option<String> {
    modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|age| crate::response::format_http_date(age.as_secs()))
}

/// Date-form `If-Range` comparison: the client's date must equal `Last-Modified` exactly
/// (RFC 9110 §13.1.5).
///
/// This is what keeps a resumable download resumable now that a streamed file's ETag is weak: a
/// weak entity-tag may not satisfy `If-Range`, but a date the origin itself published may. A
/// value that is not the exact date (a stale one, or an entity-tag) disables the range, and the
/// client receives the full representation — the correct fallback.
pub fn if_range_date_matches(value: &str, last_modified: &str) -> bool {
    let value = value.trim();
    !value.starts_with("W/") && !value.starts_with('"') && value == last_modified.trim()
}

/// A static file answer decided from metadata alone: status, headers, and the byte range that
/// must be streamed from the file.
///
/// Deciding before opening the file is what lets a streamed answer publish a `Content-Length` and
/// a validator, answer a conditional request without touching the body, and keep the whole
/// representation out of memory.
#[derive(Debug)]
pub struct FilePlan {
    pub status: u16,
    pub status_text: &'static str,
    pub headers: Vec<(&'static str, String)>,
    /// `(offset, length)` of the bytes to stream; `None` when the answer carries no body.
    pub body: Option<(u64, u64)>,
}

/// Plan the answer for one file from its metadata.
///
/// The rules mirror [`serve_static_with_range`] — the same 304 / 206 / 416 / 200 decisions — with
/// two differences forced by the single pass: the validator is [`file_etag`] over metadata instead
/// of a content hash, and `If-Range` also accepts the `Last-Modified` date this function publishes.
pub fn plan_file(
    filename: &str,
    len: u64,
    modified: Option<SystemTime>,
    if_none_match: Option<&str>,
    if_range: Option<&str>,
    range: Option<&str>,
    max_age_secs: u32,
) -> FilePlan {
    let ext = filename.rsplit('.').next().unwrap_or("");
    let mime = mime_from_extension(ext);
    let etag = file_etag(len, modified);
    let last_modified = modified.and_then(last_modified);
    let cache_control = format!("public, max-age={}", max_age_secs);

    let mut common = Vec::with_capacity(5);
    common.push(("ETag", etag.clone()));
    if let Some(ref date) = last_modified {
        common.push(("Last-Modified", date.clone()));
    }
    common.push(("Cache-Control", cache_control));
    common.push(("Accept-Ranges", "bytes".to_string()));

    // Conditional GET: 304 Not Modified (weak comparison, RFC 9110 §13.1.2).
    if let Some(req_etag) = if_none_match
        && etag_matches(req_etag, &etag)
    {
        return FilePlan {
            status: 304,
            status_text: "Not Modified",
            headers: common,
            body: None,
        };
    }

    let range_usable = if_range.is_none_or(|candidate| {
        if_range_matches(candidate, &etag)
            || last_modified
                .as_deref()
                .is_some_and(|date| if_range_date_matches(candidate, date))
    });
    let decision = match range {
        Some(value) if range_usable => parse_range_header(value, len),
        _ => RangeDecision::Ignore,
    };

    match decision {
        RangeDecision::Unsatisfiable => FilePlan {
            status: 416,
            status_text: "Range Not Satisfiable",
            headers: {
                let mut headers = common;
                headers.push(("Content-Range", format!("bytes */{}", len)));
                headers
            },
            body: None,
        },
        RangeDecision::Satisfiable { start, end } => FilePlan {
            status: 206,
            status_text: "Partial Content",
            headers: {
                let mut headers = common;
                headers.push(("Content-Type", mime.to_string()));
                headers.push(("Content-Range", format!("bytes {}-{}/{}", start, end, len)));
                headers.push(("Content-Length", (end - start + 1).to_string()));
                headers
            },
            body: Some((start, end - start + 1)),
        },
        RangeDecision::Ignore => FilePlan {
            status: 200,
            status_text: "OK",
            headers: {
                let mut headers = common;
                headers.push(("Content-Type", mime.to_string()));
                headers.push(("Content-Length", len.to_string()));
                headers
            },
            body: Some((0, len)),
        },
    }
}

/// Builds an optimized Response for static files with caching.
pub fn serve_static(
    filename: &str,
    content: Bytes,
    if_none_match: Option<&str>,
    max_age_secs: u32,
) -> Response {
    serve_static_with_range(filename, content, if_none_match, None, None, max_age_secs)
}

/// Static-file response with conditional and single-range support.
pub fn serve_static_with_range(
    filename: &str,
    content: Bytes,
    if_none_match: Option<&str>,
    if_range: Option<&str>,
    range: Option<&str>,
    max_age_secs: u32,
) -> Response {
    let ext = filename.rsplit('.').next().unwrap_or("");
    let mime = mime_from_extension(ext);
    let etag = generate_etag(&content);
    let cache_control = format!("public, max-age={}", max_age_secs);

    // Conditional GET: 304 Not Modified check (weak comparison).
    if let Some(req_etag) = if_none_match
        && etag_matches(req_etag, &etag)
    {
        let mut not_modified = Response::status(304, "Not Modified");
        not_modified.headers.push(("ETag", etag.into()));
        not_modified
            .headers
            .push(("Cache-Control", cache_control.into()));
        not_modified.headers.push(("Accept-Ranges", "bytes".into()));
        return not_modified;
    }

    let range_decision = match range {
        Some(value) if if_range.is_none_or(|candidate| if_range_matches(candidate, &etag)) => {
            parse_range_header(value, content.len() as u64)
        }
        _ => RangeDecision::Ignore,
    };

    match range_decision {
        RangeDecision::Unsatisfiable => {
            let mut res = Response::status(416, "Range Not Satisfiable");
            res.headers.push((
                "Content-Range",
                Cow::Owned(format!("bytes */{}", content.len())),
            ));
            res.headers.push(("ETag", etag.into()));
            res.headers.push(("Cache-Control", cache_control.into()));
            res.headers.push(("Accept-Ranges", "bytes".into()));
            res
        }
        RangeDecision::Satisfiable { start, end } => {
            let len = content.len() as u64;
            let body = content.slice(start as usize..=end as usize);
            let mut res = Response::status(206, "Partial Content");
            res.headers.push(("Content-Type", mime.into()));
            res.headers.push((
                "Content-Range",
                Cow::Owned(format!("bytes {}-{}/{}", start, end, len)),
            ));
            res.headers.push(("ETag", etag.into()));
            res.headers.push(("Cache-Control", cache_control.into()));
            res.headers.push(("Accept-Ranges", "bytes".into()));
            res.body = body;
            res
        }
        RangeDecision::Ignore => {
            let mut res = Response::ok();
            res.headers.push(("Content-Type", mime.into()));
            res.headers.push(("ETag", etag.into()));
            res.headers.push(("Cache-Control", cache_control.into()));
            res.headers.push(("Accept-Ranges", "bytes".into()));
            res.body = content;
            res
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_traversal_prevention() {
        let root = Path::new("public");
        assert!(safe_resolve_path(root, "app.js").is_ok());
        assert!(safe_resolve_path(root, "css/style.css").is_ok());

        // Attacks
        assert!(safe_resolve_path(root, "../etc/passwd").is_err());
        assert!(safe_resolve_path(root, "sub/../../secret").is_err());
        assert!(safe_resolve_path(root, "/etc/shadow").is_err());
        assert!(safe_resolve_path(root, "foo\0bar.txt").is_err());
        assert!(safe_resolve_path(root, "css\\..\\secret").is_err());
        assert!(safe_resolve_path(root, "C:\\Windows\\win.ini").is_err());
        assert!(safe_resolve_path(root, "a/%2e%2e/b").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn test_windows_device_and_stream_paths_are_rejected() {
        let root = Path::new("public");
        for hostile in [
            "CON",
            "nul",
            "COM1",
            "lpt9.txt",
            "app.js:hidden",
            "name.",
            "name ",
        ] {
            assert!(
                safe_resolve_path(root, hostile).is_err(),
                "{hostile} must not resolve under the static root"
            );
        }
        // "COM0" is not a device; a normal file must remain legal.
        assert!(safe_resolve_path(root, "com0.txt").is_ok());
    }

    #[test]
    fn test_etag_is_a_valid_quoted_entity_tag() {
        let etag = generate_etag(b"hello");
        assert!(
            etag.starts_with('"') && etag.ends_with('"'),
            "bad etag {etag}"
        );
        assert!(
            !etag.contains("W/"),
            "strong ETag must not embed a weak prefix: {etag}"
        );
        assert_eq!(etag, generate_etag(b"hello"));
        assert_ne!(etag, generate_etag(b"hellO"));
    }

    #[test]
    fn test_range_header_decisions() {
        use RangeDecision::*;
        let len = 10;
        assert_eq!(
            parse_range_header("bytes=0-4", len),
            Satisfiable { start: 0, end: 4 }
        );
        assert_eq!(
            parse_range_header("bytes=5-", len),
            Satisfiable { start: 5, end: 9 }
        );
        assert_eq!(
            parse_range_header("bytes=-3", len),
            Satisfiable { start: 7, end: 9 }
        );
        assert_eq!(
            parse_range_header("bytes=0-999", len),
            Satisfiable { start: 0, end: 9 }
        );
        assert_eq!(
            parse_range_header("Bytes=0-0", len),
            Satisfiable { start: 0, end: 0 }
        );
        assert_eq!(
            parse_range_header("bytes=-99", len),
            Satisfiable { start: 0, end: 9 }
        );
        assert_eq!(parse_range_header("bytes=10-", len), Unsatisfiable);
        assert_eq!(parse_range_header("bytes=20-30", len), Unsatisfiable);
        assert_eq!(parse_range_header("bytes=-0", len), Unsatisfiable);
        assert_eq!(parse_range_header("bytes=0-", 0), Unsatisfiable);
        assert_eq!(parse_range_header("bytes=0-4", 0), Unsatisfiable);

        // Malformed or unsupported fields are ignored, not treated as 416.
        for header in [
            "",
            "items=0-1",
            "bytes=",
            "bytes=abc-def",
            "bytes=+1-2",
            "bytes=5-3",
            "bytes=0-1,3-4",
            "bytes=0-1-2",
            "bytes=18446744073709551616-",
        ] {
            assert_eq!(parse_range_header(header, len), Ignore, "header {header}");
        }
    }

    #[test]
    fn test_range_response_headers_and_body() {
        let content = Bytes::from_static(b"0123456789");
        let res =
            serve_static_with_range("a.txt", content.clone(), None, None, Some("bytes=2-5"), 60);
        assert_eq!(res.status, 206);
        assert_eq!(res.body, Bytes::from_static(b"2345"));
        let header = |name: &str| {
            res.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| &**v)
        };
        assert_eq!(header("Content-Range"), Some("bytes 2-5/10"));
        assert_eq!(header("Accept-Ranges"), Some("bytes"));
        assert_eq!(header("Content-Type"), Some("text/plain; charset=utf-8"));
        assert_eq!(header("Content-Length"), None);
        assert_eq!(
            res.body_framing(1),
            crate::response::BodyFraming::ContentLength(4)
        );
    }

    #[test]
    fn test_unsatisfiable_range_is_416_without_body() {
        let content = Bytes::from_static(b"0123456789");
        let res = serve_static_with_range("a.txt", content, None, None, Some("bytes=99-"), 60);
        assert_eq!(res.status, 416);
        assert!(res.body.is_empty());
        assert_eq!(
            res.headers
                .iter()
                .find(|(k, _)| *k == "Content-Range")
                .map(|(_, v)| &**v),
            Some("bytes */10")
        );
    }

    #[test]
    fn test_if_range_mismatch_serves_full_representation() {
        let content = Bytes::from_static(b"0123456789");
        let etag = generate_etag(&content);

        let full = serve_static_with_range(
            "a.txt",
            content.clone(),
            None,
            Some("\"stale\""),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(full.status, 200);
        assert_eq!(full.body.len(), 10);
        assert!(
            !full
                .headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("content-length")),
            "a complete static body must not store its length: {:?}",
            full.headers
        );
        assert_eq!(
            full.body_framing(1),
            crate::response::BodyFraming::ContentLength(10)
        );

        let partial = serve_static_with_range(
            "a.txt",
            content.clone(),
            None,
            Some(&etag),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(partial.status, 206);
        assert_eq!(partial.body, Bytes::from_static(b"01"));

        // Weak validators must never satisfy If-Range.
        let weak = serve_static_with_range(
            "a.txt",
            content,
            None,
            Some(&format!("W/{etag}")),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(weak.status, 200);
    }

    #[test]
    fn test_conditional_get_304_with_weak_and_list_matches() {
        let content = Bytes::from_static(b"body");
        let etag = generate_etag(&content);

        for header in [
            etag.clone(),
            format!("W/{etag}"),
            format!("\"other\", {etag}"),
            "*".to_string(),
        ] {
            let res = serve_static("a.css", content.clone(), Some(&header), 60);
            assert_eq!(res.status, 304, "header {header} should match");
            assert_eq!(res.body.len(), 0);
            assert_eq!(
                res.headers
                    .iter()
                    .find(|(k, _)| *k == "ETag")
                    .map(|(_, v)| &**v),
                Some(etag.as_str())
            );
        }

        let res = serve_static("a.css", content.clone(), Some("\"nope\""), 60);
        assert_eq!(res.status, 200);
        assert_eq!(res.body, content);
        assert_eq!(
            res.headers
                .iter()
                .find(|(k, _)| *k == "Cache-Control")
                .map(|(_, v)| &**v),
            Some("public, max-age=60")
        );
    }

    fn header<'a>(plan: &'a FilePlan, name: &str) -> Option<&'a str> {
        plan.headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    fn file_time(secs: u64) -> SystemTime {
        UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    /// The planner (streaming path) and the in-memory server must reach the same
    /// 200 / 206 / 304 / 416 decision for the same request, even though each
    /// publishes its own validator (metadata hash vs content hash).
    #[test]
    fn planner_and_in_memory_server_agree_on_range_decisions() {
        let content = Bytes::from_static(b"0123456789");
        let modified = file_time(1_700_000_000);
        let plan_etag = file_etag(content.len() as u64, Some(modified));
        let mem_etag = generate_etag(&content);

        let plan = |if_none_match: Option<&str>, if_range: Option<&str>, range: Option<&str>| {
            plan_file(
                "a.txt",
                content.len() as u64,
                Some(modified),
                if_none_match,
                if_range,
                range,
                60,
            )
        };
        let mem = |if_none_match: Option<&str>, if_range: Option<&str>, range: Option<&str>| {
            serve_static_with_range("a.txt", content.clone(), if_none_match, if_range, range, 60)
        };
        let content_range = |res: &Response| {
            res.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-range"))
                .map(|(_, v)| v.to_string())
        };
        let plan_content_range = |plan: &FilePlan| {
            plan.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-range"))
                .map(|(_, v)| v.clone())
        };

        for (label, none_match, if_range, range) in [
            ("plain", None, None, None),
            ("range", None, None, Some("bytes=2-5")),
            ("suffix", None, None, Some("bytes=-3")),
            ("unsatisfiable", None, None, Some("bytes=99-")),
            ("malformed", None, None, Some("bytes=5-3")),
        ] {
            let p = plan(none_match, if_range, range);
            let m = mem(none_match, if_range, range);
            assert_eq!(p.status, m.status, "{label}: status");
            assert_eq!(
                plan_content_range(&p),
                content_range(&m),
                "{label}: content-range"
            );
        }

        // Each path matches its own published validator for a 304 ...
        assert_eq!(plan(Some(&plan_etag), None, None).status, 304);
        assert_eq!(mem(Some(&mem_etag), None, None).status, 304);
        // ... and a stale If-Range disables the range on both.
        assert_eq!(plan(None, Some("\"stale\""), Some("bytes=0-1")).status, 200);
        assert_eq!(mem(None, Some("\"stale\""), Some("bytes=0-1")).status, 200);
    }

    #[test]
    fn a_metadata_validator_is_weak_and_names_the_length_and_the_mtime() {
        let modified = file_time(1_700_000_000);
        let etag = file_etag(10, Some(modified));
        assert!(etag.starts_with("W/\""), "{etag}");
        assert!(etag.starts_with("W/\"a-"), "{etag}");
        // Without an mtime the length is all the filesystem knows.
        assert_eq!(file_etag(10, None), "W/\"a\"");
        // A weak tag must never satisfy a strong comparison.
        assert!(!if_range_matches(&etag, &etag));
        assert!(if_range_matches(&etag[2..], &etag[2..]));
        // The published date is the same IMF-fixdate `Date` uses.
        assert_eq!(
            last_modified(modified).as_deref(),
            Some("Tue, 14 Nov 2023 22:13:20 GMT")
        );
        assert_eq!(
            last_modified(UNIX_EPOCH - std::time::Duration::from_secs(1)),
            None
        );
    }

    #[test]
    fn a_planned_file_answer_publishes_the_metadata_validator_and_the_length() {
        let modified = file_time(1_700_000_000);
        let etag = file_etag(10, Some(modified));

        let full = plan_file("a.txt", 10, Some(modified), None, None, None, 60);
        assert_eq!(full.status, 200);
        assert_eq!(header(&full, "ETag"), Some(etag.as_str()));
        assert_eq!(
            header(&full, "Last-Modified"),
            Some("Tue, 14 Nov 2023 22:13:20 GMT")
        );
        assert_eq!(
            header(&full, "Content-Type"),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(header(&full, "Content-Length"), Some("10"));
        assert_eq!(header(&full, "Accept-Ranges"), Some("bytes"));
        assert_eq!(header(&full, "Cache-Control"), Some("public, max-age=60"));
        assert_eq!(full.body, Some((0, 10)));

        // Revalidation is a weak comparison: the tag the server published matches as sent.
        let not_modified = plan_file("a.txt", 10, Some(modified), Some(&etag), None, None, 60);
        assert_eq!(not_modified.status, 304);
        assert_eq!(not_modified.body, None);
        assert_eq!(header(&not_modified, "ETag"), Some(etag.as_str()));
        assert_eq!(header(&not_modified, "Content-Length"), None);

        let partial = plan_file(
            "a.txt",
            10,
            Some(modified),
            None,
            None,
            Some("bytes=2-5"),
            60,
        );
        assert_eq!(partial.status, 206);
        assert_eq!(header(&partial, "Content-Range"), Some("bytes 2-5/10"));
        assert_eq!(header(&partial, "Content-Length"), Some("4"));
        assert_eq!(partial.body, Some((2, 4)));

        let unsatisfiable = plan_file(
            "a.txt",
            10,
            Some(modified),
            None,
            None,
            Some("bytes=99-"),
            60,
        );
        assert_eq!(unsatisfiable.status, 416);
        assert_eq!(header(&unsatisfiable, "Content-Range"), Some("bytes */10"));
        assert_eq!(unsatisfiable.body, None);
    }

    #[test]
    fn a_weak_etag_does_not_satisfy_if_range_but_the_published_date_does() {
        let modified = file_time(1_700_000_000);
        let etag = file_etag(10, Some(modified));
        let date = last_modified(modified).unwrap();

        // The validator this route publishes is weak, so it may not satisfy `If-Range`
        // (RFC 9110 §13.1.5) — the client gets the full representation instead of a range
        // whose bytes it cannot verify.
        let weak = plan_file(
            "a.txt",
            10,
            Some(modified),
            None,
            Some(&etag),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(weak.status, 200);
        assert_eq!(weak.body, Some((0, 10)));

        // The date the same answer published can, and this is what keeps a resumable
        // download resumable.
        let dated = plan_file(
            "a.txt",
            10,
            Some(modified),
            None,
            Some(&date),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(dated.status, 206);
        assert_eq!(dated.body, Some((0, 2)));

        let stale = plan_file(
            "a.txt",
            10,
            Some(modified),
            None,
            Some("Tue, 14 Nov 2023 22:13:21 GMT"),
            Some("bytes=0-1"),
            60,
        );
        assert_eq!(stale.status, 200);

        assert!(if_range_date_matches(&date, &date));
        assert!(!if_range_date_matches(&format!("W/{date}"), &date));
        assert!(!if_range_date_matches(&etag, &date));
    }

    #[test]
    fn mime_lookup_is_case_insensitive_and_handles_unknown_extensions() {
        assert_eq!(mime_from_extension("HTML"), "text/html; charset=utf-8");
        assert_eq!(
            mime_from_extension("Js"),
            "application/javascript; charset=utf-8"
        );
        assert_eq!(mime_from_extension("woff2"), "font/woff2");
        assert_eq!(mime_from_extension("unknown"), "application/octet-stream");
        assert_eq!(mime_from_extension(""), "application/octet-stream");
    }
}
