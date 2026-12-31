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
                Text(
                    current == nil && model.profile != Profile.common
                        ? tr("Inherit · ") + name(effective.action) : name(effective.action)
                )
                .lineLimit(1)
            }.frame(width: 202)
        }.padding(.vertical, 3)
            .onChange(of: target) { editing = nil }
            .sheet(item: $editing) { target in
                ShortcutEditor(key: key, initial: current?.shortcut ?? Shortcut("T", [.command])) { stroke in
                    model.bind(key, to: MouseCore.Binding(.custom, shortcut: stroke), at: target)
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
                if current?.action == option { Image(systemName: "checkmark") }
            }
        }
    }
}

private struct ShortcutEditor: View {
    let key: Control
    @ViewState private var draft: Shortcut
    let apply: (Shortcut) -> Void
    @Environment(\.dismiss) private var dismiss

    init(key: Control, initial: Shortcut, apply: @escaping (Shortcut) -> Void) {
        self.key = key
        _draft = State(initialValue: initial)
        self.apply = apply
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Label(key.title, systemImage: key.icon).font(.headline)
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
            HStack {
                Spacer()
                Button(tr("Cancel"), role: .cancel) { dismiss() }.keyboardShortcut(.cancelAction)
                Button(tr("Apply")) {
                    apply(draft)
                    dismiss()
                }.keyboardShortcut(.defaultAction)
            }
        }.padding(24)
    }
}
