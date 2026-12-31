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

    private static let validSlots: Set<String> = {
        let layers: [Modifier?] = [nil] + Modifier.allCases.map(Optional.some)
        return Set(layers.flatMap { m in Control.allCases.map { Mouse.slot($0, modifier: m) } })
    }()

    public func validate() throws {
        guard version == 1 else { throw Problem.versionMismatch }
        func validateShortcut(_ shortcut: Shortcut) throws {
            guard Shortcut.codes[shortcut.key] != nil,
                Set(shortcut.modifiers).count == shortcut.modifiers.count
            else { throw Problem.invalidShortcut }
        }
        for (id, mouse) in mice {
            guard id.wholeMatch(of: /[0-9a-f]{4}:[0-9a-f]{4}/) != nil,
                !mouse.name.isEmpty, mouse.profiles[Profile.common] != nil
            else { throw Problem.invalidMouse }
            for (key, name) in mouse.controlNames ?? [:] {
                guard Control(rawValue: key) != nil, Mouse.validName(name) else {
                    throw Problem.invalidControlName
                }
            }
            for (profile, actions) in mouse.namedShortcuts ?? [:] {
                guard mouse.profiles[profile] != nil else { throw Problem.invalidMouse }
                for (name, shortcut) in actions {
                    guard Mouse.validName(name) else { throw Problem.invalidBinding }
                    try validateShortcut(shortcut)
                }
            }
            for (app, bindings) in mouse.profiles {
                guard !app.isEmpty else { throw Problem.invalidMouse }
                for (slot, binding) in bindings {
                    guard Self.validSlots.contains(slot) else { throw Problem.invalidBinding }
                    if let name = binding.shortcutName {
                        guard binding.action == .custom, binding.shortcut == nil,
                            mouse.namedShortcuts?[app]?[name] != nil
                        else { throw Problem.invalidBinding }
                    } else if (binding.action == .custom) != (binding.shortcut != nil) {
                        throw Problem.invalidShortcut
                    }
                    if let shortcut = binding.shortcut { try validateShortcut(shortcut) }
                }
            }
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
        try config.validate()
        // Codable normally discards unknown fields. Refuse to rewrite a config
        // containing extensions from another version or misspelled keys.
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
        try config.validate()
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
        try manager.createDirectory(at: dest.deletingLastPathComponent(), withIntermediateDirectories: true)
        try data.write(to: dest, options: .atomic)
        original = data
    }
}
