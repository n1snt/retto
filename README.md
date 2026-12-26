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

For local packaging, follow [development setup](CONTRIBUTING.md) and run `make package`. Open `target/Retto.app` or copy it to Applications. For published builds, use this repository's **Releases** tab when available. Download the matching ZIP and SHA256SUMS to the same folder; run `shasum -a 256 -c SHA256SUMS` there before unpacking. The release workflow targets Apple Silicon. Builds are ad-hoc signed, not Apple-notarized. If Gatekeeper blocks a download, build from source instead. No Homebrew cask is published.

Run the installed CLI without a separate installation:

```sh
alias retto='/Applications/Retto.app/Contents/MacOS/retto'
retto doctor
retto list-actions
retto run restore
retto stop
```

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
