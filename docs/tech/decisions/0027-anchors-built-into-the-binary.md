# 0027: Anchors are authored in `content/anchors.toml` and built into the binary

Status: accepted (2026-12-15).

**Context.** Named places (`::tele junction`, `--at=acres`, benchmarks, scenarios, the help window's buttons) were a
hard-coded table in `shared`. They are content, but four consumers need them: the server, the client library (which
has no content path when the help window asks), the tools and the tests. `Content::load` reads every file under
`data/`, so the file cannot live there.

**Decision.** `content/anchors.toml` (beside `zones.toml`), included with `include_str!` by `shared::anchors`. One
parsed list serves every consumer. `content-check` parses the file on disk and checks each anchor against the map.

**Consequences.** Editing anchors needs a rebuild (`studio build`), unlike scripts. A stale binary and a changed file
are not detected; acceptable for a developer list. If anchors ever carry per-player or gameplay meaning, they should
become a content kind with locked ids instead.
