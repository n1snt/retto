---
name: release
description: Use for Retto package checks, authorized tags and GitHub Release recovery.
---

Read docs/release.md. Require a clean merged default-branch checkout, configured origin, correct repository, version and changelog. Verify the tag is unused with `git ls-remote origin refs/tags/v0.1.0` (substitute the actual version). Stop on access errors, unexpected refs, dirty state or missing approval.

1. Run `python3 scripts/version.py v0.1.0`, `make install && make verify`, and `(cd target/dist && shasum -a 256 -c SHA256SUMS)`. Check real-window behavior separately.
2. Only after owner authorization, use the exact annotated tag and push sequence in docs/release.md. Do not run publish.py manually. Follow the tag workflow in Actions.
3. Inspect `gh release view v0.1.0 --json tagName,isDraft,isPrerelease,assets`, download to a fresh directory and verify checksums as in the runbook. A prerelease must not be latest.
4. On a transient failure inspect the draft first, retry only the failed publish job for the same archive, and stop on unexpected digests or a published version. Never move a tag or overwrite assets. Get approval before removing a failed draft. Use a corrective version for published defects.
