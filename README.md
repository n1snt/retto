# Retto

Keyboard-first window tiling for macOS. Move one focused window with a shortcut, repeat to change its size, or interrupt the spring mid-flight. No mouse zones or automatic rearrangement.

[Documentation](https://n1snt.github.io/retto/) · [Configuration](docs/configuration.md) · [Performance](docs/performance.md)

## Start here

macOS 14 or newer. For source builds, install Xcode or Command Line Tools and [rustup](https://rustup.rs/). The repository pins Rust. From this checkout:

```sh
cargo build --locked --release
target/release/retto preview left-half
target/release/retto init
target/release/retto check
target/release/retto
```

Preview uses a virtual 1440 × 900 desktop and needs no permission. Init is optional and won't overwrite an existing file. Quit Rectangle before starting Retto: both use the same shortcuts. Allow the running executable or its host in **System Settings → Privacy & Security → Accessibility**, then relaunch if needed. The last command stays running; use a second terminal for CLI commands.

Focus a resizable window. Press **Control + Option + A** for the left half. Press again for two thirds, then one third. Try D on another window, or F to maximize without creating a Space.

| Control + Option | Left | Middle | Right |
| --- | --- | --- | --- |
| Top | Q · quarter | W · half | E · quarter |
| Middle | A · half | S · centered half | D · half |
| Bottom | Z · quarter | X · half | C · quarter |

## Install the app

1. Follow [development setup](CONTRIBUTING.md) and run `make package`, or use [GitHub Releases](https://github.com/n1snt/retto/releases) when available. For a release, download the ZIP, `retto.rb` and `SHA256SUMS` together and run `shasum -a 256 -c SHA256SUMS` before unpacking. Release builds target Apple Silicon and are ad-hoc signed, not notarized. If Gatekeeper blocks the download, build from source.
2. Quit any running copy. Move `Retto.app` into **Applications**, then open it there. Choose **Install** to link the CLI, or **Not Now** to keep using just the app. An existing working link needs no prompt.
3. Grant Accessibility access, open a new terminal, and run:

```sh
retto status
retto doctor
retto list-actions
retto run restore
retto stop
```

Missed the prompt? Choose **Install or Repair CLI…** in the optional menu bar or run `/Applications/Retto.app/Contents/MacOS/retto install-cli`. See [CLI setup and PATH troubleshooting](docs/actions.md). The [Homebrew recipe](docs/release.md) links the CLI automatically. No public tap is required for the direct app install.

## Customize

Edit `~/.config/retto/config.toml`. For example, this complete minimal file retains all default bindings:

```toml
[gaps]
inner = 10
outer = 14

[animation.spring]
preset = "smooth"
```

See [all settings](docs/configuration.md), [actions and commands](docs/actions.md), [architecture](docs/architecture.md), [verification](docs/acceptance.md), [changes](CHANGELOG.md) and the [release guide](docs/release.md).

## Performance on ProMotion

Retto requests the display’s native refresh rate during motion and stops requesting frames at rest. On a 120 Hz MacBook Pro with an M1 Pro, **210 ms ease-in-out finished in 228 ms** from CLI launch to the last observed window change. That was 37% less time than the first custom spring below.

| Animation | Median finish | Retto CPU: move / resize |
| --- | ---: | ---: |
| Custom spring A | 361 ms | 2.6% / 2.1% |
| Custom spring B | 301 ms | 2.1% / 1.8% |
| Ease-in-out, 210 ms | 228 ms | 1.5% / 1.0% |

These are measurements from one AppKit test window, not guarantees or results for the default `snappy` preset. CPU percentages are fractions of one core averaged over repeated commands. [See the test method, GPU measurements and exact settings](docs/performance.md).

## Troubleshooting

- No reaction? Run `retto status`. Quit other hotkey managers, check Accessibility after replacing a build, then `retto reload`. Retto has no Dock or menu icon by default.
- Cannot tile a panel? Try a standard, non-fullscreen document. Some applications enforce minimum sizes or character cells.
- Unexpected movement? Disable macOS drag tiling separately in Desktop & Dock. Retto does not modify system tiling preferences.
- Invalid edits? `retto check` reports configuration errors. Fix the file and save again. If live reload is off, use `retto reload`.

Source available under [MITNC-1.1](LICENSE), not an OSI open-source license. Based on the [MIT + No Capture license](https://github.com/the-shop/mitnc). No telemetry or runtime network service.
