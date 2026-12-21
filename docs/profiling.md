# Profiling

Measure these separately:

1. Rust simulation step time
2. Collision time when ball collisions are on
3. Frame encode and effect transfer
4. Native draw time
5. Display frame time

Do not treat simulation step rate as rendering FPS. Rendering FPS comes from display frame times.

Trails default on. Glow defaults off. Turn glow on, or trails off, to measure their cost.

Rust tests step 100, 500, 1,000, 5,000, and 10,000 balls. Absolute FPS thresholds are hardware-specific; compare the same scenario on the same device.
