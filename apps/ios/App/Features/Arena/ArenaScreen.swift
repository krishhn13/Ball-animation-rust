import Combine
import SwiftUI
import UIKit

struct ArenaScreen: View {
    @ObserveInjection private var injection
    @Environment(AppContainer.self) private var container
    @State private var viewModel: ArenaViewModel?
    @State private var benchmarksViewModel: BenchmarksViewModel?
    @State private var lastTick = Date()
    @State private var playfieldSize = CGSize(width: 800, height: 600)

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: AppSpacing.lg) {
                Text(AppIdentity.name)
                    .font(AppTypography.headline)
                    .foregroundStyle(AppColors.onBackground)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
                transport
                playfield
                if let benchmarksViewModel {
                    benchmarks(benchmarksViewModel)
                }
                if let viewModel {
                    controls(viewModel)
                    dashboard(viewModel)
                    graphs(viewModel)
                }
            }
            .padding(AppSpacing.lg)
        }
        .background(AppColors.background)
        .navigationTitle(AppIdentity.name)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                NavigationLink(value: Route.benchmarks) {
                    Image(AppIcon.benchmarks)
                        .frame(width: AppIconSize.md, height: AppIconSize.md)
                }
                .accessibilityLabel(Strings.arenaOpenBenchmarks)
                .accessibilityIdentifier("arena.openBenchmarks")
            }
            ToolbarItem(placement: .primaryAction) {
                NavigationLink(value: Route.settings) {
                    Image(AppIcon.settings)
                        .frame(width: AppIconSize.md, height: AppIconSize.md)
                }
                .accessibilityLabel(Strings.arenaOpenSettings)
                .accessibilityIdentifier("arena.openSettings")
            }
        }
        .onAppear {
            if viewModel == nil {
                viewModel = ArenaViewModel(repository: container.arenaRepository)
            }
            if benchmarksViewModel == nil {
                benchmarksViewModel = BenchmarksViewModel(repository: container.benchmarksRepository)
            }
            benchmarksViewModel?.benchmarksSetHost(
                platform: "ios",
                device: UIDevice.current.model,
                os: UIDevice.current.systemVersion,
                backend: "metal",
                appVersion: AppIdentity.version
            )
            applyPlayfieldSize()
            viewModel?.arenaTick(dtMs: 0, frameMs: 16)
        }
        .background {
            if viewModel?.status == "running" || benchmarksViewModel?.status == "running" {
                Color.clear
                    .onReceive(Timer.publish(every: 1.0 / 60.0, on: .main, in: .common).autoconnect()) { now in
                        let dt = now.timeIntervalSince(lastTick) * 1000
                        lastTick = now
                        if benchmarksViewModel?.status == "running" {
                            benchmarksViewModel?.benchmarksTick(dtMs: dt, frameMs: dt)
                        } else if viewModel?.status == "running" {
                            viewModel?.arenaTick(dtMs: dt, frameMs: dt)
                        }
                    }
            }
        }
        .onDisappear {
            viewModel?.arenaBackground()
            benchmarksViewModel?.benchmarksBackground()
        }
        .enableInjection()
    }

    private var transport: some View {
        ArenaWrapLayout(spacing: AppSpacing.sm) {
            Button(Strings.arenaStart) {
                guard benchmarksViewModel?.status != "running" else { return }
                lastTick = Date()
                viewModel?.arenaStart()
            }
                .buttonStyle(.primary)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
                .accessibilityIdentifier("arena.start")
            transportButton(Strings.arenaPause, id: "arena.pause") { viewModel?.arenaPause() }
            transportButton(Strings.arenaResume, id: "arena.resume") { viewModel?.arenaResume() }
            transportButton(Strings.arenaReset, id: "arena.reset") { viewModel?.arenaReset() }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .frame(minHeight: AppSize.touchTarget)
    }

    private func transportButton(_ title: String, id: String, action: @escaping () -> Void) -> some View {
        Button(title, action: action)
            .buttonStyle(.secondary)
            .lineLimit(1)
            .fixedSize(horizontal: true, vertical: false)
            .accessibilityIdentifier(id)
    }

    private var playfield: some View {
        let runtime = benchmarksViewModel?.status == "running" ? container.benchmarksRuntime : container.arenaRuntime
        let _ = runtime.current.count
        return ArenaMetalView(runtime: runtime)
            .frame(minHeight: 280)
            .clipShape(RoundedRectangle(cornerRadius: AppRadius.lg))
            .accessibilityLabel(Strings.arenaPlayfield)
            .accessibilityIdentifier("arena.playfield")
            .background(
                GeometryReader { proxy in
                    Color.clear
                        .onAppear { updatePlayfieldSize(proxy.size) }
                        .onChange(of: proxy.size) { _, size in updatePlayfieldSize(size) }
                }
            )
    }

    private func updatePlayfieldSize(_ size: CGSize) {
        playfieldSize = size
        applyPlayfieldSize()
    }

    private func applyPlayfieldSize() {
        viewModel?.arenaSetArenaSize(width: playfieldSize.width, height: playfieldSize.height)
    }

    private func benchmarks(_ benchmarks: BenchmarksViewModel) -> some View {
        AppCard {
            Text(Strings.benchmarksPresets)
                .font(AppTypography.title)
                .foregroundStyle(AppColors.onSurface)
                .fixedSize(horizontal: false, vertical: true)
            presetButton(Strings.benchmarksLight, count: 100, id: "light", testId: "benchmarks.preset.light", benchmarks: benchmarks)
            presetButton(Strings.benchmarksMedium, count: 500, id: "medium", testId: "benchmarks.preset.medium", benchmarks: benchmarks)
            presetButton(Strings.benchmarksHeavy, count: 1000, id: "heavy", testId: "benchmarks.preset.heavy", benchmarks: benchmarks)
            presetButton(Strings.benchmarksExtreme, count: 5000, id: "extreme", testId: "benchmarks.preset.extreme", benchmarks: benchmarks)
            presetButton(Strings.benchmarksStress, count: 10000, id: "stress", testId: "benchmarks.preset.stress", benchmarks: benchmarks)
            ArenaWrapLayout(spacing: AppSpacing.sm) {
                Button(Strings.benchmarksRun) { startBenchmark(benchmarks) }
                    .buttonStyle(.primary)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
                    .accessibilityIdentifier("benchmarks.run")
                Button(Strings.benchmarksStop) { benchmarks.benchmarksStop() }
                    .buttonStyle(.secondary)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
                    .accessibilityIdentifier("benchmarks.stop")
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            HStack(alignment: .firstTextBaseline, spacing: AppSpacing.sm) {
                Text(Strings.benchmarksProgress)
                    .font(AppTypography.caption)
                    .foregroundStyle(AppColors.onSurfaceVariant)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: AppSpacing.sm)
                Text("\(Int(benchmarks.progress * 100))")
                    .font(AppTypography.label)
                    .foregroundStyle(AppColors.onSurface)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
            }
            .accessibilityIdentifier("benchmarks.progress")
            Text(Strings.benchmarksReport)
                .font(AppTypography.title)
                .foregroundStyle(AppColors.onSurface)
            Group {
                if let report = decodeBenchmarkReport(benchmarks.reportJson) {
                    BenchmarkReportFields(report: report)
                } else {
                    Text(Strings.benchmarksEmpty)
                        .font(AppTypography.body)
                        .foregroundStyle(AppColors.onSurface)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .accessibilityIdentifier("benchmarks.report")
        }
    }

    private func presetButton(_ title: String, count: Int, id: String, testId: String, benchmarks: BenchmarksViewModel) -> some View {
        Button {
            benchmarks.benchmarksSelectPreset(id: id)
        } label: {
            HStack(alignment: .firstTextBaseline, spacing: AppSpacing.sm) {
                Text(title)
                    .font(AppTypography.body)
                    .foregroundStyle(AppColors.onSurface)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: AppSpacing.sm)
                Text("\(count)")
                    .font(AppTypography.label)
                    .foregroundStyle(AppColors.onSurface)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .buttonStyle(.secondary)
        .accessibilityIdentifier(testId)
    }

    private func startBenchmark(_ benchmarks: BenchmarksViewModel) {
        if viewModel?.status == "running" {
            viewModel?.arenaPause()
        }
        lastTick = Date()
        benchmarks.benchmarksStart()
    }

    private func controls(_ viewModel: ArenaViewModel) -> some View {
        AppCard {
            Text(Strings.arenaControls).font(AppTypography.title).foregroundStyle(AppColors.onSurface)
            stepper(Strings.arenaInitialBalls, value: Int(viewModel.initialBalls), id: "arena.initialBalls") {
                viewModel.arenaSetInitialBalls(count: Int32($0))
            }
            stepper(Strings.arenaBallSpeed, value: Int(viewModel.ballSpeed), id: "arena.ballSpeed") {
                viewModel.arenaSetBallSpeed(speed: Double($0))
            }
            stepper(Strings.arenaBallRadius, value: Int(viewModel.ballRadius), id: "arena.ballRadius") {
                viewModel.arenaSetBallRadius(radius: Double($0))
            }
            stepper(Strings.arenaMaxBalls, value: Int(viewModel.maxBalls), id: "arena.maxBalls") {
                viewModel.arenaSetMaxBalls(count: Int32($0))
            }
            stepper(Strings.arenaDuplication, value: Int(viewModel.duplication), id: "arena.duplication") {
                viewModel.arenaSetDuplication(count: Int32($0))
            }
            stepper(Strings.arenaSeed, value: Int(viewModel.seed), id: "arena.seed") {
                viewModel.arenaSetSeed(seed: Int64($0))
            }
            Toggle(Strings.arenaTrails, isOn: Binding(get: { viewModel.trails }, set: { viewModel.arenaSetTrails(enabled: $0) }))
                .accessibilityIdentifier("arena.trails")
            Toggle(Strings.arenaGlow, isOn: Binding(get: { viewModel.glow }, set: { viewModel.arenaSetGlow(enabled: $0) }))
                .accessibilityIdentifier("arena.glow")
            Toggle(Strings.arenaBallCollisions, isOn: Binding(get: { viewModel.ballCollisions }, set: { viewModel.arenaSetBallCollisions(enabled: $0) }))
                .accessibilityIdentifier("arena.ballCollisions")
            Toggle(Strings.arenaWallDuplication, isOn: Binding(get: { viewModel.wallDuplication }, set: { viewModel.arenaSetWallDuplication(enabled: $0) }))
                .accessibilityIdentifier("arena.wallDuplication")
            if viewModel.configError {
                Text(Strings.arenaErrorConfig).foregroundStyle(AppColors.error).accessibilityIdentifier("arena.error")
            }
        }
    }

    private func dashboard(_ viewModel: ArenaViewModel) -> some View {
        AppCard {
            Text(Strings.arenaDashboard).font(AppTypography.title).foregroundStyle(AppColors.onSurface)
            metric(Strings.arenaActiveBalls, "\(viewModel.activeBalls)", id: "arena.activeBalls")
            metric(Strings.arenaTotalCreated, "\(viewModel.totalCreated)", id: nil)
            metric(Strings.arenaWallCollisions, "\(viewModel.wallCollisions)", id: nil)
            metric(Strings.arenaFps, String(format: "%.1f", viewModel.fps), id: "arena.fps")
            metric(Strings.arenaAvgFrame, String(format: "%.2f", viewModel.avgFrameMs), id: nil)
            metric(Strings.arenaP95Frame, String(format: "%.2f", viewModel.p95FrameMs), id: nil)
            metric(Strings.arenaMinFps, String(format: "%.1f", viewModel.minFps), id: nil)
            metric(Strings.arenaMaxFps, String(format: "%.1f", viewModel.maxFps), id: nil)
            metric(Strings.arenaRuntime, String(format: "%.0f", viewModel.runtimeMs), id: "arena.runtime")
            metric(Strings.arenaMemory, memoryText(viewModel), id: "arena.memory")
        }
    }

    private func graphs(_ viewModel: ArenaViewModel) -> some View {
        AppCard {
            Text(Strings.arenaGraphs).font(AppTypography.title).foregroundStyle(AppColors.onSurface)
            sparkline(Strings.arenaFpsGraph, values: decodeHistory(viewModel.fpsHistory), latest: viewModel.fps, format: { String(format: "%.1f", $0) }, id: "arena.fpsGraph")
            sparkline(Strings.arenaBallsGraph, values: decodeHistory(viewModel.ballsHistory), latest: Double(viewModel.activeBalls), format: { String(format: "%.0f", $0) }, id: "arena.ballsGraph")
            sparkline(Strings.arenaFrameGraph, values: decodeHistory(viewModel.frameHistory), latest: viewModel.avgFrameMs, format: { String(format: "%.2f", $0) }, id: "arena.frameGraph")
        }
    }

    private func memoryText(_ viewModel: ArenaViewModel) -> String {
        if viewModel.memoryLabel == "unavailable" { return Strings.arenaMemoryUnavailable }
        if viewModel.memoryLabel.hasPrefix("estimate:") { return "\(Strings.arenaMemoryEstimate) \(viewModel.memoryLabel.dropFirst(9))" }
        return viewModel.memoryLabel
    }

    private func stepper(_ title: String, value: Int, id: String, set: @escaping (Int) -> Void) -> some View {
        Stepper(value: Binding(get: { value }, set: set), in: 0...10_000) {
            HStack(alignment: .firstTextBaseline, spacing: AppSpacing.sm) {
                Text(title)
                    .font(AppTypography.body)
                    .foregroundStyle(AppColors.onSurface)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: AppSpacing.sm)
                Text("\(value)")
                    .font(AppTypography.label)
                    .foregroundStyle(AppColors.onSurface)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
            }
        }
        .accessibilityIdentifier(id)
    }

    private func metric(_ title: String, _ value: String, id: String?) -> some View {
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
        .modifier(OptionalId(id: id))
    }

    private func sparkline(_ title: String, values: [Double], latest: Double, format: (Double) -> String, id: String) -> some View {
        VStack(alignment: .leading, spacing: AppSpacing.xs) {
            Text(title)
                .font(AppTypography.caption)
                .foregroundStyle(AppColors.onSurfaceVariant)
                .fixedSize(horizontal: false, vertical: true)
            GeometryReader { proxy in
                Path { path in
                    guard let maxValue = values.max(), maxValue > 0, values.count > 1 else { return }
                    for (index, value) in values.enumerated() {
                        let x = proxy.size.width * CGFloat(index) / CGFloat(values.count - 1)
                        let y = proxy.size.height * (1 - CGFloat(value / maxValue))
                        if index == 0 { path.move(to: CGPoint(x: x, y: y)) } else { path.addLine(to: CGPoint(x: x, y: y)) }
                    }
                }
                .stroke(AppColors.primary, lineWidth: 2)
            }
            .frame(height: 48)
            Text(format(values.last ?? latest))
                .font(AppTypography.label)
                .foregroundStyle(AppColors.onSurface)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
        }
        .accessibilityIdentifier(id)
    }
}

private struct ArenaWrapLayout: Layout {
    var spacing: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let maxWidth = proposal.width ?? .infinity
        var x: CGFloat = 0
        var y: CGFloat = 0
        var rowHeight: CGFloat = 0
        var usedWidth: CGFloat = 0
        for subview in subviews {
            let size = subview.sizeThatFits(.unspecified)
            if x > 0, x + size.width > maxWidth {
                x = 0
                y += rowHeight + spacing
                rowHeight = 0
            }
            rowHeight = max(rowHeight, size.height)
            x += size.width + spacing
            usedWidth = max(usedWidth, x - spacing)
        }
        let width = maxWidth.isFinite ? maxWidth : usedWidth
        return CGSize(width: width, height: y + rowHeight)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX
        var y = bounds.minY
        var rowHeight: CGFloat = 0
        for subview in subviews {
            let size = subview.sizeThatFits(.unspecified)
            if x > bounds.minX, x + size.width > bounds.maxX {
                x = bounds.minX
                y += rowHeight + spacing
                rowHeight = 0
            }
            subview.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(size))
            rowHeight = max(rowHeight, size.height)
            x += size.width + spacing
        }
    }
}

private struct OptionalId: ViewModifier {
    var id: String?
    func body(content: Content) -> some View {
        if let id { content.accessibilityIdentifier(id) } else { content }
    }
}

#Preview {
    NavigationStack {
        ArenaScreen()
    }
    .environment(AppContainer.preview())
}
