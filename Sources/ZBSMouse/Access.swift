import AppKit

enum Access {
    static func allowed(for bundle: String) -> Bool {
        // Per-target AX trust was introduced in 27.3. Look up the public
        // constant at runtime so a build with an older SDK also respects it.
        if #available(macOS 27.3, *) {
            guard let framework = CFBundleGetBundleWithIdentifier("com.apple.ApplicationServices" as CFString),
                let symbol = CFBundleGetDataPointerForName(
                    framework,
                    "kAXTrustedCheckOptionTargetBundleIdentifier" as CFString),
                let key = symbol.load(as: CFString?.self)
            else { return false }
            return AXIsProcessTrustedWithOptions([key as String: bundle] as CFDictionary)
        }
        return AXIsProcessTrusted()
    }

    @MainActor static func openSettings() {
        if let url = URL(
            string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        {
            NSWorkspace.shared.open(url)
        }
    }
}
