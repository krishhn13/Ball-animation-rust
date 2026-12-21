import Foundation
import Testing
@testable import App

@Suite("Benchmarks")
struct BenchmarksTests {
    @Test("AC-benchmarks-1: presets use the expected initial counts")
    func presets() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "light")
        #expect(viewModel.initialBalls == 100)
        viewModel.benchmarksSelectPreset(id: "stress")
        #expect(viewModel.initialBalls == 10_000)
    }

    @Test("AC-benchmarks-2: starting Light adds a history row")
    func lightRun() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if !decodeHistoryRows(viewModel.history).isEmpty { break }
        }
        #expect(decodeHistoryRows(viewModel.history).count == 1)
    }

    @Test("AC-benchmarks-3: stop ends an active run")
    func stopRun() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 10)
        viewModel.benchmarksStart()
        viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
        viewModel.benchmarksStop()
        #expect(decodeHistoryRows(viewModel.history).count == 1)
    }

    @Test("AC-benchmarks-4: invalid duration is rejected")
    func invalidDuration() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSetDuration(seconds: 1)
        #expect(viewModel.configError)
    }

    @Test("AC-benchmarks-10: empty history is empty")
    func emptyHistory() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        #expect(decodeHistoryRows(viewModel.history).isEmpty)
        #expect(Strings.benchmarksEmpty != "benchmarks.empty")
    }

    @Test("AC-benchmarks-5: history survives a store reload")
    func historyReload() {
        let repository = InMemoryBenchmarksRepository()
        let viewModel = BenchmarksViewModel(repository: repository)
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if !decodeHistoryRows(viewModel.history).isEmpty { break }
        }
        let restored = BenchmarksViewModel(repository: InMemoryBenchmarksRepository(storedHistory: repository.storedHistory))
        #expect(decodeHistoryRows(restored.history).count == 1)
    }

    @Test("AC-benchmarks-6: matching runs compare")
    func compareMatch() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        for run in 0..<2 {
            viewModel.benchmarksStart()
            for _ in 0..<220 {
                viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
                if viewModel.status == "idle" && decodeHistoryRows(viewModel.history).count == run + 1 { break }
            }
        }
        viewModel.benchmarksSelectLeft(id: decodeHistoryRows(viewModel.history)[1].id)
        viewModel.benchmarksSelectRight(id: decodeHistoryRows(viewModel.history)[0].id)
        viewModel.benchmarksCompare()
        #expect(viewModel.comparable)
    }

    @Test("AC-benchmarks-7: different seeds are not comparable")
    func compareMismatch() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if decodeHistoryRows(viewModel.history).count == 1 && viewModel.status == "idle" { break }
        }
        viewModel.benchmarksSetSeed(seed: 99)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if decodeHistoryRows(viewModel.history).count == 2 && viewModel.status == "idle" { break }
        }
        viewModel.benchmarksSelectLeft(id: decodeHistoryRows(viewModel.history)[1].id)
        viewModel.benchmarksSelectRight(id: decodeHistoryRows(viewModel.history)[0].id)
        viewModel.benchmarksCompare()
        #expect(!viewModel.comparable)
    }

    @Test("AC-benchmarks-8: clear history removes stored runs")
    func clearHistory() {
        let repository = InMemoryBenchmarksRepository()
        let viewModel = BenchmarksViewModel(repository: repository)
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if !decodeHistoryRows(viewModel.history).isEmpty { break }
        }
        viewModel.benchmarksClearHistory()
        #expect(decodeHistoryRows(viewModel.history).isEmpty)
    }

    @Test("AC-benchmarks-11: latest report keeps peak balls and average FPS after reload")
    func reportSurvivesReload() {
        let repository = InMemoryBenchmarksRepository()
        let viewModel = BenchmarksViewModel(repository: repository)
        viewModel.benchmarksSelectPreset(id: "light")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<220 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if viewModel.status == "idle" && !viewModel.reportJson.isEmpty { break }
        }
        #expect(viewModel.reportJson.contains("peakBalls"))
        #expect(viewModel.reportJson.contains("avgFps"))
        let restored = BenchmarksViewModel(repository: InMemoryBenchmarksRepository(storedHistory: repository.storedHistory))
        #expect(restored.reportJson.contains("peakBalls"))
        #expect(restored.reportJson.contains("avgFps"))
    }
}

private struct HistoryRow: Decodable {
    var id: String
}
private func decodeHistoryRows(_ raw: String) -> [HistoryRow] {
    (try? JSONDecoder().decode([HistoryRow].self, from: Data(raw.utf8))) ?? []
}
