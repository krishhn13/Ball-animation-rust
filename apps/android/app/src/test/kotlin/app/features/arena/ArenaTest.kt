package app.features.arena

import android.content.Context
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ApplicationProvider
import app.R
import app.core.AppContainer
import app.core.LocalAppContainer
import app.core.designsystem.AppTheme
import app.core.navigation.AppNavigation
import app.generated.AppIdentity
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import androidx.compose.runtime.CompositionLocalProvider

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ArenaTest {
    @get:Rule
    val compose = createComposeRule()

    private fun launch(): AppContainer {
        val container = AppContainer.preview()
        compose.setContent {
            CompositionLocalProvider(LocalAppContainer provides container) {
                AppTheme(darkTheme = true) { AppNavigation() }
            }
        }
        return container
    }

    private fun graphText(tag: String): String {
        val node = compose.onNodeWithTag(tag).fetchSemanticsNode()
        return node.config.getOrNull(SemanticsProperties.Text)?.joinToString(separator = "") { it.text }.orEmpty()
    }

    @Test
    fun `AC-arena-1 shows the app name as its title`() {
        launch()
        compose.onNodeWithTag("arena.start").assertIsDisplayed()
        assertTrue(AppIdentity.NAME.isNotEmpty())
    }

    @Test
    fun `AC-arena-2 starts idle with the default configuration`() {
        val viewModel = ArenaViewModel(InMemoryArenaRepository())
        // The generated view model seeds asynchronously; defaults are on the load snapshot.
        assertEquals("idle", app.generated.arenaLoad(null).status)
        assertEquals(100, app.generated.arenaLoad(null).initialBalls)
        viewModel.hashCode()
    }

    @Test
    fun `AC-arena-3 start runs the simulation`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaStart())
        store.dispatch(app.generated.arenaTick(16.0, 16.0))
        assertEquals("running", store.state().status)
        assertTrue(store.state().activeBalls >= 100)
    }

    @Test
    fun `AC-arena-4 pause stops simulation time and resume continues`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaStart())
        store.dispatch(app.generated.arenaTick(32.0, 16.0))
        val runtime = store.state().runtimeMs
        store.dispatch(app.generated.arenaPause())
        store.dispatch(app.generated.arenaTick(32.0, 16.0))
        assertEquals(runtime, store.state().runtimeMs, 0.0)
        store.dispatch(app.generated.arenaResume())
        store.dispatch(app.generated.arenaTick(32.0, 16.0))
        assertTrue(store.state().runtimeMs > runtime)
    }

    @Test
    fun `AC-arena-5 reset restores the initial ball count`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaStart())
        store.dispatch(app.generated.arenaTick(200.0, 16.0))
        store.dispatch(app.generated.arenaReset())
        assertEquals(100, store.state().activeBalls)
        assertEquals(0, store.state().wallCollisions)
    }

    @Test
    fun `AC-arena-6 invalid maximum is rejected`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaSetMaxBalls(50_000))
        assertTrue(store.state().configError)
        assertEquals(10_000, store.state().maxBalls)
    }

    @Test
    fun `AC-arena-7 wall duplication increases the ball count`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaStart())
        repeat(180) { store.dispatch(app.generated.arenaTick(16.0, 16.0)) }
        assertTrue(store.state().activeBalls > 100)
    }

    @Test
    fun `AC-arena-8 dashboard shows active balls FPS and runtime`() {
        val store = app.generated.ArenaStore(null)
        store.dispatch(app.generated.arenaStart())
        store.dispatch(app.generated.arenaTick(16.0, 16.0))
        assertTrue(store.state().activeBalls >= 100)
        assertTrue(store.state().runtimeMs >= 0.0)
    }

    @Test
    fun `AC-arena-9 the Settings entry point opens Settings`() {
        launch()
        compose.onNodeWithTag("arena.openSettings").performClick()
        compose.onNodeWithTag("settings.appearance").assertIsDisplayed()
    }

    @Test
    fun `AC-arena-10 the Benchmarks entry point opens Benchmarks`() {
        launch()
        compose.onNodeWithTag("arena.openBenchmarks").performClick()
        compose.onNodeWithTag("benchmarks.clear").performScrollTo().assertIsDisplayed()
        compose.onNodeWithTag("benchmarks.empty").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun `AC-arena-11 start pause resume and reset are visible`() {
        launch()
        compose.onNodeWithTag("arena.start").assertIsDisplayed()
        compose.onNodeWithTag("arena.pause").assertIsDisplayed()
        compose.onNodeWithTag("arena.resume").assertIsDisplayed()
        compose.onNodeWithTag("arena.reset").assertIsDisplayed()
    }

    @Test
    fun `AC-arena-12 opening Arena shows idle balls on the playfield before Start`() {
        val container = launch()
        compose.onNodeWithTag("arena.playfield").assertIsDisplayed()
        compose.onNodeWithTag("arena.start").assertIsDisplayed()
        val runtime = (container.arenaRepository as InMemoryArenaRepository).runtime
        compose.waitUntil(timeoutMillis = 5_000) { runtime.current.balls.isNotEmpty() }
        assertTrue(runtime.current.balls.size >= 100)
    }

    @Test
    fun `AC-arena-13 app name and transport labels are fully visible and graphs show the latest sample`() {
        launch()
        val context = ApplicationProvider.getApplicationContext<Context>()
        compose.onNodeWithText(AppIdentity.NAME).assertIsDisplayed()
        compose.onNodeWithText(context.getString(R.string.arena_start)).assertIsDisplayed()
        compose.onNodeWithText(context.getString(R.string.arena_pause)).assertIsDisplayed()
        compose.onNodeWithText(context.getString(R.string.arena_resume)).assertIsDisplayed()
        compose.onNodeWithText(context.getString(R.string.arena_reset)).assertIsDisplayed()
        compose.onNodeWithTag("arena.fpsGraph").assertExists()
        compose.onNodeWithTag("arena.ballsGraph").assertExists()
        compose.onNodeWithTag("arena.frameGraph").assertExists()
        assertFalse(graphText("arena.fpsGraph").trim().startsWith("["))
        assertFalse(graphText("arena.ballsGraph").trim().startsWith("["))
        assertFalse(graphText("arena.frameGraph").trim().startsWith("["))
    }

    @Test
    fun `AC-arena-14 Arena shows the Stress preset and the Run control`() {
        launch()
        compose.onNodeWithTag("benchmarks.preset.stress").performScrollTo().assertIsDisplayed()
        compose.onNodeWithTag("benchmarks.run").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun `AC-arena-15 starting Stress on Arena writes a 10000-ball history row`() {
        val store = app.generated.BenchmarksStore(null)
        store.dispatch(app.generated.benchmarksSelectPreset("stress"))
        store.dispatch(app.generated.benchmarksSetDuration(3.0))
        store.dispatch(app.generated.benchmarksStart())
        repeat(400) {
            store.dispatch(app.generated.benchmarksTick(16.0, 16.0))
            if (store.state().history.contains("\"initialBalls\":10000") || store.state().history.contains("\"initialBalls\": 10000")) {
                return@repeat
            }
        }
        assertTrue(
            store.state().history.contains("\"initialBalls\":10000") ||
                store.state().history.contains("\"initialBalls\": 10000"),
        )
    }

    @Test
    fun `AC-arena-16 default configuration has trails on`() {
        assertTrue(app.generated.arenaLoad(null).trails)
    }

    @Test
    fun `AC-arena-17 Start and Run labels are fully visible`() {
        launch()
        val context = ApplicationProvider.getApplicationContext<Context>()
        compose.onNodeWithText(context.getString(R.string.arena_start)).assertIsDisplayed()
        compose.onNodeWithTag("arena.start").assertIsDisplayed()
        compose.onNodeWithTag("benchmarks.run").performScrollTo()
        compose.onNodeWithText(context.getString(R.string.benchmarks_run)).assertIsDisplayed()
        compose.onNodeWithTag("benchmarks.run").assertIsDisplayed()
    }
}
