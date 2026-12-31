import Foundation

public enum Control: String, CaseIterable, Codable, Sendable {
    case tiltLeft, tiltRight, middle, back, forward

    public init?(button: Int64) {
        switch button {
        case 2: self = .middle
        case 3: self = .back
        case 4: self = .forward
        default: return nil
        }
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

    public init(_ action: Action, shortcut: Shortcut? = nil) {
        self.action = action
        self.shortcut = shortcut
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
    public private(set) var learnedControls: [Control]?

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

    public static func slot(_ control: Control, modifier: Modifier?) -> String {
        if let modifier { return modifier.rawValue + "+" + control.rawValue }
        return control.rawValue
    }

    public func binding(_ control: Control, in bundle: String, modifier: Modifier? = nil) -> Binding {
        let key = Self.slot(control, modifier: modifier)
        return profiles[bundle]?[key] ?? profiles[Profile.common]?[key] ?? Binding(.passthrough)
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
