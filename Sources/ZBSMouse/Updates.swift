import AppKit
import Observation
import Sparkle

/// Keep Sparkle alive for the app's lifetime, independently of either window.
@MainActor @Observable
final class Updates: NSObject, @preconcurrency SPUStandardUserDriverDelegate {
    @ObservationIgnored private var controller: SPUStandardUpdaterController?
    private(set) var availableVersion: String?
    private(set) var automatic = false
    private(set) var enabled = false

    func start() {
        // Never replace a local debugger's app with a production update.
        guard controller == nil, Bundle.main.bundleIdentifier == "dev.romansalin.zbs-mouse" else { return }
        let driver = SPUStandardUpdaterController(
            startingUpdater: false, updaterDelegate: nil, userDriverDelegate: self)
        controller = driver
        driver.startUpdater()
        automatic = driver.updater.automaticallyChecksForUpdates
        enabled = true
    }

    func setAutomatic(_ value: Bool) {
        guard let updater = controller?.updater else { return }
        updater.automaticallyChecksForUpdates = value
        automatic = updater.automaticallyChecksForUpdates
    }

    func check() {
        NSApp.activate(ignoringOtherApps: true)
        controller?.checkForUpdates(nil)
    }

    // This is a menu-bar app. Surface a pending alert without interrupting typing.
    var supportsGentleScheduledUpdateReminders: Bool { true }

    func standardUserDriverWillHandleShowingUpdate(
        _ handleShowingUpdate: Bool, forUpdate update: SUAppcastItem, state: SPUUserUpdateState
    ) {
        if !state.userInitiated { availableVersion = update.displayVersionString }
    }

    func standardUserDriverWillFinishUpdateSession() {
        availableVersion = nil
    }
}
