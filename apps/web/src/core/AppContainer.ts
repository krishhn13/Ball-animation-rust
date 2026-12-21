import { configureLiveLogicSdk, startRealtime } from '#/core/LogicSdk'
import { browserNotifications } from '#/features/notifications/BrowserNotifications'
import { LocalNotificationsRepository } from '#/features/notifications/LocalNotificationsRepository'
import type { NotificationsRepository } from '#/features/notifications/NotificationsRepository'
import { LocalStorageSettingsRepository } from '#/features/settings/LocalStorageSettingsRepository'
import type { SettingsRepository } from '#/features/settings/settingsViewModel'
import { LocalStorageArenaRepository } from '#/features/arena/ArenaRepository'
import type { ArenaRepository } from '#/features/arena/arenaViewModel'
import { LocalStorageBenchmarksRepository } from '#/features/benchmarks/BenchmarksRepository'
import type { BenchmarksRepository } from '#/features/benchmarks/benchmarksViewModel'

export interface AppContainer {
  settingsRepository: SettingsRepository
  notificationsRepository: NotificationsRepository
  arenaRepository: ArenaRepository
  benchmarksRepository: BenchmarksRepository
}

export function createAppContainer(): AppContainer {
  configureLiveLogicSdk()
  startRealtime()
  const storage = typeof window === 'undefined' ? undefined : window.localStorage
  const notifications = new LocalNotificationsRepository(storage)
  if (storage) notifications.scheduler = browserNotifications
  return {
    settingsRepository: new LocalStorageSettingsRepository(storage),
    notificationsRepository: notifications,
    arenaRepository: new LocalStorageArenaRepository(storage),
    benchmarksRepository: new LocalStorageBenchmarksRepository(storage),
  }
}
