import { useEffect, useRef, useState } from 'react'
import { Page } from '#/core/designsystem/Page'
import { AppCard } from '#/core/designsystem/AppCard'
import { strings } from '#/generated/strings'
import { useBenchmarksViewModel } from './benchmarksViewModel'
import { BenchmarkReport, parseHistory, presetLabel } from './BenchmarkReport'

const primaryButtonClass =
  'bg-primary text-on-primary px-lg py-sm min-h-touch-target rounded-lg shrink-0 whitespace-nowrap'
const secondaryButtonClass =
  'bg-surface text-on-surface border border-outline px-lg py-sm min-h-touch-target rounded-lg shrink-0 whitespace-nowrap'

export function BenchmarksScreen() {
  const vm = useBenchmarksViewModel()
  const dialogRef = useRef<HTMLDialogElement>(null)
  const [selected, setSelected] = useState<string[]>([])

  const vmRef = useRef(vm)
  vmRef.current = vm

  useEffect(() => {
    const onHide = () => {
      if (document.hidden) void vmRef.current.benchmarksBackground()
    }
    document.addEventListener('visibilitychange', onHide)
    return () => {
      document.removeEventListener('visibilitychange', onHide)
      void vmRef.current.benchmarksBackground()
    }
  }, [])

  const rows = parseHistory(vm.history)

  return (
    <Page width="full">
      <h1 className="text-headline">{strings.benchmarksTitle}</h1>
      <AppCard>
        <h2 className="text-title">{strings.benchmarksReport}</h2>
        <BenchmarkReport reportJson={vm.reportJson} />
      </AppCard>
      <AppCard>
        <h2 className="text-title">{strings.benchmarksHistory}</h2>
        {vm.historyError ? <p className="text-error">{strings.benchmarksErrorHistory}</p> : null}
        {rows.length === 0 ? <p data-testid="benchmarks.empty">{strings.benchmarksEmpty}</p> : null}
        <ul data-testid="benchmarks.history" className="flex flex-col gap-sm">
          {rows.map((row) => (
            <li key={row.id}>
              <button
                type="button"
                className={`${secondaryButtonClass} inline-flex w-full items-center justify-between gap-sm`}
                onClick={() => {
                  const next = [...selected, row.id].slice(-2)
                  setSelected(next)
                  if (next[0]) void vm.benchmarksSelectLeft(next[0])
                  if (next[1]) void vm.benchmarksSelectRight(next[1])
                }}
              >
                <span className="min-w-0 break-words">{presetLabel(row.preset)}</span>
                <span className="shrink-0">{row.initialBalls}</span>
              </button>
            </li>
          ))}
        </ul>
        <div className="mt-md flex flex-wrap gap-sm">
          <button type="button" data-testid="benchmarks.compare" className={primaryButtonClass} onClick={() => void vm.benchmarksCompare()}>
            {strings.benchmarksCompare}
          </button>
          <button type="button" data-testid="benchmarks.clear" className={secondaryButtonClass} onClick={() => dialogRef.current?.showModal()}>
            {strings.benchmarksClear}
          </button>
        </div>
        {!vm.comparable && vm.compareLeft && vm.compareRight ? (
          <p data-testid="benchmarks.notComparable" className="mt-sm break-words">
            {strings.benchmarksNotComparable}
          </p>
        ) : null}
        {vm.comparable ? (
          <div className="mt-sm flex flex-col gap-sm">
            <div className="flex justify-between gap-md">
              <span className="min-w-0 break-words text-caption text-on-surface-variant">{strings.arenaFps}</span>
              <span className="shrink-0">{vm.fpsDelta}</span>
            </div>
            <div className="flex justify-between gap-md">
              <span className="min-w-0 break-words text-caption text-on-surface-variant">{strings.arenaP95Frame}</span>
              <span className="shrink-0">{vm.p95Delta}</span>
            </div>
          </div>
        ) : null}
        <dialog ref={dialogRef} className="rounded-lg bg-surface p-lg text-on-surface">
          <p className="break-words">{strings.benchmarksClearConfirm}</p>
          <div className="mt-md flex flex-wrap gap-sm">
            <button
              type="button"
              data-testid="benchmarks.clearConfirm"
              className={primaryButtonClass}
              onClick={() => {
                void vm.benchmarksClearHistory()
                dialogRef.current?.close()
              }}
            >
              {strings.benchmarksClear}
            </button>
            <button type="button" className={secondaryButtonClass} onClick={() => dialogRef.current?.close()}>
              {strings.benchmarksClearCancel}
            </button>
          </div>
        </dialog>
      </AppCard>
    </Page>
  )
}
