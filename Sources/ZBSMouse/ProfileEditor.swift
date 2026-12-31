import MouseCore
import SwiftUI

/// AppKit's local monitor sees every window in the process. Use a view in the
/// profiles window as the anchor, including when SwiftUI recreates the window.
struct ProfileInputMonitor: NSViewRepresentable {
    let model: Model

    @MainActor
    final class Coordinator {
        private var token: Any?

        func start(in view: NSView, receive: @escaping @MainActor (CGEvent) -> Void) {
            token = NSEvent.addLocalMonitorForEvents(matching: [.scrollWheel, .otherMouseDown]) {
                [weak view] incoming in
                if let window = view?.window, incoming.window === window, window.attachedSheet == nil,
                    let event = incoming.cgEvent
                {
                    receive(event)
                }
                return incoming
            }
        }

        func stop() {
            if let token { NSEvent.removeMonitor(token) }
            token = nil
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        context.coordinator.start(in: view) { [weak model] event in model?.inspect(event) }
        return view
    }

    func updateNSView(_ view: NSView, context: Context) {}

    static func dismantleNSView(_ view: NSView, coordinator: Coordinator) {
        coordinator.stop()
    }
}

struct ProfileEditor: View {
    @Bindable var model: Model
    let showMenuBarIcon: Bool
    @ViewState private var removal: Model.EditTarget?
    @ViewState private var showAccessHelp = false
    @ViewState private var highlighted: Control?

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
                        removal = model.editTarget
                    } label: {
                        Label(tr("Remove profile"), systemImage: "minus")
                            .labelStyle(.iconOnly)
                    }
                    .disabled(model.profile == Profile.common || model.loadError != nil || model.mouse == nil)
                }.buttonStyle(.borderless).padding(14)
                    .onChange(of: model.editTarget) { removal = nil }
                    .confirmationDialog(
                        tr("Remove this profile?"),
                        isPresented: SwiftUI.Binding(
                            get: { removal != nil }, set: { if !$0 { removal = nil } }),
                        presenting: removal
                    ) { target in
                        Button(tr("Remove"), role: .destructive) {
                            model.removeProfile(at: target)
                        }
                    }
                Divider()
                HStack {
                    SettingsLink {
                        Label(tr("Settings…"), systemImage: "gearshape")
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .contentShape(Rectangle())
                    }.buttonStyle(.plain).keyboardShortcut(",")
                    if !showMenuBarIcon {
                        Menu {
                            MouseMenu(model: model, inSidebar: true)
                        } label: {
                            Label(tr("More actions"), systemImage: "ellipsis.circle").labelStyle(.iconOnly)
                        }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize()
                            .help(tr("More actions"))
                    }
                }.padding(14)
            }.navigationSplitViewColumnWidth(min: 175, ideal: 200, max: 270)
        } detail: {
            VStack(spacing: 0) {
                header
                Divider()
                ScrollViewReader { scroll in
                    Form {
                        if let error = model.loadError {
                            Section {
                                Label(error, systemImage: "exclamationmark.triangle")
                                Button(tr("Reload config")) { model.reload() }
                            }
                        } else if model.mouse == nil || model.hardware.names[model.device] == nil {
                            Label(tr("Connect a mouse to get started."), systemImage: "computermouse")
                        } else if model.available.isEmpty {
                            Label(
                                tr("Try the middle or side buttons in this window to detect controls."),
                                systemImage: "computermouse")
                        } else {
                            access
                            mappings
                        }
                    }.formStyle(.grouped)
                        .task(id: model.detected) {
                            guard let detection = model.detected else {
                                highlighted = nil
                                return
                            }
                            // Scroll only as far as needed, including a newly learned button.
                            highlighted = detection.control
                            await Task.yield()
                            guard !Task.isCancelled else { return }
                            scroll.scrollTo(detection.control)
                            do { try await Task.sleep(for: .seconds(1)) } catch { return }
                            highlighted = nil
                        }
                }
            }
            .frame(minWidth: 490, minHeight: 510)
        }
        .onChange(of: model.device) {
            if model.mouse?.profiles[model.profile] == nil { model.profile = Profile.common }
        }
        .alert(
            "ZBS Mouse",
            isPresented: SwiftUI.Binding(get: { model.notice != nil }, set: { if !$0 { model.notice = nil } })
        ) {
            Button(tr("OK")) { model.notice = nil }
        } message: {
            Text(model.notice ?? "")
        }
    }

    private var header: some View {
        let target = model.editTarget
        return HStack(spacing: 14) {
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
                    if model.supportsTilt {
                        Divider()
                        Toggle(
                            tr("Reverse tilt directions"),
                            isOn: SwiftUI.Binding(
                                get: { model.mouse?.reverseTilt ?? false },
                                set: { value in
                                    if model.edit(at: target, { $0.reverseTilt = value }) {
                                        model.detected = nil
                                    }
                                }))
                    }
                } label: {
                    HStack {
                        Text(model.hardware.names[model.device] ?? model.mouse?.name ?? tr("Disconnected"))
                            .font(
                                .title3.bold())
                        Image(systemName: "chevron.down").font(.caption)
                    }
                }.menuStyle(.borderlessButton).menuIndicator(.hidden).disabled(model.ids.isEmpty)
                Group {
                    if model.hardware.names[model.device] == nil {
                        Text(tr("Disconnected"))
                    } else if let detected = model.detected {
                        Text(verbatim: model.title(for: detected.control)).lineLimit(1)
                    } else {
                        Text(tr("Try a button here"))
                    }
                }.font(.caption).foregroundStyle(.secondary)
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
                            model.edit(at: target) { $0.enabled = on }
                        })
                ).toggleStyle(.switch).disabled(model.loadError != nil)
            }
        }.padding(.horizontal, 22).padding(.vertical, 16)
    }

    @ViewBuilder private var access: some View {
        if model.profile == Profile.common, model.mouse?.enabled == true,
            model.mouse?.hasRules(for: Profile.common, available: model.available) == true
        {
            Section {
                Label(
                    tr("Common mappings work only in apps you allow. Select a profile to check its access."),
                    systemImage: "info.circle"
                )
                .font(.callout).foregroundStyle(.secondary)
            }
        } else if let issue = model.accessIssue {
            Section {
                VStack(alignment: .leading, spacing: 8) {
                    Label(tr("Mappings unavailable"), systemImage: "hand.raised.fill")
                        .fontWeight(.medium).foregroundStyle(.orange)
                    Text(accessMessage(issue))
                        .font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                    HStack {
                        if issue == .target && Access.supportsTargetRequest {
                            Button(tr("Request access")) {
                                // AX can return false without displaying a system dialog.
                                showAccessHelp = !Access.allowed(for: model.profile, prompt: true)
                                model.refresh()
                            }
                        }
                        Button(tr("System Settings…")) { Access.openSettings() }
                        Button(tr("Show in Finder")) {
                            NSWorkspace.shared.activateFileViewerSelecting([Bundle.main.bundleURL])
                        }
                    }.buttonStyle(.bordered).controlSize(.small)
                    if showAccessHelp && issue == .target {
                        Text(
                            tr(
                                "If no dialog appears, open Privacy & Security → System & App Protection Override. Add this copy with +, then use Choose Apps to allow only the selected app."
                            )
                        )
                        .font(.callout).fixedSize(horizontal: false, vertical: true)
                        Text(verbatim: Bundle.main.bundleURL.path)
                            .font(.caption.monospaced()).textSelection(.enabled)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(.vertical, 3)
                .onChange(of: model.profile) { showAccessHelp = false }
                .onDisappear { showAccessHelp = false }
            }
        }
    }

    private func accessMessage(_ issue: Access.Issue) -> String {
        switch issue {
        case .target:
            Access.supportsTargetRequest
                ? tr("Allow this copy of ZBS Mouse to control the selected app.")
                : tr("Check Accessibility permission for this copy of ZBS Mouse.")
        case .shortcuts:
            tr("macOS has not granted permission to send shortcuts. Mouse input passes through.")
        case .tap:
            tr("Could not attach the mouse event handler. Switch to the selected app to retry.")
        }
    }

    @ViewBuilder private var mappings: some View {
        Section {
            Picker(tr("While holding"), selection: $model.layer) {
                Text(tr("None")).tag(nil as Modifier?)
                ForEach(Modifier.allCases, id: \.self) { modifier in
                    Text(modifier.symbol).accessibilityLabel(modifier.accessibilityTitle).tag(
                        Optional(modifier))
                }
            }.pickerStyle(.segmented)
        }
        let wheel = model.wheelControls
        if !wheel.isEmpty {
            Section(tr("Wheel")) {
                ForEach(wheel, id: \.self) { key in
                    MappingRow(model: model, key: key, highlighted: highlighted == key).id(key)
                }
            }
        }
        let buttons = model.additionalButtons
        if !buttons.isEmpty {
            Section(tr("Side buttons")) {
                ForEach(buttons, id: \.self) { key in
                    MappingRow(model: model, key: key, highlighted: highlighted == key).id(key)
                }
            }
        }
        if !model.namedShortcuts.isEmpty {
            Section(tr("My actions")) {
                ForEach(model.shortcutNames, id: \.self) { name in
                    if let shortcut = model.namedShortcuts[name] {
                        NamedShortcutRow(model: model, name: name, shortcut: shortcut)
                    }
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
