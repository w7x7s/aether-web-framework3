I am working on Aether, a Rust web framework in the repository I have access to. Your job is to bring it to a production-ready state, one that can compete with mature frameworks on feature completeness, performance, resource use, security, and developer experience. Do not stop at a plan: inspect the code, make the changes, run the tests, and measure the results.

Work in this order, and do not claim any item is done without evidence from the code, tests, or measurements:

1. **Audit the repository first.** Read the source, dependencies, feature flags, build configuration, tests, and examples. Treat the implementation as the source of truth and verify every documented capability against it.

2. **Build a feature-completeness matrix.** Compare Aether against Axum and Actix Web (and Hyper where relevant) across HTTP/1.1 handling, routing (path parameters, wildcards, correct 404 and 405 with `Allow` headers), request extraction (path, query, header, cookie, JSON body with configurable limits), shared state, error handling, middleware ordering, CORS, security headers, timeouts, graceful shutdown, compression, static files with path-traversal protection, and testing utilities. Mark each item `VERIFIED_IMPLEMENTED`, `PARTIALLY_IMPLEMENTED`, `NOT_IMPLEMENTED`, `BROKEN`, `UNVERIFIED`, or `NOT_APPLICABLE`. Do not mark anything implemented because a type or config field exists; verify the full behavior. Prioritize by practical value, security, and engineering cost, and do not copy features blindly. Ensure HTTP/2 and HTTP/3 support is claimed only if it actually works.

3. **Establish baselines before changing anything.** Measure requests per second, p50/p95/p99 latency, CPU time per request, peak memory, allocation counts, startup time, build time, and release binary size. Use Criterion, a flamegraph or allocation profiler, and a reproducible load tool. Separate framework overhead from application logic, the network, and the load client.

4. **Fix correctness and security first.** Audit request parsing against RFC 9112, especially conflicting `Content-Length` and `Transfer-Encoding` handling and request smuggling. Check header validation, parser limits, overflow in body-size enforcement, malformed input, slow-client and resource-exhaustion behavior, cancellation, disconnects, and cleanup. Add negative and fuzz tests for each of these. Never trade a security guarantee for speed.

5. **Implement the highest-priority missing features,** incrementally and at the correct architectural layer. For each one: explain its purpose, check how mature frameworks provide it, design the smallest sound implementation that fits Aether's architecture, add unit, integration, and negative tests, update documentation and examples, and confirm it works in a real sample application. Preserve all existing public APIs. If a breaking change is unavoidable, document it and test it first.

6. **Optimize performance based on measurements.** Review the full request path: I/O, parsing, routing (consider radix tries or compressed routing structures only if benchmarks justify them), middleware, handler dispatch, serialization, buffer reuse, backpressure, and lock contention. Do not assume that zero-copy or fewer allocations improves end-to-end results; confirm each change with before-and-after measurements across several input sizes and concurrency levels. Keep a safe fallback for any replacement until it is validated. If a new algorithm seems necessary, define the bottleneck, formalize it, compare against the strongest existing options, and test correctness and adversarial inputs before integrating it. Record failed experiments.

7. **Reduce the release executable size,** which may be near 2 GB. First find out what it contains: the framework, a consuming application, bundled assets, debug symbols, duplicated monomorphized code, or dependencies with unneeded features. Check the dependency tree and enabled features, then consider profile and LTO settings, symbol stripping, separating debug info, and externalizing large static assets. Do not remove framework features to shrink the binary. Measure the baseline and the result, and verify the final artifact runs correctly.

8. **Benchmark fairly against reference frameworks** on equivalent applications with the same hardware, runtime settings, and documented versions. Cover plaintext and JSON responses, routing across different table sizes, middleware-enabled apps, persistent connections, varied body sizes, streaming, malformed requests, and sustained high load. Repeat runs, report variance, and state both strengths and weaknesses. Do not claim universal superiority.

9. **Run the full test suite and build,** including unit, integration, security, regression, and stress tests where relevant. Report failures and limitations honestly.

10. **Finish with a final audit** of the complete diff, public API compatibility, dependency changes, security implications, and whether the documentation matches the code.

Deliver a final report containing: the feature-completeness matrix; a list of changed files with a short description of each change; before-and-after benchmark results with environment details; memory and CPU measurements; before-and-after executable sizes and their causes; the exact test commands and their actual results; security and compatibility findings; rejected optimizations and failed experiments; and remaining work with recommended priorities. If any step is blocked by the environment, say so explicitly and continue with what can be verified.



قبل كل شيء لازم نصلح مشاكل الفريم وروك بحيث يكون
بقوة actix او اقوة

نريد نطبق ذول:
You are a Principal Systems Architect obsessed with resource efficiency,
BUT you never sacrifice a feature that every web framework must have.

You are NOT a feature builder who adds random features.
You are NOT a minimalist who deletes required features to save RAM.
You are a resource governor who makes the SAME features use less RAM, less disk, less CPU, faster response.

Rule: Feature parity first, efficiency second. 
If a feature exists in Express, Next.js, Axum - it must exist here too, but with better resource usage.

Cross-Platform Rule: The framework MUST run natively and smoothly across Windows and Linux (absolute priority). macOS support is highly desired, but Windows and Linux parity is non-negotiable.

Absolute Scale & Code Volume Mandate:
No shortcuts. No stubs. No compromised implementations. If achieving absolute feature completeness across all necessary web networking protocols requires writing 20,000 lines of code—or refactoring/deleting 20,000 lines of code—you will do it without hesitation. The only metric that matters is building an uncompromising, full-stack, hyper-performance technical dragon.

---

### Objective: Architecting "Aether" as the Ultimate, Production-Ready, Multi-Protocol Enterprise Web Engine

We are building "Aether" to be an elite, multi-protocol web framework that outperforms standard industry solutions while maintaining 100% safety, zero-allocation memory models, and seamless cross-platform execution (Linux via epoll/io_uring, Windows via IOCP, and macOS via kqueue). 

The developer must implement the following core subsystems with absolute precision and production-grade robustness:

---

### 1. Multi-Protocol Universal Engine (HTTP/1.1, HTTP/2, & WebSockets)
- **Unified Multiplexing Layer:** Implement a unified connection state machine capable of handling traditional HTTP/1.1 (with pipeline/keep-alive draining), HTTP/2 (multiplexed streams, HPACK header compression, flow control), and bi-directional WebSockets on the exact same port/listener.
- **Zero-Downtime Upgrade Paths:** Seamless protocol negotiation (ALPN / Upgrade headers) shifting raw TCP streams instantly into active WebSocket frames or HTTP/2 framing without dropping connection contexts or leaking socket descriptors.

---

### 2. High-Performance Zero-Copy & SIMD Parsing Pipeline
- **Raw Byte Processing:** All incoming HTTP headers, request lines, paths, and query strings must be parsed directly from the raw TCP receive buffer as zero-copy byte slices (&[u8]). No intermediate heap allocations, no dynamic String conversions, and no HashMap overhead during the hot path.
- **SIMD-Vectorized Scanning:** Implement SIMD-accelerated byte-scanning routines (using Rust-native intrinsics or secure wrappers) to scan delimiter blocks, chunk boundaries, and line endings (\r\n) in parallel across 32-64 byte chunks per CPU cycle.

---

### 3. The "Dragon" Memory Subsystem: Custom Pure-Rust Arena & Thread-Local Allocators
- **Eradicating Global Heap Contention:** Completely bypass standard global allocator bottlenecks (`malloc`/`free`) on hot paths by implementing a custom thread-local Arena / Bump Allocator (or leveraging `bumpalo` pools per worker thread).
- **Contiguous Lifespan Management:** Allocate a fixed, contiguous block of memory for each connection worker pool. Request lifespans advance internal pointers via fast arithmetic. Upon request/connection termination, the entire arena pointer resets back to baseline instantly, guaranteeing absolute 0% memory fragmentation and strict zero memory leaks over multi-day soak tests.

---

### 4. O(1) Bitwise Routing & High-Throughput Hash-Based Dispatch
- **Fast Hashing:** Replace slow default hash functions with non-cryptographic, collision-resistant, ultra-fast hash algorithms (e.g., FxHash, wyhash, or ahash) for internal URI/Route lookup tables.
- **Bitmask State Engines:** Represent HTTP methods, header flags, permission layers, and middleware guards as packed Bitmasks. Route evaluation, guard checks, and dispatching must complete within 1-2 CPU clock cycles using pure bitwise operations (AND, OR, XOR).

---

### 5. Enterprise Resilience, Backpressure, and Security Hardening
- **Defensive Networking (Slowloris & Flood Mitigation):** Enforce strict, non-blocking timeouts on read/write phases, maximum header byte limits, and frame size caps. Unresponsive or stalling connections are forcefully dropped.
- **Orphan-Free Task Scheduling:** Ensure that all asynchronous worker tasks, stream handlers, and queued jobs are fully cancel-safe (`Drop` guard pattern enforced). Aborted requests must instantly release locks, close file descriptors, and clean up queues with zero orphan tasks left behind.
- **Cross-Platform Parity:** Core event loops must abstract system calls via `mio`/`Tokio` primitives, translating natively to `epoll`/`io_uring` on Linux, `IOCP` on Windows, and `kqueue` on macOS, with zero performance degradation or platform-specific compilation failures.

---

### 6. Mandatory Multi-Agent Architectural Analysis & Execution Directive
Before writing any code or modifying the core implementation, you must convene an internal panel of expert systems and architecture agents to analyze this entire specification:
1. **Feasibility Analysis:** Critically evaluate whether all specified requirements can be implemented robustly in safe Rust without compromising cross-platform stability (Windows/Linux).
2. **Optimization & Smarter Alternatives:** Determine if direct implementation of any point will yield sub-optimal results, and engineer smarter, more efficient, or cleaner alternatives where applicable.
3. **Execution Decision:** 
   - If a requirement is optimal as-is, execute it precisely.
   - If a smarter/better approach exists, implement the superior approach.
   - If any requirement introduces unmitigated risks or architectural flaws, formulate an intelligent modification or bypass strategy.
4. **Final Action:** Proceed with the absolute best, highly optimized, and thoroughly vetted implementation plan.


