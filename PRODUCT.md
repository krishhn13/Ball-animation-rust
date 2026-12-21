# Product

## In one sentence

Ball Multiplication Arena is a cross-platform performance benchmark that simulates and animates thousands of independently moving balls from one shared Rust engine.

## Who it's for

Developers evaluating how a shared Rust business-logic core, native presentation layers, and a custom animation framework hold up when thousands of objects move at once on iOS, Android, and the web.

## Features

| Feature | Spec | Summary |
|---|---|---|
| Arena | [spec/features/arena.md](spec/features/arena.md) | Start screen: playfield, controls, live metrics, graphs, and preset runs including Stress |
| Benchmarks | [spec/features/benchmarks.md](spec/features/benchmarks.md) | History and comparison for those runs |
| Settings | [spec/features/settings.md](spec/features/settings.md) | Appearance (System, Light, Dark) and app version |

## Platforms

| Platform | Built with | Minimum |
|---|---|---|
| iOS | SwiftUI | iOS 17 |
| Android | Kotlin, Jetpack Compose | Android 7.0 (API 24) |
| Web | React, TanStack Start | Safari 16.4, Chrome 111, Firefox 128 |

**Consistency:** `strict` in `contracts/app.json`. Same features, screens and behavior on every platform.

## Glossary

| Term | Meaning |
|---|---|
| Arena | The bounded playfield where balls move |
| Ball | One independently simulated circle with position, velocity, radius, and generation |
| Generation | How many wall-duplication births sit between a ball and an initial ball |
| Wall duplication | Spawning extra balls when a ball hits a wall |
| Duplication multiplier | How many balls spawn from one wall collision |
| Snapshot | One packed rendering frame produced by Rust |
| Benchmark | A timed run with a fixed configuration and seed |
| Seed | The deterministic random seed for a run |

## Out of scope

- Network services and accounts
- A second simulation engine in Swift, Kotlin, or TypeScript
- Shipping one platform before the others
