//! Header storage for one request: names, value ranges, and the interned-name table.
//!
//! Extracted from `app.rs` as the first slice of ARCH-001 (large-file split). No behavior
//! changed: the items are the same, with `pub(crate)` visibility where the rest of the
//! crate (and the tests that stayed in `app.rs`) reach them.

/// A name the framework compares against — or one essentially every client sends — is interned
/// as a `&'static str`, so the store writes no name bytes and allocates nothing for the key. A name
/// outside the table is lowercased into an owned key, which is the behaviour every request had
/// before the table existed. Measured on the shipped 0.2 tree at 8 connections x 3000 requests,
/// interned names are worth one allocation per field line on the benchmark request's four fields
/// (`aether-bench-compare`, `layer_ladder.py`, 2026-11-06).
///
/// The key is always ASCII-lowercase, because the table and `to_ascii_lowercase` agree and every
/// lookup in the framework is by lowercase literal; RFC 9110 §4.2 makes the name
/// case-insensitive on the wire, so two spellings must resolve to one key.
pub(crate) type HeaderName = std::borrow::Cow<'static, str>;

/// One field line's range inside [`HeaderStore::values`].
type LineRange = std::ops::Range<u32>;

/// Distinct field names a [`HeaderStore`] holds before its entry array spills to the heap.
///
/// A browser head carries eight to twelve fields, the benchmark request carries four; eight is
/// the point where the inline array still fits one cache line's worth of entries per field.
pub(crate) const INLINE_HEADER_FIELDS: usize = 8;

/// Every field line of a request, keyed by lowercase name, in wire order.
///
/// The head costs at most two heap blocks: one inline entry array, and one `String` holding every
/// value contiguously. A `HashMap` charged a block for its table on every request — the largest
/// single site the counted instrument attributed — and a `String` per field line charged one more
/// for each. Neither is needed at this size: a linear scan of a handful of interned keys is shorter
/// than the allocation it replaces, and appending the values to one buffer costs one allocation for
/// the request instead of one per line.
///
/// A head above [`INLINE_HEADER_FIELDS`] distinct names spills the entry array to the heap — one
/// allocation, the same one-block shape the map had.
#[derive(Default)]
#[doc(hidden)]
pub(crate) struct HeaderStore {
    fields: smallvec::SmallVec<
        [(HeaderName, smallvec::SmallVec<[LineRange; 2]>); INLINE_HEADER_FIELDS],
    >,
    values: String,
}

impl HeaderStore {
    /// Reserve the value buffer for `bytes` of field values, so appending them is one allocation.
    ///
    /// The frontends know the head's value bytes before they build the store, and reserving them
    /// exactly means the buffer never grows past the length the request already declared.
    pub(crate) fn with_value_capacity(bytes: usize) -> Self {
        Self {
            fields: smallvec::SmallVec::new(),
            values: String::with_capacity(bytes),
        }
    }

    /// Append a field line, adding the name when this is its first line.
    pub(crate) fn push_line(&mut self, name: HeaderName, value: &str) {
        let range = self.append_value(value);
        match self.field_index(&name) {
            Some(index) => self.fields[index].1.push(range),
            None => self.fields.push((name, smallvec::smallvec![range])),
        }
    }

    /// Replace every line of `name` with this one, keeping its position in the store.
    ///
    /// Used by the HTTP/2 builder, where the routed authority replaces whatever `Host` lines the
    /// client sent, including duplicates. The replaced bytes stay in the buffer: the store lives
    /// one request, so compacting them would cost a copy to reclaim memory never reused.
    #[cfg(feature = "http2")]
    pub(crate) fn set_line(&mut self, name: HeaderName, value: &str) {
        let range = self.append_value(value);
        match self.field_index(&name) {
            Some(index) => {
                self.fields[index].1.clear();
                self.fields[index].1.push(range);
            }
            None => self.fields.push((name, smallvec::smallvec![range])),
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<HeaderLines<'_>> {
        self.fields
            .iter()
            .find(|(key, _)| key.as_ref() == name)
            .map(|(_, ranges)| HeaderLines {
                values: &self.values,
                ranges,
            })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, HeaderLines<'_>)> {
        self.fields.iter().map(|(name, ranges)| {
            (
                name.as_ref(),
                HeaderLines {
                    values: &self.values,
                    ranges,
                },
            )
        })
    }

    fn field_index(&self, name: &HeaderName) -> Option<usize> {
        self.fields
            .iter()
            .position(|(key, _)| key.as_ref() == name.as_ref())
    }

    fn append_value(&mut self, value: &str) -> LineRange {
        let start = self.values.len() as u32;
        self.values.push_str(value);
        start..self.values.len() as u32
    }
}

/// The lines received for one field name, borrowed from a [`HeaderStore`].
#[derive(Clone, Copy)]
pub(crate) struct HeaderLines<'a> {
    values: &'a str,
    ranges: &'a [LineRange],
}

impl<'a> HeaderLines<'a> {
    #[cfg(any(feature = "compression", test))]
    pub(crate) fn len(self) -> usize {
        self.ranges.len()
    }

    pub(crate) fn first(self) -> Option<&'a str> {
        self.ranges.first().map(|range| self.slice(range))
    }

    pub(crate) fn iter(self) -> impl Iterator<Item = &'a str> {
        let values = self.values;
        self.ranges
            .iter()
            .map(move |range| &values[range.start as usize..range.end as usize])
    }

    /// The lines joined by `separator`, which is what RFC 9110 §5.3 means by a repeated field.
    pub(crate) fn join(self, separator: &str) -> String {
        let mut joined = String::new();
        for (index, line) in self.iter().enumerate() {
            if index > 0 {
                joined.push_str(separator);
            }
            joined.push_str(line);
        }
        joined
    }

    fn slice(self, range: &LineRange) -> &'a str {
        &self.values[range.start as usize..range.end as usize]
    }
}

/// Field names this server reads, plus the ones essentially every client sends.
///
/// Interning removes one heap allocation per field line for the names a real request carries; a
/// name outside the table still costs a `String`. Every entry is lowercase: it is both the
/// canonical key and what a wire spelling is matched against case-insensitively. Adding a name
/// here is a measurement decision, not a completeness one — an entry that never appears on a
/// request only lengthens the scan.
#[cfg(test)]
pub(crate) const INTERNED_FIELD_NAMES: &[&str] = &[
    "accept",
    "accept-encoding",
    "accept-language",
    "access-control-request-headers",
    "access-control-request-method",
    "authorization",
    "connection",
    "content-length",
    "content-type",
    "cookie",
    "expect",
    "forwarded",
    "host",
    "if-modified-since",
    "if-none-match",
    "if-range",
    "origin",
    "range",
    "referer",
    "sec-websocket-key",
    "sec-websocket-protocol",
    "sec-websocket-version",
    "transfer-encoding",
    "upgrade",
    "user-agent",
    "x-forwarded-for",
    "x-request-id",
];

/// The lowercase key for a wire field name, borrowed when [`INTERNED_FIELD_NAMES`] holds it.
///
/// Dispatches on length before comparing bytes (case-insensitively), so each lookup tests only
/// the handful of known names sharing that length instead of scanning the whole table.
pub(crate) fn intern_field_name(name: &str) -> HeaderName {
    let bytes = name.as_bytes();
    let interned = match bytes.len() {
        4 => match_any(bytes, &["host"]),
        5 => match_any(bytes, &["range"]),
        6 => match_any(bytes, &["accept", "cookie", "expect", "origin"]),
        7 => match_any(bytes, &["referer", "upgrade"]),
        8 => match_any(bytes, &["if-range"]),
        9 => match_any(bytes, &["forwarded"]),
        10 => match_any(bytes, &["connection", "user-agent"]),
        12 => match_any(bytes, &["content-type", "x-request-id"]),
        13 => match_any(bytes, &["authorization", "if-none-match"]),
        14 => match_any(bytes, &["content-length"]),
        15 => match_any(
            bytes,
            &["accept-encoding", "accept-language", "x-forwarded-for"],
        ),
        17 => match_any(
            bytes,
            &[
                "if-modified-since",
                "sec-websocket-key",
                "transfer-encoding",
            ],
        ),
        21 => match_any(bytes, &["sec-websocket-version"]),
        22 => match_any(bytes, &["sec-websocket-protocol"]),
        29 => match_any(bytes, &["access-control-request-method"]),
        30 => match_any(bytes, &["access-control-request-headers"]),
        _ => None,
    };
    match interned {
        Some(known) => HeaderName::Borrowed(known),
        None => HeaderName::Owned(name.to_ascii_lowercase()),
    }
}

#[inline]
fn match_any(wire: &[u8], candidates: &[&'static str]) -> Option<&'static str> {
    candidates
        .iter()
        .copied()
        .find(|known| known.as_bytes().eq_ignore_ascii_case(wire))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_dispatch_matches_every_interned_field_name_case_insensitively() {
        for &name in INTERNED_FIELD_NAMES {
            assert_eq!(
                intern_field_name(name),
                HeaderName::Borrowed(name),
                "lowercase miss for {name}"
            );
            let upper = name.to_ascii_uppercase();
            assert_eq!(
                intern_field_name(&upper),
                HeaderName::Borrowed(name),
                "uppercase miss for {name}"
            );
        }
        assert!(matches!(
            intern_field_name("X-Custom-Header"),
            HeaderName::Owned(ref s) if s == "x-custom-header"
        ));
    }
}
