package app.features.benchmarks

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.R
import app.core.designsystem.AppCard
import app.core.designsystem.AppTheme
import app.core.designsystem.ControlContentPadding
import app.generated.AppIcons
import app.generated.AppSize
import app.generated.AppSpacing
import app.generated.AppTypography

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BenchmarksScreen(viewModel: BenchmarksViewModel, onBack: () -> Unit) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    var confirmClear by remember { mutableStateOf(false) }
    DisposableEffect(Unit) { onDispose { viewModel.benchmarksBackground() } }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.benchmarks_title)) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(AppIcons.back, contentDescription = stringResource(R.string.common_back))
                    }
                },
            )
        },
    ) { padding ->
        Column(
            Modifier.fillMaxSize().padding(padding).padding(AppSpacing.lg).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(AppSpacing.lg),
        ) {
            AppCard {
                Text(stringResource(R.string.benchmarks_custom), style = AppTypography.title)
                Text(stringResource(R.string.benchmarks_duration), modifier = Modifier.testTag("benchmarks.duration"))
                Text("${state.durationS.toInt()}")
                HistoryActionButton(stringResource(R.string.benchmarks_duration), tag = null) {
                    viewModel.benchmarksSetDuration(state.durationS + 1)
                }
                if (state.configError) Text(stringResource(R.string.arena_error_config))
            }
            AppCard {
                Text(stringResource(R.string.benchmarks_report), style = AppTypography.title)
                BenchmarkReportFields(state.reportJson)
            }
            AppCard {
                Text(stringResource(R.string.benchmarks_history), style = AppTypography.title)
                if (state.historyError) Text(stringResource(R.string.benchmarks_error_history), softWrap = true)
                val rows = decodeHistoryRows(state.history)
                if (rows.isEmpty()) Text(stringResource(R.string.benchmarks_empty), modifier = Modifier.testTag("benchmarks.empty"))
                rows.forEach { row ->
                    Button(
                        onClick = {
                            if (state.compareLeft.isEmpty()) viewModel.benchmarksSelectLeft(row.id) else viewModel.benchmarksSelectRight(row.id)
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = AppSize.touchTarget).testTag("benchmarks.history"),
                        contentPadding = ControlContentPadding,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = AppTheme.colors.surface,
                            contentColor = AppTheme.colors.onSurface,
                        ),
                        border = BorderStroke(ButtonDefaults.outlinedButtonBorder(enabled = true).width, AppTheme.colors.outline),
                    ) {
                        Column(modifier = Modifier.fillMaxWidth()) {
                            Text(presetLabel(row.preset), style = AppTypography.body, overflow = TextOverflow.Visible)
                            Text(row.initialBalls.toString(), style = AppTypography.body, overflow = TextOverflow.Visible)
                        }
                    }
                }
                HistoryActionButton(stringResource(R.string.benchmarks_compare), "benchmarks.compare") { viewModel.benchmarksCompare() }
                if (!state.comparable && state.compareLeft.isNotEmpty() && state.compareRight.isNotEmpty()) {
                    Text(stringResource(R.string.benchmarks_not_comparable), modifier = Modifier.testTag("benchmarks.notComparable"))
                }
                HistoryActionButton(stringResource(R.string.benchmarks_clear), "benchmarks.clear") { confirmClear = true }
            }
        }
    }
    if (confirmClear) {
        AlertDialog(
            onDismissRequest = { confirmClear = false },
            title = { Text(stringResource(R.string.benchmarks_clear_confirm)) },
            confirmButton = {
                TextButton(onClick = {
                    viewModel.benchmarksClearHistory()
                    confirmClear = false
                }, modifier = Modifier.testTag("benchmarks.clearConfirm")) { Text(stringResource(R.string.benchmarks_clear)) }
            },
            dismissButton = {
                TextButton(onClick = { confirmClear = false }) { Text(stringResource(R.string.benchmarks_clear_cancel)) }
            },
        )
    }
}

@Composable
private fun HistoryActionButton(label: String, tag: String?, onClick: () -> Unit) {
    Button(
        onClick = onClick,
        modifier = Modifier.height(AppSize.touchTarget).then(if (tag != null) Modifier.testTag(tag) else Modifier),
        contentPadding = ControlContentPadding,
        colors = ButtonDefaults.buttonColors(
            containerColor = AppTheme.colors.surface,
            contentColor = AppTheme.colors.onSurface,
        ),
        border = BorderStroke(ButtonDefaults.outlinedButtonBorder(enabled = true).width, AppTheme.colors.outline),
    ) {
        Text(label, maxLines = 1, softWrap = false, overflow = TextOverflow.Visible, style = AppTypography.label)
    }
}

private data class HistoryRow(val id: String, val preset: String, val initialBalls: Int)

private fun decodeHistoryRows(raw: String): List<HistoryRow> {
    val trimmed = raw.trim().removePrefix("[").removeSuffix("]")
    if (trimmed.isBlank()) return emptyList()
    return trimmed.split("},{").mapNotNull { chunk ->
        val id = Regex(""""id"\s*:\s*"([^"]+)"""").find(chunk)?.groupValues?.get(1) ?: return@mapNotNull null
        val preset = Regex(""""preset"\s*:\s*"([^"]+)"""").find(chunk)?.groupValues?.get(1) ?: ""
        val initial = Regex(""""initialBalls"\s*:\s*(\d+)"""").find(chunk)?.groupValues?.get(1)?.toIntOrNull() ?: 0
        HistoryRow(id, preset, initial)
    }
}
