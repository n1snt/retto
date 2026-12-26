# Actions and CLI

The running host handles both global shortcuts and `retto run ACTION`. Focus matters: a command typed in Terminal targets Terminal unless another app becomes frontmost. Only the focused standard window moves.

## Actions

| Name | Result |
| --- | --- |
| top-left, top-right, bottom-left, bottom-right | Fixed quarter |
| left-half, center-half, right-half | Full-height column; repeat to cycle width |
| top-half, bottom-half | Full-width row; repeat to cycle height |
| first-third, center-third, last-third | One of three equal columns |
| left-two-thirds, center-two-thirds, right-two-thirds | Two thirds of the work area width |
| maximize | Fill the usable desktop, not native fullscreen |
| almost-maximize | Center at 90% grid width and height |
| maximize-vertically, maximize-horizontally | Fill one axis, preserve the other |
| increase-size, decrease-size | Grow/shrink each dimension by 10% of the inset work area around the center, clamped to fit |
| center | Move without resizing |
| restore | Return to the saved floating frame |
| next-display, previous-display | Move proportionally in macOS display order with wraparound |
| layout:NAME | Use one configured layout |

Retto selects the display with the greatest overlap. It reads current bounds including Dock and menu bar reservations. Display transfers need two usable screens. The last 128 targeted windows have separate in-memory histories. Restore needs an original frame and consumes it. Moving a settled window manually starts a new baseline on the next tile. A restarted process has no history.

## CLI installation and repair

Launch Retto.app from `/Applications` or `~/Applications`. The first time the CLI is missing, Retto offers to link the bundled executable. **Not Now** dismisses the offer without creating a link. Your decision is remembered in `~/.config/retto/cli-prompted`. Source builds, Downloads and temporary mounts do not prompt.

To retry, enable `menu_bar_icon = true` in the [general settings](configuration.md) and select **Install or Repair CLI…**, or use the full path:

```sh
/Applications/Retto.app/Contents/MacOS/retto install-cli
```

For a per-user app, start the command with `~/Applications/` instead. The installer checks for existing commands in `/opt/homebrew/bin` and `/usr/local/bin`, then prefers the first writable one. It falls back to `~/.local/bin`. To select another directory, pass its absolute path after `install-cli`. No administrator privileges or shell profile edits are requested.

Existing working links are reused. Retto only repairs broken symlinks pointing to one of its two supported app locations. An unrelated command is never replaced. Updating the app in place keeps the link working. Homebrew manages its own link when installed via the cask.

If zsh still says **command not found**, open a new login shell or run `rehash`, then check `command -v retto`. For a link in `~/.local/bin`, add the following line to `~/.zshrc` if needed and reopen Terminal:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

## Commands

Start with `retto` or open Retto.app. No arguments starts a resident host; `--no-prompt` suppresses both the CLI offer and Accessibility prompt, not the permission check. A second instance for the same user is rejected.

| Local commands | Result |
| --- | --- |
| install-cli [BIN_DIR] | Link the installed app into a standard bin directory or an existing absolute directory. Does not require the host. |
| init | Create the annotated TOML file without overwriting |
| check | Validate file, actions and bindings, or built-in defaults if absent |
| config | Print merged TOML from disk |
| schema | Print editor JSON Schema |
| list-actions, list-bindings | Print action IDs including configured layouts, or sorted configured shortcuts |
| preview ACTION | Print first-press JSON in logical points on a virtual 1440 × 900 display named Preview. Restore and transfers require a real window. |
| --help, --version | Show usage or Cargo version |

| Host commands | Result |
| --- | --- |
| status | Show pause state, Accessibility and last registration/reload issue |
| doctor | Check disk config, host connectivity, registration status and Accessibility |
| list-displays | Show display IDs, localized names and available sizes |
| run ACTION | Submit a command. Accepted means scheduled, not confirmation that the app honored every AX update. |
| pause, resume | Release or reclaim shortcuts without disabling the CLI |
| reload | Apply a validated file without restarting |
| stop | Exit the background host |
| restart | Stop the running host and run its replacement in the current terminal |

Commands exit nonzero on failure. To automate the two sides of a 70/30 split, create two [layouts](configuration.md) with matching opposing positions. Run one command on each focused window; Retto never rearranges the other side.
