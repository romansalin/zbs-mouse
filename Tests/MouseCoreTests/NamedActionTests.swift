import Foundation
import MouseCore
import Testing

struct NamedActionTests {
    private let name = "Терминал"
    private let editor = "com.microsoft.VSCode"
    private let toggle = Shortcut("`", [.control])

    @Test func namedBindingsFollowChangesAndSurviveDeletion() throws {
        var mouse = Mouse(name: "Test")
        mouse.addProfile(editor, supportsTilt: false)
        let created = mouse.saveShortcut(toggle, named: name, in: editor)
        #expect(created)
        mouse.profiles[editor] = ["middle": Binding(named: name), "shift+back": Binding(named: name)]
        let duplicate = mouse.saveShortcut(Shortcut("B", [.command]), named: name, in: editor)
        #expect(!duplicate)
        #expect(mouse.binding(.middle, in: editor).shortcut == toggle)
        let replacement = Shortcut("J", [.command])
        let renamed = mouse.saveShortcut(replacement, named: "面板", in: editor, replacing: name)
        #expect(renamed)
        #expect(mouse.profiles[editor]?["middle"]?.shortcutName == "面板")
        #expect(mouse.binding(.back, in: editor, modifier: .shift).shortcut == replacement)
        let config = Configuration(mice: ["0001:0001": mouse])
        try config.validate()
        let restored = try JSONDecoder().decode(Configuration.self, from: JSONEncoder().encode(config))
        #expect(restored == config)
        mouse.removeShortcut(named: "面板", in: editor)
        #expect(mouse.namedShortcuts == nil)
        #expect(mouse.profiles[editor]?["middle"] == Binding(.custom, shortcut: replacement))
        #expect(mouse.binding(.back, in: editor, modifier: .shift).shortcut == replacement)
    }

    @Test func inheritanceResolvesNamesAtTheirSource() throws {
        var mouse = Mouse(name: "Test")
        mouse.addProfile(editor, supportsTilt: false)
        mouse.saveShortcut(toggle, named: name, in: Profile.common)
        mouse.saveShortcut(Shortcut("B", [.command]), named: name, in: editor)
        mouse.profiles[Profile.common]?["middle"] = Binding(named: name)
        #expect(mouse.binding(.middle, in: editor).shortcut == toggle)
        mouse.profiles[editor]?["middle"] = Binding(named: name)
        #expect(mouse.binding(.middle, in: editor).shortcut == Shortcut("B", [.command]))
        #expect(mouse.binding(.middle, in: Profile.safari).shortcut == toggle)
        mouse.removeProfile(editor)
        #expect(mouse.namedShortcuts?[editor] == nil)
        #expect(mouse.binding(.middle, in: editor).shortcut == toggle)
        try Configuration(mice: ["0001:0001": mouse]).validate()
    }

    @Test func invalidOrDanglingNamesCannotBeSaved() {
        var mouse = Mouse(name: "Test")
        for invalid in ["", " ", " abc", "a\nb"] {
            let saved = mouse.saveShortcut(toggle, named: invalid, in: Profile.common)
            #expect(!saved)
        }
        mouse.profiles[Profile.common]?["middle"] = Binding(named: name)
        #expect(throws: Configuration.Problem.invalidBinding) {
            try Configuration(mice: ["0001:0001": mouse]).validate()
        }
        #expect(mouse.binding(.middle, in: Profile.safari).action == .passthrough)
    }
}
