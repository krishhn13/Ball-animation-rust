import { createFileRoute } from '@tanstack/react-router'
import { BenchmarksScreen } from '#/features/benchmarks/BenchmarksScreen'
import { AppIdentity } from '#/generated/app'
import { strings } from '#/generated/strings'

export const Route = createFileRoute('/benchmarks')({
  head: () => ({ meta: [{ title: `${strings.benchmarksTitle} · ${AppIdentity.name}` }] }),
  component: BenchmarksScreen,
})
