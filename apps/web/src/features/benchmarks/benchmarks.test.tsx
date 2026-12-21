// @vitest-environment happy-dom
import { act } from 'react'
import { describe, expect, test } from 'vitest'
import { strings } from '#/generated/strings'
import { renderApp, testContainer } from '#/testing/renderApp'
import { InMemoryBenchmarksRepository } from './BenchmarksRepository'
import {
  BenchmarksStore,
  benchmarksClearHistory,
  benchmarksCompare,
  benchmarksLoad,
  benchmarksSelectLeft,
  benchmarksSelectPreset,
  benchmarksSelectRight,
  benchmarksSetDuration,
  benchmarksSetSeed,
  benchmarksStart,
  benchmarksStop,
  benchmarksTick,
} from '#/generated/logic/logic'

describe('Benchmarks', () => {
  test('AC-benchmarks-1: lists the five presets', async () => {
    const app = await renderApp('/')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.light"]')?.textContent).toContain(strings.benchmarksLight)
    expect(app.element.querySelector('[data-testid="benchmarks.preset.light"]')?.textContent).toContain('100')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.medium"]')?.textContent).toContain('500')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.heavy"]')?.textContent).toContain('1000')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.extreme"]')?.textContent).toContain('5000')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.stress"]')?.textContent).toContain('10000')
    app.unmount()
  })

  test('AC-benchmarks-2: starting Light adds a history row', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    for (let i = 0; i < 220; i += 1) {
      store.dispatch(benchmarksTick(16, 16))
      if (JSON.parse(store.state().history).length > 0) break
    }
    expect(JSON.parse(store.state().history).length).toBe(1)
    store.free()
  })

  test('AC-benchmarks-3: stop ends an active run', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(10))
    store.dispatch(benchmarksStart())
    store.dispatch(benchmarksTick(16, 16))
    store.dispatch(benchmarksStop())
    expect(JSON.parse(store.state().history).length).toBe(1)
    store.free()
  })

  test('AC-benchmarks-4: invalid duration is rejected', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSetDuration(1))
    expect(store.state().configError).toBe(true)
    store.free()
  })

  test('AC-benchmarks-5: history survives a store reload', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    let saved = '[]'
    for (let i = 0; i < 220; i += 1) {
      const effects = store.dispatch(benchmarksTick(16, 16))
      const persist = effects.find((effect) => effect.tag === 'PersistHistory')
      if (persist?.json) saved = persist.json
      if (JSON.parse(store.state().history).length > 0) break
    }
    const restored = new BenchmarksStore(saved)
    expect(JSON.parse(restored.state().history).length).toBe(1)
    store.free()
    restored.free()
  })

  test('AC-benchmarks-6: matching runs compare', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    for (let run = 0; run < 2; run += 1) {
      store.dispatch(benchmarksStart())
      for (let i = 0; i < 220; i += 1) {
        store.dispatch(benchmarksTick(16, 16))
        if (store.state().status === 'idle' && JSON.parse(store.state().history).length === run + 1) break
      }
    }
    store.dispatch(benchmarksSelectLeft(JSON.parse(store.state().history)[1].id))
    store.dispatch(benchmarksSelectRight(JSON.parse(store.state().history)[0].id))
    store.dispatch(benchmarksCompare())
    expect(store.state().comparable).toBe(true)
    store.free()
  })

  test('AC-benchmarks-7: different seeds are not comparable', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    for (let i = 0; i < 220; i += 1) {
      store.dispatch(benchmarksTick(16, 16))
      if (JSON.parse(store.state().history).length === 1 && store.state().status === 'idle') break
    }
    store.dispatch(benchmarksSetSeed(99n))
    store.dispatch(benchmarksStart())
    for (let i = 0; i < 220; i += 1) {
      store.dispatch(benchmarksTick(16, 16))
      if (JSON.parse(store.state().history).length === 2 && store.state().status === 'idle') break
    }
    store.dispatch(benchmarksSelectLeft(JSON.parse(store.state().history)[1].id))
    store.dispatch(benchmarksSelectRight(JSON.parse(store.state().history)[0].id))
    store.dispatch(benchmarksCompare())
    expect(store.state().comparable).toBe(false)
    store.free()
  })

  test('AC-benchmarks-8: clear history removes stored runs', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    for (let i = 0; i < 220; i += 1) {
      store.dispatch(benchmarksTick(16, 16))
      if (JSON.parse(store.state().history).length > 0) break
    }
    store.dispatch(benchmarksClearHistory())
    expect(JSON.parse(store.state().history).length).toBe(0)
    store.free()
  })

  test('AC-benchmarks-9: shows the preset list and the Run control', async () => {
    const app = await renderApp('/')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.light"]')).toBeTruthy()
    expect(app.element.querySelector('[data-testid="benchmarks.run"]')).toBeTruthy()
    app.unmount()
  })

  test('AC-benchmarks-10: empty history shows the empty message', async () => {
    const app = await renderApp('/benchmarks')
    expect(JSON.parse(benchmarksLoad(null).history).length).toBe(0)
    expect(app.element.textContent).toContain(strings.benchmarksEmpty)
    app.unmount()
  })

  test('AC-benchmarks-11: a finished run keeps peak balls and average FPS after reload', async () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('light'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    let saved = '[]'
    for (let i = 0; i < 220; i += 1) {
      const effects = store.dispatch(benchmarksTick(16, 16))
      const persist = effects.find((effect) => effect.tag === 'PersistHistory')
      if (persist?.json) saved = persist.json
      if (JSON.parse(store.state().history).length > 0) break
    }
    expect(store.state().reportJson).toContain('peakBalls')
    expect(store.state().reportJson).toContain('avgFps')
    const restored = new BenchmarksStore(saved)
    expect(restored.state().reportJson).toContain('peakBalls')
    expect(restored.state().reportJson).toContain('avgFps')
    store.free()
    restored.free()

    const container = testContainer({ benchmarksRepository: new InMemoryBenchmarksRepository(saved) })
    const app = await renderApp('/', container)
    await act(async () => {
      for (let i = 0; i < 40; i += 1) {
        const report = app.element.querySelector('[data-testid="benchmarks.report"]')
        if (report && !report.textContent?.includes(strings.benchmarksEmpty)) break
        await new Promise((resolve) => setTimeout(resolve, 25))
      }
    })
    const report = app.element.querySelector('[data-testid="benchmarks.report"]')
    expect(report?.textContent).not.toContain(strings.benchmarksEmpty)
    expect(report?.textContent).toContain(strings.benchmarksPeakBalls)
    expect(report?.textContent).toContain(strings.arenaFps)
    app.unmount()
  })
})
