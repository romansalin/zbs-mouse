import SwiftUI

/// Application preferences are independent of the selected mouse and profile.
struct SettingsView: View {
    let model: Model
    @Binding var showMenuBarIcon: Bool
    @Environment(\.openWindow) private var openWindow

    private var language: Binding<String> {
        Binding(
            get: { Language.shared.current },
            set: {
                Language.shared.current = $0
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
                Toggle(tr("Show icon in menu bar"), isOn: $showMenuBarIcon)
                if !showMenuBarIcon {
                    VStack(alignment: .leading, spacing: 6) {
                        Text(tr("Open ZBS Mouse from Spotlight or Applications to return to your profiles."))
                            .font(.caption).foregroundStyle(.secondary).fixedSize(
                                horizontal: false, vertical: true)
                        Button(tr("Mouse profiles…")) { openWindow(id: "profiles") }
                    }
                }
                Toggle(
                    tr("Open at login"),
                    isOn: Binding(
                        get: { model.login.enabled },
                        set: { model.login.setEnabled($0) })
                )
                .disabled(!model.login.isInstalled)
                if !model.login.isInstalled {
                    Text(tr("Open ZBS Mouse from Applications to manage Open at login."))
                        .font(.caption).foregroundStyle(.secondary)
                } else if model.login.needsApproval {
                    Button(tr("Allow in Login Items…")) { model.login.openSettings() }
                } else if model.login.failed {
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
                    .disabled(!model.updates.isReleaseBuild)
            } header: {
                Text(tr("Updates"))
            } footer: {
                Text(
                    model.updates.isReleaseBuild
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
        .onAppear { model.refresh() }
    }
}
