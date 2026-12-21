package app.features.benchmarks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import app.R
import app.generated.AppSpacing
import app.generated.AppTypography
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive

internal data class BenchmarkReport(
    val peakBalls: Int,
    val finalBalls: Int,
    val totalCreated: Int,
    val wallCollisions: Int,
    val avgFps: Double,
    val minFps: Double,
    val maxFps: Double,
    val avgFrameMs: Double,
    val p95FrameMs: Double,
    val p99FrameMs: Double,
    val avgSimMs: Double,
    val runtimeMs: Double,
    val memory: String,
    val platform: String,
    val seed: Long,
    val backend: String,
)

internal fun parseBenchmarkReport(json: String): BenchmarkReport? {
    if (json.isBlank()) return null
    return runCatching {
        val obj = Json.parseToJsonElement(json) as? JsonObject ?: return null
        BenchmarkReport(
            peakBalls = obj.int("peakBalls"),
            finalBalls = obj.int("finalBalls"),
            totalCreated = obj.int("totalCreated"),
            wallCollisions = obj.int("wallCollisions"),
            avgFps = obj.double("avgFps"),
            minFps = obj.double("minFps"),
            maxFps = obj.double("maxFps"),
            avgFrameMs = obj.double("avgFrameMs"),
            p95FrameMs = obj.double("p95FrameMs"),
            p99FrameMs = obj.double("p99FrameMs"),
            avgSimMs = obj.double("avgSimMs"),
            runtimeMs = obj.double("runtimeMs"),
            memory = obj.string("memory"),
            platform = obj.string("platform"),
            seed = obj.long("seed"),
            backend = obj.string("backend"),
        )
    }.getOrNull()
}

@Composable
internal fun BenchmarkReportFields(reportJson: String, modifier: Modifier = Modifier) {
    val report = parseBenchmarkReport(reportJson)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(AppSpacing.xs)) {
        if (report == null) {
            Text(
                stringResource(R.string.benchmarks_empty),
                modifier = Modifier.testTag("benchmarks.report"),
                style = AppTypography.body,
                softWrap = true,
            )
        } else {
            Column(
                modifier = Modifier.fillMaxWidth().testTag("benchmarks.report"),
                verticalArrangement = Arrangement.spacedBy(AppSpacing.xs),
            ) {
                ReportRow(stringResource(R.string.benchmarks_peak_balls), report.peakBalls.toString())
                ReportRow(stringResource(R.string.benchmarks_final_balls), report.finalBalls.toString())
                ReportRow(stringResource(R.string.arena_total_created), report.totalCreated.toString())
                ReportRow(stringResource(R.string.arena_wall_collisions), report.wallCollisions.toString())
                ReportRow(stringResource(R.string.arena_fps), report.avgFps.toString())
                ReportRow(stringResource(R.string.arena_min_fps), report.minFps.toString())
                ReportRow(stringResource(R.string.arena_max_fps), report.maxFps.toString())
                ReportRow(stringResource(R.string.arena_avg_frame), report.avgFrameMs.toString())
                ReportRow(stringResource(R.string.arena_p95_frame), report.p95FrameMs.toString())
                ReportRow(stringResource(R.string.benchmarks_p99_frame), report.p99FrameMs.toString())
                ReportRow(stringResource(R.string.benchmarks_avg_sim), report.avgSimMs.toString())
                ReportRow(stringResource(R.string.arena_runtime), report.runtimeMs.toInt().toString())
                ReportRow(stringResource(R.string.arena_memory), reportMemoryText(report.memory))
                ReportRow(stringResource(R.string.benchmarks_platform), report.platform)
                ReportRow(stringResource(R.string.arena_seed), report.seed.toString())
                ReportRow(stringResource(R.string.benchmarks_backend), report.backend)
            }
        }
    }
}

@Composable
internal fun presetLabel(preset: String): String = when (preset) {
    "light" -> stringResource(R.string.benchmarks_light)
    "medium" -> stringResource(R.string.benchmarks_medium)
    "heavy" -> stringResource(R.string.benchmarks_heavy)
    "extreme" -> stringResource(R.string.benchmarks_extreme)
    "stress" -> stringResource(R.string.benchmarks_stress)
    else -> preset
}

@Composable
private fun ReportRow(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, modifier = Modifier.weight(1f), style = AppTypography.body, softWrap = true)
        Text(value, style = AppTypography.body, overflow = TextOverflow.Visible)
    }
}

@Composable
private fun reportMemoryText(label: String): String = when {
    label == "unavailable" -> stringResource(R.string.arena_memory_unavailable)
    label.startsWith("estimate:") -> "${stringResource(R.string.arena_memory_estimate)} ${label.removePrefix("estimate:")}"
    else -> label
}

private fun JsonObject.int(key: String): Int = this[key]?.jsonPrimitive?.intOrNull ?: 0

private fun JsonObject.double(key: String): Double = this[key]?.jsonPrimitive?.doubleOrNull ?: 0.0

private fun JsonObject.long(key: String): Long = this[key]?.jsonPrimitive?.content?.toLongOrNull() ?: 0L

private fun JsonObject.string(key: String): String = this[key]?.jsonPrimitive?.content.orEmpty()
