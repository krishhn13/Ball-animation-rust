import Foundation
import Observation

enum ArenaStorage {
    static let configKey = "arena.config"
}

@Observable
final class UserDefaultsArenaRepository: ArenaRepository {
    private(set) var storedConfig: String?
    @ObservationIgnored private let defaults: UserDefaults
    let runtime = BallAnimationRuntime()

    init(defaults: UserDefaults) {
        self.defaults = defaults
        storedConfig = defaults.string(forKey: ArenaStorage.configKey)
    }

    func persistConfig(json: String) {
        storedConfig = json
        defaults.set(json, forKey: ArenaStorage.configKey)
    }

    func presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }
}

@Observable
final class InMemoryArenaRepository: ArenaRepository {
    private(set) var storedConfig: String?
    let runtime = BallAnimationRuntime()

    init(storedConfig: String? = nil) {
        self.storedConfig = storedConfig
    }

    func persistConfig(json: String) {
        storedConfig = json
    }

    func presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }
}

func decodePacked(_ packed: String) -> [Double] {
    (try? JSONDecoder().decode([Double].self, from: Data(packed.utf8))) ?? []
}

func decodeHistory(_ raw: String) -> [Double] {
    (try? JSONDecoder().decode([Double].self, from: Data(raw.utf8))) ?? []
}
