import MouseCore
import SwiftUI

@main
struct ZBSMouseApp: App {
    @ViewState private var model = Model()
    @Environment(\.openWindow) private var openWindow

    var body: some Scene {
        Window("ZBS Mouse", id: "settings") {
            SettingsView(model: model)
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

        MenuBarExtra {
            Button(tr("Settings…")) {
                openWindow(id: "settings")
                NSApp.activate(ignoringOtherApps: true)
            }.keyboardShortcut(",")
            Toggle(tr("Pause mappings"), isOn: $model.paused)
            Button(tr("Reload configuration")) { model.reload() }
            Divider()
            Button(tr("Quit ZBS Mouse")) {
                model.stop()
                NSApp.terminate(nil)
            }
            .keyboardShortcut("q")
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
