import { decodePackedFrame, type PackedBall, type PackedFrame } from './packedFrame'

/** Interpolates between the last two Rust snapshots. Physics stays in Rust. */
export class BallAnimationRuntime {
  current: PackedFrame = decodePackedFrame([])
  private receivedAt = 0

  present(packed: number[]) {
    this.current = decodePackedFrame(packed)
    this.receivedAt = performance.now()
  }

  interpolatedBalls(now = performance.now()): PackedBall[] {
    const elapsed = this.receivedAt === 0 ? 16 : now - this.receivedAt
    const alpha = Math.min(Math.max(elapsed / 16, 0), 1)
    return this.current.balls.map((ball) => ({
      ...ball,
      x: ball.prevX + (ball.x - ball.prevX) * alpha,
      y: ball.prevY + (ball.y - ball.prevY) * alpha,
    }))
  }
}
