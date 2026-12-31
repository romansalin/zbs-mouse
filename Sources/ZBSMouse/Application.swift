import MouseCore
import SwiftUI

@main
struct ZBSMouseApp: App {
    @ViewState private var model = Model()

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
            Image(systemName: model.paused ? "pause.circle" : "computermouse")
                .accessibilityLabel("ZBS Mouse")
                .onAppear { model.start() }
        }
    }
}

// Select the property wrapper explicitly. Some Command Line Tools ship the
// State macro declaration without the SwiftUIMacros compiler plug-in.
typealias ViewState<Value> = SwiftUI.State<Value>
