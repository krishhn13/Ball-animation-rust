import type { ArenaRepository } from '#/features/arena/arenaViewModel'
import { BallAnimationRuntime } from '#/core/animation/BallAnimationRuntime'

export const ARENA_CONFIG_KEY = 'arena.config'

type KeyValueStorage = Pick<Storage, 'getItem' | 'setItem'>

export class LocalStorageArenaRepository implements ArenaRepository {
  readonly runtime = new BallAnimationRuntime()
  constructor(private readonly storage: KeyValueStorage | undefined) {}

  async getStoredConfig(): Promise<string | null> {
    return this.storage?.getItem(ARENA_CONFIG_KEY) ?? null
  }

  async persistConfig(json: string): Promise<void> {
    this.storage?.setItem(ARENA_CONFIG_KEY, json)
  }

  async presentFrame(packed: string): Promise<void> {
    this.runtime.present(decodePacked(packed))
  }
}

export class InMemoryArenaRepository implements ArenaRepository {
  readonly runtime = new BallAnimationRuntime()
  constructor(private stored: string | null = null) {}

  async getStoredConfig(): Promise<string | null> {
    return this.stored
  }

  async persistConfig(json: string): Promise<void> {
    this.stored = json
  }

  async presentFrame(packed: string): Promise<void> {
    this.runtime.present(decodePacked(packed))
  }
}

export function decodePacked(packed: string): number[] {
  try {
    const value = JSON.parse(packed) as unknown
    return Array.isArray(value) ? value.map(Number) : []
  } catch {
    return []
  }
}
