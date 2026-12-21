// @vitest-environment happy-dom
import { act } from 'react'
import { describe, expect, test } from 'vitest'
import { AppIdentity } from '#/generated/app'
import { strings } from '#/generated/strings'
import { click, renderApp, testContainer } from '#/testing/renderApp'
import { InMemoryArenaRepository } from './ArenaRepository'
import { arenaLoad, ArenaStore, arenaSetMaxBalls, arenaStart, arenaTick, arenaPause, arenaResume, arenaReset, BenchmarksStore, benchmarksSelectPreset, benchmarksSetDuration, benchmarksStart, benchmarksTick } from '#/generated/logic/logic'

describe('Arena', () => {
  test('AC-arena-1: shows the app name as its title', async () => {
    const app = await renderApp('/')
    const title = app.element.querySelector('header a.text-title')
    expect(title?.textContent).toBe(AppIdentity.name)
    app.unmount()
  })

  test('AC-arena-2: starts idle with the default configuration', () => {
    const state = arenaLoad(null)
    expect(state.status).toBe('idle')
    expect(state.initialBalls).toBe(100)
  })

  test('AC-arena-3: start runs the simulation', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaStart())
    store.dispatch(arenaTick(16, 16))
    expect(store.state().status).toBe('running')
    expect(store.state().activeBalls).toBeGreaterThanOrEqual(100)
    store.free()
  })

  test('AC-arena-4: pause stops simulation time and resume continues', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaStart())
    store.dispatch(arenaTick(32, 16))
    const runtime = store.state().runtimeMs
    store.dispatch(arenaPause())
    store.dispatch(arenaTick(32, 16))
    expect(store.state().runtimeMs).toBe(runtime)
    store.dispatch(arenaResume())
    store.dispatch(arenaTick(32, 16))
    expect(store.state().runtimeMs).toBeGreaterThan(runtime)
    store.free()
  })

  test('AC-arena-5: reset restores the initial ball count', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaStart())
    store.dispatch(arenaTick(200, 16))
    store.dispatch(arenaReset())
    expect(store.state().activeBalls).toBe(100)
    expect(store.state().wallCollisions).toBe(0)
    store.free()
  })

  test('AC-arena-6: invalid maximum is rejected', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaSetMaxBalls(50000))
    expect(store.state().configError).toBe(true)
    expect(store.state().maxBalls).toBe(10000)
    store.free()
  })

  test('AC-arena-7: wall duplication increases the ball count', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaStart())
    for (let i = 0; i < 180; i += 1) store.dispatch(arenaTick(16, 16))
    expect(store.state().activeBalls).toBeGreaterThan(100)
    store.free()
  })

  test('AC-arena-8: dashboard shows active balls, FPS, and runtime', () => {
    const store = new ArenaStore(null)
    store.dispatch(arenaStart())
    store.dispatch(arenaTick(16, 16))
    expect(store.state().activeBalls).toBeGreaterThanOrEqual(100)
    expect(store.state().runtimeMs).toBeGreaterThanOrEqual(0)
    store.free()
  })

  test('AC-arena-9: the Settings entry point opens Settings', async () => {
    const app = await renderApp('/')
    const entry = app.element.querySelector('[data-testid="arena.openSettings"]')
    expect(entry?.getAttribute('aria-label')).toBe(strings.arenaOpenSettings)
    await click(entry)
    expect(app.router.state.location.pathname).toBe('/settings')
    app.unmount()
  })

  test('AC-arena-10: the Benchmarks entry point opens Benchmarks', async () => {
    const app = await renderApp('/')
    const entry = app.element.querySelector('a[href="/benchmarks"]')
    await click(entry)
    expect(app.router.state.location.pathname).toBe('/benchmarks')
    expect(app.element.querySelector('[data-testid="benchmarks.history"]')).toBeTruthy()
    expect(app.element.textContent).toContain(strings.benchmarksEmpty)
    app.unmount()
  })

  test('AC-arena-11: start pause resume and reset are visible', async () => {
    const app = await renderApp('/')
    expect(app.element.querySelector('[data-testid="arena.start"]')).toBeTruthy()
    expect(app.element.querySelector('[data-testid="arena.pause"]')).toBeTruthy()
    expect(app.element.querySelector('[data-testid="arena.resume"]')).toBeTruthy()
    expect(app.element.querySelector('[data-testid="arena.reset"]')).toBeTruthy()
    app.unmount()
  })

  test('AC-arena-12: opening Arena shows idle balls before Start', async () => {
    const container = testContainer()
    const app = await renderApp('/', container)
    expect(app.element.querySelector('[data-testid="arena.playfield"]')).toBeTruthy()
    const repository = container.arenaRepository as InMemoryArenaRepository
    await act(async () => {
      for (let i = 0; i < 40; i += 1) {
        if (repository.runtime.current.balls.length >= 100) break
        await new Promise((resolve) => setTimeout(resolve, 25))
      }
    })
    expect(repository.runtime.current.balls.length).toBeGreaterThanOrEqual(100)
    app.unmount()
  })

  test('AC-arena-13: app name, transport labels, and graph text stay fully visible', async () => {
    const app = await renderApp('/')
    const title = app.element.querySelector('header a.text-title')
    expect(title?.textContent).toBe(AppIdentity.name)
    expect(app.element.querySelector('[data-testid="arena.start"]')?.textContent).toBe(strings.arenaStart)
    expect(app.element.querySelector('[data-testid="arena.pause"]')?.textContent).toBe(strings.arenaPause)
    expect(app.element.querySelector('[data-testid="arena.resume"]')?.textContent).toBe(strings.arenaResume)
    expect(app.element.querySelector('[data-testid="arena.reset"]')?.textContent).toBe(strings.arenaReset)
    await click(app.element.querySelector('[data-testid="arena.start"]'))
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 400))
    })
    for (const testId of ['arena.fpsGraph', 'arena.ballsGraph', 'arena.frameGraph']) {
      const text = app.element.querySelector(`[data-testid="${testId}"]`)?.textContent ?? ''
      expect(text.length).toBeLessThan(80)
      expect(text.includes('60.0') && text.indexOf('60.0') !== text.lastIndexOf('60.0')).toBe(false)
    }
    app.unmount()
  })

  test('AC-arena-14: Arena shows the Stress preset and the Run control', async () => {
    const app = await renderApp('/')
    expect(app.element.querySelector('[data-testid="benchmarks.preset.stress"]')).toBeTruthy()
    expect(app.element.querySelector('[data-testid="benchmarks.run"]')).toBeTruthy()
    app.unmount()
  })

  test('AC-arena-16: default configuration has trails on', async () => {
    expect(arenaLoad(null).trails).toBe(true)
    const app = await renderApp('/')
    const trails = app.element.querySelector('[data-testid="arena.trails"]') as HTMLInputElement | null
    expect(trails?.checked).toBe(true)
    app.unmount()
  })

  test('AC-arena-17: Start and Run keep their labels fully visible with padding', async () => {
    const app = await renderApp('/')
    const start = app.element.querySelector('[data-testid="arena.start"]')
    const run = app.element.querySelector('[data-testid="benchmarks.run"]')
    expect(start?.textContent).toBe(strings.arenaStart)
    expect(run?.textContent).toBe(strings.benchmarksRun)
    for (const button of [start, run]) {
      expect(button?.className).toContain('px-lg')
      expect(button?.className).toContain('py-sm')
      expect(button?.className).toContain('min-h-touch-target')
      expect(button?.className).toContain('bg-primary')
    }
    app.unmount()
  })

  test('AC-arena-15: starting Stress writes a 10000-ball history row', () => {
    const store = new BenchmarksStore(null)
    store.dispatch(benchmarksSelectPreset('stress'))
    store.dispatch(benchmarksSetDuration(3))
    store.dispatch(benchmarksStart())
    for (let i = 0; i < 8; i += 1) {
      store.dispatch(benchmarksTick(1000, 16))
      if (JSON.parse(store.state().history).length > 0) break
    }
    const history = JSON.parse(store.state().history) as { initialBalls: number }[]
    expect(history[0]?.initialBalls).toBe(10000)
    store.free()
  })
})
