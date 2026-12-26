# Architecture

Retto is one macOS executable. The CLI and the installed app share the same binary and config. Rust owns behavior. Objective-C bridges the Apple frameworks; Swift is used only to draw the build-time icon.

## Tree and ownership

```text
.cargo/config.toml        macOS deployment floor
.github/workflows/        CI, Pages and gated release publication
.pi/skills/               maintainer procedures, indexed in AGENTS.md
Cargo.toml, Cargo.lock    package metadata, version and dependency graph
rust-toolchain.toml       compiler, formatter and Clippy pin
build.rs                  clang, archive and framework linkage
config.toml               embedded defaults and user template
src/
  main.rs                 macOS argument routing and file operations
  lib.rs                  portable rules, schema, binding list and config check
  validator.rs            WebAssembly entry point for the same config parser
  cli_install.rs          consent, destination choice and safe CLI symlinks
  config.rs, keys.rs      parsing, validation, gap precedence, Carbon key encoding
  layout.rs               actions, geometry and per-window cycle history
  animation.rs            deterministic elapsed-time easing and spring integration
  windows.rs              display selection, saved frames and in-flight motions
  runtime.rs              state on main thread, registration, reload, callbacks
  ipc.rs                  single-instance lock, local commands and replies
  mac.rs                  native ABI and retained AX handle ownership
  tests.rs                deterministic rule tests
native/
  bridge.h                C-compatible frames, shortcuts and callback declarations
  host.m                  AppKit, Carbon, consent alerts, menu, login and filesystem events
  clock.m                 screen-synchronized animation callbacks
  window.m                Accessibility and visible screen coordinates
examples/site.rs          portable CLI for the Linux site build
tests/cli.rs              process-level CLI tests
site/                     public page templates, styles, preview and local checker
scripts/                  size, site generator, requirements, icon, package/smoke,
                          cask generation, version, assembly, publish and delivery tests
docs/                     configuration, actions, performance, architecture, acceptance, release
Makefile                  local and CI commands
README.md, CONTRIBUTING.md, CHANGELOG.md, LICENSE
```

Generated artifacts go under target, never in source. The bundle includes both Retto’s license and third-party dependency notices. The public site has Home, Config and Downloads pages plus a GitHub link. The Config reference renders docs/configuration.md and docs/actions.md. Keep contributor and release material in the repository.

The validator compiles the native Rust config and layout modules as a WebAssembly example, without AppKit or a second parser. The browser passes UTF-8 through one fixed 64 KiB buffer and reads diagnostics as text. No file contents are submitted. The site helper and the app use the same Rust config commands. scripts/test-validator.mjs compares the built module with the portable helper on Ubuntu and also with the macOS CLI in make verify. Both use a temporary home.

## Boundaries

Only a copy in /Applications or ~/Applications can install the CLI. AppKit asks for consent outside a runtime borrow because a modal alert can dispatch other events. Rust selects the destination and rechecks it before linking. The CLI subcommand is an explicit install request. Neither path runs the user's shell.

The CLI selects an offline operation or sends a bounded local command through a user-private Unix socket. The listener holds an exclusive file lock and waits synchronously while AppKit handles each request. The main run loop owns hotkeys, AX elements and window histories. Only the worker calls the synchronous main-queue handoff. Do not block the main thread waiting on that worker.

Registration acquires new shortcuts before releasing unused ones. Unsupported or duplicate keys fail validation; registration conflicts leave the previous bindings intact. Vnode notifications cover in-place edits and atomic saves. No idle window polling. System activation notifications handle exclusions. A CADisplayLink runs only during motion. It follows the most recently targeted display and is recreated on screen changes. Skip unchanged whole-point frames. For tiles anchored away from the top left, read the accepted size after resizing and before positioning, including during animation. If the original position limits expansion, move to the target origin, retry the size and align any remaining app constraint. Record the settled frame for cycling.

The runtime calls windows, which combines native snapshots with deterministic layout and animation rules. Keep framework calls in mac.rs and native/, not the math. Configuration resolves IDs and ratios into concrete layouts before calling pure placement math. Neither layout nor animation imports configuration. The synchronous IPC handoff lives in ipc.rs. Avoid cross-feature cycles. Carbon key positions use physical ANSI codes, not text input. AX uses top-left global coordinates; window.m flips AppKit's vertical axis relative to the primary screen. Window equality uses CFEqual, not process IDs.

mac.rs owns each retained window until its entry is evicted or dropped. Do not let borrowed C strings escape their call. Keep C and Rust field order identical. AX writes can block or be constrained; never assume the target matches the settled frame. There is no private window-server API, mouse hook or screenshot layer.

## Worked example: add a top third

1. Add TopThird to Tile in layout.rs. The derived kebab-case ID is top-third, used by list-actions, validation and schema export.
2. Add the grid case (1.0, 1.0 / 3.0, Position::Top) to Tile::layout. Leave Action::cycles unchanged for a fixed row.
3. In src/tests.rs assert its height, top edge, gap to a complementary bottom tile and placement on a negative-origin screen. Use `retto preview top-third` after building.
4. Document it in actions.md. Don't change config.toml unless intentionally changing defaults. No host, IPC or ABI change is needed. Run `make verify`.

## File and function policy

Target at most 250 nonblank lines per handwritten production file. Review at 300. Above 400 split by responsibility or add a path-specific reviewed limit in scripts/size.py **and** document the reason here. There are no exceptions. Review functions near 40 lines, earlier for deep nesting. Keep coherent behavior together; no compressed formatting or arbitrary numbered chunks. Generated/vendor files, lockfiles, snapshots and fixtures are excluded. Organize larger tests by behavior. Checks run with `make lint`.

For example, if window handling grows, keep AX lifetime and native reads in mac.rs, extract pure screen selection and transfer math to a display module, and keep orchestration in windows.rs. Don't create a generic utils layer.
