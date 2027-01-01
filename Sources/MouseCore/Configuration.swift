import CZBSCore
import Foundation

public struct Configuration: Codable, Equatable, Sendable {
    public var version = 1
    public var mice: [String: Mouse]
    public init(mice: [String: Mouse] = [:]) {
        self.mice = mice
    }

    /// Seed a model exactly once, including on hot-plug. Never reset an
    /// existing device or recreate an app profile the user removed.
    public mutating func discover(
        _ names: [String: String], installed: Set<String>, controls: [String: Set<Control>] = [:]
    ) {
        for (id, name) in names where mice[id] == nil {
            mice[id] = Mouse(
                name: name.isEmpty ? id : name, installed: installed,
                supportsTilt: controls[id]?.contains(.tiltLeft) == true)
        }
    }

    public enum Problem: String, LocalizedError {
        case unsupportedField, versionMismatch, invalidMouse, invalidControlName
        case invalidBinding, invalidShortcut, externalChange
        public var errorDescription: String? {
            switch self {
            case .unsupportedField: "Unknown configuration field."
            case .versionMismatch: "Unsupported config version."
            case .invalidMouse: "Invalid device or application ID."
            case .invalidControlName: "Invalid button ID or name in controlNames."
            case .invalidBinding: "Invalid button or modifier."
            case .invalidShortcut: "Invalid key or modifier list."
            case .externalChange: "Config changed on disk. Reload before editing."
            }
        }
    }

    public func validate() throws {
        try Self.validate(JSONEncoder().encode(self))
    }

    /// Validate the original bytes as well as in-memory edits. Decoding into
    /// Swift dictionaries first would conceal duplicate JSON keys.
    static func validate(_ data: Data) throws {
        let status = data.withUnsafeBytes { bytes in
            zbs_validate(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        }
        switch status {
        case ZBS_VALID: return
        case ZBS_VERSION: throw Problem.versionMismatch
        case ZBS_MOUSE: throw Problem.invalidMouse
        case ZBS_CONTROL: throw Problem.invalidControlName
        case ZBS_BINDING: throw Problem.invalidBinding
        case ZBS_SHORTCUT: throw Problem.invalidShortcut
        default: throw Problem.unsupportedField
        }
    }
}

/// Single owner. A symlink at config.json must survive an atomic save.
public struct ConfigFile {
    public let url: URL
    private var original: Data?
    public init(url: URL) { self.url = url }

    public mutating func load() throws -> Configuration {
        let data = try Data(contentsOf: url)
        let config = try JSONDecoder().decode(Configuration.self, from: data)
        try Configuration.validate(data)
        // Swift may merge canonically equivalent Unicode dictionary keys.
        // Keep the additional round-trip check against the native editor.
        let encoded = try JSONEncoder().encode(config)
        guard let raw = try JSONSerialization.jsonObject(with: data) as? NSDictionary,
            raw.isEqual(try JSONSerialization.jsonObject(with: encoded))
        else {
            throw Configuration.Problem.unsupportedField
        }
        original = data
        return config
    }

    public mutating func save(_ config: Configuration) throws {
        let manager = FileManager.default
        let dest = url.resolvingSymlinksInPath()
        if manager.fileExists(atPath: url.path) {
            guard try Data(contentsOf: url) == original else { throw Configuration.Problem.externalChange }
        } else if original != nil || (try? manager.destinationOfSymbolicLink(atPath: url.path)) != nil {
            throw Configuration.Problem.externalChange
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        let data = try encoder.encode(config) + Data([10])
        try Configuration.validate(data)
        try manager.createDirectory(at: dest.deletingLastPathComponent(), withIntermediateDirectories: true)
        try data.write(to: dest, options: .atomic)
        original = data
    }
}
