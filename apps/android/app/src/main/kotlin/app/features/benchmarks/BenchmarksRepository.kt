package app.features.benchmarks

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import app.core.animation.BallAnimationRuntime
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map

const val BENCHMARKS_HISTORY_KEY = "benchmarks.history"

class DataStoreBenchmarksRepository(private val dataStore: DataStore<Preferences>) : BenchmarksRepository {
    val runtime = BallAnimationRuntime()
    override val storedHistory: Flow<String?> = dataStore.data.map { it[historyKey] }

    override suspend fun persistHistory(json: String) {
        dataStore.edit { it[historyKey] = json }
    }

    override suspend fun presentFrame(packed: String) {
        runtime.present(app.features.arena.decodePacked(packed))
    }

    private companion object {
        val historyKey = stringPreferencesKey(BENCHMARKS_HISTORY_KEY)
    }
}

class InMemoryBenchmarksRepository(initial: String? = null) : BenchmarksRepository {
    val runtime = BallAnimationRuntime()
    private val state = MutableStateFlow(initial)
    override val storedHistory: Flow<String?> = state

    override suspend fun persistHistory(json: String) {
        state.value = json
    }

    override suspend fun presentFrame(packed: String) {
        runtime.present(app.features.arena.decodePacked(packed))
    }
}
