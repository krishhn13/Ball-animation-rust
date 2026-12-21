import Foundation
import SwiftUI

struct BenchmarkReport: Decodable {
    var peakBalls: Int
    var finalBalls: Int
    var totalCreated: Int
    var wallCollisions: Int
    var avgFps: Double
    var minFps: Double
    var maxFps: Double
    var avgFrameMs: Double
    var p95FrameMs: Double
    var p99FrameMs: Double
    var avgSimMs: Double
    var runtimeMs: Double
    var memory: String
    var platform: String
    var device: String
    var os: String
    var backend: String
    var engineVersion: String
    var seed: Int64
}

func decodeBenchmarkReport(_ raw: String) -> BenchmarkReport? {
    guard !raw.isEmpty else { return nil }
    return try? JSONDecoder().decode(BenchmarkReport.self, from: Data(raw.utf8))
}

func benchmarkPresetTitle(_ id: String) -> String {
    switch id {
    case "light": Strings.benchmarksLight
    case "medium": Strings.benchmarksMedium
    case "heavy": Strings.benchmarksHeavy
    case "extreme": Strings.benchmarksExtreme
    case "stress": Strings.benchmarksStress
    case "custom": Strings.benchmarksCustom
    default: id
    }
}

struct BenchmarkReportFields: View {
    var report: BenchmarkReport

    var body: some View {
        field(Strings.benchmarksPeakBalls, "\(report.peakBalls)")
        field(Strings.benchmarksFinalBalls, "\(report.finalBalls)")
        field(Strings.arenaTotalCreated, "\(report.totalCreated)")
        field(Strings.arenaWallCollisions, "\(report.wallCollisions)")
        field(Strings.arenaFps, String(format: "%.1f", report.avgFps))
        field(Strings.arenaMinFps, String(format: "%.1f", report.minFps))
        field(Strings.arenaMaxFps, String(format: "%.1f", report.maxFps))
        field(Strings.arenaAvgFrame, String(format: "%.2f", report.avgFrameMs))
        field(Strings.arenaP95Frame, String(format: "%.2f", report.p95FrameMs))
        field(Strings.benchmarksP99Frame, String(format: "%.2f", report.p99FrameMs))
        field(Strings.benchmarksAvgSim, String(format: "%.2f", report.avgSimMs))
        field(Strings.arenaRuntime, String(format: "%.0f", report.runtimeMs))
        field(Strings.arenaMemory, memoryText)
        field(Strings.benchmarksPlatform, report.platform)
        field(Strings.benchmarksDevice, report.device)
        field(Strings.benchmarksOs, report.os)
        field(Strings.benchmarksBackend, report.backend)
        field(Strings.benchmarksEngine, report.engineVersion)
        field(Strings.arenaSeed, "\(report.seed)")
    }

    private var memoryText: String {
        if report.memory == "unavailable" { return Strings.arenaMemoryUnavailable }
        if report.memory.hasPrefix("estimate:") {
            return "\(Strings.arenaMemoryEstimate) \(report.memory.dropFirst(9))"
        }
        return report.memory
    }

    private func field(_ title: String, _ value: String) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: AppSpacing.sm) {
            Text(title)
                .font(AppTypography.caption)
                .foregroundStyle(AppColors.onSurfaceVariant)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: AppSpacing.sm)
            Text(value)
                .font(AppTypography.label)
                .foregroundStyle(AppColors.onSurface)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
        }
    }
}
