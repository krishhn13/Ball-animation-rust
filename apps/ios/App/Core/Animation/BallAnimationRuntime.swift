import Foundation
import Observation

/// Interpolates between the last two Rust snapshots. Physics stays in Rust.
@Observable
final class BallAnimationRuntime {
    private(set) var current = PackedFrame()
    private(set) var previous = PackedFrame()
    private var receivedAt = Date()

    func present(_ packed: [Double]) {
        previous = current
        current = PackedFrame.decode(packed)
        receivedAt = Date()
    }

    func interpolatedBalls(now: Date = Date()) -> [PackedBall] {
        let elapsed = now.timeIntervalSince(receivedAt)
        let alpha = min(max(elapsed / 0.016, 0), 1)
        return current.balls.map { ball in
            var next = ball
            next.x = ball.prevX + (ball.x - ball.prevX) * alpha
            next.y = ball.prevY + (ball.y - ball.prevY) * alpha
            return next
        }
    }
}
