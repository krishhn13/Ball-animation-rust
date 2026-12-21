package app.core

import android.content.Context
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.datastore.preferences.preferencesDataStore
import app.features.arena.ArenaRepository
import app.features.arena.DataStoreArenaRepository
import app.features.arena.InMemoryArenaRepository
import app.features.benchmarks.BenchmarksRepository
import app.features.benchmarks.DataStoreBenchmarksRepository
import app.features.benchmarks.InMemoryBenchmarksRepository
import app.features.notifications.DataStoreNotificationsRepository
import app.features.notifications.InMemoryNotificationsRepository
import app.features.notifications.NotificationsRepository
import app.features.notifications.SystemNotificationScheduler
import app.features.settings.DataStoreSettingsRepository
import app.features.settings.InMemorySettingsRepository
import app.features.settings.SettingsRepository

private val Context.settingsDataStore by preferencesDataStore(name = "settings")
internal val Context.notificationsDataStore by preferencesDataStore(name = "notifications")
private val Context.arenaDataStore by preferencesDataStore(name = "arena")
private val Context.benchmarksDataStore by preferencesDataStore(name = "benchmarks")

class AppContainer(
    val settingsRepository: SettingsRepository,
    val notificationsRepository: NotificationsRepository,
    val arenaRepository: ArenaRepository,
    val benchmarksRepository: BenchmarksRepository,
) {
    companion object {
        fun live(context: Context): AppContainer {
            val notifications = DataStoreNotificationsRepository(context.applicationContext.notificationsDataStore)
            notifications.scheduler = SystemNotificationScheduler(context.applicationContext)
            LogicSdk.configureLive(context)
            LogicRealtime.start()
            return AppContainer(
                settingsRepository = DataStoreSettingsRepository(context.applicationContext.settingsDataStore),
                notificationsRepository = notifications,
                arenaRepository = DataStoreArenaRepository(context.applicationContext.arenaDataStore),
                benchmarksRepository = DataStoreBenchmarksRepository(context.applicationContext.benchmarksDataStore),
            )
        }

        fun preview(): AppContainer {
            LogicSdk.configurePreview()
            return AppContainer(
                settingsRepository = InMemorySettingsRepository(),
                notificationsRepository = InMemoryNotificationsRepository(),
                arenaRepository = InMemoryArenaRepository(),
                benchmarksRepository = InMemoryBenchmarksRepository(),
            )
        }
    }
}

val LocalAppContainer = staticCompositionLocalOf<AppContainer> { error("AppContainer not provided") }
