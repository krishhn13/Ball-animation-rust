import { useEffect, useRef } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useRouteContext } from '@tanstack/react-router'
import { Page } from '#/core/designsystem/Page'
import { AppCard } from '#/core/designsystem/AppCard'
import { ArenaRenderer } from '#/core/animation/ArenaRenderer'
import { useHydrated } from '#/generated/hydrated'
import { strings } from '#/generated/strings'
import { AppIdentity } from '#/generated/app'
import { arenaStoredConfigQuery, useArenaViewModel } from './arenaViewModel'
import { decodePacked, type InMemoryArenaRepository, type LocalStorageArenaRepository } from './ArenaRepository'
import { useBenchmarksViewModel } from '#/features/benchmarks/benchmarksViewModel'
import { type InMemoryBenchmarksRepository, type LocalStorageBenchmarksRepository } from '#/features/benchmarks/BenchmarksRepository'
import { BenchmarkReport } from '#/features/benchmarks/BenchmarkReport'

const PRESETS = [
  { id: 'light', testId: 'benchmarks.preset.light', label: strings.benchmarksLight, balls: 100 },
  { id: 'medium', testId: 'benchmarks.preset.medium', label: strings.benchmarksMedium, balls: 500 },
  { id: 'heavy', testId: 'benchmarks.preset.heavy', label: strings.benchmarksHeavy, balls: 1000 },
  { id: 'extreme', testId: 'benchmarks.preset.extreme', label: strings.benchmarksExtreme, balls: 5000 },
  { id: 'stress', testId: 'benchmarks.preset.stress', label: strings.benchmarksStress, balls: 10000 },
] as const

const primaryButtonClass =
  'bg-primary text-on-primary px-lg py-sm min-h-touch-target rounded-lg shrink-0 whitespace-nowrap'
const secondaryButtonClass =
  'bg-surface text-on-surface border border-outline px-lg py-sm min-h-touch-target rounded-lg shrink-0 whitespace-nowrap'

export function ArenaScreen() {
  const vm = useArenaViewModel()
  const benchmarks = useBenchmarksViewModel()
  const { container } = useRouteContext({ from: '__root__' })
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const runtime = (container.arenaRepository as LocalStorageArenaRepository | InMemoryArenaRepository).runtime
  const benchRuntime = (container.benchmarksRepository as LocalStorageBenchmarksRepository | InMemoryBenchmarksRepository).runtime
  const vmRef = useRef(vm)
  vmRef.current = vm
  const benchRef = useRef(benchmarks)
  benchRef.current = benchmarks
  const hydrated = useHydrated()
  const storedConfigQuery = useQuery(arenaStoredConfigQuery(container.arenaRepository))
  const vmReady = hydrated && storedConfigQuery.isSuccess
  const vmReadyRef = useRef(vmReady)
  vmReadyRef.current = vmReady
  const benchTickBusy = useRef(false)

  useEffect(() => {
    if (!vmReady) return
    void vmRef.current.arenaTick(0, 16)
  }, [vmReady, runtime])

  useEffect(() => {
    if (typeof navigator === 'undefined') return
    void benchRef.current.benchmarksSetHost('web', navigator.userAgent, navigator.platform, 'webgl', AppIdentity.version)
  }, [benchmarks.history, benchmarks.status])

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const renderer = new ArenaRenderer(canvas)
    let last = performance.now()
    let frame = 0
    const loop = (now: number) => {
      const dt = now - last
      last = now
      const benchRunning = benchRef.current.status === 'running'
      if (benchRunning) {
        if (!benchTickBusy.current) {
          benchTickBusy.current = true
          void benchRef.current.benchmarksTick(dt, dt).finally(() => {
            benchTickBusy.current = false
          })
        }
        renderer.draw(benchRuntime)
      } else {
        if (vmRef.current.status === 'running') void vmRef.current.arenaTick(dt, dt)
        else if (vmReadyRef.current && runtime.current.balls.length === 0) void vmRef.current.arenaTick(0, 16)
        renderer.draw(runtime)
      }
      frame = requestAnimationFrame(loop)
    }
    frame = requestAnimationFrame(loop)
    const onHide = () => {
      if (document.hidden) {
        void vmRef.current.arenaBackground()
        void benchRef.current.benchmarksBackground()
      }
    }
    document.addEventListener('visibilitychange', onHide)
    return () => {
      cancelAnimationFrame(frame)
      document.removeEventListener('visibilitychange', onHide)
      void vmRef.current.arenaBackground()
      void benchRef.current.benchmarksBackground()
    }
  }, [runtime, benchRuntime])

  const memory =
    vm.memoryLabel === 'unavailable'
      ? strings.arenaMemoryUnavailable
      : vm.memoryLabel.startsWith('estimate:')
        ? `${strings.arenaMemoryEstimate} ${vm.memoryLabel.slice(9)}`
        : vm.memoryLabel

  const benchRunning = benchmarks.status === 'running'

  return (
    <Page width="full">
      <h1 className="text-headline">{strings.navHome}</h1>
      <div className="flex flex-wrap gap-sm">
        <button
          type="button"
          data-testid="arena.start"
          className={primaryButtonClass}
          disabled={benchRunning}
          onClick={() => {
            if (benchRef.current.status === 'running') return
            void vm.arenaStart()
          }}
        >
          {strings.arenaStart}
        </button>
        <button type="button" data-testid="arena.pause" className={secondaryButtonClass} onClick={() => void vm.arenaPause()}>
          {strings.arenaPause}
        </button>
        <button type="button" data-testid="arena.resume" className={secondaryButtonClass} onClick={() => void vm.arenaResume()}>
          {strings.arenaResume}
        </button>
        <button type="button" data-testid="arena.reset" className={secondaryButtonClass} onClick={() => void vm.arenaReset()}>
          {strings.arenaReset}
        </button>
      </div>
      <div className="grid gap-lg md:grid-cols-[2fr_1fr]">
        <canvas
          ref={canvasRef}
          data-testid="arena.playfield"
          aria-label={strings.arenaPlayfield}
          className="h-80 w-full rounded-lg bg-arena"
        />
        <AppCard>
          <h2 className="text-title">{strings.arenaControls}</h2>
          <NumberField label={strings.arenaInitialBalls} testId="arena.initialBalls" value={vm.initialBalls} onChange={(value) => void vm.arenaSetInitialBalls(value)} />
          <NumberField label={strings.arenaBallSpeed} testId="arena.ballSpeed" value={vm.ballSpeed} onChange={(value) => void vm.arenaSetBallSpeed(value)} />
          <NumberField label={strings.arenaBallRadius} testId="arena.ballRadius" value={vm.ballRadius} onChange={(value) => void vm.arenaSetBallRadius(value)} />
          <NumberField label={strings.arenaMaxBalls} testId="arena.maxBalls" value={vm.maxBalls} onChange={(value) => void vm.arenaSetMaxBalls(value)} />
          <NumberField label={strings.arenaDuplication} testId="arena.duplication" value={vm.duplication} onChange={(value) => void vm.arenaSetDuplication(value)} />
          <NumberField label={strings.arenaSeed} testId="arena.seed" value={Number(vm.seed)} onChange={(value) => void vm.arenaSetSeed(BigInt(value))} />
          <Toggle label={strings.arenaTrails} testId="arena.trails" checked={vm.trails} onChange={(value) => void vm.arenaSetTrails(value)} />
          <Toggle label={strings.arenaGlow} testId="arena.glow" checked={vm.glow} onChange={(value) => void vm.arenaSetGlow(value)} />
          <Toggle label={strings.arenaBallCollisions} testId="arena.ballCollisions" checked={vm.ballCollisions} onChange={(value) => void vm.arenaSetBallCollisions(value)} />
          <Toggle label={strings.arenaWallDuplication} testId="arena.wallDuplication" checked={vm.wallDuplication} onChange={(value) => void vm.arenaSetWallDuplication(value)} />
          {vm.configError ? (
            <p data-testid="arena.error" className="text-error">
              {strings.arenaErrorConfig}
            </p>
          ) : null}
        </AppCard>
      </div>
      <AppCard>
        <h2 className="text-title">{strings.benchmarksPresets}</h2>
        <div className="flex flex-wrap gap-sm">
          {PRESETS.map((preset) => (
            <button
              key={preset.id}
              type="button"
              data-testid={preset.testId}
              className={`${secondaryButtonClass} inline-flex items-center gap-sm`}
              onClick={() => void benchmarks.benchmarksSelectPreset(preset.id)}
            >
              <span>{preset.label}</span>
              <span>{preset.balls}</span>
            </button>
          ))}
        </div>
        <label className="mt-md flex items-center justify-between gap-md">
          <span>{strings.benchmarksDuration}</span>
          <input
            data-testid="benchmarks.duration"
            className="min-h-touch-target w-24 rounded-md border border-outline px-sm"
            type="number"
            value={benchmarks.durationS}
            onChange={(event) => void benchmarks.benchmarksSetDuration(Number(event.target.value))}
          />
        </label>
        {benchmarks.configError ? <p className="text-error">{strings.arenaErrorConfig}</p> : null}
        <div className="mt-md flex flex-wrap gap-sm">
          <button
            type="button"
            data-testid="benchmarks.run"
            className={primaryButtonClass}
            onClick={() => {
              void (async () => {
                if (vmRef.current.status === 'running') await vmRef.current.arenaPause()
                await benchRef.current.benchmarksStart()
              })()
            }}
          >
            {strings.benchmarksRun}
          </button>
          <button type="button" data-testid="benchmarks.stop" className={secondaryButtonClass} onClick={() => void benchmarks.benchmarksStop()}>
            {strings.benchmarksStop}
          </button>
        </div>
        <div data-testid="benchmarks.progress" className="mt-sm flex justify-between gap-md">
          <span className="text-caption text-on-surface-variant">{strings.benchmarksProgress}</span>
          <span>{Math.round(benchmarks.progress * 100)}</span>
        </div>
      </AppCard>
      <AppCard>
        <h2 className="text-title">{strings.benchmarksReport}</h2>
        <BenchmarkReport reportJson={benchmarks.reportJson} />
      </AppCard>
      <AppCard>
        <h2 className="text-title">{strings.arenaDashboard}</h2>
        <Metric label={strings.arenaActiveBalls} value={String(vm.activeBalls)} testId="arena.activeBalls" />
        <Metric label={strings.arenaTotalCreated} value={String(vm.totalCreated)} />
        <Metric label={strings.arenaWallCollisions} value={String(vm.wallCollisions)} />
        <Metric label={strings.arenaFps} value={vm.fps.toFixed(1)} testId="arena.fps" />
        <Metric label={strings.arenaAvgFrame} value={vm.avgFrameMs.toFixed(2)} />
        <Metric label={strings.arenaP95Frame} value={vm.p95FrameMs.toFixed(2)} />
        <Metric label={strings.arenaMinFps} value={vm.minFps.toFixed(1)} />
        <Metric label={strings.arenaMaxFps} value={vm.maxFps.toFixed(1)} />
        <Metric label={strings.arenaRuntime} value={String(Math.round(vm.runtimeMs))} testId="arena.runtime" />
        <Metric label={strings.arenaMemory} value={memory} testId="arena.memory" />
      </AppCard>
      <AppCard>
        <h2 className="text-title">{strings.arenaGraphs}</h2>
        <Graph label={strings.arenaFpsGraph} testId="arena.fpsGraph" values={decodePacked(vm.fpsHistory)} />
        <Graph label={strings.arenaBallsGraph} testId="arena.ballsGraph" values={decodePacked(vm.ballsHistory)} />
        <Graph label={strings.arenaFrameGraph} testId="arena.frameGraph" values={decodePacked(vm.frameHistory)} />
      </AppCard>
    </Page>
  )
}

function NumberField({ label, testId, value, onChange }: { label: string; testId: string; value: number; onChange: (value: number) => void }) {
  return (
    <label className="mt-sm flex items-center justify-between gap-md">
      <span className="min-w-0 break-words">{label}</span>
      <input data-testid={testId} className="min-h-touch-target w-24 shrink-0 rounded-md border border-outline bg-surface px-sm" type="number" value={value} onChange={(event) => onChange(Number(event.target.value))} />
    </label>
  )
}

function Toggle({ label, testId, checked, onChange }: { label: string; testId: string; checked: boolean; onChange: (value: boolean) => void }) {
  return (
    <label className="mt-sm flex min-h-touch-target items-center justify-between gap-md">
      <span className="min-w-0 break-words">{label}</span>
      <input data-testid={testId} className="shrink-0" type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
    </label>
  )
}

function Metric({ label, value, testId }: { label: string; value: string; testId?: string }) {
  return (
    <div className="flex justify-between gap-md" data-testid={testId}>
      <span className="min-w-0 break-words text-caption text-on-surface-variant">{label}</span>
      <span className="shrink-0">{value}</span>
    </div>
  )
}

function Graph({ label, testId, values }: { label: string; testId: string; values: number[] }) {
  const latest = values.length > 0 ? values[values.length - 1] : null
  return (
    <div data-testid={testId} className="mt-sm min-w-0">
      <p className="break-words text-caption text-on-surface-variant">{label}</p>
      <Sparkline values={values} />
      {latest != null ? <p className="text-caption">{latest.toFixed(1)}</p> : null}
    </div>
  )
}

function Sparkline({ values }: { values: number[] }) {
  if (values.length === 0) return null
  const min = Math.min(...values)
  const max = Math.max(...values)
  const span = max - min || 1
  const last = Math.max(values.length - 1, 1)
  const points = values
    .map((value, index) => {
      const x = (index / last) * 100
      const y = 28 - ((value - min) / span) * 24
      return `${x},${y}`
    })
    .join(' ')
  return (
    <svg viewBox="0 0 100 32" className="mt-xs h-8 w-full text-primary" aria-hidden>
      <polyline fill="none" stroke="currentColor" strokeWidth="2" points={points} />
    </svg>
  )
}
