import MouseCore
import SwiftUI

/// The remapper must keep running even when neither a window nor the status item is visible.
@MainActor @Observable
final class ApplicationDelegate: NSObject, NSApplicationDelegate {
    let model = Model()

    enum WindowRequest: Equatable {
        case background
        case profiles(UUID)
    }

    private(set) var windowRequest: WindowRequest?

    static func isLoginLaunch(_ event: NSAppleEventDescriptor?) -> Bool {
        guard let event, event.eventID == kAEOpenApplication else { return false }
        return event.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue == keyAELaunchedAsLogInItem
            || event.paramDescriptor(forKeyword: keyAELaunchedAsLogInItem) != nil
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let login = Self.isLoginLaunch(NSAppleEventManager.shared().currentAppleEvent)
        model.start()
        windowRequest = login ? .background : .profiles(UUID())
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        windowRequest = .profiles(UUID())
        return false
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    func applicationWillTerminate(_ notification: Notification) {
        model.stop()
    }
}

@main
struct ZBSMouseApp: App {
    @NSApplicationDelegateAdaptor(ApplicationDelegate.self) private var delegate
    @Environment(\.openWindow) private var openWindow
    @Environment(\.dismissWindow) private var dismissWindow
    @AppStorage("showMenuBarIcon") private var showMenuBarIcon = true
    private var model: Model { delegate.model }

    #if DEBUG
        // Read-only diagnostics for the exact copy launched from VS Code or Terminal.
        init() {
            let args = CommandLine.arguments
            if args.count == 3, args[1] == "--check-access" {
                print("App:", Bundle.main.bundleIdentifier ?? "unbundled")
                print("Profiles:", tr("Profiles"))
                print("Target access:", Access.allowed(for: args[2]))
                print("Event posting:", CGPreflightPostEventAccess())
                print("Mouse tap:", MouseEngine.probeTap(for: args[2]))
                exit(0)
            }
        }
    #endif

    var body: some Scene {
        profiles

        Settings {
            SettingsView(model: model, showMenuBarIcon: $showMenuBarIcon)
        }

        MenuBarExtra(isInserted: $showMenuBarIcon) {
            MouseMenu(model: model)
        } label: {
            menuBarIcon
                .badge(model.updates.availableVersion == nil ? 0 : 1)
                .accessibilityLabel("ZBS Mouse")
        }
    }

    private var profiles: some Scene {
        Window("ZBS Mouse", id: "profiles") {
            ProfileEditor(model: model, showMenuBarIcon: showMenuBarIcon)
                .background(ProfileInputMonitor(model: model))
                .onAppear { model.setProfilesVisible(true) }
                .onDisappear { model.setProfilesVisible(false) }
        }
        .defaultSize(width: 820, height: 650)
        .windowResizability(.contentMinSize)
        .onChange(of: delegate.windowRequest) {
            switch delegate.windowRequest {
            case .profiles:
                NSApp.activate(ignoringOtherApps: true)
                openWindow(id: "profiles")
            case .background:
                dismissWindow(id: "profiles")
            case nil: break
            }
        }
    }

    private var menuBarIcon: Image {
        if model.paused { return Image(systemName: "pause.circle") }
        guard let mark = NSImage(named: "MouseMenuTemplate") else {
            return Image(systemName: "computermouse")
        }
        return Image(nsImage: mark).renderingMode(.template)
    }
}

// Select the property wrapper explicitly. Some Command Line Tools ship the
// State macro declaration without the SwiftUIMacros compiler plug-in.
typealias ViewState<Value> = SwiftUI.State<Value>
