import Foundation
import Testing

private let root = URL(filePath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent()

@Test func translationKeysMatch() throws {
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
        for (key, value) in translated {
            #expect(value.matches(of: /%@/).count == key.matches(of: /%@/).count, "\(id) · \(key)")
        }
    }
}

// A misspelled key shared by every catalog passes the parity check above.
@Test(arguments: ["en", "ru", "zh-Hans", "zh-Hant"])
func interfaceStringsResolve(in language: String) throws {
    let bundle = try #require(Bundle(url: root.appending(path: "Resources/\(language).lproj")))
    let sources = try FileManager.default.contentsOfDirectory(
        at: root.appending(path: "Sources/ZBSMouse"), includingPropertiesForKeys: nil)
    let literal = #/\btr\(\s*"([^"\\]+)"\s*\)/#
    var keys = Set<String>()
    for file in sources where file.pathExtension == "swift" {
        let source = try String(contentsOf: file, encoding: .utf8)
        keys.formUnion(source.matches(of: literal).map { String($0.1) })
    }
    #expect(keys.contains("Mouse profiles…"))
    for key in keys.sorted() {
        let value = bundle.localizedString(forKey: key, value: "<missing>", table: nil)
        #expect(value != "<missing>", "Missing \(language) translation for \(key)")
    }
}
