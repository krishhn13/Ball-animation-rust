package app.features.arena

import android.os.Build
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.R
import app.core.animation.ArenaCanvas
import app.core.animation.BallAnimationRuntime
import app.core.designsystem.AppCard
import app.core.designsystem.AppTheme
import app.features.benchmarks.BenchmarkReportFields
import app.features.benchmarks.BenchmarksViewModel
import app.generated.AppIconSize
import app.generated.AppIcons
import app.generated.AppIdentity
import app.generated.AppSize
import app.generated.AppSpacing
import app.generated.AppTypography
import kotlinx.coroutines.flow.first
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun ArenaScreen(
    viewModel: ArenaViewModel,
    runtime: BallAnimationRuntime,
    benchmarksViewModel: BenchmarksViewModel,
    benchmarksRuntime: BallAnimationRuntime,
    onOpenSettings: () -> Unit,
    onOpenBenchmarks: () -> Unit,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    val benchmarksState by benchmarksViewModel.uiState.collectAsStateWithLifecycle()
    val benchmarkRunning = benchmarksState.status == "running"
    LaunchedEffect(Unit) {
        viewModel.arenaTick(0.0, 16.0)
        benchmarksViewModel.benchmarksSetHost("android", Build.MODEL, Build.VERSION.RELEASE, "canvas", AppIdentity.VERSION)
    }
    LaunchedEffect(state.status, benchmarkRunning) {
        if (state.status != "running" || benchmarkRunning) return@LaunchedEffect
        var last = 0L
        while (true) {
            withFrameNanos { now ->
                val dt = if (last == 0L) 16.0 else (now - last) / 1_000_000.0
                last = now
                viewModel.arenaTick(dt, dt)
            }
        }
    }
    LaunchedEffect(benchmarkRunning) {
        if (!benchmarkRunning) return@LaunchedEffect
        var last = 0L
        while (benchmarksViewModel.uiState.value.status == "running") {
            val before = benchmarksViewModel.uiState.value
            withFrameNanos { now ->
                val dt = if (last == 0L) 16.0 else (now - last) / 1_000_000.0
                last = now
                benchmarksViewModel.benchmarksTick(dt, dt)
            }
            benchmarksViewModel.uiState.first { next ->
                next.status != before.status || next.progress != before.progress
            }
        }
    }
    DisposableEffect(Unit) {
        onDispose {
            viewModel.arenaBackground()
            benchmarksViewModel.benchmarksBackground()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        AppIdentity.NAME,
                        maxLines = 2,
                        softWrap = true,
                        style = AppTypography.title,
                    )
                },
                actions = {
                    IconButton(onClick = onOpenBenchmarks, modifier = Modifier.testTag("arena.openBenchmarks")) {
                        Icon(AppIcons.benchmarks, contentDescription = stringResource(R.string.arena_open_benchmarks), modifier = Modifier.size(AppIconSize.md))
                    }
                    IconButton(onClick = onOpenSettings, modifier = Modifier.testTag("arena.openSettings")) {
                        Icon(AppIcons.settings, contentDescription = stringResource(R.string.arena_open_settings), modifier = Modifier.size(AppIconSize.md))
                    }
                },
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier.fillMaxSize().padding(padding).padding(AppSpacing.lg).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(AppSpacing.lg),
        ) {
            FlowRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
                verticalArrangement = Arrangement.spacedBy(AppSpacing.sm),
            ) {
                PrimaryActionButton(stringResource(R.string.arena_start), "arena.start") {
                    if (!benchmarkRunning) viewModel.arenaStart()
                }
                SecondaryActionButton(stringResource(R.string.arena_pause), "arena.pause") { viewModel.arenaPause() }
                SecondaryActionButton(stringResource(R.string.arena_resume), "arena.resume") {
                    if (!benchmarkRunning) viewModel.arenaResume()
                }
                SecondaryActionButton(stringResource(R.string.arena_reset), "arena.reset") { viewModel.arenaReset() }
            }
            ArenaCanvas(
                if (benchmarkRunning) benchmarksRuntime else runtime,
                Modifier.fillMaxWidth().height(280.dp),
                animate = state.status == "running" || benchmarkRunning,
            )
            AppCard {
                Text(stringResource(R.string.benchmarks_presets), style = AppTypography.title)
                FlowRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
                    verticalArrangement = Arrangement.spacedBy(AppSpacing.sm),
                ) {
                    PresetButton(stringResource(R.string.benchmarks_light), "100", "benchmarks.preset.light") {
                        benchmarksViewModel.benchmarksSelectPreset("light")
                    }
                    PresetButton(stringResource(R.string.benchmarks_medium), "500", "benchmarks.preset.medium") {
                        benchmarksViewModel.benchmarksSelectPreset("medium")
                    }
                    PresetButton(stringResource(R.string.benchmarks_heavy), "1000", "benchmarks.preset.heavy") {
                        benchmarksViewModel.benchmarksSelectPreset("heavy")
                    }
                    PresetButton(stringResource(R.string.benchmarks_extreme), "5000", "benchmarks.preset.extreme") {
                        benchmarksViewModel.benchmarksSelectPreset("extreme")
                    }
                    PresetButton(stringResource(R.string.benchmarks_stress), "10000", "benchmarks.preset.stress") {
                        benchmarksViewModel.benchmarksSelectPreset("stress")
                    }
                }
                FlowRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
                    verticalArrangement = Arrangement.spacedBy(AppSpacing.sm),
                ) {
                    PrimaryActionButton(stringResource(R.string.benchmarks_run), "benchmarks.run") {
                        if (state.status == "running") viewModel.arenaPause()
                        benchmarksViewModel.benchmarksStart()
                    }
                    SecondaryActionButton(stringResource(R.string.benchmarks_stop), "benchmarks.stop") {
                        benchmarksViewModel.benchmarksStop()
                    }
                }
                Text(
                    stringResource(R.string.benchmarks_progress),
                    modifier = Modifier.testTag("benchmarks.progress"),
                    style = AppTypography.body,
                    softWrap = true,
                )
                Text(
                    (benchmarksState.progress * 100).toInt().toString(),
                    style = AppTypography.body,
                    overflow = TextOverflow.Visible,
                )
            }
            AppCard {
                Text(stringResource(R.string.benchmarks_report), style = AppTypography.title)
                BenchmarkReportFields(benchmarksState.reportJson)
            }
            AppCard {
                Text(stringResource(R.string.arena_controls), style = AppTypography.title)
                ControlRow(
                    label = stringResource(R.string.arena_initial_balls),
                    value = state.initialBalls.toString(),
                    tag = "arena.initialBalls",
                    onDecrease = { viewModel.arenaSetInitialBalls(state.initialBalls - 10) },
                    onIncrease = { viewModel.arenaSetInitialBalls(state.initialBalls + 10) },
                )
                ControlRow(
                    label = stringResource(R.string.arena_ball_speed),
                    value = state.ballSpeed.toInt().toString(),
                    tag = "arena.ballSpeed",
                    onDecrease = { viewModel.arenaSetBallSpeed(state.ballSpeed - 10.0) },
                    onIncrease = { viewModel.arenaSetBallSpeed(state.ballSpeed + 10.0) },
                )
                ControlRow(
                    label = stringResource(R.string.arena_ball_radius),
                    value = state.ballRadius.toInt().toString(),
                    tag = "arena.ballRadius",
                    onDecrease = { viewModel.arenaSetBallRadius(state.ballRadius - 1.0) },
                    onIncrease = { viewModel.arenaSetBallRadius(state.ballRadius + 1.0) },
                )
                ControlRow(
                    label = stringResource(R.string.arena_max_balls),
                    value = state.maxBalls.toString(),
                    tag = "arena.maxBalls",
                    onDecrease = { viewModel.arenaSetMaxBalls(state.maxBalls - 100) },
                    onIncrease = { viewModel.arenaSetMaxBalls(state.maxBalls + 100) },
                )
                ControlRow(
                    label = stringResource(R.string.arena_duplication),
                    value = state.duplication.toString(),
                    tag = "arena.duplication",
                    onDecrease = { viewModel.arenaSetDuplication(state.duplication - 1) },
                    onIncrease = { viewModel.arenaSetDuplication(state.duplication + 1) },
                )
                ControlRow(
                    label = stringResource(R.string.arena_seed),
                    value = state.seed.toString(),
                    tag = "arena.seed",
                    onDecrease = { viewModel.arenaSetSeed((state.seed - 1).coerceAtLeast(0)) },
                    onIncrease = { viewModel.arenaSetSeed(state.seed + 1) },
                )
                ToggleRow(stringResource(R.string.arena_trails), state.trails, "arena.trails") { viewModel.arenaSetTrails(it) }
                ToggleRow(stringResource(R.string.arena_glow), state.glow, "arena.glow") { viewModel.arenaSetGlow(it) }
                ToggleRow(stringResource(R.string.arena_ball_collisions), state.ballCollisions, "arena.ballCollisions") { viewModel.arenaSetBallCollisions(it) }
                ToggleRow(stringResource(R.string.arena_wall_duplication), state.wallDuplication, "arena.wallDuplication") { viewModel.arenaSetWallDuplication(it) }
                if (state.configError) Text(stringResource(R.string.arena_error_config), color = AppTheme.colors.error, modifier = Modifier.testTag("arena.error"), softWrap = true)
            }
            AppCard {
                Text(stringResource(R.string.arena_dashboard), style = AppTypography.title)
                MetricRow(stringResource(R.string.arena_active_balls), state.activeBalls.toString(), "arena.activeBalls")
                MetricRow(stringResource(R.string.arena_total_created), state.totalCreated.toString())
                MetricRow(stringResource(R.string.arena_wall_collisions), state.wallCollisions.toString())
                MetricRow(stringResource(R.string.arena_fps), state.fps.toString(), "arena.fps")
                MetricRow(stringResource(R.string.arena_avg_frame), state.avgFrameMs.toString())
                MetricRow(stringResource(R.string.arena_p95_frame), state.p95FrameMs.toString())
                MetricRow(stringResource(R.string.arena_min_fps), state.minFps.toString())
                MetricRow(stringResource(R.string.arena_max_fps), state.maxFps.toString())
                MetricRow(stringResource(R.string.arena_runtime), state.runtimeMs.toInt().toString(), "arena.runtime")
                MetricRow(stringResource(R.string.arena_memory), memoryText(state.memoryLabel), "arena.memory")
            }
            AppCard {
                Text(stringResource(R.string.arena_graphs), style = AppTypography.title)
                GraphBlock(
                    label = stringResource(R.string.arena_fps_graph),
                    historyJson = state.fpsHistory,
                    fallback = state.fps,
                    tag = "arena.fpsGraph",
                )
                GraphBlock(
                    label = stringResource(R.string.arena_balls_graph),
                    historyJson = state.ballsHistory,
                    fallback = state.activeBalls.toDouble(),
                    tag = "arena.ballsGraph",
                )
                GraphBlock(
                    label = stringResource(R.string.arena_frame_graph),
                    historyJson = state.frameHistory,
                    fallback = state.avgFrameMs,
                    tag = "arena.frameGraph",
                )
            }
        }
    }
}

@Composable
private fun PresetButton(label: String, count: String, tag: String, onClick: () -> Unit) {
    SecondaryActionButton("$label $count", tag, onClick)
}

@Composable
private fun PrimaryActionButton(label: String, tag: String, onClick: () -> Unit) {
    Button(
        onClick = onClick,
        modifier = Modifier.height(AppSize.touchTarget).testTag(tag),
        contentPadding = PaddingValues(horizontal = AppSpacing.lg, vertical = AppSpacing.sm),
        colors = ButtonDefaults.buttonColors(
            containerColor = AppTheme.colors.primary,
            contentColor = AppTheme.colors.onPrimary,
        ),
    ) {
        Text(label, maxLines = 1, softWrap = false, overflow = TextOverflow.Visible, style = AppTypography.label)
    }
}

@Composable
private fun SecondaryActionButton(label: String, tag: String?, onClick: () -> Unit) {
    Button(
        onClick = onClick,
        modifier = Modifier.height(AppSize.touchTarget).then(if (tag != null) Modifier.testTag(tag) else Modifier),
        contentPadding = PaddingValues(horizontal = AppSpacing.lg, vertical = AppSpacing.sm),
        colors = ButtonDefaults.buttonColors(
            containerColor = AppTheme.colors.surface,
            contentColor = AppTheme.colors.onSurface,
        ),
        border = BorderStroke(ButtonDefaults.outlinedButtonBorder(enabled = true).width, AppTheme.colors.outline),
    ) {
        Text(label, maxLines = 1, softWrap = false, overflow = TextOverflow.Visible, style = AppTypography.label)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ControlRow(
    label: String,
    value: String,
    tag: String,
    onDecrease: () -> Unit,
    onIncrease: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(AppSpacing.xs)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(label, modifier = Modifier.weight(1f).testTag(tag), style = AppTypography.body, softWrap = true)
            Text(value, style = AppTypography.body, overflow = TextOverflow.Visible)
        }
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
            verticalArrangement = Arrangement.spacedBy(AppSpacing.sm),
        ) {
            SecondaryActionButton(stringResource(R.string.arena_decrease), tag = null, onClick = onDecrease)
            SecondaryActionButton(stringResource(R.string.arena_increase), tag = null, onClick = onIncrease)
        }
    }
}

@Composable
private fun ToggleRow(label: String, checked: Boolean, tag: String, onChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, modifier = Modifier.weight(1f), style = AppTypography.body, softWrap = true)
        Switch(checked = checked, onCheckedChange = onChange, modifier = Modifier.testTag(tag))
    }
}

@Composable
private fun MetricRow(label: String, value: String, tag: String? = null) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(AppSpacing.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            label,
            modifier = Modifier.weight(1f).then(if (tag != null) Modifier.testTag(tag) else Modifier),
            style = AppTypography.body,
            softWrap = true,
        )
        Text(value, style = AppTypography.body, overflow = TextOverflow.Visible)
    }
}

@Composable
private fun GraphBlock(label: String, historyJson: String, fallback: Double, tag: String) {
    val samples = parseHistory(historyJson)
    val latest = samples.lastOrNull() ?: fallback
    Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(AppSpacing.xs)) {
        Text(label, style = AppTypography.label, softWrap = true)
        Sparkline(samples)
        Text(latest.toString(), modifier = Modifier.testTag(tag), style = AppTypography.body, overflow = TextOverflow.Visible)
    }
}

@Composable
private fun Sparkline(samples: List<Double>) {
    val color = AppTheme.colors.primary
    val track = AppTheme.colors.outline
    Canvas(modifier = Modifier.fillMaxWidth().height(AppSize.touchTarget)) {
        drawLine(track, Offset(0f, size.height), Offset(size.width, size.height), strokeWidth = AppSpacing.xs.toPx())
        if (samples.size < 2) return@Canvas
        val min = samples.min()
        val max = samples.max()
        val range = (max - min).takeIf { it > 0.0 } ?: 1.0
        val stepX = size.width / (samples.size - 1).coerceAtLeast(1)
        for (index in 1 until samples.size) {
            val previous = samples[index - 1]
            val current = samples[index]
            val y1 = size.height - (((previous - min) / range) * size.height).toFloat()
            val y2 = size.height - (((current - min) / range) * size.height).toFloat()
            drawLine(
                color = color,
                start = Offset((index - 1) * stepX, y1),
                end = Offset(index * stepX, y2),
                strokeWidth = AppSpacing.xs.toPx(),
                cap = StrokeCap.Round,
            )
        }
    }
}

private fun parseHistory(json: String): List<Double> =
    runCatching {
        Json.parseToJsonElement(json).jsonArray.mapNotNull { it.jsonPrimitive.doubleOrNull }
    }.getOrDefault(emptyList())

@Composable
private fun memoryText(label: String): String = when {
    label == "unavailable" -> stringResource(R.string.arena_memory_unavailable)
    label.startsWith("estimate:") -> "${stringResource(R.string.arena_memory_estimate)} ${label.removePrefix("estimate:")}"
    else -> label
}
