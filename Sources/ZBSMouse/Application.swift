import MouseCore
import SwiftUI

@main
struct ZBSMouseApp: App {
    @ViewState private var model = Model()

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
        Window("ZBS Mouse", id: "profiles") {
            ProfileEditor(model: model)
                .onAppear {
                    model.start()
                    model.inspect(true)
                }
                .onDisappear { model.inspect(false) }
                .onReceive(NotificationCenter.default.publisher(for: NSApplication.willTerminateNotification)) {
                    _ in
                    model.stop()
                }
        }
        .defaultSize(width: 820, height: 650)
        .windowResizability(.contentMinSize)

        Settings {
            SettingsView(model: model)
        }

        MenuBarExtra {
            MouseMenu(model: model)
        } label: {
            menuBarIcon
                .badge(model.updates.availableVersion == nil ? 0 : 1)
                .accessibilityLabel("ZBS Mouse")
                .onAppear { model.start() }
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
