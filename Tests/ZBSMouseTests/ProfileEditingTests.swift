import AppKit
import MouseCore
import Testing

@testable import ZBSMouse

@MainActor
struct ProfileEditingTests {
    private let a = "0001:0001"
    private let b = "0002:0002"

    private func withMice(
        _ second: Mouse,
        at url: URL = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString),
        test: (Model) throws -> Void
    ) throws {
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

    @Test func editorSnapshotFollowsChangesToDeviceProfileAndRules() throws {
        var second = Mouse(name: "B")
        second.profiles[Profile.common] = ["middle": Binding(.paste)]
        try withMice(second) { model in
            model.profile = Profile.common
            model.bind(.middle, to: Binding(.copy), at: model.editTarget)
            model.profile = Profile.safari
            #expect(model.selectedRules?.binding(.middle).action == .copy)
            model.bind(.middle, to: Binding(.passthrough), at: model.editTarget)
            #expect(model.selectedRules?.hasRules() == false)
            model.device = b
            #expect(model.selectedRules?.binding(.middle).action == .paste)
            model.device = a
            model.profile = Profile.common
            #expect(model.selectedRules?.binding(.middle).action == .copy)
        }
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

    @Test func defaultLabelAndInheritanceAgreeAcrossProfiles() throws {
        try withMice(Mouse(name: "B")) { model in
            let row = MappingRow(model: model, key: .middle, highlighted: false)
            let plain = Action.passthrough.title
            #expect(row.actionTitle == plain)
            #expect(!row.isSelected(.passthrough))
            model.profile = Profile.common
            #expect(row.actionTitle == plain)
            #expect(row.isSelected(.passthrough))
            model.bind(.middle, to: Binding(.copy), at: model.editTarget)
            model.profile = Profile.safari
            #expect(row.actionTitle == tr("Inherit · ") + Action.copy.title)
            model.bind(.middle, to: Binding(.passthrough), at: model.editTarget)
            #expect(row.actionTitle == plain)
            #expect(row.isSelected(.passthrough))
            model.bind(.middle, to: nil, at: model.editTarget)
            #expect(row.actionTitle == tr("Inherit · ") + Action.copy.title)
        }
    }

    @Test func namesFollowTheMouseAndOnlyAvailableButtonsAppear() throws {
        try withMice(Mouse(name: "B")) { model in
            let button = try #require(Control(button: 11))
            let sixth = try #require(Control(button: 5))
            model.updateHardware(
                Hardware(names: [a: "A", b: "B"], controls: [a: [button, sixth], b: [button]]))
            #expect(model.wheelControls.isEmpty)
            #expect(model.additionalButtons == [sixth, button])
            let target = model.editTarget
            model.rename(button, to: "侧键", at: target)
            model.rename(.back, to: "Hidden", at: target)
            #expect(model.mouse?.controlNames == ["button12": "侧键"])
            model.profile = Profile.common
            model.layer = .option
            #expect(model.title(for: button) == "侧键")
            model.device = b
            model.rename(button, to: "Stale", at: target)
            #expect(model.title(for: button) == button.title)
            model.device = a
            model.reload()
            #expect(model.title(for: button) == "侧键")
            model.rename(button, to: nil, at: model.editTarget)
            #expect(model.title(for: button) == button.title)
        }
    }

    @Test func identicalAliasesKeepDistinctControlTitles() throws {
        try withMice(Mouse(name: "B")) { model in
            model.updateHardware(Hardware(names: [a: "A"], controls: [a: [.back, .forward]]))
            for button in [Control.back, .forward] {
                model.rename(button, to: "Thumb", at: model.editTarget)
                let row = MappingRow(model: model, key: button, highlighted: false)
                #expect(row.controlTitle == button.title + " · Thumb")
            }
        }
    }

    @Test func invalidNameIdentifiesTheConfigFieldWithoutRewritingIt() throws {
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        let data = Data(
            #"""
            {"version":1,"mice":{"1111:2222":{"name":"Mouse","enabled":true,"reverseTilt":false,
             "controlNames":{"button6":" "},"profiles":{"*":{}}}}}
            """#.utf8)
        try data.write(to: url)
        let model = Model(configURL: url)
        model.reload()
        #expect(model.loadError == tr("Invalid button ID or name in controlNames."))
        #expect(try Data(contentsOf: url) == data)
    }

    @Test func localInspectionLearnsOnlyTheSelectedMouseAndRefreshesTheHighlight() throws {
        try withMice(Mouse(name: "B")) { model in
            model.updateHardware(Hardware(names: [a: "A", b: "B"], senders: [12: a, 13: b]))
            let e = try #require(
                CGEvent(
                    mouseEventSource: nil, mouseType: .otherMouseDown,
                    mouseCursorPosition: .zero, mouseButton: .center))
            e.flags = []
            e.setIntegerValueField(.mouseEventButtonNumber, value: 9)
            model.identify(try #require(MouseInput(e, sender: 13, reversed: false)))
            #expect(model.available.isEmpty)
            #expect(model.detected == nil)
            let input = try #require(MouseInput(e, sender: 12, reversed: false))
            model.identify(input, at: 0)
            model.identify(input, at: 0.1)
            #expect(model.detected == Model.Detection(control: input.control, time: 0.1))
            #expect(model.additionalButtons.map(\.rawValue) == ["button10"])
            model.bind(input.control, to: Binding(.newTab), at: model.editTarget)
            model.reload()
            #expect(model.binding(input.control) == Binding(.newTab))
            #expect(model.additionalButtons == [input.control])
            let wheel = try #require(
                CGEvent(
                    scrollWheelEvent2Source: nil, units: .line, wheelCount: 2,
                    wheel1: 0, wheel2: 1, wheel3: 0))
            wheel.flags = []
            let scroll = try #require(MouseInput(wheel, sender: 12, reversed: false))
            model.identify(scroll, at: 1)
            model.identify(scroll, at: 1.05)
            #expect(model.detected == Model.Detection(control: scroll.control, time: 1))
            model.identify(scroll, at: 1.3)
            #expect(model.detected == Model.Detection(control: scroll.control, time: 1.3))
            #expect(model.wheelControls == [.tiltLeft, .tiltRight])
            model.device = b
            #expect(model.detected == nil)
            #expect(model.available.isEmpty)
        }
    }

    @Test func onlyTheProfilesWindowLearnsNewButtons() throws {
        let app = NSApplication.shared
        func window() -> NSWindow {
            NSWindow(
                contentRect: NSRect(x: 0, y: 0, width: 80, height: 80),
                styleMask: [.titled], backing: .buffered, defer: false)
        }
        let profiles = window()
        let settings = window()
        let view = try #require(profiles.contentView)
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try withMice(Mouse(name: "B"), at: url) { model in
            model.updateHardware(Hardware(names: [a: "A"], senders: [12: a]))
            let monitor = ProfileInputMonitor(model: model).makeCoordinator()
            // Synthetic NSEvents have no hardware sender. Feed the same test mouse into both windows.
            let click = try #require(
                CGEvent(
                    mouseEventSource: nil, mouseType: .otherMouseDown,
                    mouseCursorPosition: .zero, mouseButton: .center))
            click.flags = []
            click.setIntegerValueField(.mouseEventButtonNumber, value: 5)
            let input = try #require(MouseInput(click, sender: 12, reversed: false))
            monitor.start(in: view) { _ in model.identify(input) }
            defer { monitor.stop() }
            @MainActor func press(in window: NSWindow) throws {
                let number = window.windowNumber
                let event = try #require(
                    NSEvent.mouseEvent(
                        with: .otherMouseDown, location: .zero, modifierFlags: [], timestamp: 0,
                        windowNumber: number, context: nil, eventNumber: 1, clickCount: 1,
                        pressure: 1))
                #expect(event.window === window)
                app.sendEvent(event)
            }
            let before = try Data(contentsOf: url)
            try press(in: settings)
            #expect(model.detected == nil)
            #expect(try Data(contentsOf: url) == before)
            try press(in: profiles)
            #expect(model.detected?.control.buttonNumber == 6)
            #expect(model.mouse?.learnedControls?.map(\.buttonNumber) == [6])
            #expect(try Data(contentsOf: url) != before)
            monitor.stop()
            model.detected = nil
            try press(in: profiles)
            #expect(model.detected == nil)
        }
    }

    @Test func keycapTitlesAreStableAndGrouped() {
        let keys = Shortcut.keyGroups.flatMap { $0 }
        #expect(Set(keys) == Set(Shortcut.codes.keys))
        #expect(keys.count == Shortcut.codes.count)
        #expect(Shortcut.keyGroups.contains((1...12).map { "F\($0)" }))
        for key in keys {
            #expect(Shortcut(key, [.command]).title == "⌘" + key)
        }
    }
}
