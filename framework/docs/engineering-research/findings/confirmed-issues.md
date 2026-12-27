# Confirmed Issues (source-evidence)

This file lists issues confirmed by source inspection in this session. Performance impact is **not** claimed without measurement.

## PERF-001 - Handler clone in dispatch
- Evidence: ramework/aether/src/serve.rs (let handler = handler.clone(); inside dispatch); ramework/aether/src/handler.rs (HandlerEntry::run(self, ctx) consumes entry; variants hold Arc).
- Why it matters: avoidable refcount increments on hot path; also obscures ownership.
- Risk of fix: low if signature changed to &self and clone removed carefully.
- Validation: existing tests + dispatch micro/alloc probe.

## PERF-002 / PERF-003 - Request ID allocation and clone; mutability contract blocks naive dedupe
- Evidence: ramework/aether/src/app.rs 
ext_request_id() allocates String; serve.rs clones parts.request_id.
- Constraint: RequestContext.request_id is mutable String; ramework/tests/tests/user_middleware.rs mutates it.
- Decision: do not make immutable without redesign.

## PERF-004 - Router param clone on match
- Evidence: ramework/router/src/trie.rs returns params.clone()/out.clone() in match paths.
- Impact: small (SmallVec of borrowed slices); not a proven hotspot.

## HTTP-001 - Allow header insertion can duplicate
- Evidence: 
esponse.rs::add_header pushes unconditionally; serve sets Allow in 404/405/OPTIONS/CORS paths.
- Validation: add/inspect tests for duplicate Allow.

## ARCH-001 - Large core files
- Evidence: ether/src/app.rs (~5821 lines), ether/src/serve.rs (~1309 lines).
- Risk: review/maintenance burden.

## ARCH-002 - Legacy runtime crate still present
- Evidence: 
untime/src/lib.rs warns legacy prototype; worker.rs contains demo behavior.
- Risk: misuse by contributors.
