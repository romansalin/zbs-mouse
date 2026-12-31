import Foundation
import Observation
import ServiceManagement

@MainActor @Observable
final class LoginItem {
    private static let initializedKey = "loginItemInitialized"
    private(set) var status = SMAppService.mainApp.status
    private(set) var failed = false
    var enabled: Bool { status == .enabled }
    var needsApproval: Bool { status == .requiresApproval }
    var isInstalled: Bool { Self.isInstalled(at: Bundle.main.bundleURL) }

    static func isInstalled(at location: URL) -> Bool {
        let directory = location.standardizedFileURL.deletingLastPathComponent().path
        let userApps = FileManager.default.homeDirectoryForCurrentUser.appending(path: "Applications")
        return directory == "/Applications" || directory == userApps.path
    }

    // Do not register a copy running from a mounted image, Downloads, or a build directory.
    static func registerOnce(
        bundleID: String?, location: URL, status: SMAppService.Status,
        defaults: UserDefaults, hasConfiguration: Bool, register: () throws -> Void
    ) throws {
        guard bundleID == "dev.romansalin.zbs-mouse" else { return }
        // Older builds kept manual opt-outs only in macOS. A fresh launch outside
        // Applications must remain eligible after it creates the first config.
        if defaults.object(forKey: initializedKey) == nil {
            defaults.set(hasConfiguration, forKey: initializedKey)
        }
        guard isInstalled(at: location), !defaults.bool(forKey: initializedKey) else { return }

        // Remember the attempt even if macOS declines it. Manual changes always take priority.
        defaults.set(true, forKey: initializedKey)
        if status == .notRegistered { try register() }
    }

    func start(hasConfiguration: Bool) {
        do {
            try Self.registerOnce(
                bundleID: Bundle.main.bundleIdentifier, location: Bundle.main.bundleURL,
                status: SMAppService.mainApp.status, defaults: .standard, hasConfiguration: hasConfiguration
            ) { try SMAppService.mainApp.register() }
        } catch { failed = true }
        refresh()
    }

    func refresh() {
        let current = SMAppService.mainApp.status
        if status != current {
            status = current
            failed = false
        }
    }

    func setEnabled(_ value: Bool) {
        guard isInstalled else { return }
        UserDefaults.standard.set(true, forKey: Self.initializedKey)
        refresh()
        failed = false
        if value && needsApproval {
            openSettings()
            return
        }
        do {
            if value { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch { failed = true }
        refresh()
        if needsApproval { openSettings() }
    }

    func openSettings() {
        SMAppService.openSystemSettingsLoginItems()
    }
}
