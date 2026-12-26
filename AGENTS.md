# Retto

macOS 14+, Rust toolchain pinned. Start with [architecture](docs/architecture.md) and [development](CONTRIBUTING.md). Keep keyboard-only manual tiling, no mouse hooks, automatic rearrangement, telemetry, external runtime networking or private APIs. Never print secrets or change user permissions, shortcuts or login settings for tests.

Use these Pi project skills:

- [versioning](.pi/skills/versioning/SKILL.md) — select and update versions.
- [release](.pi/skills/release/SKILL.md) — preflight, package, authorized publication and recovery.
- [code-quality](.pi/skills/code-quality/SKILL.md) — implementation, review and verification.
- [folder-structure](.pi/skills/folder-structure/SKILL.md) — module boundaries and size review.

Follow the **Writing commits** rules in [CONTRIBUTING.md](CONTRIBUTING.md). Use one focused change per commit, inspect the staged diff, and report verification honestly.

Read git status before edits. Keep unrelated work. Update corresponding checks in [acceptance](docs/acceptance.md). Run `make install && make verify`; distinguish automated evidence from live macOS or GitHub checks. Don't tag, push, publish or change remote settings without explicit authorization. Follow the [runbook](docs/release.md).
