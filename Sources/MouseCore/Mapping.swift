import Foundation

/// The same identifier is used by HID discovery, Quartz events and saved profiles.
public struct Control: RawRepresentable, Hashable, CaseIterable, Codable, Sendable {
    public let rawValue: String
    public let buttonNumber: Int?

    private init(_ key: String, number: Int? = nil) {
        rawValue = key
        buttonNumber = number
    }

    public static let tiltLeft = Control("tiltLeft")
    public static let tiltRight = Control("tiltRight")
    public static let middle = Control("middle", number: 3)
    public static let back = Control("back", number: 4)
    public static let forward = Control("forward", number: 5)

    // CGMouseButton supports 32 buttons. Keep the original JSON keys for 3–5.
    static let buttonNumbers = 3...32
    public static let additionalButtons =
        [back, forward]
        + (6...buttonNumbers.upperBound).map {
            Control("button\($0)", number: $0)
        }
    private static let buttons = [middle] + additionalButtons
    public static let allCases = [tiltLeft, tiltRight] + buttons

    public init?(rawValue: String) {
        guard let control = Self.allCases.first(where: { $0.rawValue == rawValue }) else { return nil }
        self = control
    }

    init?(hidButton number: Int) {
        guard Self.buttonNumbers.contains(number) else { return nil }
        self = Self.buttons[number - Self.buttonNumbers.lowerBound]
    }

    /// Quartz numbers buttons from zero. The primary and secondary clicks always pass through.
    public init?(button: Int64) {
        guard button >= 2, button < Self.buttonNumbers.upperBound else { return nil }
        self.init(hidButton: Int(button) + 1)
    }

    public static func tilt(
        horizontal: Double, vertical: Double, continuous: Bool,
        phased: Bool, inverted: Bool
    ) -> Control? {
        guard !continuous, !phased, vertical == 0, horizontal.isFinite, horizontal != 0 else { return nil }
        return (horizontal > 0) != inverted ? .tiltLeft : .tiltRight
    }
}

public enum Modifier: String, Codable, CaseIterable, Sendable {
    case control, option, shift, command
}

public struct Shortcut: Codable, Equatable, Sendable {
    public var key: String
    public var modifiers: [Modifier]

    public init(_ key: String, _ modifiers: [Modifier]) {
        self.key = key
        self.modifiers = modifiers
    }

    // Physical ANSI key positions. No keyboard event monitor is needed.
    public static let codes: [String: UInt16] = [
        "A": 0, "S": 1, "D": 2, "F": 3, "H": 4, "G": 5, "Z": 6, "X": 7, "C": 8, "V": 9, "B": 11,
        "Q": 12, "W": 13, "E": 14, "R": 15, "Y": 16, "T": 17, "1": 18, "2": 19, "3": 20, "4": 21,
        "6": 22, "5": 23, "=": 24, "9": 25, "7": 26, "-": 27, "8": 28, "0": 29, "]": 30, "O": 31,
        "U": 32, "[": 33, "I": 34, "P": 35, "Return": 36, "L": 37, "J": 38, "'": 39, "K": 40,
        ";": 41, "\\": 42, ",": 43, "/": 44, "N": 45, "M": 46, ".": 47, "Tab": 48, "Space": 49,
        "`": 50, "Delete": 51, "Esc": 53, "Home": 115, "Page Up": 116, "End": 119, "Page Down": 121,
        "←": 123, "→": 124, "↓": 125, "↑": 126, "F1": 122, "F2": 120, "F3": 99, "F4": 118, "F5": 96,
        "F6": 97, "F7": 98, "F8": 100, "F9": 101, "F10": 109, "F11": 103, "F12": 111,
    ]
}

public enum Action: String, CaseIterable, Codable, Sendable {
    case passthrough, disabled, custom
    case previousTab, nextTab, newTab, closeTab, reopenTab
    case back, forward, reload, address
    case previousPane, nextPane, splitVertical, splitHorizontal
    case copy, paste, cut, undo, redo, selectAll, find
    case newWindow, minimize, fullscreen, hide

    public func shortcut(for bundle: String) -> Shortcut? {
        let terminal = bundle == Profile.terminal
        switch self {
        case .passthrough, .disabled, .custom: return nil
        case .previousTab:
            if bundle == Profile.chrome { return Shortcut("←", [.command, .option]) }
            return terminal ? Shortcut("[", [.command, .shift]) : Shortcut("Tab", [.control, .shift])
        case .nextTab:
            if bundle == Profile.chrome { return Shortcut("→", [.command, .option]) }
            return terminal ? Shortcut("]", [.command, .shift]) : Shortcut("Tab", [.control])
        case .newTab: return Shortcut("T", [.command])
        case .closeTab: return Shortcut("W", [.command])
        case .reopenTab: return Shortcut("T", [.command, .shift])
        case .back: return Shortcut("[", [.command])
        case .forward: return Shortcut("]", [.command])
        case .reload: return Shortcut("R", [.command])
        case .address: return Shortcut("L", [.command])
        case .previousPane: return Shortcut("[", [.command])
        case .nextPane: return Shortcut("]", [.command])
        case .splitVertical: return Shortcut("D", [.command])
        case .splitHorizontal: return Shortcut("D", [.command, .shift])
        case .copy: return Shortcut("C", [.command])
        case .paste: return Shortcut("V", [.command])
        case .cut: return Shortcut("X", [.command])
        case .undo: return Shortcut("Z", [.command])
        case .redo: return Shortcut("Z", [.command, .shift])
        case .selectAll: return Shortcut("A", [.command])
        case .find: return Shortcut("F", [.command])
        case .newWindow: return Shortcut("N", [.command])
        case .minimize: return Shortcut("M", [.command])
        case .fullscreen: return Shortcut("F", [.control, .command])
        case .hide: return Shortcut("H", [.command])
        }
    }
}

public struct Binding: Codable, Equatable, Sendable {
    public let action: Action
    public let shortcut: Shortcut?
    public let shortcutName: String?

    public init(_ action: Action, shortcut: Shortcut? = nil) {
        self.action = action
        self.shortcut = shortcut
        shortcutName = nil
    }

    public init(named name: String) {
        action = .custom
        shortcut = nil
        shortcutName = name
    }

    public func resolved(in bundle: String) -> Shortcut? {
        action == .custom ? shortcut : action.shortcut(for: bundle)
    }
}

public struct Profile: Equatable, Sendable {
    public static let safari = "com.apple.Safari"
    public static let chrome = "com.google.Chrome"
    public static let presets = [safari, chrome, terminal]
    public static let terminal = "com.googlecode.iterm2"
    public static let common = "*"

    public static func deviceID(vendor: Int, product: Int) -> String {
        String(format: "%04x:%04x", vendor, product)
    }
}

public struct Mouse: Codable, Equatable, Sendable {
    public var name: String
    public var enabled: Bool
    public var reverseTilt = false
    public var profiles: [String: [String: Binding]]
    public private(set) var namedShortcuts: [String: [String: Shortcut]]?
    public private(set) var learnedControls: [Control]?
    public private(set) var controlNames: [String: String]?

    /// A label belongs to the mouse model, independent of the app or modifier.
    public mutating func rename(_ control: Control, to name: String?) {
        if let name {
            guard Self.validName(name) else { return }
            if controlNames == nil { controlNames = [:] }
            controlNames?[control.rawValue] = name
        } else {
            controlNames?[control.rawValue] = nil
            if controlNames?.isEmpty == true { controlNames = nil }
        }
    }

    public mutating func learn(_ control: Control) {
        let horizontal = control == .tiltLeft || control == .tiltRight
        var known = Set(learnedControls ?? [])
        known.formUnion(horizontal ? [.tiltLeft, .tiltRight] : [control])
        learnedControls = Control.allCases.filter(known.contains)
    }

    public func available(reported: Set<Control>) -> Set<Control> {
        reported.union(learnedControls ?? [])
    }

    public init(name: String, installed: Set<String> = [], supportsTilt: Bool = false) {
        self.name = name
        enabled = true
        profiles = [Profile.common: [:]]
        for id in Profile.presets where installed.contains(id) { addProfile(id, supportsTilt: supportsTilt) }
    }

    public mutating func addProfile(_ id: String, supportsTilt: Bool) {
        guard profiles[id] == nil else { return }
        profiles[id] =
            supportsTilt && Profile.presets.contains(id)
            ? ["tiltLeft": Binding(.previousTab), "tiltRight": Binding(.nextTab)] : [:]
    }

    public mutating func removeProfile(_ id: String) {
        guard id != Profile.common else { return }
        profiles[id] = nil
        namedShortcuts?[id] = nil
        if namedShortcuts?.isEmpty == true { namedShortcuts = nil }
    }

    public static func validName(_ name: String) -> Bool {
        !name.isEmpty && name == name.trimmingCharacters(in: .whitespacesAndNewlines)
            && name.rangeOfCharacter(from: .controlCharacters) == nil
    }

    @discardableResult
    public mutating func saveShortcut(
        _ shortcut: Shortcut, named name: String, in profile: String, replacing original: String? = nil
    ) -> Bool {
        guard profiles[profile] != nil, Self.validName(name) else { return false }
        var actions = namedShortcuts?[profile] ?? [:]
        guard original == name || actions[name] == nil else { return false }
        if let original {
            guard actions.removeValue(forKey: original) != nil else { return false }
            if name != original { replaceReferences(to: original, in: profile, with: Binding(named: name)) }
        }
        actions[name] = shortcut
        if namedShortcuts == nil { namedShortcuts = [:] }
        namedShortcuts?[profile] = actions
        return true
    }

    public mutating func removeShortcut(named name: String, in profile: String) {
        guard let shortcut = namedShortcuts?[profile]?.removeValue(forKey: name) else { return }
        // Preserve the button behavior when its reusable action is removed.
        replaceReferences(to: name, in: profile, with: Binding(.custom, shortcut: shortcut))
        if namedShortcuts?[profile]?.isEmpty == true { namedShortcuts?[profile] = nil }
        if namedShortcuts?.isEmpty == true { namedShortcuts = nil }
    }

    private mutating func replaceReferences(to name: String, in profile: String, with replacement: Binding) {
        profiles[profile] = profiles[profile]?.mapValues { $0.shortcutName == name ? replacement : $0 }
    }

    public static func slot(_ control: Control, modifier: Modifier?) -> String {
        if let modifier { return modifier.rawValue + "+" + control.rawValue }
        return control.rawValue
    }

    public func binding(_ control: Control, in bundle: String, modifier: Modifier? = nil) -> Binding {
        let key = Self.slot(control, modifier: modifier)
        // Resolve inherited names in the profile that owns the binding.
        let owner = profiles[bundle]?[key] == nil ? Profile.common : bundle
        guard let binding = profiles[owner]?[key] else { return Binding(.passthrough) }
        guard let name = binding.shortcutName else { return binding }
        guard let shortcut = namedShortcuts?[owner]?[name] else { return Binding(.passthrough) }
        return Binding(.custom, shortcut: shortcut)
    }

    public func hasRules(for bundle: String, available: Set<Control>? = nil) -> Bool {
        if let available {
            return available.contains { key in
                binding(key, in: bundle).action != .passthrough
                    || Modifier.allCases.contains {
                        binding(key, in: bundle, modifier: $0).action != .passthrough
                    }
            }
        }
        let overrides = profiles[bundle] ?? [:]
        if overrides.values.contains(where: { $0.action != .passthrough }) { return true }
        return profiles[Profile.common]?.contains { key, binding in
            overrides[key] == nil && binding.action != .passthrough
        } == true
    }
}
