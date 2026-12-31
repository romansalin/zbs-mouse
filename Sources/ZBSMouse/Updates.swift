import AppKit
import Observation
import Sparkle
import SwiftUI

/// Keep Sparkle alive for the app's lifetime, independently of either window.
@MainActor @Observable
final class Updates: NSObject, SPUUpdaterDelegate {
    private let driver = UpdateDriver()
    @ObservationIgnored private var updater: SPUUpdater?
    @ObservationIgnored private var panel: NSPanel?
    let isReleaseBuild = Updates.supportsUpdates(Bundle.main.infoDictionary ?? [:])
    var availableVersion: String? { driver.availableVersion }
    private(set) var automatic = false
    private(set) var enabled = false

    static func supportsUpdates(_ info: [String: Any]) -> Bool {
        info["CFBundleIdentifier"] as? String == "dev.romansalin.zbs-mouse"
            && info["ZBSReleaseBuild"] as? Bool == true
    }

    func start() {
        guard updater == nil, isReleaseBuild else { return }
        driver.onPresent = { [weak self] background in self?.present(background: background) }
        driver.onDismiss = { [weak self] in self?.panel?.orderOut(nil) }
        let updater = SPUUpdater(
            hostBundle: .main, applicationBundle: .main, userDriver: driver, delegate: self)
        do {
            try updater.start()
            self.updater = updater
            automatic = updater.automaticallyChecksForUpdates
            enabled = true
        } catch {
            driver.showUpdaterError(error, acknowledgement: {})
        }
    }

    func setAutomatic(_ value: Bool) {
        guard let updater else { return }
        updater.automaticallyChecksForUpdates = value
        automatic = updater.automaticallyChecksForUpdates
    }

    func check() {
        guard isReleaseBuild else { return }
        NSApp.activate(ignoringOtherApps: true)
        if driver.step != nil {
            driver.showUpdateInFocus()
        } else {
            // Allow a manual retry after a failed startup.
            if updater == nil { start() }
            updater?.checkForUpdates()
        }
    }

    func updater(_ updater: SPUUpdater, shouldDownloadReleaseNotesForUpdate item: SUAppcastItem) -> Bool {
        false
    }

    private func present(background: Bool) {
        if panel == nil {
            let content = NSHostingView(rootView: UpdateDialog(driver: driver))
            let window = NSPanel(
                contentRect: NSRect(origin: .zero, size: content.fittingSize),
                styleMask: [.titled, .fullSizeContentView], backing: .buffered, defer: true)
            window.title = "ZBS Mouse"
            window.titleVisibility = .hidden
            window.titlebarAppearsTransparent = true
            window.hidesOnDeactivate = false
            window.isReleasedWhenClosed = false
            window.isMovableByWindowBackground = true
            window.contentView = content
            window.center()
            panel = window
        }
        if background {
            panel?.orderFront(nil)
        } else {
            panel?.makeKeyAndOrderFront(nil)
        }
    }
}
