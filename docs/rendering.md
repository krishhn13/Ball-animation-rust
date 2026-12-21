# Rendering

The custom animation framework lives in each app:

- iOS: `apps/ios/App/Core/Animation` with a Metal view
- Android: `apps/android/.../core/animation` with one Compose canvas
- Web: `apps/web/src/core/animation` with WebGL and a Canvas 2D fallback

Packed layout: count, alpha, trails, glow, width, height, frame, then id, x, y, prevX, prevY, radius, generation for each ball.

The runtime interpolates from previous to current positions. Physics stays in Rust. One view draws every ball. Each ball is colored by `id % 8` with `ball0` through `ball7`. When the frame's trails flag is on, the renderer draws a fading trail from the previous position to the current one. Glow is an optional flag on the frame.
