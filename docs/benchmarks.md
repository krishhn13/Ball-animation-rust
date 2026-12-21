# Benchmark methodology

Presets: Light 100, Medium 500, Heavy 1,000, Extreme 5,000, Stress 10,000. Custom runs use the fields on the Benchmarks screen.

A run applies the scenario, collects metrics for the duration, then writes a report. Stop ends early and still stores a report.

Each record includes platform, device, OS, backend, app version, engine version, configuration, seed, and duration.

Percentiles use nearest-rank on a rolling window of 120 frame samples: rank = ceil(p/100 * n).

Two runs are comparable only when configuration, seed, duration, and timestep match.
