import SwiftUI

/// Application preferences are independent of the selected mouse and profile.
struct SettingsView: View {
    let model: Model
    @ViewState private var loginFailed = false

    private var language: Binding<String> {
        Binding(
            get: { Language.shared.current },
            set: {
                Language.shared.current = $0
                model.detected = nil
            })
    }

    var body: some View {
        Form {
            Section(tr("General")) {
                Picker(tr("Language"), selection: language) {
                    Text(tr("System")).tag("auto")
                    Text("English").tag("en")
                    Text("Русский").tag("ru")
                    Text("简体中文").tag("zh-Hans")
                    Text("繁體中文").tag("zh-Hant")
                }
                Toggle(
                    tr("Open at login"),
                    isOn: Binding(
                        get: { model.login },
                        set: { value in
                            do {
                                try model.toggleLogin(value)
                                loginFailed = false
                            } catch { loginFailed = true }
                        }))
                if loginFailed {
                    Text(tr("Could not change Open at login. Check Login Items in System Settings."))
                        .foregroundStyle(.red)
                }
            }

            Section {
                Toggle(
                    tr("Check for updates automatically"),
                    isOn: Binding(get: { model.updates.automatic }, set: { model.updates.setAutomatic($0) })
                ).disabled(!model.updates.enabled)
                Button(tr("Check for Updates…")) { model.updates.check() }
                    .disabled(!model.updates.enabled)
            } header: {
                Text(tr("Updates"))
            } footer: {
                Text(
                    model.updates.enabled
                        ? tr(
                            "Checks GitHub daily when enabled. Downloads and installs only with your approval.")
                        : tr("Use a tagged release build to check for updates.")
                )
                .font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            }

            Section(tr("Configuration")) {
                Label(
                    Model.url.path.replacingOccurrences(
                        of: FileManager.default.homeDirectoryForCurrentUser.path + "/", with: "~/"),
                    systemImage: "doc.text"
                )
                .font(.system(.callout, design: .monospaced))
                .textSelection(.enabled)
                HStack {
                    Button(tr("Show config")) {
                        NSWorkspace.shared.activateFileViewerSelecting([Model.url])
                    }
                    Spacer()
                    Button(tr("Reload")) { model.reload() }
                }
                if let error = model.loadError { Text(error).foregroundStyle(.red) }
            }

            Section(tr("Permissions")) {
                Button(tr("System Settings…")) { Access.openSettings() }
            }
        }
        .formStyle(.grouped)
        .navigationTitle(tr("Settings"))
        .frame(width: 500, height: 550)
        .onAppear {
            model.start()
            model.refresh()
        }
    }
}
