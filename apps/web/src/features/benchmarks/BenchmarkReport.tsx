import { strings } from '#/generated/strings'

export type BenchmarkReportFields = {
  peakBalls?: number
  finalBalls?: number
  totalCreated?: number
  wallCollisions?: number
  avgFps?: number
  minFps?: number
  maxFps?: number
  avgFrameMs?: number
  p95FrameMs?: number
  p99FrameMs?: number
  avgSimMs?: number
  runtimeMs?: number
  memory?: string
  platform?: string
  seed?: number
  backend?: string
  device?: string
  os?: string
  engineVersion?: string
}

export function parseReport(raw: string): BenchmarkReportFields | null {
  if (!raw) return null
  try {
    const value = JSON.parse(raw) as unknown
    if (!value || typeof value !== 'object' || Array.isArray(value)) return null
    return value as BenchmarkReportFields
  } catch {
    return null
  }
}

export function parseHistory(raw: string): { id: string; preset: string; initialBalls: number }[] {
  try {
    const value = JSON.parse(raw) as unknown
    return Array.isArray(value) ? (value as { id: string; preset: string; initialBalls: number }[]) : []
  } catch {
    return []
  }
}

export function presetLabel(id: string): string {
  switch (id) {
    case 'light':
      return strings.benchmarksLight
    case 'medium':
      return strings.benchmarksMedium
    case 'heavy':
      return strings.benchmarksHeavy
    case 'extreme':
      return strings.benchmarksExtreme
    case 'stress':
      return strings.benchmarksStress
    default:
      return strings.benchmarksCustom
  }
}

function memoryText(label: string): string {
  if (label === 'unavailable') return strings.arenaMemoryUnavailable
  if (label.startsWith('estimate:')) return `${strings.arenaMemoryEstimate} ${label.slice(9)}`
  return label
}

function ReportField({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-md">
      <span className="min-w-0 break-words text-caption text-on-surface-variant">{label}</span>
      <span className="shrink-0">{value}</span>
    </div>
  )
}

/** Labeled latest-run fields. Empty history uses the empty-state copy. */
export function BenchmarkReport({ reportJson }: { reportJson: string }) {
  const report = parseReport(reportJson)
  if (!report) {
    return (
      <div data-testid="benchmarks.report">
        <p>{strings.benchmarksEmpty}</p>
      </div>
    )
  }
  return (
    <div data-testid="benchmarks.report">
      {report.peakBalls != null ? <ReportField label={strings.benchmarksPeakBalls} value={String(report.peakBalls)} /> : null}
      {report.finalBalls != null ? <ReportField label={strings.benchmarksFinalBalls} value={String(report.finalBalls)} /> : null}
      {report.totalCreated != null ? <ReportField label={strings.arenaTotalCreated} value={String(report.totalCreated)} /> : null}
      {report.wallCollisions != null ? <ReportField label={strings.arenaWallCollisions} value={String(report.wallCollisions)} /> : null}
      {report.avgFps != null ? <ReportField label={strings.arenaFps} value={report.avgFps.toFixed(1)} /> : null}
      {report.minFps != null ? <ReportField label={strings.arenaMinFps} value={report.minFps.toFixed(1)} /> : null}
      {report.maxFps != null ? <ReportField label={strings.arenaMaxFps} value={report.maxFps.toFixed(1)} /> : null}
      {report.avgFrameMs != null ? <ReportField label={strings.arenaAvgFrame} value={report.avgFrameMs.toFixed(2)} /> : null}
      {report.p95FrameMs != null ? <ReportField label={strings.arenaP95Frame} value={report.p95FrameMs.toFixed(2)} /> : null}
      {report.p99FrameMs != null ? <ReportField label={strings.benchmarksP99Frame} value={report.p99FrameMs.toFixed(2)} /> : null}
      {report.avgSimMs != null ? <ReportField label={strings.benchmarksAvgSim} value={report.avgSimMs.toFixed(2)} /> : null}
      {report.runtimeMs != null ? <ReportField label={strings.arenaRuntime} value={String(Math.round(report.runtimeMs))} /> : null}
      {report.memory != null ? <ReportField label={strings.arenaMemory} value={memoryText(report.memory)} /> : null}
      {report.platform != null ? <ReportField label={strings.benchmarksPlatform} value={report.platform} /> : null}
      {report.device != null ? <ReportField label={strings.benchmarksDevice} value={report.device} /> : null}
      {report.os != null ? <ReportField label={strings.benchmarksOs} value={report.os} /> : null}
      {report.backend != null ? <ReportField label={strings.benchmarksBackend} value={report.backend} /> : null}
      {report.engineVersion != null ? <ReportField label={strings.benchmarksEngine} value={report.engineVersion} /> : null}
      {report.seed != null ? <ReportField label={strings.arenaSeed} value={String(report.seed)} /> : null}
    </div>
  )
}
