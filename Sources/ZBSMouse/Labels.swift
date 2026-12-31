import Foundation
import MouseCore
import Observation

@Observable @MainActor
final class Language {
    static let shared = Language()
    private(set) var bundle: Bundle
    var current: String {
        didSet {
            UserDefaults.standard.set(current, forKey: "language")
            bundle = Self.resolve(current)
        }
    }

    private init() {
        let preference = UserDefaults.standard.string(forKey: "language") ?? "auto"
        current = preference
        bundle = Self.resolve(preference)
    }

    static func resolve(_ language: String) -> Bundle {
        let supported = ["en", "ru", "zh-Hans", "zh-Hant"]
        guard supported.contains(language),
            let url = Bundle.main.url(forResource: language, withExtension: "lproj"),
            let bundle = Bundle(url: url)
        else { return .main }
        return bundle
    }
}

@MainActor func tr(_ key: String) -> String {
    Language.shared.bundle.localizedString(forKey: key, value: key, table: nil)
}

extension Control {
    @MainActor var title: String {
        switch self {
        case .tiltLeft: tr("Tilt left")
        case .tiltRight: tr("Tilt right")
        case .middle: tr("Middle click")
        case .back: tr("Back button")
        case .forward: tr("Forward button")
        }
    }
    var icon: String {
        switch self {
        case .tiltLeft: "arrow.left"
        case .tiltRight: "arrow.right"
        case .middle: "computermouse"
        case .back: "chevron.backward.square"
        case .forward: "chevron.forward.square"
        }
    }
}

extension Modifier {
    @MainActor var accessibilityTitle: String {
        switch self {
        case .command: tr("Command key")
        case .control: tr("Control key")
        case .option: tr("Option key")
        case .shift: tr("Shift key")
        }
    }

    var symbol: String {
        switch self {
        case .control: "⌃"
        case .option: "⌥"
        case .shift: "⇧"
        case .command: "⌘"
        }
    }
}

extension Shortcut {
    // Keep the physical key identifiers stable in JSON regardless of the display language.
    @MainActor static func keyTitle(_ key: String) -> String {
        switch key {
        case "Return": tr("Return")
        case "Space": tr("Space")
        case "Delete": tr("Delete")
        case "Tab": tr("Tab")
        case "Esc": tr("Esc")
        case "Home": tr("Home")
        case "End": tr("End")
        case "Page Up": tr("Page Up")
        case "Page Down": tr("Page Down")
        default: key
        }
    }

    @MainActor var title: String {
        Modifier.allCases.filter { modifiers.contains($0) }.map(\.symbol).joined() + Self.keyTitle(key)
    }
}

extension Action {
    @MainActor var title: String {
        switch self {
        case .passthrough: tr("System default")
        case .disabled: tr("Disable button")
        case .custom: tr("Custom shortcut…")
        case .previousTab: tr("Previous tab")
        case .nextTab: tr("Next tab")
        case .newTab: tr("New tab")
        case .closeTab: tr("Close tab")
        case .reopenTab: tr("Reopen closed tab")
        case .back: tr("Go back")
        case .forward: tr("Go forward")
        case .reload: tr("Reload page")
        case .address: tr("Focus address bar")
        case .previousPane: tr("Previous pane")
        case .nextPane: tr("Next pane")
        case .splitVertical: tr("Split vertically")
        case .splitHorizontal: tr("Split horizontally")
        case .copy: tr("Copy")
        case .paste: tr("Paste")
        case .cut: tr("Cut")
        case .undo: tr("Undo")
        case .redo: tr("Redo")
        case .selectAll: tr("Select all")
        case .find: tr("Find")
        case .newWindow: tr("New window")
        case .minimize: tr("Minimize")
        case .fullscreen: tr("Toggle full screen")
        case .hide: tr("Hide application")
        }
    }
}
