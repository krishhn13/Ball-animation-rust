package app.core.animation

/** Interpolates between the last two Rust snapshots. Physics stays in Rust. */
class BallAnimationRuntime {
    @Volatile
    var current: PackedFrame = PackedFrame()
        private set

    @Volatile
    private var receivedAt = 0L

    fun present(packed: List<Double>) {
        current = PackedFrame.decode(packed)
        receivedAt = System.nanoTime()
    }

    fun interpolatedBalls(now: Long = System.nanoTime()): List<PackedBall> {
        val elapsedMs = if (receivedAt == 0L) 16.0 else (now - receivedAt) / 1_000_000.0
        val alpha = (elapsedMs / 16.0).coerceIn(0.0, 1.0)
        return current.balls.map { ball ->
            ball.copy(
                x = ball.prevX + (ball.x - ball.prevX) * alpha,
                y = ball.prevY + (ball.y - ball.prevY) * alpha,
            )
        }
    }
}
