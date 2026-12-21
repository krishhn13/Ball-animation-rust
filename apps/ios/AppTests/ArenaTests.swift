import Foundation
import SwiftUI
import Testing
import UIKit
@testable import App

@Suite("Arena")
struct ArenaTests {
    @MainActor
    private func renderArena() {
        let host = UIHostingController(
            rootView: NavigationStack { ArenaScreen() }
                .environment(AppContainer.preview())
        )
        host.loadViewIfNeeded()
        host.view.frame = CGRect(x: 0, y: 0, width: 390, height: 844)
        host.view.layoutIfNeeded()
    }

    @Test("AC-arena-1: shows the app name as its title")
    func showsAppName() {
        #expect(!AppIdentity.name.isEmpty)
        renderArena()
    }

    @Test("AC-arena-2: starts idle with the default configuration")
    func startsIdle() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        #expect(viewModel.status == "idle")
        #expect(viewModel.initialBalls == 100)
        #expect(viewModel.activeBalls == 100)
    }

    @Test("AC-arena-3: start runs the simulation")
    func startRuns() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        viewModel.arenaTick(dtMs: 16, frameMs: 16)
        #expect(viewModel.status == "running")
        #expect(viewModel.activeBalls >= 100)
    }

    @Test("AC-arena-4: pause stops simulation time and resume continues")
    func pauseResume() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        viewModel.arenaTick(dtMs: 32, frameMs: 16)
        let runtime = viewModel.runtimeMs
        viewModel.arenaPause()
        viewModel.arenaTick(dtMs: 32, frameMs: 16)
        #expect(viewModel.status == "paused")
        #expect(viewModel.runtimeMs == runtime)
        viewModel.arenaResume()
        viewModel.arenaTick(dtMs: 32, frameMs: 16)
        #expect(viewModel.runtimeMs > runtime)
    }

    @Test("AC-arena-5: reset restores the initial ball count")
    func resetRestores() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        viewModel.arenaTick(dtMs: 200, frameMs: 16)
        viewModel.arenaReset()
        #expect(viewModel.activeBalls == 100)
        #expect(viewModel.wallCollisions == 0)
    }

    @Test("AC-arena-6: invalid maximum is rejected")
    func invalidMax() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaSetMaxBalls(count: 50_000)
        #expect(viewModel.configError)
        #expect(viewModel.maxBalls == 10_000)
    }

    @Test("AC-arena-7: wall duplication increases the ball count")
    func duplication() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        for _ in 0..<180 {
            viewModel.arenaTick(dtMs: 16, frameMs: 16)
        }
        #expect(viewModel.activeBalls > 100)
    }

    @Test("AC-arena-8: dashboard shows active balls, FPS, and runtime")
    func dashboard() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        viewModel.arenaTick(dtMs: 16, frameMs: 16)
        #expect(viewModel.activeBalls >= 100)
        #expect(viewModel.runtimeMs >= 0)
        #expect(Strings.arenaFps != "arena.fps")
    }

    @Test("AC-arena-12: idle snapshot is presented before Start")
    func idleSnapshotBeforeStart() {
        let repository = InMemoryArenaRepository()
        let viewModel = ArenaViewModel(repository: repository)
        #expect(viewModel.status == "idle")
        viewModel.arenaTick(dtMs: 0, frameMs: 16)
        #expect(viewModel.status == "idle")
        #expect(viewModel.activeBalls == 100)
        #expect(repository.runtime.current.balls.count == 100)
        renderArena()
    }

    @Test("AC-arena-13: app name and transport labels stay complete")
    func fullTitleAndTransportLabels() {
        #expect(AppIdentity.name == "Ball Multiplication Arena")
        #expect(!AppIdentity.name.contains("…"))
        #expect(Strings.arenaStart == "Start")
        #expect(Strings.arenaPause == "Pause")
        #expect(Strings.arenaResume == "Resume")
        #expect(Strings.arenaReset == "Reset")
        #expect(Strings.arenaFpsGraph != "arena.fpsGraph")
        #expect(Strings.arenaBallsGraph != "arena.ballsGraph")
        #expect(Strings.arenaFrameGraph != "arena.frameGraph")
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        viewModel.arenaStart()
        var fpsHistory = decodeHistory(viewModel.fpsHistory)
        for _ in 0..<40 {
            if fpsHistory.last != nil { break }
            viewModel.arenaTick(dtMs: 16, frameMs: 16)
            fpsHistory = decodeHistory(viewModel.fpsHistory)
        }
        #expect(fpsHistory.last != nil)
        #expect(viewModel.fpsHistory != Strings.arenaFpsGraph)
        renderArena()
    }

    @Test("AC-arena-16: default Arena load has trails true")
    func defaultTrailsOn() {
        let viewModel = ArenaViewModel(repository: InMemoryArenaRepository())
        #expect(viewModel.trails)
        viewModel.arenaTick(dtMs: 0, frameMs: 16)
        #expect(viewModel.trails)
    }

    @Test("AC-arena-15: starting Stress on Arena writes a 10000-ball history row")
    func stressRunWritesHistory() {
        let viewModel = BenchmarksViewModel(repository: InMemoryBenchmarksRepository())
        viewModel.benchmarksSelectPreset(id: "stress")
        viewModel.benchmarksSetDuration(seconds: 3)
        viewModel.benchmarksStart()
        for _ in 0..<400 {
            viewModel.benchmarksTick(dtMs: 16, frameMs: 16)
            if decodeStressHistory(viewModel.history).contains(where: { $0.preset == "stress" && $0.initialBalls == 10_000 }) {
                break
            }
        }
        #expect(decodeStressHistory(viewModel.history).contains(where: { $0.preset == "stress" && $0.initialBalls == 10_000 }))
    }
}

private struct StressHistoryRow: Decodable {
    var preset: String
    var initialBalls: Int
}

private func decodeStressHistory(_ raw: String) -> [StressHistoryRow] {
    (try? JSONDecoder().decode([StressHistoryRow].self, from: Data(raw.utf8))) ?? []
}
