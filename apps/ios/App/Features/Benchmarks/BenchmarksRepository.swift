import Foundation
import Observation

enum BenchmarksStorage {
    static let historyKey = "benchmarks.history"
}

@Observable
final class UserDefaultsBenchmarksRepository: BenchmarksRepository {
    private(set) var storedHistory: String?
    @ObservationIgnored private let defaults: UserDefaults
    let runtime = BallAnimationRuntime()

    init(defaults: UserDefaults) {
        self.defaults = defaults
        storedHistory = defaults.string(forKey: BenchmarksStorage.historyKey)
    }

    func persistHistory(json: String) {
        storedHistory = json
        defaults.set(json, forKey: BenchmarksStorage.historyKey)
    }

    func presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }
}

@Observable
final class InMemoryBenchmarksRepository: BenchmarksRepository {
    private(set) var storedHistory: String?
    let runtime = BallAnimationRuntime()

    init(storedHistory: String? = nil) {
        self.storedHistory = storedHistory
    }

    func persistHistory(json: String) {
        storedHistory = json
    }

    func presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }
}
