# Architecture

Ball Multiplication Arena is one product on iOS, Android, and web. Rust in `core/crates/modules/ball_arena` owns simulation, collisions, duplication, metrics, and benchmarks. Each app owns native screens, storage, and drawing.

```
Arena / Benchmarks screens
        |
Generated view models
        |
UniFFI / WASM bindings
        |
ArenaStore / BenchmarksStore
        |
Engine, simulation, metrics, benchmark run
```

Published state stays small: status, configuration, and dashboard numbers. Packed rendering frames travel as a `PresentFrame` effect so thousands of balls never ride the view-model snapshot.

Geeknative stores export only `new`, `state`, and `dispatch`. The store keeps the engine privately and rebuilds the published snapshot after each action.
