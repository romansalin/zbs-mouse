import Foundation
import MouseCore
import Testing

@testable import ZBSMouse

@MainActor
struct ProfileEditingTests {
    private let a = "0001:0001"
    private let b = "0002:0002"

    private func withMice(_ second: Mouse, test: (Model) throws -> Void) throws {
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        var file = ConfigFile(url: url)
        let first = Mouse(name: "A", installed: [Profile.safari])
        try file.save(Configuration(mice: [a: first, b: second]))
        let model = Model(configURL: url)
        model.paused = true
        model.reload()
        model.updateHardware(
            Hardware(names: [a: "A", b: "B"], controls: [a: [.middle], b: [.middle]]))
        model.device = a
        model.profile = Profile.safari
        try test(model)
        #expect(model.loadError == nil)
        #expect(try file.load() == model.config)
    }

    @Test func disconnectedMouseCannotWriteIntoAllApps() throws {
        try withMice(Mouse(name: "B")) { model in
            let before = model.config
            let target = model.editTarget
            model.updateHardware(Hardware(names: [b: "B"], controls: [b: [.middle]]))
            #expect(model.device == b)
            #expect(model.profile == Profile.common)
            model.bind(.middle, to: Binding(.custom, shortcut: Shortcut("W", [.command])), at: target)
            model.addProfile(Profile.chrome, at: target)
            #expect(model.config == before)
        }
    }

    @Test func deletionCannotFollowSelectionToAnotherMouse() throws {
        var second = Mouse(name: "B", installed: [Profile.safari])
        second.profiles[Profile.safari] = ["middle": Binding(.copy)]
        try withMice(second) { model in
            let before = model.config
            let target = model.editTarget
            model.updateHardware(Hardware(names: [b: "B"], controls: [b: [.middle]]))
            #expect(model.profile == Profile.safari)
            model.removeProfile(at: target)
            #expect(model.config == before)
            model.removeProfile(at: model.editTarget)
            #expect(model.profile == Profile.common)
            #expect(model.mouse?.profiles[Profile.safari] == nil)
            model.removeProfile(at: model.editTarget)
            #expect(model.mouse?.profiles[Profile.common] != nil)
        }
    }

    @Test func editsRequireTheOriginalLayerAndProfile() throws {
        try withMice(Mouse(name: "B")) { model in
            let before = model.config
            let target = model.editTarget
            model.layer = .option
            model.bind(.middle, to: Binding(.copy), at: target)
            model.layer = nil
            model.profile = Profile.common
            model.bind(.middle, to: Binding(.copy), at: target)
            #expect(model.config == before)
            model.bind(.middle, to: Binding(.copy), at: model.editTarget)
            #expect(model.binding(.middle) == Binding(.copy))
        }
    }

    @Test func rightOnlyWheelIsVisibleAndEditable() throws {
        let data = Data(
            #"""
            {"name":"B","enabled":true,"reverseTilt":false,"learnedControls":["tiltRight"],
             "profiles":{"*":{"tiltRight":{"action":"nextTab"}}}}
            """#.utf8)
        try withMice(JSONDecoder().decode(Mouse.self, from: data)) { model in
            model.updateHardware(Hardware(names: [b: "B"]))
            #expect(model.wheelControls == [.tiltRight])
            #expect(model.supportsTilt)
            #expect(model.binding(.tiltRight) == Binding(.nextTab))
            model.bind(.tiltRight, to: nil, at: model.editTarget)
            #expect(model.binding(.tiltRight) == nil)
        }
    }

    @Test func namedActionsStayInTheirOriginalProfile() throws {
        try withMice(Mouse(name: "B")) { model in
            let target = model.editTarget
            let shortcut = Shortcut("J", [.command])
            model.saveShortcut(shortcut, name: "Panel", for: .middle, at: target)
            #expect(model.binding(.middle) == Binding(named: "Panel"))
            model.bind(.middle, to: nil, at: target)
            #expect(model.namedShortcuts["Panel"] == shortcut)
            model.layer = .option
            model.bind(.middle, to: Binding(named: "Panel"), at: model.editTarget)
            #expect(model.mouse?.binding(.middle, in: Profile.safari, modifier: .option).shortcut == shortcut)
            model.device = b
            model.saveShortcut(shortcut, name: "Other", for: .middle, at: target)
            #expect(model.namedShortcuts.isEmpty)
        }
    }

    @Test func reloadingInvalidatesOpenEditors() throws {
        try withMice(Mouse(name: "B")) { model in
            let initial = model.editTarget
            model.reload()
            #expect(initial != model.editTarget)
            model.saveShortcut(Shortcut("J", [.command]), name: "Old", for: .middle, at: initial)
            #expect(model.namedShortcuts.isEmpty)
        }
    }
}
