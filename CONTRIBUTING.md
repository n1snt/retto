# Development

Use a Mac with macOS 14+, Apple development tools (clang, Swift, iconutil, codesign), rustup, Make, Python 3.9+ with venv, and actionlint 1.7.12 or Go 1.25+ to install it locally. No account, signing identity or Accessibility grant is required for automated checks. A GUI login session is needed for AppKit.

```sh
make install
make verify
```

Install fetches locked crates, provisions the Python venv with hash-locked docs dependencies and obtains actionlint if missing. Cargo reads rust-toolchain.toml. To start from scratch run `make clean` first, which removes target and .venv. Don't run cleanup while using the built app.

| Task | Command |
| --- | --- |
| Run from source | make dev |
| Format Rust | make fmt |
| Check formatting, Rust lint, workflows and file sizes | make lint |
| Strict compiler checks including tests | make check |
| Rules, CLI and release tests | make test |
| Optimized CLI | make build |
| Build and link-check site under /retto/ | make docs |
| Preview at http://127.0.0.1:8000/retto/ | make preview |
| Bundle, zip, verify signature and smoke-test extracted app | make package |
| All quality gates including packaging | make verify |

Native compilation enables warnings as errors. Use the project default clang. The release profile avoids stripping proc-macro Mach-O images because some Apple loaders reject the resulting string pool alignment. The smoke test isolates HOME, disables shortcuts and suppresses the permission prompt. It does not prove that other apps honor AX calls.

Read [architecture and size policy](docs/architecture.md), [acceptance checks](docs/acceptance.md) and the [release guide](docs/release.md). Include a regression test for each fix, update canonical docs and changelog, and review `git diff --check` and `git diff --cached`. Keep unrelated changes out. Contributions are governed by [MITNC-1.1](LICENSE).
