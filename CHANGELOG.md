# Changes

## 0.1.0

First stable release for macOS 14 and newer.

- Retry expansion at the destination when macOS limits resizing at the original position, including with animations off.
- Keep edge tiles aligned when an app like System Settings enforces a minimum window size.
- Keyboard-only macOS tiling with ten default shortcuts, repeat cycling, gaps, restore and multi-display actions.
- Display-synchronized springs and easing, including ProMotion support, with fewer redundant Accessibility updates and support for Reduce Motion.
- TOML layouts, exclusions, configuration reload, CLI and optional menu bar.
- Optional first-launch CLI linking, menu repair, an install-cli command and a checksum-pinned Homebrew recipe.
- Interactive shortcut preview and local TOML validation in the browser using Retto’s Rust config parser.
- Independent Linux Pages builds and native release packages for Apple Silicon and Intel, with one architecture-aware Homebrew cask.
- Source-available under MITNC-1.1. macOS 14 or newer. Release ZIPs are ad-hoc signed, not notarized.
