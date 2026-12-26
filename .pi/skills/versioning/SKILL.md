---
name: versioning
description: Use when choosing or changing Retto's SemVer, lock entry or changelog.
---

Start with a reviewed diff and installed dependencies (`make install`). Read docs/release.md, Cargo.toml, Cargo.lock and CHANGELOG.md. Stop if the release scope, compatibility or intended prerelease is ambiguous.

1. Classify the change. Example: a rounding fix to 0.1.0 becomes 0.1.1; new layouts may become 0.2.0-rc.1 before 0.2.0 stable.
2. Change package.version in Cargo.toml. Run `cargo check --offline`. Inspect `git diff -- Cargo.toml Cargo.lock`; stop on unrelated dependency churn.
3. Add a matching unprefixed level-two changelog heading and user-facing notes. Update worked commands if needed.
4. Run `python3 scripts/version.py v0.1.1` with the selected tag, then `make verify`. Check target/dist filenames and bundle version (numeric core for Apple, full SemVer for CLI). Stop if anything differs. Do not create a tag.
