package app.core.animation

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.testTag
import app.core.designsystem.AppTheme
import kotlin.math.abs

@Composable
fun ArenaCanvas(
    runtime: BallAnimationRuntime,
    modifier: Modifier = Modifier,
    animate: Boolean = false,
) {
    val colors = AppTheme.colors
    val ballColors = listOf(colors.ball0, colors.ball1, colors.ball2, colors.ball3, colors.ball4, colors.ball5, colors.ball6, colors.ball7)
    var frameNanos by remember { mutableLongStateOf(0L) }
    LaunchedEffect(animate) {
        if (!animate) return@LaunchedEffect
        while (true) {
            withFrameNanos { frameNanos = it }
        }
    }
    Canvas(modifier = modifier.fillMaxSize().testTag("arena.playfield")) {
        val frame = runtime.current
        drawRect(colors.arena)
        val scaleX = size.width / frame.width.toFloat()
        val scaleY = size.height / frame.height.toFloat()
        val now = if (frameNanos == 0L) System.nanoTime() else frameNanos
        runtime.interpolatedBalls(now).forEach { ball ->
            val color = ballColors[(abs(ball.id.toLong()) % ballColors.size).toInt()]
            val radius = (ball.radius * ((scaleX + scaleY) / 2.0)).toFloat()
            val center = Offset((ball.x * scaleX).toFloat(), (ball.y * scaleY).toFloat())
            val previous = Offset((ball.prevX * scaleX).toFloat(), (ball.prevY * scaleY).toFloat())
            if (frame.trails && previous != center) {
                drawLine(
                    brush = Brush.linearGradient(
                        colors = listOf(color.copy(alpha = 0.05f), color.copy(alpha = 0.65f)),
                        start = previous,
                        end = center,
                    ),
                    start = previous,
                    end = center,
                    strokeWidth = (radius * 0.9f).coerceAtLeast(1f),
                    cap = StrokeCap.Round,
                )
            }
            if (frame.glow) {
                drawCircle(color.copy(alpha = 0.25f), radius * 1.6f, center)
            }
            drawCircle(color, radius, center)
        }
    }
}
