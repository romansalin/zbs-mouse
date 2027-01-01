import Foundation
import MouseCore
import Testing

struct SharedCoreTests {
    @Test func swiftProfilesRoundTripThroughRust() throws {
        var mouse = Mouse(name: "Тест", installed: [Profile.chrome])
        let layers: [Modifier?] = [nil] + Modifier.allCases.map(Optional.some)
        let slots = layers.flatMap { modifier in Control.allCases.map { ($0, modifier) } }
        let keys = Shortcut.codes.keys.sorted()
        let actions = Action.allCases
        let editor = "org.example.编辑器"
        mouse.addProfile(editor, supportsTilt: false)
        mouse.reverseTilt = true
        for control in Control.allCases {
            mouse.learn(control)
            mouse.rename(control, to: "Кнопка \(control.rawValue)")
        }
        for (index, pair) in slots.enumerated() {
            let slot = Mouse.slot(pair.0, modifier: pair.1)
            let shortcut = Shortcut(keys[index % keys.count], Modifier.allCases)
            let name = "Действие \(index)"
            let action = actions[index % actions.count]
            mouse.profiles[Profile.common]?[slot] = Binding(
                action, shortcut: action == .custom ? shortcut : nil)
            let saved = mouse.saveShortcut(shortcut, named: name, in: editor)
            #expect(saved)
            mouse.profiles[editor]?[slot] = Binding(named: name)
        }
        try Configuration(mice: ["abcd:0123": mouse]).validate()
        let inherited = mouse.resolvedProfile(for: Profile.chrome)
        let named = mouse.resolvedProfile(for: editor)
        #expect(named.reverseTilt)
        for (index, pair) in slots.enumerated() {
            let slot = Mouse.slot(pair.0, modifier: pair.1)
            #expect(inherited.binding(pair.0, modifier: pair.1) == mouse.profiles[Profile.common]?[slot])
            #expect(
                named.binding(pair.0, modifier: pair.1).shortcut
                    == Shortcut(keys[index % keys.count], Modifier.allCases))
        }
    }

    @Test func rawConfigurationCannotLoseDuplicateOrNullFields() throws {
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        for rules in [
            #""middle":{"action":"copy"},"middle":{"action":"copy"}"#,
            #""middle":{"action":"copy","shortcut":null}"#,
        ] {
            let raw = Data(
                """
                {"version":1,"mice":{"1234:0000":{"name":"M","enabled":true,"reverseTilt":false,
                "profiles":{"*":{\(rules)}}}}}
                """.utf8)
            try raw.write(to: url)
            var file = ConfigFile(url: url)
            #expect(throws: Configuration.Problem.unsupportedField) { try file.load() }
            #expect(throws: Configuration.Problem.externalChange) { try file.save(Configuration()) }
            #expect(try Data(contentsOf: url) == raw)
        }
    }

    @Test func equivalentUnicodeNamesStillResolveAfterEditingAndReload() throws {
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        let name = "Café"
        let other = "Cafe\u{301}"
        var mouse = Mouse(name: "Test")
        mouse.profiles[Profile.common]?["middle"] = Binding(.closeTab)
        mouse.profiles[name] = ["middle": Binding(.passthrough)]
        #expect(mouse.resolvedProfile(for: other).binding(.middle).action == .passthrough)
        let key = Shortcut("K", [.command])
        mouse.saveShortcut(key, named: name, in: Profile.common)
        mouse.profiles[Profile.common]?["back"] = Binding(named: name)
        mouse.saveShortcut(key, named: other, in: Profile.common, replacing: name)
        var file = ConfigFile(url: url)
        try file.save(Configuration(mice: ["abcd:1234": mouse]))
        let saved = try file.load()
        #expect(saved.mice["abcd:1234"]?.binding(.back, in: Profile.chrome).shortcut == key)
        try Data(#"{"version":2,"mice":{},"futureFlag":true}"#.utf8).write(to: url)
        #expect(throws: Configuration.Problem.versionMismatch) { try file.load() }
    }

    @Test func copiedStreamsKeepIndependentReleaseAndTiltState() {
        var first = Router()
        let action = Binding(.newTab)
        func route(_ router: inout Router, _ phase: Phase, _ time: Double) -> Decision {
            router.route(
                sender: 7, control: phase == .scroll ? .tiltLeft : .back, phase: phase,
                binding: action, bundle: Profile.safari, time: time)
        }
        let send = Decision.send(Shortcut("T", [.command]))
        #expect(route(&first, .down, 1) == send)
        #expect(route(&first, .scroll, 1) == send)
        var second = first
        #expect(route(&second, .up, 1.1) == .consume)
        #expect(route(&first, .up, 1.1) == .consume)
        #expect(route(&second, .scroll, 1.159) == .consume)
        #expect(route(&first, .scroll, 1 + Router.scrollRepeatInterval) == send)
        #expect(route(&second, .scroll, 1.160) == .consume)
    }

    @Test func deliveryCallbackIsSynchronousAndOnlyRunsForAcceptedActions() {
        var router = Router()
        var received = [Shortcut]()
        func route(_ phase: Phase, _ binding: Binding, _ success: Bool) -> Decision {
            router.route(
                sender: 1, control: .middle, phase: phase, binding: binding,
                bundle: Profile.safari, time: 1, modifier: .option
            ) { shortcut in
                received.append(shortcut)
                return success
            }
        }
        #expect(route(.down, Binding(.disabled), true) == .consume)
        #expect(route(.up, Binding(.copy), true) == .consume)
        #expect(received.isEmpty)
        #expect(route(.down, Binding(.paste), false) == .pass)
        #expect(route(.up, Binding(.paste), true) == .pass)
        #expect(received == [Shortcut("V", [.command])])
    }
}
