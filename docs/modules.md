# Module responsibilities

| File | Responsibility |
|---|---|
| `model.rs` | Host facts and memory labels |
| `config.rs` | Defaults, validation, presets |
| `ball.rs` | Structure-of-arrays ball storage |
| `collisions.rs` | Wall and ball collision response |
| `spatial_index.rs` | Uniform grid for ball collisions |
| `simulation.rs` | Fixed-step movement and spawning |
| `engine.rs` | Start, pause, reset, tick, frame publish |
| `animation.rs` | Packed snapshot layout |
| `metrics.rs` | Frame-time window, nearest-rank percentiles |
| `benchmark.rs` | Timed runs, history, comparison |
| `view_models/arena.rs` | Arena store and actions |
| `view_models/benchmark.rs` | Benchmarks store and actions |
| `view_models/controls.rs` | Config mapping into arena state |
| `view_models/dashboard.rs` | Metric mapping into arena state |

Apps persist `arena.config` and `benchmarks.history`. They do not simulate balls.
