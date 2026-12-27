# Aether 0.2 — migrating from 0.1

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/11_migration_0_1_to_0_2.md`
- role: docs / kind: markdown / status: live
- size: 5.5 KiB, 112 line(s), sha256 `24dec6ef8ccf`
- modified: 2026-11-06

## Gist (first paragraph, verbatim)

- 0.2 is a breaking release with two public API breaks. Both fail at compile time, and neither changes what the server sends on the wire. - `docs/11_migration_0_1_to_0_2.md:3`

## Headings

- # Aether 0.2 — migrating from 0.1
- ## 1. Builder methods take `self` and return `Self`
- ## 2. `RequestContext` has one private header store
- ## 3. Checking a consumer

## Key lines (verbatim)

- [decision] That failure mode is the point: a half-converted call site is a compile error, never a route that silently went missing. The entry points `listen`, `bind`, `run` and `serve` consumed `self` before 0.2 and still do. `RouteGroup` and `Router` keep `&mut self`, so a configure closure is unchanged: - `docs/11_migration_0_1_to_0_2.md:56`
- [decision] There is no mutable counterpart. A guard that used to rewrite the request refuses by returning a response instead. Per-request data that is not a header belongs in the extension map: `insert_extension` to add a value, `extensions_mut` to reach the map. - `docs/11_migration_0_1_to_0_2.md:87`
- [decision] A consumer that only called `header()` / `header_values()` and never touched the public map needs nothing beyond the builder rebinding, because the read accessors kept their names and their meaning. A consumer that enumerated or mutated `headers` needs the mapping above. In this repository the downstream application `my_cool_site` was ported and compiled against 0.2 in the same pass. - `docs/11_migration_0_1_to_0_2.md:106`

## Decision coverage (verbatim)

### Aether 0.2 — migrating from 0.1 - `docs/11_migration_0_1_to_0_2.md:1`

0.2 is a breaking release with two public API breaks. Both fail at compile time, and neither changes
what the server sends on the wire. - `docs/11_migration_0_1_to_0_2.md:3`

الخلاصة بالعربية: (١) دوال التسجيل على `AetherApp` صارت تأخذ `self` وتُرجع `Self`، فالسلسلة أو
`app = app.get(...)` بدل الاستدعاء المجرّد؛ (٢) حقل `RequestContext::headers` العام اختفى وحلّ محله
مخزن واحد يُقرأ عبر `header` و`header_values` و`headers`. - `docs/11_migration_0_1_to_0_2.md:6`

The workspace version lives in `framework/Cargo.toml` under `[workspace.package]`, and every member
reads it with `version.workspace = true`, so consuming the path moves all crates together. - `docs/11_migration_0_1_to_0_2.md:10`

### 1. Builder methods take `self` and return `Self` - `docs/11_migration_0_1_to_0_2.md:13`

That failure mode is the point: a half-converted call site is a compile error, never a route that
silently went missing. The entry points `listen`, `bind`, `run` and `serve` consumed
`self` before 0.2 and still do.
`RouteGroup` and `Router` keep `&mut self`, so a configure closure is unchanged: - `docs/11_migration_0_1_to_0_2.md:56`

### 2. `RequestContext` has one private header store - `docs/11_migration_0_1_to_0_2.md:67`

In 0.1 `RequestContext` exposed `pub headers: HashMap<String, String>` beside a private store that
held every repeated line and that `header()` / `header_values()` actually read. Its key casing was
frontend-dependent: HTTP/1 kept the first field line's casing, HTTP/2 lowercased the name, so
`get("X-Id")` matched over HTTP/1 and not over HTTP/2. A middleware could mutate that map, and
those writes reached a later handler but not the framework's own decisions — PROB-0005. - `docs/11_migration_0_1_to_0_2.md:69`

In 0.2 the field is gone. One store holds every line under a lowercase name, and three read-only
accessors expose it: - `docs/11_migration_0_1_to_0_2.md:75`

| Accessor | Returns | - `docs/11_migration_0_1_to_0_2.md:78`

| :--- | :--- | - `docs/11_migration_0_1_to_0_2.md:79`

| `header(name)` | the first field line for `name`, case-insensitive, as `Option<&str>` | - `docs/11_migration_0_1_to_0_2.md:80`

| `header_values(name)` | every field line for `name`, in wire order, as `Vec<&str>` | - `docs/11_migration_0_1_to_0_2.md:81`

| `headers()` | every field as `(lowercase name, first line)`, in no particular order | - `docs/11_migration_0_1_to_0_2.md:82`

`headers()` is new in 0.2: 0.1 had no enumeration accessor, only the public map and the two
name lookups. It is an addition, not one of the two breaks. - `docs/11_migration_0_1_to_0_2.md:84`

There is no mutable counterpart. A guard that used to rewrite the request refuses by returning a
response instead. Per-request data that is not a header belongs in the extension map:
`insert_extension` to add a value, `extensions_mut` to reach the map. - `docs/11_migration_0_1_to_0_2.md:87`

Porting reads: - `docs/11_migration_0_1_to_0_2.md:91`

| 0.1 | 0.2 | - `docs/11_migration_0_1_to_0_2.md:93`

| :--- | :--- | - `docs/11_migration_0_1_to_0_2.md:94`

| `req.headers.get("X-Id")` | `req.header("x-id")` — returns `Option<&str>`, not `Option<&String>` | - `docs/11_migration_0_1_to_0_2.md:95`

| `req.headers.get("X-Id").cloned()` | `req.header("x-id").map(str::to_string)` | - `docs/11_migration_0_1_to_0_2.md:96`

| `for (k, v) in &req.headers` | `for (k, v) in req.headers()` — keys are lowercase now | - `docs/11_migration_0_1_to_0_2.md:97`

| `req.headers.len()` | `req.headers().count()` | - `docs/11_migration_0_1_to_0_2.md:98`

| `req.headers.insert(k, v)` / `remove(k)` | no equivalent; return a response, or use `insert_extension` | - `docs/11_migration_0_1_to_0_2.md:99`

Wire semantics did not move: `header()` still reports the first line, `header_values()` still keeps
every line, and both frontends still build the same store from the request they parsed. - `docs/11_migration_0_1_to_0_2.md:101`

### 3. Checking a consumer - `docs/11_migration_0_1_to_0_2.md:104`

A consumer that only called `header()` / `header_values()` and never touched the public map needs
nothing beyond the builder rebinding, because the read accessors kept their names and their meaning.
A consumer that enumerated or mutated `headers` needs the mapping above. In this repository the
downstream application `my_cool_site` was ported and compiled against 0.2 in the same pass. - `docs/11_migration_0_1_to_0_2.md:106`

The workspace suite and the gate ladder are the check that the release is what this note describes;
`PRODUCTION_READINESS_REPORT.md` carries the measured reading for the tree that ships with 0.2. - `docs/11_migration_0_1_to_0_2.md:111`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether 0.2 — migrating from 0.1 | 1 | 7 |
| 1. Builder methods take `self` and return `Self` | 13 | 4 |
| 2. `RequestContext` has one private header store | 67 | 27 |
| 3. Checking a consumer | 104 | 6 |

per-file cap: 577 quoted decision lines

