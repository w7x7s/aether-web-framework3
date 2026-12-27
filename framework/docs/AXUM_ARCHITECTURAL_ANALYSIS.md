## 11. Simple improvement candidates (Aether side)

Ranked by hot-path frequency x cost, derived from the Axum design points (see section 8) and read from the Aether sources:

1. C-3 - remove the per-request clone of the request id in `serve()` (`framework/aether/src/serve.rs:327`). Each request currently pays two allocations for the id: the original from `next_request_id` (stored in `RequestParts`/`RequestContext`) and the clone for the response's `X-Request-ID`. Sharing the id via `Arc<str>` would remove one allocation per request. Blocked: `RequestContext.request_id` is a `String` and the test `middleware_observes_and_can_modify_request` (framework/tests/tests/user_middleware.rs:139-153) requires mutating it; changing the field to `Arc<str>` is a behavior change, not allowed under the no-correctness-sacrifice rule.

2. C-1 - remove `let handler = handler.clone();` in `dispatch` (`framework/aether/src/serve.rs:961`). `HandlerEntry` is two `Arc` arms; the clone is refcount bumps only. No allocation or RPS effect expected.

3. C-2 - remove the two `let mut found = params.clone();` sites in the trie (`framework/router/src/trie.rs:428`, `499`). `PathParams` holds at most four `Copy` entries; the clone is a stack memcpy. No allocation or RPS effect expected.

4. C-4 + C-6 - insert the `Allow` header only if absent (Axum `set_allow_header` behavior) and avoid the `String` clone for `OPTIONS *` (`framework/aether/src/serve.rs:522`). Only edge paths (405/OPTIONS/CORS preflight); no effect on the benchmark workload.

5. C-5 - deserialize `Query<T>` directly from the query string without the intermediate `HashMap<String, String>`. Needs new dependencies (`serde_urlencoded`, `serde_path_to_error`) and only affects requests using the `Query` extractor.

Conclusion: with the no-correctness-sacrifice rule, C-3 is not applicable (it conflicts with the middleware id-override test), and C-1/C-2/C-4+C-6/C-5 have no expected effect on the benchmark metrics (alloc counts / RPS). No candidate from this list is expected to qualify under the isolated MVP gate; the next step is the aether-vs-axum baseline.
