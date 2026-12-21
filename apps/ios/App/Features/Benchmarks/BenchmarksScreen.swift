import SwiftUI
import UIKit

struct BenchmarksScreen: View {
    @ObserveInjection private var injection
    @State private var viewModel: BenchmarksViewModel
    @State private var confirmClear = false

    init(viewModel: BenchmarksViewModel) {
        _viewModel = State(initialValue: viewModel)
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: AppSpacing.lg) {
                custom
                report
                history
            }
            .padding(AppSpacing.lg)
        }
        .background(AppColors.background)
        .navigationTitle(Strings.benchmarksTitle)
        .onAppear {
            viewModel.benchmarksSetHost(platform: "ios", device: UIDevice.current.model, os: UIDevice.current.systemVersion, backend: "metal", appVersion: AppIdentity.version)
        }
        .onDisappear { viewModel.benchmarksBackground() }
        .confirmationDialog(Strings.benchmarksClearConfirm, isPresented: $confirmClear) {
            Button(Strings.benchmarksClear, role: .destructive) { viewModel.benchmarksClearHistory() }
                .accessibilityIdentifier("benchmarks.clearConfirm")
            Button(Strings.benchmarksClearCancel, role: .cancel) {}
        }
        .enableInjection()
    }

    private var custom: some View {
        AppCard {
            Text(Strings.benchmarksCustom)
                .font(AppTypography.title)
                .foregroundStyle(AppColors.onSurface)
                .fixedSize(horizontal: false, vertical: true)
            Stepper(value: Binding(
                get: { Int(viewModel.durationS) },
                set: { viewModel.benchmarksSetDuration(seconds: Double($0)) }
            ), in: 1...120) {
                HStack(alignment: .firstTextBaseline, spacing: AppSpacing.sm) {
                    Text(Strings.benchmarksDuration)
                        .font(AppTypography.body)
                        .foregroundStyle(AppColors.onSurface)
                        .fixedSize(horizontal: false, vertical: true)
                    Spacer(minLength: AppSpacing.sm)
                    Text("\(Int(viewModel.durationS))")
                        .font(AppTypography.label)
                        .foregroundStyle(AppColors.onSurface)
                        .lineLimit(1)
                        .fixedSize(horizontal: true, vertical: false)
                }
            }
            .accessibilityIdentifier("benchmarks.duration")
            if viewModel.configError {
                Text(Strings.arenaErrorConfig)
                    .foregroundStyle(AppColors.error)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    private var report: some View {
        AppCard {
            Text(Strings.benchmarksReport)
                .font(AppTypography.title)
                .foregroundStyle(AppColors.onSurface)
                .fixedSize(horizontal: false, vertical: true)
            Group {
                if let parsed = decodeBenchmarkReport(viewModel.reportJson) {
                    BenchmarkReportFields(report: parsed)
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

    private var history: some View {
        AppCard {
            Text(Strings.benchmarksHistory)
                .font(AppTypography.title)
                .foregroundStyle(AppColors.onSurface)
                .fixedSize(horizontal: false, vertical: true)
            if viewModel.historyError {
                Text(Strings.benchmarksErrorHistory)
                    .foregroundStyle(AppColors.error)
                    .fixedSize(horizontal: false, vertical: true)
            }
            if decodeHistoryRows(viewModel.history).isEmpty {
                Text(Strings.benchmarksEmpty)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("benchmarks.empty")
            } else {
                VStack(alignment: .leading, spacing: AppSpacing.sm) {
                    ForEach(decodeHistoryRows(viewModel.history), id: \.id) { row in
                        Button {
                            if viewModel.compareLeft.isEmpty {
                                viewModel.benchmarksSelectLeft(id: row.id)
                            } else {
                                viewModel.benchmarksSelectRight(id: row.id)
                            }
                        } label: {
                            VStack(alignment: .leading, spacing: AppSpacing.xs) {
                                Text(benchmarkPresetTitle(row.preset))
                                    .font(AppTypography.body)
                                    .foregroundStyle(AppColors.onSurface)
                                    .fixedSize(horizontal: false, vertical: true)
                                Text("\(row.initialBalls)")
                                    .font(AppTypography.label)
                                    .foregroundStyle(AppColors.onSurface)
                                    .fixedSize(horizontal: true, vertical: false)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                        .buttonStyle(.secondary)
                    }
                }
                .accessibilityIdentifier("benchmarks.history")
            }
            Button(Strings.benchmarksCompare) { viewModel.benchmarksCompare() }
                .buttonStyle(.secondary)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
                .accessibilityIdentifier("benchmarks.compare")
            if !viewModel.comparable && !viewModel.compareLeft.isEmpty && !viewModel.compareRight.isEmpty {
                Text(Strings.benchmarksNotComparable)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("benchmarks.notComparable")
            } else if viewModel.comparable {
                Text(Strings.arenaFps)
                    .fixedSize(horizontal: false, vertical: true)
                Text("\(viewModel.fpsDelta)")
                    .fixedSize(horizontal: true, vertical: false)
                Text(Strings.arenaP95Frame)
                    .fixedSize(horizontal: false, vertical: true)
                Text("\(viewModel.p95Delta)")
                    .fixedSize(horizontal: true, vertical: false)
            }
            Button(Strings.benchmarksClear) { confirmClear = true }
                .buttonStyle(.secondary)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
                .accessibilityIdentifier("benchmarks.clear")
        }
    }
}

private struct HistoryRow: Decodable, Identifiable {
    var id: String
    var preset: String
    var initialBalls: Int
}

private func decodeHistoryRows(_ raw: String) -> [HistoryRow] {
    (try? JSONDecoder().decode([HistoryRow].self, from: Data(raw.utf8))) ?? []
}

#Preview {
    NavigationStack {
        BenchmarksScreen(viewModel: BenchmarksViewModel(repository: InMemoryBenchmarksRepository()))
    }
    .environment(AppContainer.preview())
}
