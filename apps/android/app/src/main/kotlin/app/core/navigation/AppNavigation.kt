package app.core.navigation

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.navigation3.rememberViewModelStoreNavEntryDecorator
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberNavBackStack
import androidx.navigation3.runtime.rememberSaveableStateHolderNavEntryDecorator
import androidx.navigation3.ui.NavDisplay
import app.core.LocalAppContainer
import app.features.notifications.NotificationRoutes
import app.features.arena.ArenaScreen
import app.features.arena.ArenaViewModel
import app.features.arena.DataStoreArenaRepository
import app.features.arena.InMemoryArenaRepository
import app.features.benchmarks.BenchmarksScreen
import app.features.benchmarks.BenchmarksViewModel
import app.features.benchmarks.DataStoreBenchmarksRepository
import app.features.benchmarks.InMemoryBenchmarksRepository
import app.features.settings.SettingsScreen
import app.features.settings.SettingsViewModel
import app.core.animation.BallAnimationRuntime

/** The navigation root: one back stack, starting at Home. */
@Composable
fun AppNavigation() {
    val container = LocalAppContainer.current
    val backStack = rememberNavBackStack(Route.Arena)
    val opened by NotificationRoutes.route.collectAsStateWithLifecycle()
    LaunchedEffect(opened) {
        val route = opened ?: return@LaunchedEffect
        // A tap already opened this app. Show the screen the row points at.
        if (route == "settings") backStack.add(Route.Settings) else {
            backStack.clear()
            backStack.add(Route.Arena)
        }
        NotificationRoutes.consume()
    }

    NavDisplay(
        backStack = backStack,
        onBack = { backStack.removeLastOrNull() },
        entryDecorators = listOf(
            rememberSaveableStateHolderNavEntryDecorator(),
            rememberViewModelStoreNavEntryDecorator(),
        ),
        entryProvider = entryProvider {
            entry<Route.Arena> {
                ArenaScreen(
                    viewModel = viewModel { ArenaViewModel(container.arenaRepository) },
                    runtime = when (val repository = container.arenaRepository) {
                        is DataStoreArenaRepository -> repository.runtime
                        is InMemoryArenaRepository -> repository.runtime
                        else -> BallAnimationRuntime()
                    },
                    benchmarksViewModel = viewModel { BenchmarksViewModel(container.benchmarksRepository) },
                    benchmarksRuntime = when (val repository = container.benchmarksRepository) {
                        is DataStoreBenchmarksRepository -> repository.runtime
                        is InMemoryBenchmarksRepository -> repository.runtime
                        else -> BallAnimationRuntime()
                    },
                    onOpenSettings = { backStack.add(Route.Settings) },
                    onOpenBenchmarks = { backStack.add(Route.Benchmarks) },
                )
            }
            entry<Route.Benchmarks> {
                BenchmarksScreen(
                    viewModel = viewModel { BenchmarksViewModel(container.benchmarksRepository) },
                    onBack = { backStack.removeLastOrNull() },
                )
            }
            entry<Route.Settings> {
                SettingsScreen(
                    viewModel = viewModel {
                        SettingsViewModel(container.settingsRepository)
                    },
                    notifications = container.notificationsRepository,
                    onBack = { backStack.removeLastOrNull() },
                )
            }
        },
    )
}
