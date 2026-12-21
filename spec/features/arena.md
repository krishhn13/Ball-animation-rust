---
id: arena
title: Arena
status:
  ios: in-progress
  android: in-progress
  web: in-progress
---

# Arena

## Summary

The start screen. The user runs a ball simulation in a bounded arena, changes configuration, and watches live performance while thousands of balls move.

## User stories

- As a developer, I want to start, pause, resume, and reset the arena so that I can watch the simulation under load.
- As a developer, I want to change ball count, speed, radius, limits, and visual flags so that I can see how the engine and renderer respond.
- As a developer, I want live FPS, ball counts, and graphs so that I can judge frame consistency.

## Screens and states

**Arena**, the start screen.

- Title: the app name, from contracts/app.json. The full name stays readable. When it does not fit one line, it wraps onto a second line. It is not cut off or replaced with an ellipsis.
- Transport: Start, Pause, Resume, Reset. Each label stays on one line. When the row is wider than the screen, the controls wrap onto another line instead of shrinking a label until a word breaks. Every button on this screen, including presets, Run, and Stop, has at least `touchTarget` height, horizontal padding of `lg`, vertical padding of `sm`, and a gap of `sm` between neighbors. Start and Run use the primary fill. The other buttons use a surface fill with an outline.
- Playfield: one canvas of balls from the latest Rust snapshot. Each ball is a circle colored by `id % 8` using `ball0` through `ball7`, so the opening 100 balls already use several colors. When trails are on, each moving ball draws a fading trail from its previous position to its current position. Idle shows the configured balls at rest before Start. Empty of motion while idle or paused; balls stay visible in their last positions when paused.
- Controls: initial balls, speed, radius, maximum balls, duplication multiplier, trails, glow, ball collisions, wall duplication, seed.
- Dashboard: active balls, total created, wall collisions, FPS, average frame time, p95 frame time, minimum FPS, maximum FPS, runtime, memory.
- Graphs: FPS, active balls, and frame time over a bounded history. Each graph is a sparkline plus the latest sample as its own text. The full history is not printed as one long string.
- Benchmarks on this screen: presets Light, Medium, Heavy, Extreme, and Stress, each with its initial ball count; Run; Stop; progress; and the latest report. Stress starts 10,000 balls.
- While a benchmark is running, the playfield shows that run. The Arena transport does not advance a second simulation at the same time.
- Labels, values, and controls stay fully visible. Long text wraps or the row stacks. Nothing is clipped, ellipsized, or squeezed so a word breaks in the middle.
- Entries to Benchmarks history and Settings.
- Loading: stored configuration is applied before the first simulation. Until then the screen shows the default configuration.
- Empty: idle with the configured initial balls at rest.
- Error: an invalid stored configuration is replaced with defaults and `arena.errorConfig` is shown until the next valid change.
- Success: running, paused, or idle with current metrics.

## Behavior and rules

- Rust owns simulation, collisions, duplication, limits, metrics, and validation in `core/crates/modules/ball_arena`.
- Start begins the simulation. Repeated Start while running is ignored.
- Pause freezes simulation time. Resume continues. Reset clears balls and metrics and rebuilds from the current configuration and seed.
- Defaults: 100 initial balls, speed 180, radius 6, maximum 10,000 balls, duplication 1, wall duplication on, ball collisions off, trails on, glow off, seed 1.
- Initial balls must be from 1 through the maximum. Speed must be from 20 through 800. Radius must be from 2 through 24. Maximum balls must be from 1 through 10,000. Duplication must be from 0 through 8. Seed is any non-negative integer.
- Invalid values are rejected in Rust. The previous valid configuration stays in effect and `arena.errorConfig` is shown.
- Configuration changes apply without restarting the app. Changing initial balls, radius, maximum, seed, or collision flags while running takes effect on the next Reset, except speed, trails, and glow, which apply immediately.
- Wall collision: detect, keep the ball inside, reflect velocity, count one event, spawn the duplication multiplier when wall duplication is on, respect the maximum, original ball continues. A ball still overlapping a wall does not emit another event until it has left that wall.
- When ball collisions are on, overlapping balls separate and exchange normal velocity. When off, balls pass through each other.
- Movement uses a fixed step of 1/120 s, independent of display refresh. At most 8 substeps run in one Tick.
- The same seed, configuration, arena size, timestep, and duration produce the same ball positions, subject to floating-point limits.
- Rendering snapshots travel as a packed frame effect. The generated view model does not publish per-ball fields.
- Performance numbers publish about four times per second. Rendering FPS is measured from display frame times, not from simulation steps.
- Memory shows a labeled estimate or `arena.memoryUnavailable`.
- Percentiles use nearest-rank on a rolling window of 120 frame samples.
- Stored keys, identical on every platform:
  - `arena.config`: JSON object with `initialBalls`, `ballSpeed`, `ballRadius`, `maxBalls`, `duplication`, `trails`, `glow`, `ballCollisions`, `wallDuplication`, `seed`.
- Leaving the screen or sending the app to the background pauses a running simulation. Destroying the screen stops ticks.
- Arena size comes from the playfield layout and is sent to Rust. Default size before layout is 800 by 600.
- The screen presents the idle snapshot as soon as the store is ready, before Start, so the playfield is not blank while idle.
- Choosing a preset on Arena selects that benchmark scenario. Run starts it on the playfield, progress advances, and Stop ends it early. A finished run writes history and shows the latest report, including peak balls and average FPS. Reloading the screen still shows that latest report from stored history.
- Starting a benchmark pauses a running Arena simulation. Arena Start does not run while a benchmark is running.

## Acceptance criteria

- AC-arena-1: Arena shows the app name as its title.
- AC-arena-2: Arena starts idle with the default configuration.
- AC-arena-3: Start runs the simulation and ball count stays at least the initial count.
- AC-arena-4: Pause stops simulation time; Resume continues it.
- AC-arena-5: Reset restores the initial ball count and clears collision totals.
- AC-arena-6: An invalid maximum ball count is rejected and the previous maximum stays.
- AC-arena-7: Wall duplication increases the ball count after a wall hit when the multiplier is at least 1.
- AC-arena-8: The dashboard shows active balls, FPS, and runtime while running.
- AC-arena-9 (ui): Arena has an entry point that opens Settings.
- AC-arena-10 (ui): Arena has an entry point that opens Benchmarks.
- AC-arena-11 (ui): Start, Pause, Resume, and Reset are visible controls.
- AC-arena-12 (ui): Opening Arena shows the idle balls on the playfield before Start.
- AC-arena-13 (ui): The app name and the Start, Pause, Resume, and Reset labels are fully visible. Graph text is the latest sample, not the whole history.
- AC-arena-14 (ui): Arena shows the Stress preset and the Run control.
- AC-arena-15: Starting Stress on Arena runs the 10,000-ball scenario and writes a history row.
- AC-arena-16: The default configuration has trails on.
- AC-arena-17 (ui): Arena buttons, including Start and Run, keep their labels fully visible with padding around the text.

## Copy

- `arena.openSettings`, `arena.openBenchmarks`
- `arena.decrease`, `arena.increase`
- `arena.start`, `arena.pause`, `arena.resume`, `arena.reset`
- `arena.controls`, `arena.initialBalls`, `arena.ballSpeed`, `arena.ballRadius`, `arena.maxBalls`, `arena.duplication`, `arena.seed`
- `arena.trails`, `arena.glow`, `arena.ballCollisions`, `arena.wallDuplication`
- `arena.dashboard`, `arena.activeBalls`, `arena.totalCreated`, `arena.wallCollisions`, `arena.fps`, `arena.avgFrame`, `arena.p95Frame`, `arena.minFps`, `arena.maxFps`, `arena.runtime`, `arena.memory`, `arena.memoryUnavailable`, `arena.memoryEstimate`
- `arena.graphs`, `arena.fpsGraph`, `arena.ballsGraph`, `arena.frameGraph`
- `arena.playfield`, `arena.errorConfig`, `arena.statusIdle`, `arena.statusRunning`, `arena.statusPaused`
- `nav.benchmarks`
- `benchmarks.presets`, `benchmarks.run`, `benchmarks.stop`, `benchmarks.light`, `benchmarks.medium`, `benchmarks.heavy`, `benchmarks.extreme`, `benchmarks.stress`
- `benchmarks.progress`, `benchmarks.report`, `benchmarks.peakBalls`

## Platform notes

- iOS: the full app name is a wrapping headline on the screen. The navigation bar also carries the app name. If the system large title would ellipsize that name, the screen uses the inline navigation title together with the wrapping headline so the full name stays visible. Benchmarks and Settings are toolbar buttons.
- Android: top app bar with the app name, wrapping to a second line instead of an ellipsis. Benchmarks and Settings are app-bar actions.
- Web: the site header shows the app name as a link to Arena, wrapping instead of clipping. Benchmarks is a header destination. Settings is a gear link. The playfield and controls sit side by side on a wide window. `nav.openMenu` and `nav.closeMenu` are web-only.
- Rendering backends differ: Metal on iOS, a Compose canvas on Android, WebGL with a Canvas 2D fallback on web. Behavior and snapshot layout stay the same.

## Test IDs

- `arena.openSettings`: the Settings entry point.
- `arena.openBenchmarks`: the Benchmarks entry point.
- `arena.start`, `arena.pause`, `arena.resume`, `arena.reset`
- `arena.playfield`
- `arena.initialBalls`, `arena.ballSpeed`, `arena.ballRadius`, `arena.maxBalls`, `arena.duplication`, `arena.seed`
- `arena.trails`, `arena.glow`, `arena.ballCollisions`, `arena.wallDuplication`
- `arena.activeBalls`, `arena.fps`, `arena.runtime`, `arena.memory`
- `arena.fpsGraph`, `arena.ballsGraph`, `arena.frameGraph`
- `benchmarks.preset.light`, `benchmarks.preset.medium`, `benchmarks.preset.heavy`, `benchmarks.preset.extreme`, `benchmarks.preset.stress`
- `benchmarks.run`, `benchmarks.stop`, `benchmarks.progress`, `benchmarks.report`
- `arena.error`
- `nav.menuToggle` (not on iOS, Android): leading hamburger that opens the compact web left drawer when there is a destination besides Home
- `nav.menu` (not on iOS, Android): the left drawer on compact viewports
- `nav.menuClose` (not on iOS, Android): closes the left drawer

## Assumptions and open questions

- Assumption: speed is logical units per second.
- Assumption: trails default on so moving balls leave a visible trail. Glow stays off until the user turns it on.
- Assumption: process memory is shown when the host can read it; otherwise the unavailable label is used.
- AC-arena-9, AC-arena-10, and AC-arena-11 are (ui) criteria and need a test that drives the real UI on each platform.
