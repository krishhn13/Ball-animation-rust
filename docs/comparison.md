# Cross-platform comparison

Run the same preset, seed, duration, and timestep on iOS, Android, and web.

Compare average FPS, p95 frame time, peak balls, average simulation time, and memory when both runs measured it.

Do not treat two runs as comparable when configuration or environment differs. The Benchmarks screen shows that message.

Known limits:

- Generated view models dispatch on the UI thread, so the Rust step must stay inside a frame budget.
- Web keeps the WASM store on the main thread.
- Process memory is shown only when the host can read it. Otherwise the dashboard shows Unavailable. Rust heap figures are labeled estimates.
- Simulation is deterministic for a seed. Rendering interpolation is not part of that guarantee.
