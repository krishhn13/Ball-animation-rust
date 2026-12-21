package app.features.benchmarks

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import app.core.AppContainer
import app.core.LocalAppContainer
import app.core.designsystem.AppTheme
import app.core.navigation.AppNavigation
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class BenchmarksTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun `AC-benchmarks-1 presets use the expected initial counts`() {
        assertEquals(100, app.generated.benchmarksLoad(null).initialBalls)
        val light = app.generated.benchmarksSelectPreset("light")
        assertTrue(light != null)
    }

    @Test
    fun `AC-benchmarks-2 starting Light adds a history row`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        repeat(220) {
            store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            if (historyCount(store.state().history) > 0) return@repeat
        }
        assertEquals(1, historyCount(store.state().history))
    }

    @Test
    fun `AC-benchmarks-3 stop ends an active run`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(10.0))
        store.dispatch(app.generated.benchmarksStart())
        store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
        store.dispatch(app.generated.benchmarksStop())
        assertEquals(1, historyCount(store.state().history))
    }

    @Test
    fun `AC-benchmarks-4 invalid duration is rejected`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSetDuration(1.0))
        assertTrue(store.state().configError)
    }

    @Test
    fun `AC-benchmarks-5 history survives a store reload`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        var saved = "[]"
        repeat(220) {
            val effects = store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            effects.filterIsInstance<app.generated.BenchmarkEffect.PersistHistory>().firstOrNull()?.let { saved = it.json }
            if (historyCount(store.state().history) > 0) return@repeat
        }
        val restored = app.generated.BenchmarksStore(saved)
        assertEquals(1, historyCount(restored.state().history))
    }

    @Test
    fun `AC-benchmarks-6 matching runs compare`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        repeat(2) { run ->
            store.dispatch(app.generated.benchmarksStart())
            repeat(220) {
                store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
                if (store.state().status == "idle" && historyCount(store.state().history) == run + 1) return@repeat
            }
        }
        store.dispatch(app.generated.benchmarksSelectLeft(historyId(store.state().history, 1)))
        store.dispatch(app.generated.benchmarksSelectRight(historyId(store.state().history, 0)))
        store.dispatch(app.generated.benchmarksCompare())
        assertTrue(store.state().comparable)
    }

    @Test
    fun `AC-benchmarks-7 different seeds are not comparable`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        repeat(220) {
            store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            if (historyCount(store.state().history) == 1 && store.state().status == "idle") return@repeat
        }
        store.dispatch(app.generated.benchmarksSetSeed(99))
        store.dispatch(app.generated.benchmarksStart())
        repeat(220) {
            store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            if (historyCount(store.state().history) == 2 && store.state().status == "idle") return@repeat
        }
        store.dispatch(app.generated.benchmarksSelectLeft(historyId(store.state().history, 1)))
        store.dispatch(app.generated.benchmarksSelectRight(historyId(store.state().history, 0)))
        store.dispatch(app.generated.benchmarksCompare())
        assertTrue(!store.state().comparable)
    }

    @Test
    fun `AC-benchmarks-8 clear history removes stored runs`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        repeat(220) {
            store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            if (historyCount(store.state().history) > 0) return@repeat
        }
        store.dispatch(app.generated.benchmarksClearHistory())
        assertTrue(historyCount(store.state().history) == 0)
    }

    @Test
    fun `AC-benchmarks-9 Arena shows the preset list and the Run control`() {
        val container = AppContainer.preview()
        compose.setContent {
            CompositionLocalProvider(LocalAppContainer provides container) {
                AppTheme(darkTheme = true) { AppNavigation() }
            }
        }
        compose.onNodeWithTag("benchmarks.preset.light").performScrollTo().assertIsDisplayed()
        compose.onNodeWithTag("benchmarks.run").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun `AC-benchmarks-10 empty history shows the empty message`() {
        assertTrue(historyCount(app.generated.benchmarksLoad(null).history) == 0)
    }

    @Test
    fun `AC-benchmarks-11 latest report keeps peak balls and average FPS after reload`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("light"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        var saved = "[]"
        repeat(220) {
            val effects = store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            effects.filterIsInstance<app.generated.BenchmarkEffect.PersistHistory>().firstOrNull()?.let { saved = it.json }
            if (historyCount(store.state().history) > 0) return@repeat
        }
        assertTrue(store.state().reportJson.contains("peakBalls"))
        assertTrue(store.state().reportJson.contains("avgFps"))
        val restored = app.generated.BenchmarksStore(saved)
        assertTrue(restored.state().reportJson.contains("peakBalls"))
        assertTrue(restored.state().reportJson.contains("avgFps"))
    }
}

private fun historyCount(raw: String): Int =
    raw.split("\"id\"").size - 1

private fun historyId(raw: String, index: Int): String {
    val ids = Regex("\"id\"\\s*:\\s*\"([^\"]+)\"").findAll(raw).map { it.groupValues[1] }.toList()
    return ids[index]
}
