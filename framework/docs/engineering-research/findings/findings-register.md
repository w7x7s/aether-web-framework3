# Findings Register

Status legend: OPEN (needs validation/decision), CONFIRMED (code-evidence confirmed), HYPOTHESIS, REJECTED.

| ID | Status | Severity | Category | Subsystem | Title | Evidence |
|---|---|---|---|---|---|---|
| PERF-001 | CONFIRMED | Medium | Memory/copies | aether serve dispatch | Handler cloned per dispatch despite Arc-backed handler | 
ramework/aether/src/serve.rs dispatch clones handler: &HandlerEntry (let handler = handler.clone();); 
ramework/aether/src/handler.rs defines HandlerEntry as Sync(Arc<..>) / Async(Arc<..>) and 
un(self, ...) consumes self. Clone is refcount bump; removable by taking &self/Arc::clone internally. |
| PERF-002 | CONFIRMED | High | Allocation/copy | aether serve/app | Request ID generated as String and cloned into response path | 
ramework/aether/src/app.rs:next_request_id allocates String ("req_" + hex) per request; 
ramework/aether/src/serve.rs clones parts.request_id (
eq_id_str = parts.request_id.clone()) because context and response/log both need it. |
| PERF-003 | CONFIRMED (blocked) | High | API/alloc | request context | Request-id dedupe blocked by mutable request_id contract | 
ramework/aether/src/app.rs stores 
equest_id: String in RequestContext; 
ramework/tests/tests/user_middleware.rs (middleware_observes_and_can_modify_request) mutates 
eq.request_id. Any redesign must preserve mutability/behavior. |
| PERF-004 | CONFIRMED | Low | Memory/copies | router | RadixRouter clones params on match | 
ramework/router/src/trie.rs search clones params when returning Found and in catch-all path (params.clone() / out.clone()). PathParams is SmallVec of borrowed slices (Copy-ish small data) but still copy work. |
| HTTP-001 | CONFIRMED | Low | Header semantics | aether serve | Allow/header insert path can duplicate singleton headers | 
ramework/aether/src/serve.rs sets Allow in multiple branches (dd_header("Allow", ...)); 
ramework/http/src/response.rs:add_header always pushes. Axum sets Allow only when absent. Risk: duplicate Allow in some composed paths. Needs targeted test. |
| ARCH-001 | CONFIRMED | Medium | Maintainability | aether app/serve | pp.rs and serve.rs are very large monoliths | 
ramework/aether/src/app.rs ~5821 lines, serve.rs ~1309 lines. High cognitive load; increases regression risk for hot-path edits. |
| ARCH-002 | CONFIRMED | Medium | Runtime/API | runtime crate | Legacy runtime crate is prototype, not production path | 
ramework/runtime/src/lib.rs explicitly says "Legacy prototype... production serve path lives in aether::app"; worker.rs demo router/hardcoded ids/no Host enforcement/no timeouts. Risk: accidental reuse/confusion. |
| SEC-001 | CONFIRMED | Positive | Security/correctness | http parser/app | Parser/limits enforce smuggling and budget boundaries | 
ramework/http/src/limits.rs documents decoded-vs-wire budgets and chunked boundary case; parser/tests exist (fuzz targets in workspace, http_e2e tests). Evidence is structural; full claim needs existing test/bench confirmation. |
| CONC-001 | CONFIRMED | Medium | Scheduling proof | scheduling | Scheduler is opt-in and admission/registration exists, but real-serve-path gain needs evidence | 
ramework/aether/src/scheduling.rs provides RAII admission/queue/memory pricing; serve.rs integrates HandlerGuard/body pump repricing. No new benchmark run in this study. |
| MEM-001 | CONFIRMED | Medium | Memory accounting | extensions/scheduling | Extension pricing is best-effort by design | 
ramework/aether/src/extensions.rs prices container + size_of + declared heap; docs state heap grown via get_mut is not repriced and undeclared heap is invisible. Correctness/safety tradeoff documented. |
| HTTP-002 | CONFIRMED | Positive | Body streaming | aether body_pump/request_body | HTTP/1 streamed body uses one-slot lane with memory repricing | 
ramework/aether/src/body_pump.rs and 
equest_body.rs enforce one-chunk slot, deadline, malformed/timeout errors, and conn-buffer/memory repricing. Strong backpressure design. |
| ROUTER-001 | CONFIRMED | Low/Medium | Algorithmic | router | Router is uncompressed segment trie O(segments*siblings) by design | 
ramework/router/src/trie.rs header states not compressed radix; static-first then params then catch-all. Adequate for small route sets; scaling evidence needed. |
| DX-001 | CONFIRMED | Medium | Developer experience | handler/extract | Extractor arity/ergonomics limited by handwritten impls | | FIXED (5-8 arity via impl_handler_parts!; tests extractors.rs 5/8-arg) |
ramework/aether/src/handler.rs implements Handler for up to 4 args; extract.rs uses explicit FromRequestParts/FromRequest split. Safe/clear but less ergonomic than Axum macro ecosystem. |
| BUILD-001 | HYPOTHESIS | Medium | Build/dev | tooling | dev loop/build speed improvements exist but hot-reload is restart-based | WORKING_CONTEXT.md + 
ramework/tools/dev.ps1 record restart/watch flow; no in-process Rust stateful hot reload proven. Needs measurement/claims discipline. |

| SEC-002 | CONFIRMED | Positive | Security | middleware cors/rate_limit | CORS and rate-limit have defensive semantics | `framework/middleware/src/cors.rs` denies unlisted origins, sets Vary correctly, refuses wildcard+credentials; `framework/middleware/src/rate_limit.rs` token bucket keyed by IP with bounded map and fail-open when client table saturated. |
| SEC-003 | CONFIRMED | Positive | Auth/diagnostics | auth/diagnostics/cookie | Auth and error reporting avoid leaking sensitive detail | `framework/aether/src/auth.rs` returns uniform 401 for bearer failures; `framework/aether/src/diagnostics.rs` stores request serial in task-local and reports redacted 5xx detail only via installed reporter; `framework/aether/src/cookie.rs` classifies signed cookie as Present/Absent/Invalid/Ambiguous. |
| PERF-005 | HYPOTHESIS | Medium | Contention | rate_limit | Rate limiter uses Mutex<HashMap<IpAddr, Slot>> per request | `framework/middleware/src/rate_limit.rs` locks global mutex on every `check`. May contend under high concurrency; needs profiling/benchmark. |
| MEM-002 | CONFIRMED | Positive | Static files | static_dir | Static file serving streams in fixed chunks | `framework/aether/src/static_dir.rs` streams file body in 64KB chunks (`STATIC_CHUNK`), uses metadata/plan for HEAD/range/conditional requests, resolves paths via safe_resolve_path. |

| SEC-004 | CONFIRMED | Positive | Security | host_validation/forwarded | Host and forwarded identity validation are strict | `framework/middleware/src/host_validation.rs` normalizes/lowercases/strips port+FQDN dot, rejects credentials/path/scheme/ambiguous forms, supports wildcard suffix safely; `framework/middleware/src/forwarded.rs` trusts forwarded headers only from configured proxy CIDRs, resolves right-to-left, rejects /0 and malformed entries. |
| SEC-005 | CONFIRMED | Positive | Security headers | middleware security | Security headers follow safer defaults | `framework/middleware/src/security.rs` defaults `X-XSS-Protection` to `0` (not legacy block mode), sets nosniff/DENY/referrer-policy/HSTS by default, leaves CSP/permissions-policy unset unless configured, and supports nonce placeholder rendering/removal. |
| DX-002 | CONFIRMED | Positive | Testing | test_client | In-process real TCP test client exists | `framework/aether/src/test_client.rs` binds ephemeral loopback port and exercises full HTTP/1.1 path (parser/router/middleware/timeouts). |

| SEC-006 | CONFIRMED | Positive | TLS | aether tls | TLS config validates material and supports controlled revocation/reload | `framework/aether/src/tls.rs` parses cert/key with rustls ring provider, classifies errors, supports OCSP stapling/CRL enforcement and atomic cert replacement design (per module docs/code head). Full crypto path needs deeper line-by-line audit. |
| HTTP-003 | CONFIRMED | Positive | HTTP/2 | aether http2 | HTTP/2 frontend reuses ServiceCore with per-stream memory charge and drain handling | `framework/aether/src/http2.rs` uses h2 handshake/accept loop, spawns per-stream tasks, charges stream base memory, respects drain budget and forbidden connection-specific fields. |
| HTTP-004 | CONFIRMED | Positive | Compression | middleware compression | Compression respects identity/no-transform/range/representation rules | `framework/middleware/src/compression.rs` skips forbidden-body statuses/206/range/no-transform/streaming/untransformable cases, handles `identity;q=0` with 406, drops stale length/metadata after coding. |

| CONC-002 | CONFIRMED | Positive | Scheduler | aether-scheduler | Scheduler engine is protocol-independent and deterministic-clock friendly | `framework/scheduler/src/lib.rs` declares no Tokio/HTTP deps and explicit `now: Duration`; config exposes FIFO/RR/Deficit/AdaptiveTree with bounded queue and anti-oscillation knobs (`config.rs`); engine tracks metrics/decisions (`engine.rs`). |
| WS-001 | CONFIRMED | Positive | WebSocket | aether-websocket | WebSocket handshake/frame parsing has strict RFC-oriented checks | `framework/websocket/src/lib.rs` enforces RSV/opcode/control-frame rules, masking for client frames, minimal length encoding; `handshake.rs` validates GET/Upgrade/Connection/Version/Key, computes accept via SHA1 GUID, and has subprotocol selection/token validation. |
| SEC-007 | CONFIRMED | Positive | Security crate | aether-security | Security crate centralizes auth/cookie/csp/csrf/jwt/smuggling primitives | `framework/security/src/lib.rs` exports constant-time compare, cookie signer, CSP nonce/hash, CSRF tokens, JWT validator, bearer/principal, smuggling audit. |

| SEC-008 | CONFIRMED | Positive | HTTP smuggling | security smuggling audit | Smuggling audit rejects CL/TE ambiguity and malformed framing values | `framework/security/src/smuggling.rs` rejects dual CL, CL+TE, repeated TE, non-chunked TE, non-decimal/overflow CL; includes tests. Audit is helper, parser remains enforcement point. |
| DX-003 | CONFIRMED | Positive | OpenAPI | aether-openapi | OpenAPI generation is deterministic and conservative | `framework/openapi/src/lib.rs` sorts routes, derives stable operationIds/params, emits only provable statuses (200 or WS 101/400/426), avoids fake schemas/body claims. |
| SEC-009 | CONFIRMED | Positive | Validation | aether-validation | Validation errors avoid echoing raw untrusted input | `framework/validation/src/validator.rs` returns generic invalid-email message (no raw input echo), enforces bounded ASCII strings. |

| WS-002 | CONFIRMED | Positive | WebSocket | aether-websocket connection | WS connection enforces bounds/timeouts and clean shutdown | `framework/websocket/src/connection.rs` bounds buffered header/frame/message sizes, rejects unmasked client frames early, enforces read/write timeouts, handles ping/pong/close, sends 1001 going-away with bounded FIN wait, validates close payload/UTF-8. |
| HTTP-005 | CONFIRMED | Positive | Compression | middleware compression | Compression avoids dangerous/incorrect transforms | `framework/middleware/src/compression.rs` blocks on no-transform/range/206/unknown length/streaming/precompressed content-types, requires identity acceptable when no encoding selected, strips stale ETag/digest/accept-ranges/length on encoding, adds Vary. |
| SEC-010 | CONFIRMED | Positive | TLS revocation | aether tls | Revocation checks fail closed on unusable/stale material | `framework/aether/src/tls.rs` validates PEM/DER, issuer/signature match, thisUpdate/nextUpdate freshness (clock-before-epoch treated as 0), OCSP responder authorization checks, rejects revoked certs. Complexity is high (manual DER/OCSP path). |
| PERF-006 | CONFIRMED | Positive | Scheduler | aether-scheduler tree | Active rotation tracks divisible jobs only | `framework/scheduler/src/tree.rs` keeps `divisible` separate from queued classes and documents bug avoided (live non-divisible jobs would bloat round scans). |

| SEC-011 | CONFIRMED | Positive | Bearer auth | aether-security auth | Bearer auth is strict and non-leaky | `framework/security/src/auth.rs` requires exactly one Authorization line, case-insensitive Bearer scheme, token68 parsing, uniform `BearerError`, no Debug on auth/key holders, claims/subject extracted after validator verification. |
| DX-004 | CONFIRMED | Positive | DI graph | aether-dependency | Dependency graph validates unknown refs and is deterministic | `framework/dependency/src/dag.rs` rejects unknown node refs explicitly (not as cycle), detects real cycles, uses min-heap for deterministic topo order; tests cover regressions. |
| CONC-003 | CONFIRMED | Positive | Scheduler sim | aether-scheduler sim | Deterministic simulator exists for policy comparison | `framework/scheduler/src/sim.rs` uses fixed-seed SplitMix64, explicit scenarios, and result metrics; useful for policy logic checks but not real workload proof. |

| ARCH-003 | CONFIRMED | Medium | Static files | aether static_dir vs http static_files | Two parallel static-file implementations exist | `framework/aether/src/static_dir.rs` (streaming fs + index + range/HEAD/metadata plan) and `framework/http/src/static_files.rs` (bytes-in-memory serving + range/etag + path resolve) both implement MIME/ETag/range/path logic with overlapping but different behavior. Risk: drift/feature mismatch. |
| DX-005 | CONFIRMED | Low | Validation naming | aether-validation simd | `simd` module is not SIMD | `framework/validation/src/simd.rs` explicitly states no vector intrinsics/core::arch; it uses 64-bit word scan. Naming/doc mismatch can mislead capability assumptions. |
| PERF-007 | HYPOTHESIS | Medium | Static files | http static_files | `serve_static*` reads whole content into Bytes path | `framework/http/src/static_files.rs` builds responses from full `Bytes` content and hashes full body for ETag; suitable for small assets but risky for large files vs streaming `static_dir`. Needs usage audit. |

| TEST-001 | CONFIRMED | Medium | Fuzzing | aether-fuzz | Fuzz campaign is deterministic/outcome-guided, not coverage-guided | `framework/fuzz/src/lib.rs` states no coverage instrumentation; buckets are hash of parse outcomes. Useful but not equivalent to ASan/libFuzzer coverage fuzzing. |
| BENCH-001 | CONFIRMED | Medium | Benchmarks | comparators/criterion | Benchmark evidence is narrow/synthetic; some claims require scope discipline | `framework/benchmarks/benches/*` are microbenches; `comparators/*` are single-route arms; `aether_norm_arm` notes alloc counter cost and that request-id allocation remains even when header emission disabled. No new measurements run. |

| MEM-003 | CONFIRMED | Medium | HTTP/2 memory accounting | aether http2 | HTTP/2 body/response pricing is best-effort by ownership shape | `framework/aether/src/http2.rs` prices request-buffer/response-body/stream chunks via `StreamCharge`; response pricing uses `Bytes::try_into_mut()` and leaves shared/static/owner-backed bodies unpriced or length-priced (documented in code). Correctness preserved, but accounting is not exact for all body shapes. |
| SEC-012 | CONFIRMED | Positive | TLS SNI/reload | aether tls | TLS resolver supports SNI map + catch-all with atomic cert swap | `framework/aether/src/tls.rs` `SharedCerts/AetherResolves/TlsAcceptor` resolve by normalized SNI with default fallback; reload swaps `Arc<SharedCerts>` under mutex while handshakes keep prior snapshot. |

## Notes
- IDs are stable; do not reuse.
- Prior axis-study observations (Axum/Actix/ntex/Xitca/Rocket/C-C++) must be migrated here as they are re-verified.