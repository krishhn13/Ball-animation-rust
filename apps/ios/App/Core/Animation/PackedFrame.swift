import Foundation

/// Packed Rust snapshot: count, alpha, trails, glow, width, height, frame,
/// then id, x, y, prevX, prevY, radius, generation for each ball.
struct PackedBall {
    var id: Double
    var x: Double
    var y: Double
    var prevX: Double
    var prevY: Double
    var radius: Double
    var generation: Int
}

struct PackedFrame {
    var count: Int = 0
    var trails: Bool = false
    var glow: Bool = false
    var width: Double = 800
    var height: Double = 600
    var balls: [PackedBall] = []

    static func decode(_ packed: [Double]) -> PackedFrame {
        guard packed.count >= 7 else { return PackedFrame() }
        var frame = PackedFrame()
        frame.count = Int(packed[0])
        frame.trails = packed[2] > 0.5
        frame.glow = packed[3] > 0.5
        frame.width = max(packed[4], 1)
        frame.height = max(packed[5], 1)
        var balls: [PackedBall] = []
        balls.reserveCapacity(frame.count)
        var index = 7
        while index + 6 < packed.count {
            balls.append(
                PackedBall(
                    id: packed[index],
                    x: packed[index + 1],
                    y: packed[index + 2],
                    prevX: packed[index + 3],
                    prevY: packed[index + 4],
                    radius: packed[index + 5],
                    generation: Int(packed[index + 6])
                )
            )
            index += 7
        }
        frame.balls = balls
        frame.count = balls.count
        return frame
    }
}
