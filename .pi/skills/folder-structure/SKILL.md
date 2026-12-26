---
name: folder-structure
description: Use when adding files, moving Retto features or reviewing module boundaries and size.
---

Read docs/architecture.md and inspect neighboring files and tests before moving anything. Require a buildable baseline or document the pre-existing failure.

1. Follow the data: pure ratios in layout.rs, motion in animation.rs, validation in config.rs, effects in windows.rs and runtime.rs, Apple APIs in native/ behind mac.rs. Keep the CLI thin. Avoid I/O imports into calculation code.
2. Example split: before, windows.rs selects displays, scores overlaps and owns AX state. After, a pure display module accepts frame slices and selects by intersection; windows.rs still obtains screens, owns handles and schedules motion. Move the negative-origin and tie tests with the rule. Don't add an unused module just to hit a count.
3. Use the thresholds in docs/architecture.md: target 250 nonblank lines, review at 300 and around 40 per function. Above 400 split or obtain review for an explicit scripts/size.py exception with corresponding rationale in architecture.md.
4. Update the tree and test mapping. Run `make lint`, `make verify` and `git diff --stat`. Stop if a split adds a cycle, leaks AX types into math, needs a silent lint exemption or conflicts with unrelated work.
