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

    enum Route: Equatable {
        case blocked(Issue)
        case processTap
        case postToPID

        var issue: Issue? {
            if case .blocked(let issue) = self { return issue }
            return nil
        }
    }

    static func route(for bundle: String) -> Route {
        guard allowed(for: bundle) else { return .blocked(.target) }
        return route(authorized: true, canPost: CGPreflightPostEventAccess(), scoped: targetKey != nil)
    }

    // The general posting check has no target parameter. With per-app
    // permission, let macOS decide whether it permits an active PID tap.
    // No session-wide tap or system-wide event posting is used.
    static func route(authorized: Bool, canPost: Bool, scoped: Bool) -> Route {
        guard authorized else { return .blocked(.target) }
        if canPost { return .postToPID }
        return scoped ? .processTap : .blocked(.shortcuts)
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
