import MouseCore
import SwiftUI

struct SettingsView: View {
    @Bindable var model: Model
    @ViewState private var removing = false

    var body: some View {
        NavigationSplitView {
            VStack(spacing: 0) {
                List(selection: $model.profile) {
                    Section(tr("Profiles")) {
                        ForEach(model.profiles, id: \.self) { app in
                            ProfileRow(id: app).tag(app)
                        }
                    }
                }
                .listStyle(.sidebar)
                Divider()
                HStack {
                    Button(action: { model.addApplication() }) {
                        Label(tr("Add app"), systemImage: "plus")
                    }.disabled(model.mouse == nil || model.loadError != nil)
                    Spacer()
                    Button {
                        removing = true
                    } label: {
                        Label(tr("Remove profile"), systemImage: "minus")
                            .labelStyle(.iconOnly)
                    }
                    .disabled(model.profile == Profile.common || model.loadError != nil || model.mouse == nil)
                }.buttonStyle(.borderless).padding(14)
                    .confirmationDialog(
                        tr("Remove this profile?"), isPresented: $removing
                    ) {
                        Button(tr("Remove"), role: .destructive) {
                            model.edit { $0.profiles[model.profile] = nil }
                            model.profile = Profile.common
                        }
                    }
            }.navigationSplitViewColumnWidth(min: 175, ideal: 200, max: 270)
        } detail: {
            VStack(spacing: 0) {
                header
                Divider()
                Form {
                    if let error = model.loadError {
                        Section {
                            Label(error, systemImage: "exclamationmark.triangle")
                            Button(tr("Reload config")) { model.reload() }
                        }
                    } else if model.mouse == nil {
                        Label(tr("Connect a mouse to get started."), systemImage: "computermouse")
                    } else if model.hardware.names[model.device] == nil {
                        Label(tr("Connect a mouse to get started."), systemImage: "computermouse")
                    } else if model.available.isEmpty {
                        Label(
                            tr("Try the middle or side buttons in this window to detect controls."),
                            systemImage: "computermouse")
                    } else {
                        access
                        mappings
                    }
                    Section {
                        Picker(
                            tr("Language"),
                            selection: SwiftUI.Binding(
                                get: { Language.shared.current },
                                set: {
                                    Language.shared.current = $0
                                    model.detected = nil
                                }
                            )
                        ) {
                            Text(tr("System")).tag("auto")
                            Text("English").tag("en")
                            Text("Русский").tag("ru")
                            Text("简体中文").tag("zh-Hans")
                            Text("繁體中文").tag("zh-Hant")
                        }
                        Toggle(
                            tr("Open at login"),
                            isOn: SwiftUI.Binding(get: { model.login }, set: { model.toggleLogin($0) }))
                        HStack {
                            Button(tr("Show config")) {
                                NSWorkspace.shared.activateFileViewerSelecting([Model.url])
                            }
                            Spacer()
                            Button(tr("Reload")) { model.reload() }
                        }
                    }
                }.formStyle(.grouped)
            }
            .frame(minWidth: 490, minHeight: 510)
        }
        .onChange(of: model.device) {
            model.detected = nil
            if model.mouse?.profiles[model.profile] == nil { model.profile = Profile.common }
        }
        .alert(
            "ZBS Mouse",
            isPresented: SwiftUI.Binding(get: { model.notice != nil }, set: { if !$0 { model.notice = nil } })
        ) {
            Button("OK") { model.notice = nil }
        } message: {
            Text(model.notice ?? "")
        }
    }

    private var header: some View {
        HStack(spacing: 14) {
            Image(systemName: "computermouse.fill")
                .font(.system(size: 33)).foregroundStyle(Color.accentColor.gradient)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 5) {
                Menu {
                    ForEach(model.ids, id: \.self) { id in
                        Button((model.hardware.names[id] ?? model.config.mice[id]?.name ?? id) + "  ·  " + id) {
                            model.device = id
                        }
                    }
                } label: {
                    HStack {
                        Text(model.hardware.names[model.device] ?? model.mouse?.name ?? tr("Disconnected"))
                            .font(
                                .title3.bold())
                        Image(systemName: "chevron.down").font(.caption)
                    }
                }.menuStyle(.borderlessButton).menuIndicator(.hidden).disabled(model.ids.isEmpty)
                Text(
                    model.hardware.names[model.device] == nil
                        ? tr("Disconnected")
                        : model.detected ?? tr("Try a button here")
                )
                .font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            if model.paused {
                Button(tr("Resume")) { model.paused = false }
            } else if let mouse = model.mouse {
                Toggle(
                    tr("Enabled"),
                    isOn: SwiftUI.Binding(
                        get: { mouse.enabled },
                        set: { on in
                            model.edit { $0.enabled = on }
                        })
                ).toggleStyle(.switch).disabled(model.loadError != nil)
            }
        }.padding(.horizontal, 22).padding(.vertical, 16)
    }

    @ViewBuilder private var access: some View {
        if !model.canPost || model.state == .missingPermission || model.state == .unavailable {
            Section {
                HStack(alignment: .center, spacing: 12) {
                    Image(systemName: "hand.raised.fill").foregroundStyle(.orange).font(.title2)
                    VStack(alignment: .leading, spacing: 3) {
                        Text(tr("Mappings unavailable")).fontWeight(.medium)
                        Text(
                            tr(
                                "Check Accessibility access for ZBS Mouse. macOS may require control of all apps. You can test the mouse here without access."
                            )
                        )
                        .font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer()
                    Button(tr("Settings…")) { Access.openSettings() }
                }.padding(.vertical, 3)
            }
        }
    }

    @ViewBuilder private var mappings: some View {
        Section {
            Picker(tr("While holding"), selection: $model.layer) {
                Text(tr("None")).tag(nil as Modifier?)
                ForEach(Modifier.allCases, id: \.self) { modifier in
                    Text(modifier.symbol).tag(Optional(modifier))
                }
            }.pickerStyle(.segmented)
        }
        if model.available.contains(.middle) || model.available.contains(.tiltLeft) {
            Section(tr("Wheel")) {
                ForEach([Control.tiltLeft, .tiltRight, .middle].filter(model.available.contains), id: \.self) {
                    key in
                    MappingRow(model: model, key: key)
                }
                if model.available.contains(.tiltLeft) {
                    Toggle(
                        tr("Reverse tilt directions"),
                        isOn: SwiftUI.Binding(
                            get: { model.mouse?.reverseTilt ?? false },
                            set: { value in
                                model.edit { $0.reverseTilt = value }
                                model.detected = nil
                            }))
                }
            }
        }
        if model.available.contains(.back) || model.available.contains(.forward) {
            Section(tr("Side buttons")) {
                ForEach([Control.back, .forward].filter(model.available.contains), id: \.self) { key in
                    MappingRow(model: model, key: key)
                }
            }
        }
    }
}

private struct ProfileRow: View {
    let id: String
    var body: some View {
        HStack(spacing: 8) {
            if id == Profile.common {
                Image(systemName: "slider.horizontal.3").frame(width: 22, height: 22)
                Text(tr("All apps"))
            } else if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id) {
                Image(nsImage: NSWorkspace.shared.icon(forFile: url.path)).resizable().frame(
                    width: 22, height: 22)
                Text(url.deletingPathExtension().lastPathComponent)
            } else {
                Image(systemName: "app").frame(width: 22, height: 22)
                Text(id == Profile.terminal ? "iTerm2" : id)
            }
        }.padding(.vertical, 4).lineLimit(1)
    }
}
