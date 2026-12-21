package app.core.animation

data class PackedBall(
    val id: Double,
    val x: Double,
    val y: Double,
    val prevX: Double,
    val prevY: Double,
    val radius: Double,
    val generation: Int,
)

data class PackedFrame(
    val count: Int = 0,
    val trails: Boolean = false,
    val glow: Boolean = false,
    val width: Double = 800.0,
    val height: Double = 600.0,
    val balls: List<PackedBall> = emptyList(),
) {
    companion object {
        fun decode(packed: List<Double>): PackedFrame {
            if (packed.size < 7) return PackedFrame()
            val balls = ArrayList<PackedBall>()
            var index = 7
            while (index + 6 < packed.size) {
                balls.add(
                    PackedBall(
                        id = packed[index],
                        x = packed[index + 1],
                        y = packed[index + 2],
                        prevX = packed[index + 3],
                        prevY = packed[index + 4],
                        radius = packed[index + 5],
                        generation = packed[index + 6].toInt(),
                    ),
                )
                index += 7
            }
            return PackedFrame(
                count = balls.size,
                trails = packed[2] > 0.5,
                glow = packed[3] > 0.5,
                width = packed[4].coerceAtLeast(1.0),
                height = packed[5].coerceAtLeast(1.0),
                balls = balls,
            )
        }
    }
}
