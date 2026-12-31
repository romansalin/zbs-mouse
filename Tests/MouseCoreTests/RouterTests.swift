import MouseCore
import Testing

struct RouterTests {
    @Test func horizontalOnly() {
        for (x, reversed, result): (Double, Bool, Control) in [
            (1, false, .tiltLeft), (-1, false, .tiltRight), (1, true, .tiltRight), (-1, true, .tiltLeft),
        ] {
            #expect(
                Control.tilt(horizontal: x, vertical: 0, continuous: false, phased: false, inverted: reversed)
                    == result)
        }
        #expect(
            Control.tilt(horizontal: 0, vertical: 1, continuous: false, phased: false, inverted: false) == nil)
        #expect(
            Control.tilt(horizontal: 1, vertical: 1, continuous: false, phased: false, inverted: false) == nil)
        #expect(
            Control.tilt(horizontal: 1, vertical: 0, continuous: true, phased: false, inverted: false) == nil)
        #expect(
            Control.tilt(horizontal: 1, vertical: 0, continuous: false, phased: true, inverted: false) == nil)
        #expect(
            Control.tilt(horizontal: .nan, vertical: 0, continuous: false, phased: false, inverted: false)
                == nil)
    }

    @Test func leavePrimaryClicksAlone() {
        #expect(Control(button: 0) == nil)
        #expect(Control(button: 1) == nil)
        #expect(Control(button: 2) == .middle)
        #expect(Control(button: 3) == .back)
        #expect(Control(button: 4) == .forward)
        #expect(Control(button: 5)?.rawValue == "button6")
        #expect(Control(button: 31)?.rawValue == "button32")
        #expect(Control(button: 32) == nil)
    }

    @Test func defaultProfiles() throws {
        let config = fixtureConfiguration()
        try config.validate()
        let mouse = try #require(config.mice[Profile.deviceID(vendor: 1133, product: 45118)])
        for id in [Profile.safari, Profile.terminal] {
            #expect(mouse.binding(.tiltLeft, in: id).action == .previousTab)
            #expect(mouse.binding(.tiltRight, in: id).action == .nextTab)
            #expect(mouse.binding(.middle, in: id).action == .passthrough)
            #expect(mouse.binding(.tiltLeft, in: id, modifier: .shift).action == .passthrough)
        }
        #expect(!mouse.hasRules(for: "org.sample.Editor"))
        #expect(Action.nextTab.shortcut(for: Profile.terminal) == Shortcut("]", [.command, .shift]))
        #expect(Action.previousTab.shortcut(for: Profile.safari) == Shortcut("Tab", [.control, .shift]))
    }

    @Test func overrideInheritanceAndException() {
        var mouse = Mouse(name: "test")
        mouse.profiles[Profile.common] = ["middle": Binding(.paste), "option+middle": Binding(.copy)]
        mouse.profiles[Profile.safari] = ["middle": Binding(.passthrough)]
        #expect(mouse.binding(.middle, in: Profile.safari).action == .passthrough)
        #expect(mouse.binding(.middle, in: Profile.safari, modifier: .option).action == .copy)
        #expect(mouse.binding(.middle, in: Profile.terminal).action == .paste)
        #expect(mouse.binding(.middle, in: Profile.terminal, modifier: .command).action == .passthrough)
        mouse.profiles[Profile.safari] = [:]
        #expect(mouse.binding(.middle, in: Profile.safari).action == .paste)
    }

    @Test func failedShortcutLeavesButtonAndWheelUsable() {
        var router = Router()
        func route(_ phase: Phase, deliver: Bool) -> Decision {
            router.route(
                sender: 7, control: phase == .scroll ? .tiltRight : .middle,
                phase: phase, binding: Binding(.nextTab), bundle: Profile.safari,
                time: 1.0, deliver: { _ in deliver })
        }
        #expect(route(.down, deliver: false) == .pass)
        #expect(route(.drag, deliver: true) == .pass)
        #expect(route(.up, deliver: true) == .pass)
        #expect(route(.scroll, deliver: false) == .pass)
        #expect(route(.scroll, deliver: true) == .send(Shortcut("Tab", [.control])))
    }

    @Test func burstIsolation() {
        var router = Router()
        func tilt(_ time: Double, _ key: Control = .tiltRight, _ sender: UInt64 = 10) -> Decision {
            router.route(
                sender: sender, control: key, phase: .scroll, binding: Binding(.nextTab),
                bundle: Profile.safari, time: time)
        }
        let send = Decision.send(Shortcut("Tab", [.control]))
        #expect(tilt(1) == send)
        #expect(tilt(1.03) == .consume)
        #expect(tilt(1.1) == .consume)
        #expect(tilt(1.12, .tiltRight, 20) == send)
        #expect(tilt(1.13, .tiltLeft) == send)
        #expect(tilt(1.35, .tiltLeft) == send)
    }

    @Test func buttonUpFollowsDownEvenIfModifierChanges() {
        var router = Router()
        func route(_ phase: Phase, _ action: Action, _ sender: UInt64 = 1) -> Decision {
            router.route(
                sender: sender, control: .back, phase: phase, binding: Binding(action), bundle: Profile.safari,
                time: 0)
        }
        #expect(route(.down, .copy) == .send(Shortcut("C", [.command])))
        #expect(route(.drag, .passthrough) == .consume)
        #expect(route(.up, .passthrough, 2) == .pass)
        #expect(route(.up, .passthrough) == .consume)
        #expect(route(.up, .copy) == .pass)
        #expect(route(.down, .disabled) == .consume)
        #expect(route(.up, .disabled) == .consume)
        #expect(route(.down, .passthrough) == .pass)
        #expect(route(.up, .disabled) == .pass)
    }

    @Test func extraButtonsRouteIndependentlyIncludingDragAndRelease() throws {
        let first = try #require(Control(button: 5))
        let last = try #require(Control(button: 31))
        var mouse = Mouse(name: "Test", installed: [Profile.chrome])
        mouse.profiles[Profile.common]?["button6"] = Binding(.copy)
        mouse.profiles[Profile.chrome]?["option+button32"] = Binding(.paste)
        var router = Router()
        func route(_ key: Control, _ phase: Phase, _ modifier: Modifier? = nil) -> Decision {
            let binding = mouse.binding(key, in: Profile.chrome, modifier: modifier)
            return router.route(
                sender: 42, control: key, phase: phase, binding: binding,
                bundle: Profile.chrome, time: 0, modifier: modifier)
        }
        #expect(route(first, .down) == .send(Shortcut("C", [.command])))
        #expect(route(last, .drag) == .pass)
        #expect(route(last, .down, .option) == .send(Shortcut("V", [.command])))
        #expect(route(first, .up) == .consume)
        #expect(route(last, .drag) == .consume)
        #expect(route(last, .up) == .consume)
        #expect(route(last, .down) == .pass)
    }

    @Test func everyPresetHasAValidKey() throws {
        for action in Action.allCases where ![.custom, .disabled, .passthrough].contains(action) {
            for id in [Profile.safari, Profile.terminal] {
                let key = try #require(action.shortcut(for: id))
                #expect(Shortcut.codes[key.key] != nil)
            }
        }
    }
}

struct RegressionTests {
    @Test func disconnectClearsOnlyRemovedAndReassignedSenders() {
        var router = Router()
        func route(_ sender: UInt64, _ phase: Phase, _ time: Double) -> Decision {
            router.route(
                sender: sender, control: phase == .scroll ? .tiltRight : .middle,
                phase: phase, binding: Binding(.nextTab), bundle: Profile.safari, time: time)
        }
        let next = Decision.send(Shortcut("Tab", [.control]))
        for sender: UInt64 in [1, 2, 3] {
            #expect(route(sender, .down, 1) == next)
            #expect(route(sender, .scroll, 1) == next)
        }
        router.reconcileSenders(from: [1: "A", 2: "B", 3: "C"], to: [2: "B", 3: "D"])
        for sender: UInt64 in [1, 3] {
            #expect(route(sender, .up, 1.02) == .pass)
            #expect(route(sender, .scroll, 1.03) == next)
        }
        #expect(route(2, .up, 1.02) == .consume)
        #expect(route(2, .scroll, 1.03) == .consume)
    }

    @Test func passthroughEndsOnlyThisMousesBurst() {
        var router = Router()
        func tilt(_ sender: UInt64, _ time: Double, _ direction: Control) -> Decision {
            router.route(
                sender: sender, control: direction, phase: .scroll,
                binding: Binding(direction == .tiltRight ? .nextTab : .passthrough),
                bundle: Profile.safari, time: time)
        }
        let next = Decision.send(Shortcut("Tab", [.control]))
        #expect(tilt(1, 1, .tiltRight) == next)
        #expect(tilt(2, 1, .tiltRight) == next)
        #expect(tilt(1, 1.065, .tiltLeft) == .pass)
        #expect(tilt(1, 1.13, .tiltRight) == next)
        #expect(tilt(2, 1.13, .tiltRight) == .consume)
        #expect(tilt(1, 1.15, .tiltRight) == .consume)
    }

    @Test func terminalPanesAndAppException() {
        #expect(Action.previousPane.shortcut(for: Profile.terminal) == Shortcut("[", [.command]))
        #expect(Action.nextPane.shortcut(for: Profile.terminal) == Shortcut("]", [.command]))
        var mouse = Mouse(name: "test")
        mouse.profiles[Profile.common] = ["middle": Binding(.copy)]
        mouse.profiles[Profile.safari] = ["middle": Binding(.passthrough)]
        #expect(!mouse.hasRules(for: Profile.safari))
        #expect(mouse.hasRules(for: Profile.terminal))
    }

    @Test func layerChangeStartsNewBurst() {
        var router = Router()
        for (time, layer, action): (Double, Modifier?, Action) in [
            (0, nil, .nextTab), (0.03, .option, .nextTab), (0.04, .option, .paste),
        ] {
            let result = router.route(
                sender: 1, control: .tiltLeft, phase: .scroll, binding: Binding(action),
                bundle: Profile.safari, time: time, modifier: layer)
            #expect(result != .consume)
        }
    }
}

@Test func installAwarePresets() {
    var mouse = Mouse(name: "Example", installed: [Profile.safari])
    #expect(mouse.profiles.count == 2)
    #expect(mouse.profiles[Profile.terminal] == nil)
    #expect(mouse.profiles[Profile.chrome] == nil)
    mouse.addProfile(Profile.chrome, supportsTilt: true)
    #expect(
        mouse.binding(.tiltRight, in: Profile.chrome).resolved(in: Profile.chrome)
            == Shortcut("→", [.command, .option]))
    #expect(
        mouse.binding(.tiltLeft, in: Profile.chrome).resolved(in: Profile.chrome)
            == Shortcut("←", [.command, .option]))
    mouse.profiles[Profile.chrome]?["middle"] = Binding(.paste)
    mouse.addProfile(Profile.chrome, supportsTilt: true)
    #expect(mouse.binding(.middle, in: Profile.chrome).action == .paste)
    mouse.addProfile(Profile.terminal, supportsTilt: true)
    #expect(mouse.binding(.tiltLeft, in: Profile.terminal).action == .previousTab)
    mouse.addProfile("org.example", supportsTilt: true)
    #expect(!mouse.hasRules(for: "org.example"))
}
