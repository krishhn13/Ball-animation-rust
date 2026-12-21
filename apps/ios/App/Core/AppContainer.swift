import Foundation
import Observation

/// The app's dependencies, created once at launch. Screens read it from the environment.
/// Swap an implementation here (for example, a backend-backed repository) without touching screens.
@Observable
final class AppContainer {
    let settingsRepository: any SettingsRepository
    let notificationsRepository: any NotificationsRepository
    let arenaRepository: any ArenaRepository
    let benchmarksRepository: any BenchmarksRepository
    let arenaRuntime: BallAnimationRuntime
    let benchmarksRuntime: BallAnimationRuntime

    init(
        settingsRepository: any SettingsRepository,
        notificationsRepository: any NotificationsRepository,
        arenaRepository: any ArenaRepository,
        benchmarksRepository: any BenchmarksRepository,
        arenaRuntime: BallAnimationRuntime,
        benchmarksRuntime: BallAnimationRuntime
    ) {
        self.settingsRepository = settingsRepository
        self.notificationsRepository = notificationsRepository
        self.arenaRepository = arenaRepository
        self.benchmarksRepository = benchmarksRepository
        self.arenaRuntime = arenaRuntime
        self.benchmarksRuntime = benchmarksRuntime
    }

    static func live() -> AppContainer {
        let defaults = UserDefaults.standard
        let notifications = UserDefaultsNotificationsRepository(defaults: defaults)
        notifications.scheduler = SystemNotificationScheduler.shared
        LogicSdk.configureLive()
        LogicRealtime.start()
        let arena = UserDefaultsArenaRepository(defaults: defaults)
        let benchmarks = UserDefaultsBenchmarksRepository(defaults: defaults)
        return AppContainer(
            settingsRepository: UserDefaultsSettingsRepository(defaults: defaults),
            notificationsRepository: notifications,
            arenaRepository: arena,
            benchmarksRepository: benchmarks,
            arenaRuntime: arena.runtime,
            benchmarksRuntime: benchmarks.runtime
        )
    }

    /// In-memory dependencies, for previews and tests.
    static func preview() -> AppContainer {
        LogicSdk.configurePreview()
        let arena = InMemoryArenaRepository()
        let benchmarks = InMemoryBenchmarksRepository()
        return AppContainer(
            settingsRepository: InMemorySettingsRepository(),
            notificationsRepository: InMemoryNotificationsRepository(),
            arenaRepository: arena,
            benchmarksRepository: benchmarks,
            arenaRuntime: arena.runtime,
            benchmarksRuntime: benchmarks.runtime
        )
    }
}
