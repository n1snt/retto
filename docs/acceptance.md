# Acceptance and evidence

Use this checklist against a specific commit. A test is evidence for its named boundary only. Passing offline checks is not evidence of live window movement, timings, CI, deployment or publishing.

## Automated gates

| Requested outcome | Evidence in make verify |
| --- | --- |
| Native macOS 14+ executable, pinned Rust, strict warnings, minimal dependencies | Cargo locked check, Clippy, clang warnings-as-errors, optimized build, signature check and extracted executable |
| Ten Control–Option bindings, aliases and conflicts | src/tests.rs keymap and invalid_config; packaged CLI lists ten shortcuts. OS conflicts require live check. |
| Instant expansion from a short window | short_window_gets_room_to_expand_before_final_resize; live: start with a short window away from the top and check full height on the first left or right tile with animations disabled. |
| Layouts, size changes, margins, thirds, display overrides and split rounding | all_grid_actions_fit, overrides_and_custom, split_odd_width_has_one_gap, rounding_never_doubles_or_loses_a_point |
| Per-window cycling, interruption, reset and proportional transfers | history_resets_after_manual_move_not_interruption, independent_histories_restore_the_original_not_previous_tile, no_cycle_and_maximize_without_margins and display_transfer. Real window identity and restore require live check. |
| Spring presets, velocity transfer, easing and final frame | spring_retargets_and_settles, easing_duration and only_changed_attributes_are_written_until_settled. Frame pacing requires a live app. |
| Missing settings, schema, unknown input, duplicates, invalid ratios, init safety | invalid_config and tests/cli.rs, including recovery from malformed input |
| CLI consent, decline, repair and collisions | src/cli_install/tests.rs checks temporary links. scripts/smoke.py installs into a temporary Applications folder, invokes install-cli twice and verifies retto status from a clean zsh PATH. |
| Homebrew linking and artifact identity | Packaging checks Ruby syntax. scripts/test_publish.py checks the binary stanza, archive digest and rejection of a local recipe at publication. |
| Resident app, single instance, CLI, pause/resume, config watcher, atomic replacement, invalid reload, recovery, exit | scripts/smoke.py launches the exact extracted app binary with private HOME, no bound keys and no permission prompt |
| Documentation, subpath-safe links, schema and license | scripts/site.py serves the built pages under /retto/. scripts/test-validator.mjs compares the shipped browser checker with the portable config commands and the native CLI. |
| Contributor instructions, file limits and workflows | scripts/size.py, actionlint, manual skill and diff review |
| Stable and prerelease versions, malformed or mismatched tags, release notes, partial drafts and digest mismatches | scripts/test_version.py and scripts/test_publish.py. Each native ZIP is checked in scripts/package.py. scripts/test_publish.py exercises two-architecture assembly, bad checksums and missing assets. |

Coverage is tracked by these behavior partitions rather than a line percentage. Add a failing regression case for each defect. Test both the accepted and rejected path for new inputs.

## Live Mac sign-off

Use a consenting test account. Quit other window managers; do not alter system preferences automatically.

1. Launch the installed app with no config. Deny Accessibility and verify doctor reports the missing grant. Grant access, relaunch and confirm status. Start a conflicting shortcut manager separately: registration must fail visibly in status, then recover on reload once released.
2. Use two standard windows. Try all ten shortcuts, cycle each axis, manually move one, switch between them, maximize and restore. Check that moving a window by dragging never triggers Retto and opening/closing windows never reflows others.
3. Test ignore.apps in Finder and verify normal key handling returns. Test fullscreen, alerts, panels, non-resizable windows, a terminal with grid constraints and a slow app. Cycle right-half four times on System Settings with animation on and off. Check the right gap at each stop, including the narrow third, then restore. Unsupported targets must not crash or resize unrelated windows.
4. Test rapid A → D → F, all spring presets, easing, instant mode and Reduce Motion. Confirm no queued animation. Measure hotkey-to-first-frame separately from AX time. Compare idle CPU, RSS, startup and animation cadence with Rectangle under identical conditions. Targets, not guarantees: near-zero idle CPU, under 20 MB, under 200 ms startup, under 5 ms internal handling and display-paced updates where feasible. On ProMotion, compare the spacing between distinct intermediate frames during a full-width movement, excluding the stationary spring tail. Use the [performance test method](performance.md) to distinguish display callbacks, observed window changes and system-wide GPU activity.
5. Try different display scales, negative origins, Dock sides and menu bar reservations. Transfer both directions. Connect/disconnect a monitor and retry. Verify per-display gaps and no automatic movement at rest.
6. In an isolated test account, decline CLI installation on first launch and confirm the offer stays dismissed on relaunch. Use Install or Repair CLI from the menu, verify retto status in a new terminal and check that replacing the bundle in place preserves the command. Enable the optional menu, open config, reload, pause/resume, check About and Quit. Opt into login in Applications, approve if prompted, log in, then disable it and confirm removal. No Dock icon or settings GUI.
7. Preview the site at desktop and mobile widths. Tab from the skip link through navigation, verify visible focus, reduced motion, readable code and no page-wide horizontal scrolling. Test the shortcut preview, file picker, empty config, syntax errors, unsupported settings, retry after a loading error and downloading a valid copy. Check that validation never transmits the input.

## Exclusions and remote boundaries

Review native/host.m and native/window.m for registered hotkeys, workspace notifications and public AX operations only. No mouse tracking, drag snapping, automatic tiling, Spaces control, focus switcher, application launcher, decorations, transparency, screenshot overlays, screen recording, input monitoring request, privileged helper, SIP changes or private APIs. Retto does not modify macOS tiling preferences. No plugin engine, cloud sync, telemetry, window-content collection, persisted window history, external runtime network, webview, Electron, Tauri or idle window/config polling. IPC is a local user-private socket. Docs testing uses a loopback-only HTTP server.

Review the [runbook](release.md) for protected tags, read-only PR jobs, Pages permissions, artifact checks, recovery and the no-overwrite rule. Check that site-only changes run Pages on Ubuntu, native-only changes run Intel CI, and shared rules run both. On an authorized release, verify both native jobs and the combined four-file release. Validate live workflows only in an authorized repository. Never push, change settings, publish a registry package or create a release as part of local verification.
