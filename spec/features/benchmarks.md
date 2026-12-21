---
id: benchmarks
title: Benchmarks
status:
  ios: in-progress
  android: in-progress
  web: in-progress
---

# Benchmarks

## Summary

The user runs timed benchmark scenarios from Arena, stores the reports locally, and compares two runs when their configuration and environment match. History, comparison, and clear stay on the Benchmarks screen.

## User stories

- As a developer, I want preset loads from 100 to 10,000 balls so that I can repeat the same stress cases.
- As a developer, I want a custom scenario so that I can change seed, duration, and collision flags.
- As a developer, I want history and comparison so that I can see improvements and regressions.

## Screens and states

**Arena**, the start screen, runs the presets. **Benchmarks**, opened from Arena, keeps history.

- Arena shows presets Light 100, Medium 500, Heavy 1,000, Extreme 5,000, Stress 10,000, plus Run, Stop, progress, and the latest report. The playfield draws the active benchmark.
- Benchmarks title: `benchmarks.title`.
- Custom fields: initial balls, maximum balls, speed, radius, duplication, duration, seed, collisions, trails, glow, wall duplication.
- Latest report: peak balls, final balls, created, wall collisions, average/min/max FPS, average/p95/p99 frame time, average simulation step, runtime, memory, platform, seed, backend. The report is labeled fields, not a raw JSON blob. After a reload, the newest stored run is the latest report.
- History list, newest first. Empty history shows `benchmarks.empty`.
- Comparison of two selected runs: FPS, p95 frame time, peak balls, simulation time, and memory when both runs measured it.
- Clear history, with a confirmation.
- Loading: stored history is read before the list appears.
- Error: a failed history read shows `benchmarks.errorHistory` and an empty list.
- Success: idle with presets, or a completed report.

## Behavior and rules

- Rust owns scenario validation, execution, report math, comparison, and history encoding in `core/crates/modules/ball_arena`.
- Preset maxima: Light 500, Medium 2,000, Heavy 4,000, Extreme 8,000, Stress 10,000. Other fields use the arena defaults unless the user edits Custom.
- Duration must be from 3 through 120 seconds. Other numeric limits match the arena.
- A run initializes the simulation, applies the scenario, collects metrics for the duration, then completes automatically. Stop ends early and still writes a report marked stopped.
- Every record stores platform, device, OS, rendering backend, app version, engine version, configuration, seed, and duration.
- Two runs are comparable only when configuration, seed, duration, and timestep match. Otherwise the screen shows `benchmarks.notComparable`.
- History is stored locally under `benchmarks.history` as a JSON array. The key and shape are the same on every platform.
- Clear history removes every stored run after confirmation.
- Leaving the screen or backgrounding the app stops an active run.

## Acceptance criteria

- AC-benchmarks-1: The five presets use their initial ball counts. Arena lists those presets.
- AC-benchmarks-2: Starting Light runs to completion and adds a history row.
- AC-benchmarks-3: Stop ends an active run and keeps a report.
- AC-benchmarks-4: An invalid duration is rejected.
- AC-benchmarks-5: History is still present after the store is recreated from the saved JSON.
- AC-benchmarks-6: Comparing two matching runs shows FPS and p95 differences.
- AC-benchmarks-7: Comparing runs with different seeds shows that they are not comparable.
- AC-benchmarks-8: Clear history removes stored runs.
- AC-benchmarks-9 (ui): Arena shows the preset list and the Run control.
- AC-benchmarks-10: Empty history shows the empty message.
- AC-benchmarks-11: After a run, the latest report shows peak balls and average FPS, including after history is loaded again.

## Copy

- `benchmarks.title`, `benchmarks.presets`, `benchmarks.custom`, `benchmarks.run`, `benchmarks.stop`
- `benchmarks.light`, `benchmarks.medium`, `benchmarks.heavy`, `benchmarks.extreme`, `benchmarks.stress`
- `benchmarks.duration`, `benchmarks.progress`, `benchmarks.report`, `benchmarks.history`, `benchmarks.empty`
- `benchmarks.compare`, `benchmarks.notComparable`, `benchmarks.clear`, `benchmarks.clearConfirm`, `benchmarks.clearCancel`
- `benchmarks.peakBalls`, `benchmarks.finalBalls`, `benchmarks.avgSim`, `benchmarks.p99Frame`
- `benchmarks.platform`, `benchmarks.device`, `benchmarks.os`, `benchmarks.backend`, `benchmarks.engine`
- `benchmarks.errorHistory`, `benchmarks.improvement`, `benchmarks.regression`
- `common.cancel`, `common.ok`

## Platform notes

- iOS: presets and Run sit on Arena. Benchmarks is pushed on the navigation stack for history; clear history uses a confirmation dialog.
- Android: presets and Run sit on Arena. Benchmarks is pushed on the back stack; the top app bar has a back button labeled `common.back`. Clear history uses a dialog.
- Web: presets and Run sit on `/`. `/benchmarks` keeps history. Clear history uses a native `<dialog>`.

## Test IDs

- `benchmarks.preset.light`, `benchmarks.preset.medium`, `benchmarks.preset.heavy`, `benchmarks.preset.extreme`, `benchmarks.preset.stress`
- `benchmarks.run`, `benchmarks.stop`
- `benchmarks.duration`, `benchmarks.progress`
- `benchmarks.report`, `benchmarks.history`, `benchmarks.empty`
- `benchmarks.compare`, `benchmarks.clear`, `benchmarks.clearConfirm`
- `benchmarks.notComparable`

## Assumptions and open questions

- Assumption: default custom duration is 10 seconds.
- Assumption: a custom run uses the values currently shown in the custom fields.
- AC-benchmarks-9 is a (ui) criterion and needs a test that drives the real UI on each platform.
