# Configuration

Retto reads `~/.config/retto/config.toml`. The [annotated defaults](../config.toml) are embedded in the binary. Use `retto init` once, or start with an empty file. Omitted fields inherit defaults. An explicit `[keybindings]` **replaces** the whole map. An empty table disables all shortcuts.

Use the [browser validator](https://n1snt.github.io/retto/configuration.html) or run `retto check` in Terminal. The browser accepts UTF-8 TOML up to 64 KiB. Both use the same Rust parser. Neither can predict conflicts with running apps or whether a particular window can resize.

Every setting below is reloadable. Save the file or run `retto reload`; effects apply to future commands, not existing window positions. If watching is off, reload manually to re-enable it. A missing file means defaults, including after deletion. A malformed edit keeps the last accepted settings. A conflicting shortcut rejects the new map and keeps existing registrations. Check `retto status` for the most recent reload error. Do not move the whole config directory while running.

`retto config` resolves the file on disk, not a cached runtime snapshot. Use `retto schema > ~/.config/retto/schema.json` after init to generate JSON Schema. For Taplo, put `#:schema ./schema.json` on the first line of config.toml. The schema suggests keys, actions and enum values; `retto check` is authoritative for ranges and cross-references.

## General and behavior

All fields are booleans.

| Key | Default | Effect |
| --- | --- | --- |
| general.launch_at_login | false | Request login registration from an installed Retto.app. macOS may require approval under General → Login Items. Set false and reload to remove an active registration. |
| general.menu_bar_icon | false | Show a status menu for opening config, reloading, pausing, login, installing or repairing the CLI, About and Quit. No Dock icon. |
| general.live_reload | true | Watch file writes and atomic replacements; coalesce events for 80 ms. |
| behavior.maximize_respects_gaps | true | False removes outer gaps only for maximize. Never covers the menu bar or Dock deliberately. |
| behavior.follow_window_to_display | true | Request AXRaise for the transferred window. Does not warp the pointer or switch Spaces. |

The login menu controls the system registration, not the config file. Keep the file in sync if you want the same behavior on reload.

## Gaps

All values are whole logical points from 0 to 65535. Use 0 for no gap. A command fails if its computed window would have no usable area.

| Key under gaps | Default | Meaning |
| --- | --- | --- |
| outer | 8 | Margin around the display's usable work area |
| inner | 8 | Total separation of neighboring tiles, counted once |
| top, bottom | outer | Independent upper and lower margins |
| left, right | outer | Independent side margins |
| horizontal | inner | Gap between columns |
| vertical | inner | Gap between rows |

```toml
[gaps]
inner = 8
outer = 10
top = 16
bottom = 12
left = 20
right = 20
horizontal = 12
vertical = 6

[displays."LG UltraWide".gaps]
outer = 24
top = 20
```

Display keys are exact localized names from `retto list-displays`; identical names share overrides. Precedence is display-specific field, display inner/outer, global field, global inner/outer. A display table needs a gaps table. Screen dimensions and usable bounds are read for each action.

## Cycling

```toml
[cycling]
enabled = true
ratios = [0.5, 0.6666666667, 0.3333333333]
```

These are the defaults. The list must contain at least one finite number greater than zero and at most one. Enabled is a boolean; disabling fixes halves at 50%. The first ratio is the first press. There is no timeout. Width cycles on left, center and right; height cycles on top and bottom. A different action resets the sequence. Manual movement of at least two points after settling resets it on the next tile. Corners stay fixed.

## Animation

| Key | Default | Accepted values |
| --- | --- | --- |
| animation.enabled | true | Boolean. False applies the final frame immediately. |
| animation.type | spring | spring or easing |
| animation.respect_reduce_motion | true | Boolean. Honor macOS Reduce Motion by skipping animations. |
| animation.spring.preset | snappy | snappy, smooth, bouncy or custom |
| animation.spring.stiffness | 400 | Number 1–2000. Higher pulls harder. |
| animation.spring.damping | 35 | Number 0.1–100. Higher reduces oscillation. |
| animation.spring.mass | 1 | Number 0.1–10. Higher feels heavier. |
| animation.easing.duration_ms | 140 | Integer 1–5000 |
| animation.easing.curve | ease-out | linear, ease-in, ease-out, ease-in-out, ease-out-cubic, ease-out-quint |

Preset stiffness/damping/mass: snappy 900/54/1, smooth 400/40/1, bouncy 500/27/1. Only custom reads the three numeric overrides. All fields are validated even in inactive modes.

```toml
[animation]
type = "spring"

[animation.spring]
preset = "custom"
stiffness = 500
damping = 40
mass = 1
```

Change type to `"easing"` for fixed timing. Spring commands retarget from the observed frame and carry current velocity. Retto synchronizes animation with the source display and requests its maximum refresh rate, including 120 Hz on supported ProMotion displays. No FPS setting is required. macOS or the destination app may delay or constrain updates. Springs settle at the exact target or stop after five seconds.

## Shortcuts, exclusions and layouts

```toml
[keybindings]
"ctrl+alt+a" = "left-half"
"ctrl+alt+d" = "right-half"
"ctrl+alt+r" = "layout:reading"
"ctrl+alt+return" = "restore"

[layouts.reading]
width = 0.65
height = 0.95
position = "center"

[ignore]
apps = ["com.apple.finder"]
```

- Keys are case-insensitive physical ANSI positions. Combine one or more distinct modifiers (ctrl/control, alt/option, cmd, shift) with one final key using + and no spaces.
- Keys: A–Z, 0–9, arrows (left, right, up, down), return, tab, space, escape, backspace, minus, backslash and the punctuation keys `=`, `[`, `]`, `'`, `;`, `,`, `/`, `.` and grave accent. System-reserved shortcuts may be unavailable. Duplicate aliases are rejected.
- Values are [action names](actions.md) or `layout:NAME`. Layouts default to none. Names use ASCII letters, digits, hyphens or underscores. Both dimensions are required fractions in (0, 1]. Position is required: top-left, top, top-right, left, center, right, bottom-left, bottom or bottom-right.
- Fractions are shares of a grid, not raw pixels. Each axis uses the inset length plus one inner gap, rounds shared boundaries, then subtracts one gap. A left 0.7 and right 0.3 fit together. An app can enforce its own final size.
- ignore.apps defaults to an empty array. Supply exact, nonempty bundle identifier strings. Retto releases its global shortcuts when an ignored app becomes frontmost and rejects CLI tiling there. Registration can fail when returning if another tool claimed a shortcut.
