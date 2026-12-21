import SwiftUI

/// The secondary action (DESIGN.md: Secondary action): `onSurface` text on a `surface` fill with an
/// `outline` border, at least `AppSize.touchTarget` tall, with the same horizontal padding as the
/// primary action.
struct SecondaryButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(AppTypography.label)
            .foregroundStyle(AppColors.onSurface)
            .padding(.horizontal, AppSpacing.lg)
            .padding(.vertical, AppSpacing.sm)
            .frame(minHeight: AppSize.touchTarget)
            .background(AppColors.surface, in: .rect(cornerRadius: AppRadius.lg))
            .overlay {
                RoundedRectangle(cornerRadius: AppRadius.lg)
                    .stroke(AppColors.outline, lineWidth: 1)
            }
            .opacity(isEnabled ? (configuration.isPressed ? 0.8 : 1) : 0.4)
            .contentShape(.rect(cornerRadius: AppRadius.lg))
    }
}

extension ButtonStyle where Self == SecondaryButtonStyle {
    /// `Button(...) { }.buttonStyle(.secondary)`
    static var secondary: SecondaryButtonStyle { SecondaryButtonStyle() }
}

#Preview {
    VStack(spacing: AppSpacing.lg) {
        Button(Strings.arenaPause) {}.buttonStyle(.secondary)
        Button(Strings.arenaPause) {}.buttonStyle(.secondary).disabled(true)
    }
    .padding(AppSpacing.xl)
    .background(AppColors.background)
}
