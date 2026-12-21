# FFI and WASM

`make gen` writes UniFFI bindings for iOS and Android and wasm-bindgen bindings for web. Do not edit `core/bindings`, `Logic.swift`, `Logic.kt`, or `apps/web/src/generated/logic/`.

Each screen owns one generated view model. The view model creates the Rust store from repository input, copies `state()` after `dispatch`, and performs effects.

`PresentFrame` carries a JSON array of packed doubles. Repositories decode that string and hand the numbers to the animation runtime.

Crossing field names on the published state use camelCase so the web bindings match the generated view models.
