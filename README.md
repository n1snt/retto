# Retto

Retto is a keyboard-first window manager for macOS, built in Rust. Put your editor on the left, a terminal on the right, and leave every other window alone. Press the same shortcut again to change the split.

[Website](https://n1snt.github.io/retto/) · [Config & validator](https://n1snt.github.io/retto/configuration.html) · [Downloads](https://n1snt.github.io/retto/downloads.html) · macOS 14+

**Install with Homebrew** · [Review the cask](https://github.com/n1snt/homebrew-tap/blob/main/Casks/retto.rb) before trusting it. Skip the trust step if your Homebrew version doesn't support it.

```sh
brew tap n1snt/tap
brew trust --cask n1snt/tap/retto
brew install --cask n1snt/tap/retto
```

[![Retto layout illustration: a config editor on the left, Terminal and a shortcut reference on the right](docs/retto.png)](https://n1snt.github.io/retto/)

## How fast is it?

On an M1 Pro MacBook Pro with a 120 Hz display, the 210 ms easing profile finished in **228 ms**. The faster of the two custom springs reached 95% of its destination sooner, then eased into place.

| Animation | 95% of the way | Finished | Retto CPU, move / resize |
| --- | ---: | ---: | ---: |
| Custom spring A | 211 ms | 361 ms | 2.6% / 2.1% |
| Custom spring B | 185 ms | 301 ms | 2.1% / 1.8% |
| Ease-in-out, 210 ms | 200 ms | 228 ms | 1.5% / 1.0% |

Median times from CLI launch to observed window changes, 16 actions per profile in one AppKit test window. CPU is a percentage of one core averaged over repeated commands. These are test profiles, not the default spring. [Measurements and settings](docs/performance.md) · [Retto vs Rectangle](docs/performance.md#retto-vs-rectangle)

## Get started

1. Install with Homebrew above, download a [release ZIP](https://github.com/n1snt/retto/releases/latest) (`arm64` for Apple Silicon, `x86_64` for Intel), or [build from source](#build-from-source). Builds aren't notarized.
2. For manual installs, move **Retto.app** to Applications. Homebrew installs both the app and CLI. Don't install over a manual copy.
3. Quit other window managers using the same shortcuts, open Retto and allow it in **System Settings → Privacy & Security → Accessibility**.

To update a Homebrew install, run `brew update && brew upgrade --cask n1snt/tap/retto`.

Hold **Control + Option** and press a key:

| | Left | Middle | Right |
| --- | --- | --- | --- |
| Top | **Q** · top left | **W** · top half | **E** · top right |
| Middle | **A** · left half | **S** · center half | **D** · right half |
| Bottom | **Z** · bottom left | **X** · bottom half | **C** · bottom right |

Press **F** with the same modifiers to maximize without entering fullscreen. Repeat a half shortcut to cycle through ½, ⅔ and ⅓. No drag zones or automatic rearranging.

## Make it yours

Run `retto init` to create `~/.config/retto/config.toml`, or start with just the settings you want to change:

```toml
[gaps]
inner = 8
outer = 12

[animation.spring]
preset = "smooth"
```

Retto reloads the file on save and keeps the last working settings if an edit fails. Run `retto check` or [validate in your browser](https://n1snt.github.io/retto/configuration.html). Your file stays on your device.

[All settings](docs/configuration.md) · [Shortcuts, CLI and installation help](docs/actions.md) · [Default config](config.toml)

## Build from source

Install [the build tools](CONTRIBUTING.md), then run these commands from the repository root:

```sh
make install
make package
open target
```

Move the resulting **Retto.app** to Applications. If a shortcut doesn't work, run `retto doctor` to check permissions and registration. To run the full test suite, use `make verify`.

[Contributing](CONTRIBUTING.md) · [Architecture](docs/architecture.md) · [Changelog](CHANGELOG.md) · [Source available under MITNC-1.1](LICENSE)
