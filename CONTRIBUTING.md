# Development

Use a Mac with macOS 14+, Apple development tools (clang, Swift, iconutil, codesign), rustup, Make, curl, system Ruby (cask syntax check), Node.js 20+ (browser validator tests) and Python 3.9+ with venv. No account, signing identity or Accessibility grant is required for automated checks. A GUI login session is needed for AppKit.

```sh
make install
make verify
```

Install adds the wasm32-unknown-unknown target for the docs validator, fetches locked crates, provisions the Python venv with hash-locked docs dependencies and downloads and checksum-verifies actionlint 1.7.12 under target/tools. Cargo reads rust-toolchain.toml. To start from scratch run `make clean` first, which removes target and .venv. Don't run cleanup while using the built app.

For website work on Linux, use rustup, Make, Python with venv and Node.js. Run `make install-site && make docs`. This builds the portable config commands and WebAssembly validator, not the macOS host. App-only CI uses `make install-app && make verify-app` without Node or WebAssembly.

| Task | Command |
| --- | --- |
| Run from source | make dev |
| Format Rust | make fmt |
| Check formatting, Rust lint, workflows and file sizes | make lint |
| Strict compiler checks including tests | make check |
| Rules, CLI and release tests | make test |
| Optimized CLI | make build |
| Build and link-check site under /retto/ and test validator parity | make docs |
| Preview at http://127.0.0.1:8000/retto/ | make preview |
| Bundle, zip, generate casks, verify signature and smoke-test extracted app and CLI | make package |
| All quality gates including packaging | make verify |

## Writing commits

- Make one independently reviewable change per commit. Include related tests and documentation. Separate unrelated refactors, formatting and dependency updates.
- Use `type(scope): imperative summary`. Scope is optional; use a real area such as layout, animation, config, macos or release. Choose feat, fix, perf, refactor, test, docs, build, ci or chore.
- Keep the subject at most 72 characters, lowercase after the colon, without a trailing period. Describe the effect, not the files edited. For example: `fix(layout): preserve the shared gap on odd-width screens`.
- For nontrivial changes, add a blank line, then explain the problem, why the solution works, tradeoffs and verification. Distinguish automated checks from untested live behavior. Wrap prose around 72 columns. Reference relevant issues if known.
- For breaking changes, put `!` before the colon and add a `BREAKING CHANGE:` footer with migration steps. Never invent issue references, test results, authors or sign-offs.
- Stage only intended paths. Inspect `git diff --cached` and `git diff --cached --check` before committing. Never include credentials, personal config, logs or built apps. Do not rewrite shared history, force-push, tag or publish without explicit approval.

## Native checks

Native compilation enables warnings as errors. Use the project default clang. The release profile avoids stripping proc-macro Mach-O images because some Apple loaders reject the resulting string pool alignment. The smoke test isolates HOME, disables shortcuts and suppresses the permission prompt. It does not prove that other apps honor AX calls.

Read [architecture and size policy](docs/architecture.md), [acceptance checks](docs/acceptance.md) and the [release guide](docs/release.md). Include a regression test for each fix, update canonical docs and changelog, and review `git diff --check` and `git diff --cached`. Keep unrelated changes out. Contributions are governed by [MITNC-1.1](LICENSE).
