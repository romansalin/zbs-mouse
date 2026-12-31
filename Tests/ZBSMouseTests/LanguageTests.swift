import Foundation
import Testing

@Test func translationKeysMatch() throws {
    let root = URL(filePath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent()
    func strings(_ id: String) throws -> [String: String] {
        let data = try Data(contentsOf: root.appending(path: "Resources/\(id).lproj/Localizable.strings"))
        return try #require(
            PropertyListSerialization.propertyList(from: data, format: nil) as? [String: String])
    }
    let en = try strings("en")
    #expect(en.count > 70)
    for id in ["ru", "zh-Hans", "zh-Hant"] {
        let translated = try strings(id)
        #expect(Set(translated.keys) == Set(en.keys))
        #expect(translated.values.allSatisfy { !$0.isEmpty })
    }
}
