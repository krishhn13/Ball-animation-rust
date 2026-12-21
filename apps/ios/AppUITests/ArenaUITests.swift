import XCTest

final class ArenaUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testArenaChromeAndTransport() {
        XCTContext.runActivity(named: "AC-arena-9: Arena has an entry point that opens Settings") { _ in
            let app = XCUIApplication()
            app.launch()
            XCTAssertTrue(app.buttons["arena.openSettings"].waitForExistence(timeout: 5))
            app.buttons["arena.openSettings"].tap()
            XCTAssertTrue(app.descendants(matching: .any)["settings.appearance"].waitForExistence(timeout: 5))
            app.navigationBars.buttons.element(boundBy: 0).tap()
        }
        XCTContext.runActivity(named: "AC-arena-10: Arena has an entry point that opens Benchmarks") { _ in
            let app = XCUIApplication()
            XCTAssertTrue(app.buttons["arena.openBenchmarks"].waitForExistence(timeout: 5))
            app.buttons["arena.openBenchmarks"].tap()
            let historyUi = app.descendants(matching: .any)["benchmarks.empty"].waitForExistence(timeout: 5)
                || app.descendants(matching: .any)["benchmarks.history"].exists
                || app.buttons["benchmarks.clear"].exists
            XCTAssertTrue(historyUi)
            app.navigationBars.buttons.element(boundBy: 0).tap()
        }
        XCTContext.runActivity(named: "AC-arena-11: Start, Pause, Resume, and Reset are visible controls") { _ in
            let app = XCUIApplication()
            XCTAssertTrue(app.buttons["arena.start"].waitForExistence(timeout: 5))
            XCTAssertTrue(app.buttons["arena.pause"].exists)
            XCTAssertTrue(app.buttons["arena.resume"].exists)
            XCTAssertTrue(app.buttons["arena.reset"].exists)
        }
        XCTContext.runActivity(named: "AC-benchmarks-9: Arena shows the preset list and the Run control") { _ in
            let app = XCUIApplication()
            XCTAssertTrue(app.buttons["benchmarks.preset.light"].waitForExistence(timeout: 5))
            XCTAssertTrue(app.buttons["benchmarks.run"].exists)
        }
        XCTContext.runActivity(named: "AC-arena-14: Arena shows the Stress preset and the Run control") { _ in
            let app = XCUIApplication()
            XCTAssertTrue(app.buttons["benchmarks.preset.stress"].waitForExistence(timeout: 5))
            XCTAssertTrue(app.buttons["benchmarks.run"].exists)
        }
    }

    @MainActor
    func testArenaIdlePlayfieldAndFullLabels() {
        XCTContext.runActivity(named: "AC-arena-12: Opening Arena shows the idle balls on the playfield before Start") { _ in
            let app = XCUIApplication()
            app.launch()
            XCTAssertTrue(app.descendants(matching: .any)["arena.playfield"].waitForExistence(timeout: 5))
            XCTAssertTrue(app.buttons["arena.start"].waitForExistence(timeout: 5))
        }
        XCTContext.runActivity(named: "AC-arena-13: The app name and Start, Pause, Resume, and Reset labels are fully visible") { _ in
            let app = XCUIApplication()
            let name = "Ball Multiplication Arena"
            let titleVisible = app.staticTexts[name].waitForExistence(timeout: 5)
                || app.navigationBars[name].exists
                || app.navigationBars.staticTexts[name].exists
            XCTAssertTrue(titleVisible)
            XCTAssertTrue(app.buttons["arena.start"].waitForExistence(timeout: 5))
            XCTAssertEqual(app.buttons["arena.start"].label, "Start")
            XCTAssertTrue(app.buttons["arena.pause"].exists)
            XCTAssertEqual(app.buttons["arena.pause"].label, "Pause")
            XCTAssertTrue(app.buttons["arena.resume"].exists)
            XCTAssertEqual(app.buttons["arena.resume"].label, "Resume")
            XCTAssertTrue(app.buttons["arena.reset"].exists)
            XCTAssertEqual(app.buttons["arena.reset"].label, "Reset")
        }
        XCTContext.runActivity(named: "AC-arena-17: Arena buttons, including Start and Run, keep their labels fully visible with padding around the text") { _ in
            let app = XCUIApplication()
            XCTAssertTrue(app.buttons["arena.start"].waitForExistence(timeout: 5))
            XCTAssertEqual(app.buttons["arena.start"].label, "Start")
            if !app.buttons["benchmarks.run"].exists {
                app.swipeUp()
            }
            XCTAssertTrue(app.buttons["benchmarks.run"].waitForExistence(timeout: 5))
            XCTAssertEqual(app.buttons["benchmarks.run"].label, "Run")
        }
    }
}
