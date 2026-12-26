---
name: code-quality
description: Use when implementing or reviewing Retto code, tests, configuration or workflows.
---

Require a Mac with the prerequisites in CONTRIBUTING.md. Start with `git status -sb`, the relevant modules and docs/acceptance.md.

1. Check precise types at TOML, CLI, Unix socket and AX boundaries. Keep unsafe calls scoped, validate finite dimensions and preserve the last working bindings on errors.
2. Prefer a direct rule over a new abstraction. Review Cargo.lock and `cargo tree --locked` for dependency cost. Keep timers inactive at rest.
3. Add behavior-level regression tests. Example: for a half-width change test odd widths and shared gaps in src/tests.rs, then `cargo test --locked rounding`.
4. Run `make install`, `make fmt`, `make verify`, `git diff --check`, and inspect the full staged and unstaged diff. Update the canonical docs and changelog. Before committing, follow Writing commits in CONTRIBUTING.md, including the subject format and staged checks.
5. Fix introduced failures. Stop on missing prerequisites, destructive operations or an unexpected user change. Report untested live AX paths separately; never grant permissions or commandeer the user's windows.
