# Animation performance

**For the shortest measured finish, use 210 ms ease-in-out.** For a spring that responds quickly to another shortcut, try spring B. It reached 95% of the destination first, but took longer to settle. The difference matters if you often change direction mid-animation.

These results come from one Apple M1 Pro MacBook Pro running macOS 27.2.1 on its built-in 120 Hz ProMotion display. We tested [Retto 9ea64f5](https://github.com/n1snt/retto/commit/9ea64f5) with a lightweight AppKit window. The two springs are custom configurations, **not** the default `snappy` preset.

## Retto vs Rectangle

On the same M1 Pro laptop, Rectangle 0.95 and [Retto 331c6ed](https://github.com/n1snt/retto/commit/331c6ed) each controlled a real, instrumented AppKit window. With animations off, Retto used about 59% less physical memory and 42% less resident-process CPU during this workload. With spring A, Retto used more CPU than Rectangle while animating.

| Measurement | Rectangle | Retto, spring A | Retto, instant |
| --- | ---: | ---: | ---: |
| Physical footprint after idle | 19.88 MiB | 8.41 MiB | 8.06 MiB |
| Idle CPU, one core | 0.019% | 0.001% | 0.011% |
| Active CPU, one core | 0.328% | 1.958% | 0.192% |
| First observed change | 42.38 ms | 16.76 ms | 16.66 ms |
| Last observed change | 42.38 ms | 358.77 ms | 16.66 ms |
| Observed changes per action | 1 | 39 | 1 |

**These are not keyboard latency measurements.** The timer started at process launch: `open -g` with Rectangle’s action URL versus `retto run`. Launch Services and CLI overhead differ. CPU covers only the resident manager, not command launchers, the target app or WindowServer.

One run per configuration: warm up on the left, idle for five seconds, then alternate right/left halves for 12 actions and maximize/left for 12 more, allowing 550 ms per action. Times and counts are medians over the 24 actions; AppKit notifications within 2 ms were grouped. The screen’s usable area was 2056 × 1290 pt. Rectangle and instant Retto had zero gaps; spring A had 8 pt gaps. We sampled physical footprint and cumulative process CPU time with `proc_pid_rusage`, converting Mach ticks with the host timebase. Treat the short idle samples as near zero, not a ranking.

An earlier instant run exposed a height bug: starting from a short window, the first tile stopped at 742 pt instead of 1290 pt. The reported instant run started at full height so all measured actions reached their targets. These timings predate the resize fix; they do not measure the retry path.

## What the window did

Each column is a median across 16 actions: eight moves and eight resizes. Times start just before launching the CLI command and include process startup and local IPC. They are not keyboard latency measurements.

| Measurement | Spring A | Spring B | Ease-in-out |
| --- | ---: | ---: | ---: |
| First window change | 18 ms | 17 ms | 22 ms |
| 95% of distance | 211 ms | 185 ms | 200 ms |
| Last window change | 361 ms | 301 ms | 228 ms |
| Window changes per action | 39 | 34 | 25 |
| Largest step per action | 73 pt | 83 pt | 61 pt |

All 48 actions reached the requested frame without observed overshoot. Ease-in-out took **37% less time to finish** than spring A, with a smaller peak step. Spring B covered most of the distance quickly, then spent another 116 ms approaching its target.

Retto uses a display link only while moving windows. The clock delivered 60 callbacks at an average interval of 8.34 ms in a separate check, consistent with 120 Hz. That is **not** a claim that every app renders 120 distinct frames per second. Retto skips unchanged whole-point positions and sizes. AppKit notifications measure window changes, not frames presented on the display.

## CPU and GPU

Each cell reports **move / resize**. CPU is the percentage of one logical core averaged over the entire phase, including the gaps between commands. Retto CPU covers the resident process, not the short-lived CLI.

| Process or device | Spring A | Spring B | Ease-in-out |
| --- | ---: | ---: | ---: |
| Retto CPU | 2.6% / 2.1% | 2.1% / 1.8% | 1.5% / 1.0% |
| Test app CPU | 19.4% / 18.0% | 17.0% / 16.2% | 13.3% / 12.5% |
| WindowServer CPU | 41.6% / 31.1% | 42.9% / 32.8% | 36.7% / 29.0% |
| System GPU | 13.2% / 16.3% | 14.2% / 16.3% | 11.0% / 13.9% |

Retto used **no measurable CPU** in the short idle intervals. WindowServer averaged 12–13% of one core at idle. Mean system GPU utilization during those intervals ranged from 0.8% to 3.4%.

The test app and WindowServer used more CPU than Retto during both operations. WindowServer composites the whole desktop, and the GPU readings cover **all applications**. Neither is a measure of Retto alone. The test app also recorded notifications and launched commands. Treat the differences as a guide for choosing settings, not an isolated energy benchmark.

## Try these settings

Edit the matching sections in `~/.config/retto/config.toml` rather than adding duplicate tables. Run `retto check`, then `retto reload` if live reload is disabled. See [configuration](configuration.md) for the other presets and Reduce Motion behavior.

### Ease-in-out

```toml
[animation]
type = "easing"

[animation.easing]
curve = "ease-in-out"
duration_ms = 210
```

### Spring B

```toml
[animation]
type = "spring"

[animation.spring]
preset = "custom"
stiffness = 625
damping = 46
mass = 1.0
```

For **spring A**, change stiffness to 484 and damping to 41. Keep mass at 1.0. Spring animations carry velocity when interrupted; the fixed-duration easing curve does not.

## How to repeat the comparison

1. Start the optimized Retto.app build with Accessibility access. Use 8 pt inner and outer gaps. The test display had a 2056 × 1290 pt usable area. Keep the same display mode, foreground app and background workload across profiles.
2. Focus a resizable AppKit test window and warm up with `retto run left-half`. Keep the test window focused while launching commands from a separate process. Abort if focus changes.
3. Record approximately 3.2 seconds idle. Alternate `right-half` and `left-half` four times, then `maximize` and `left-half` four times. Allow approximately 480 ms per command. Record another 3.2 seconds idle. Each move changes x by 1024 pt; each resize changes width by 1024 pt.
4. Timestamp the launch and each AppKit move or resize notification with a monotonic clock. Track x for moves and width for resizes. For each action, find the first change, the first sample at 95% travel, the last change and the largest absolute step. Take medians across actions, excluding warm-up.
5. For each phase, divide the change in process CPU time from `ps -o time` by elapsed wall time. Sample the IOAccelerator device utilization counter with `ioreg` roughly every 120 ms and average the readings. Availability varies by Mac.

There was one run per profile, not a series of independent trials. Short samples, background activity, display refresh policy and application redraw costs can change the result. Repeat on your own workload before drawing conclusions about other hardware or apps.
