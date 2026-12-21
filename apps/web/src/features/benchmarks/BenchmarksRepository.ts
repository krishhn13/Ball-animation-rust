import type { BenchmarksRepository } from '#/features/benchmarks/benchmarksViewModel'
import { BallAnimationRuntime } from '#/core/animation/BallAnimationRuntime'

export const BENCHMARKS_HISTORY_KEY = 'benchmarks.history'

type KeyValueStorage = Pick<Storage, 'getItem' | 'setItem'>

export class LocalStorageBenchmarksRepository implements BenchmarksRepository {
  readonly runtime = new BallAnimationRuntime()
  constructor(private readonly storage: KeyValueStorage | undefined) {}

  async getStoredHistory(): Promise<string | null> {
    return this.storage?.getItem(BENCHMARKS_HISTORY_KEY) ?? null
  }

  async persistHistory(json: string): Promise<void> {
    this.storage?.setItem(BENCHMARKS_HISTORY_KEY, json)
  }

  async presentFrame(packed: string): Promise<void> {
    this.runtime.present(decodePacked(packed))
  }
}

export class InMemoryBenchmarksRepository implements BenchmarksRepository {
  readonly runtime = new BallAnimationRuntime()
  constructor(private stored: string | null = null) {}

  async getStoredHistory(): Promise<string | null> {
    return this.stored
  }

  async persistHistory(json: string): Promise<void> {
    this.stored = json
  }

  async presentFrame(packed: string): Promise<void> {
    this.runtime.present(decodePacked(packed))
  }
}

function decodePacked(packed: string): number[] {
  try {
    const value = JSON.parse(packed) as unknown
    return Array.isArray(value) ? value.map(Number) : []
  } catch {
    return []
  }
}
