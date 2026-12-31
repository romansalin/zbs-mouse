import Foundation
import MouseCore
import Testing

struct ConfigTests {
    @Test func oldProfilesAndNewButtonNamesRoundTrip() throws {
        let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        let old = Data(
            #"""
            {"version":1,"mice":{"1111:2222":{"name":"Mouse","enabled":true,"reverseTilt":false,
             "learnedControls":["back","forward"],"profiles":{"*":{"middle":{"action":"copy"},
             "shift+back":{"action":"paste"},"forward":{"action":"nextTab"}}}}}}
            """#.utf8)
        try old.write(to: url)
        var file = ConfigFile(url: url)
        var config = try file.load()
        let id = "1111:2222"
        var mouse = try #require(config.mice[id])
        #expect(mouse.learnedControls == [.back, .forward])
        #expect(mouse.binding(.back, in: Profile.chrome, modifier: .shift).action == .paste)
        #expect(mouse.binding(.forward, in: Profile.safari).action == .nextTab)
        let button = try #require(Control(rawValue: "button12"))
        mouse.learn(button)
        mouse.rename(button, to: "Рабочий стол")
        mouse.profiles[Profile.common]?["option+button12"] = Binding(.newTab)
        config.mice[id] = mouse
        try file.save(config)
        let restored = try file.load()
        #expect(restored == config)
        #expect(restored.mice[id]?.controlNames?["button12"] == "Рабочий стол")
        #expect(restored.mice[id]?.binding(button, in: Profile.safari, modifier: .option).action == .newTab)
        mouse.rename(button, to: nil)
        #expect(mouse.controlNames == nil)
        #expect(mouse.binding(button, in: Profile.safari, modifier: .option).action == .newTab)
    }

    @Test func onlyCanonicalButtonKeysAreAccepted() throws {
        for key in [
            "button0", "button1", "button2", "button3", "button4", "button5", "button06",
            "button33", "button-1", "button", "shift+button7",
        ] {
            #expect(Control(rawValue: key) == nil)
            let invalid = Data(
                """
                {"name":"M","enabled":true,"reverseTilt":false,"profiles":{"*":{}},
                 "controlNames":{"\(key)":"Label"}}
                """.utf8)
            let mouse = try JSONDecoder().decode(Mouse.self, from: invalid)
            let config = Configuration(mice: ["1234:5678": mouse])
            #expect(throws: Configuration.Problem.invalidControlName) { try config.validate() }
        }
        for control in Control.allCases {
            let data = try JSONEncoder().encode(control)
            #expect(try JSONDecoder().decode(String.self, from: data) == control.rawValue)
        }
    }

    @Test func rejectInvalidData() {
        var c = fixtureConfiguration()
        c.version = 2
        #expect(throws: Configuration.Problem.versionMismatch) { try c.validate() }
        c.version = 1
        c.mice["046d:b03e"]?.profiles[Profile.common] = ["unknown": Binding(.paste)]
        #expect(throws: Configuration.Problem.invalidBinding) { try c.validate() }
        for key in [nil, Shortcut("nonsense", []), Shortcut("A", [.control, .control])] {
            c.mice["046d:b03e"]?.profiles[Profile.common] = ["middle": Binding(.custom, shortcut: key)]
            #expect(throws: Configuration.Problem.invalidShortcut) { try c.validate() }
        }
    }

    @Test func fileRoundTripAndConflict() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: folder) }
        var config = fixtureConfiguration()
        config.mice["046d:b03e"]?.profiles[Profile.common] = [
            "shift+back": Binding(.custom, shortcut: Shortcut("Q", [.control]))
        ]
        let url = folder.appending(path: "config.json")
        var file = ConfigFile(url: url)
        try file.save(config)
        #expect(try file.load() == config)
        let changed = Data("{ broken".utf8)
        try changed.write(to: url)
        #expect(throws: DecodingError.self) { try file.load() }
        #expect(throws: Configuration.Problem.externalChange) { try file.save(config) }
        #expect(try Data(contentsOf: url) == changed)
    }

    @Test func savePreservesSymlink() throws {
        let manager = FileManager.default
        let folder = manager.temporaryDirectory.appending(path: UUID().uuidString)
        defer { try? manager.removeItem(at: folder) }
        let dest = folder.appending(path: "real.json")
        let link = folder.appending(path: "config.json")
        var original = ConfigFile(url: dest)
        try original.save(fixtureConfiguration())
        try manager.createSymbolicLink(at: link, withDestinationURL: dest)
        var file = ConfigFile(url: link)
        var updated = try file.load()
        updated.mice["046d:b03e"]?.reverseTilt = true
        try file.save(updated)
        #expect(try original.load() == updated)
        #expect(try manager.destinationOfSymbolicLink(atPath: link.path) == dest.path)
    }
}

@Test func documentedConfiguration() throws {
    let root = URL(filePath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent()
    var file = ConfigFile(url: root.appending(path: "docs/config.example.json"))
    let loaded = try file.load()
    let mouse = try #require(loaded.mice["046d:b03e"])
    #expect(mouse.binding(.middle, in: Profile.safari, modifier: .option).action == .copy)
    #expect(mouse.binding(.middle, in: Profile.terminal, modifier: .option).action == .passthrough)
    #expect(
        mouse.binding(.middle, in: Profile.terminal, modifier: .shift).shortcut
            == Shortcut("D", [.command, .shift]))
}

@Test func unknownKeysCannotBeSilentlyDiscarded() throws {
    let url = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: url) }
    try Data(#"{"version":1,"mice":{},"typo":false}"#.utf8).write(to: url)
    var file = ConfigFile(url: url)
    #expect(throws: Configuration.Problem.unsupportedField) { try file.load() }
}

func fixtureConfiguration() -> Configuration {
    var config = Configuration()
    config.discover(
        ["046d:b03e": "MX Ergo S"], installed: Set(Profile.presets),
        controls: ["046d:b03e": [.tiltLeft, .tiltRight]])
    return config
}

@Test func discoverOnlyActualMiceAndKeepEdits() {
    var config = Configuration()
    #expect(config.mice.isEmpty)
    let id = "1234:abc0"
    config.discover([id: "Generic"], installed: [Profile.chrome])
    #expect(config.mice.count == 1)
    #expect(config.mice["046d:b03e"] == nil)
    #expect(config.mice[id]?.profiles[Profile.chrome] != nil)
    #expect(config.mice[id]?.profiles[Profile.terminal] == nil)
    config.mice[id]?.enabled = false
    config.mice[id]?.profiles[Profile.chrome] = nil
    config.discover([id: "Renamed", "abcd:0001": "Second"], installed: Set(Profile.presets))
    #expect(config.mice[id]?.enabled == false)
    #expect(config.mice[id]?.profiles[Profile.chrome] == nil)
    #expect(config.mice["abcd:0001"]?.profiles[Profile.terminal] != nil)
}
