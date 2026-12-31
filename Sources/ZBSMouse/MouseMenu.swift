import AppKit
import SwiftUI

struct MouseMenu: View {
    @Bindable var model: Model
    var inSidebar = false
    @Environment(\.openWindow) private var openWindow
    @Environment(\.openSettings) private var openSettings

    private let repository = "https://github.com/romansalin/zbs-mouse"

    var body: some View {
        if !inSidebar {
            Button(tr("Mouse profiles…")) {
                NSApp.activate(ignoringOtherApps: true)
                openWindow(id: "profiles")
            }
        }
        Toggle(tr("Pause mappings"), isOn: $model.paused)
        Divider()
        if !inSidebar {
            Button(tr("Settings…")) {
                NSApp.activate(ignoringOtherApps: true)
                openSettings()
            }.keyboardShortcut(",")
        }
        if model.updates.isReleaseBuild {
            if let version = model.updates.availableVersion {
                Button(tr("Update available") + " · " + version + "…") { model.updates.check() }
            } else {
                Button(tr("Check for Updates…")) { model.updates.check() }
            }
        }
        Button(tr("About ZBS Mouse")) { showAbout() }
        Button(tr("Report an issue…")) {
            if let url = URL(string: repository + "/issues") { NSWorkspace.shared.open(url) }
        }
        Divider()
        Button(tr("Quit ZBS Mouse")) {
            NSApp.terminate(nil)
        }.keyboardShortcut("q")
    }

    private func showAbout() {
        let paragraph = NSMutableParagraphStyle()
        paragraph.alignment = .center
        let text = NSMutableAttributedString(string: tr("MIT License") + "  ·  GitHub")
        let range = NSRange(location: 0, length: text.length)
        text.addAttributes(
            [
                .paragraphStyle: paragraph, .font: NSFont.systemFont(ofSize: NSFont.smallSystemFontSize),
                .foregroundColor: NSColor.secondaryLabelColor,
            ], range: range)
        text.addAttribute(.link, value: repository, range: (text.string as NSString).range(of: "GitHub"))
        text.addAttribute(
            .link, value: repository + "/blob/main/LICENSE",
            range: (text.string as NSString).range(of: tr("MIT License")))
        NSApp.activate(ignoringOtherApps: true)
        var options: [NSApplication.AboutPanelOptionKey: Any] = [.credits: text]
        if !model.updates.isReleaseBuild {
            options[.applicationVersion] = tr("Local build")
            options[.version] = Bundle.main.object(forInfoDictionaryKey: "ZBSBuildRevision") as? String ?? ""
        }
        NSApp.orderFrontStandardAboutPanel(options: options)
    }
}
