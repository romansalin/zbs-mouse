import MouseCore
import SwiftUI

struct MappingRow: View {
    let model: Model
    let key: Control
    @ViewState private var editing: Model.EditTarget?

    private var current: MouseCore.Binding? { model.binding(key) }
    private var effective: MouseCore.Binding {
        model.mouse?.binding(key, in: model.profile, modifier: model.layer) ?? MouseCore.Binding(.passthrough)
    }

    private var actionTitle: String {
        if let current { return current.shortcutName ?? name(current.action) }
        guard model.profile != Profile.common else { return name(effective.action) }
        let slot = Mouse.slot(key, modifier: model.layer)
        let inherited = model.mouse?.profiles[Profile.common]?[slot]
        return tr("Inherit · ") + (inherited?.shortcutName ?? name(effective.action))
    }

    var body: some View {
        let target = model.editTarget
        HStack {
            Label(key.title, systemImage: key.icon)
            Spacer()
            if let stroke = effective.resolved(in: model.profile) {
                Text(stroke.title).foregroundStyle(.secondary).font(.callout.monospaced())
            }
            Menu {
                if model.profile != Profile.common {
                    Button {
                        model.bind(key, to: nil, at: target)
                    } label: {
                        Text(tr("Use all apps setting"))
                        if current == nil { Image(systemName: "checkmark") }
                    }
                }
                actions([.passthrough, .disabled, .custom])
                if !model.namedShortcuts.isEmpty {
                    Menu(tr("My actions")) {
                        ForEach(model.shortcutNames, id: \.self) { name in
                            Button {
                                model.bind(key, to: MouseCore.Binding(named: name), at: target)
                            } label: {
                                Text(verbatim: name)
                                if current?.shortcutName == name { Image(systemName: "checkmark") }
                            }
                        }
                    }
                }
                Divider()
                Menu(tr("Tabs")) {
                    actions([.previousTab, .nextTab, .newTab, .closeTab, .reopenTab])
                }
                if model.profile == Profile.terminal {
                    Menu("iTerm2") { actions([.previousPane, .nextPane, .splitVertical, .splitHorizontal]) }
                } else {
                    Menu(tr("Navigation")) { actions([.back, .forward, .reload, .address]) }
                }
                Menu(tr("Edit")) { actions([.copy, .paste, .cut, .undo, .redo, .selectAll, .find]) }
                Menu(tr("Window")) { actions([.newWindow, .minimize, .fullscreen, .hide]) }
            } label: {
                Text(verbatim: actionTitle).lineLimit(1).help(actionTitle)
            }.frame(width: 202)
        }.padding(.vertical, 3)
            .onChange(of: target) { editing = nil }
            .sheet(item: $editing) { target in
                ShortcutEditor(
                    title: key.title, icon: key.icon, initial: effective.shortcut ?? Shortcut("T", [.command]),
                    existing: model.shortcutNames
                ) { stroke, name in
                    model.saveShortcut(stroke, name: name, for: key, at: target)
                }
            }
    }

    private func name(_ action: Action) -> String {
        if action == .closeTab && model.profile == Profile.terminal {
            return tr("Close session")
        }
        return action.title
    }

    private func actions(_ options: [Action]) -> some View {
        let target = model.editTarget
        return ForEach(options, id: \.self) { option in
            Button {
                guard target == model.editTarget else { return }
                if option == .custom {
                    editing = target
                } else if option == .passthrough && target.profile == Profile.common {
                    model.bind(key, to: nil, at: target)
                } else {
                    model.bind(key, to: MouseCore.Binding(option), at: target)
                }
            } label: {
                Text(name(option))
                if current?.action == option && current?.shortcutName == nil { Image(systemName: "checkmark") }
            }
        }
    }
}

struct NamedShortcutRow: View {
    let model: Model
    let name: String
    let shortcut: Shortcut
    @ViewState private var editing: Model.EditTarget?

    var body: some View {
        HStack {
            Text(verbatim: name).lineLimit(1).help(name)
            Spacer()
            Text(shortcut.title).foregroundStyle(.secondary).font(.callout.monospaced())
            Button(tr("Edit")) { editing = model.editTarget }
        }
        .onChange(of: model.editTarget) { editing = nil }
        .sheet(item: $editing) { target in
            ShortcutEditor(
                title: tr("Edit action"), icon: "keyboard", initial: shortcut,
                existing: model.shortcutNames, original: name,
                remove: {
                    model.edit(at: target) { $0.removeShortcut(named: name, in: target.profile) }
                }
            ) { stroke, newName in
                model.edit(at: target) {
                    $0.saveShortcut(stroke, named: newName, in: target.profile, replacing: name)
                }
            }
        }
    }
}

private struct ShortcutEditor: View {
    let title: String
    let icon: String
    let existing: [String]
    let original: String?
    let remove: (() -> Void)?
    @ViewState private var confirmingRemoval = false
    @ViewState private var draft: Shortcut
    @ViewState private var name: String
    let apply: (Shortcut, String) -> Void
    @Environment(\.dismiss) private var dismiss

    init(
        title: String, icon: String, initial: Shortcut, existing: [String], original: String? = nil,
        remove: (() -> Void)? = nil, apply: @escaping (Shortcut, String) -> Void
    ) {
        self.title = title
        self.icon = icon
        self.existing = existing
        self.original = original
        self.remove = remove
        _name = State(initialValue: original ?? "")
        _draft = State(initialValue: initial)
        self.apply = apply
    }

    private var trimmed: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }
    private var duplicate: Bool { trimmed != original && existing.contains(trimmed) }
    private var valid: Bool {
        if trimmed.isEmpty { return original == nil }
        return !duplicate && Mouse.validName(trimmed)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Label(title, systemImage: icon).font(.headline)
            Text(draft.title).font(.system(size: 28, weight: .medium, design: .rounded))
                .frame(maxWidth: .infinity).padding().background(
                    .quaternary, in: RoundedRectangle(cornerRadius: 12))
            HStack {
                ForEach(Modifier.allCases, id: \.self) { modifier in
                    Toggle(
                        modifier.symbol,
                        isOn: SwiftUI.Binding(
                            get: { draft.modifiers.contains(modifier) },
                            set: { on in
                                draft.modifiers.removeAll { $0 == modifier }
                                if on { draft.modifiers.append(modifier) }
                            })
                    ).toggleStyle(.button).accessibilityLabel(modifier.accessibilityTitle)
                }
                Picker(tr("Key"), selection: $draft.key) {
                    ForEach(Shortcut.codes.keys.sorted(), id: \.self) { key in
                        Text(Shortcut.keyTitle(key)).tag(key)
                    }
                }.labelsHidden().frame(width: 156)
            }
            VStack(alignment: .leading, spacing: 6) {
                TextField(original == nil ? tr("Action name (optional)") : tr("Action name"), text: $name)
                if duplicate {
                    Text(tr("This profile already has an action with this name.")).foregroundStyle(.red)
                } else if !valid {
                    Text(tr("Enter a name without control characters.")).foregroundStyle(.red)
                } else if original != nil {
                    Text(tr("Changes apply to all buttons using this action.")).foregroundStyle(.secondary)
                } else {
                    Text(tr("Name this shortcut to reuse it in this profile.")).foregroundStyle(.secondary)
                }
            }.fixedSize(horizontal: false, vertical: true)
            HStack {
                if let remove {
                    Button(tr("Delete action…"), role: .destructive) { confirmingRemoval = true }
                        .confirmationDialog(tr("Delete this action?"), isPresented: $confirmingRemoval) {
                            Button(tr("Remove"), role: .destructive) {
                                remove()
                                dismiss()
                            }
                            Button(tr("Cancel"), role: .cancel) {}
                        } message: {
                            Text(tr("Buttons will keep their shortcuts without the action name."))
                        }
                }
                Spacer()
                Button(tr("Cancel"), role: .cancel) { dismiss() }.keyboardShortcut(.cancelAction)
                Button(tr("Apply")) {
                    apply(draft, trimmed)
                    dismiss()
                }.keyboardShortcut(.defaultAction).disabled(!valid)
            }
        }.padding(24).frame(width: 460)
    }
}
