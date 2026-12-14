# Quality gates

This page records what the repository actually checks, where each check runs and what it does not prove. Keep it synchronized with .github/workflows/ci.yml and tools/check.ps1.

## Local gates

From the repository root:

~~~powershell
pwsh tools/check.ps1
~~~

The script runs these steps in order and reports failures:

1. cargo fmt --all -- --check
2. cargo clippy --workspace --all-targets -- -D warnings
3. cargo test --workspace
4. cargo run -p content-check

Run a focused test while iterating, for example cargo test -p server <test_filter>; then run the full script before a Rust/content PR is ready. The script does not invoke Godot or luau-lsp.

## Continuous integration

The current workflow runs on pull requests and pushes to main.

| Job | Pull request | Push to main | What it verifies |
|---|---|---|---|
| rust matrix | Windows, Linux, macOS | Windows, Linux, macOS | Formatting, Clippy with warnings denied, workspace tests and content validation |
| luau-types | Linux | Linux | Pinned luau-lsp analysis against generated server definitions |
| godot-smoke matrix | Linux | Linux, Windows, macOS | Extension load, map exporter and map consistency, network/login/persistence smoke, world smoke and UI smoke |

Godot downloads and the Luau analyzer are checksum-pinned in the workflow. The Godot import step is allowed to return non-zero because the headless editor can report a non-zero import exit despite completing the import; the subsequent extension smoke assertion is the actual load check. Do not remove that assertion or replace it with an unconditional success.

## Checks outside CI

- Visual polish, layout, camera feel, readability and interaction quality still need a screenshot review or an in-editor playtest. Headless success cannot prove visual quality.
- A smoke test proves the scenario it exercises, not that every gameplay edge case works. Add focused Rust tests for new game rules and failure paths.
- The CI PR Godot matrix currently runs Linux only; all supported OSes are exercised on pushes to main. Keep that distinction explicit when reporting PR verification.
- CI does not currently enforce a full dependency vulnerability audit or a minimum coverage percentage. Do not imply either is checked.

## Main branch protection

Configure this in GitHub repository settings; documentation does not mean it is enabled. For a protected main, recommended settings are:

- Require a pull request before merging; no direct pushes for routine development.
- Require the Rust matrix, luau-types and PR Linux godot-smoke checks.
- Require the branch to be up to date (or use merge queue if one is later adopted).
- Block force pushes and branch deletion.
- Do not require a fixed number of human approvals if this is a solo repository; keep explicit owner review for risky design/product decisions.

If job names or platform matrices change, update these required-check recommendations. Never mark a check as required before confirming its actual status name in GitHub.
