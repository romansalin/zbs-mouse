import AppKit
import MouseCore

enum Access {
    enum Issue: Equatable {
        case target, shortcuts, tap
    }

    // Use the public key at runtime so builds made with older SDKs also
    // respect the target selected in System Settings on macOS 27.3+.
    private static let targetKey = optionKey("kAXTrustedCheckOptionTargetBundleIdentifier")
    private static let promptKey = optionKey("kAXTrustedCheckOptionPrompt")

    private static func optionKey(_ name: String) -> String? {
        guard #available(macOS 27.3, *),
            let framework = CFBundleGetBundleWithIdentifier("com.apple.ApplicationServices" as CFString),
            let symbol = CFBundleGetDataPointerForName(framework, name as CFString),
            let key = symbol.load(as: CFString?.self)
        else { return nil }
        return key as String
    }

    static func allowed(for bundle: String, prompt: Bool = false) -> Bool {
        guard bundle != Profile.common, !bundle.isEmpty else { return false }
        if #available(macOS 27.3, *) {
            guard let targetKey else { return false }
            var options: [String: Any] = [targetKey: bundle]
            if prompt, let promptKey { options[promptKey] = true }
            return AXIsProcessTrustedWithOptions(options as CFDictionary)
        }
        return AXIsProcessTrusted()
    }

    static var supportsTargetRequest: Bool { targetKey != nil && promptKey != nil }

    // AX authorizes control of the target. Quartz separately checks event
    // synthesis. Never swallow a mouse event when posting isn't authorized.
    static func issue(for bundle: String) -> Issue? {
        guard allowed(for: bundle) else { return .target }
        return CGPreflightPostEventAccess() ? nil : .shortcuts
    }

    @MainActor static func openSettings() {
        let destination: String
        if #available(macOS 27.3, *) {
            // App control is separate from Accessibility in newer System Settings.
            destination = "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension"
        } else {
            destination = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        if let url = URL(string: destination) { NSWorkspace.shared.open(url) }
    }
}
