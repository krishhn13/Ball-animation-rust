package app.features.arena

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import app.core.animation.BallAnimationRuntime
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map

const val ARENA_CONFIG_KEY = "arena.config"

class DataStoreArenaRepository(private val dataStore: DataStore<Preferences>) : ArenaRepository {
    val runtime = BallAnimationRuntime()
    override val storedConfig: Flow<String?> = dataStore.data.map { it[configKey] }

    override suspend fun persistConfig(json: String) {
        dataStore.edit { it[configKey] = json }
    }

    override suspend fun presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }

    private companion object {
        val configKey = stringPreferencesKey(ARENA_CONFIG_KEY)
    }
}

class InMemoryArenaRepository(initial: String? = null) : ArenaRepository {
    val runtime = BallAnimationRuntime()
    private val state = MutableStateFlow(initial)
    override val storedConfig: Flow<String?> = state

    override suspend fun persistConfig(json: String) {
        state.value = json
    }

    override suspend fun presentFrame(packed: String) {
        runtime.present(decodePacked(packed))
    }
}

fun decodePacked(packed: String): List<Double> =
    packed.trim().removePrefix("[").removeSuffix("]").split(',').mapNotNull { it.trim().toDoubleOrNull() }
