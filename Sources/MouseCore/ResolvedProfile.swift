import CZBSCore
import Foundation

/// The Rust core resolves inheritance, pass-through exceptions and named
/// shortcuts at profile selection time. Event callbacks only read this table.
public struct ResolvedProfile: Sendable {
    private let rules: [String: Binding]
    public let reverseTilt: Bool

    init(mouse: Mouse, bundle: String) {
        reverseTilt = mouse.reverseTilt
        // An unavailable rule set must leave the original mouse input intact.
        guard !bundle.utf8.contains(0), let encoded = try? JSONEncoder().encode(mouse),
            let json = encoded.withUnsafeBytes({ bytes in
                bundle.withCString { app in
                    zbs_profile(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count, app)
                }
            })
        else {
            rules = [:]
            return
        }
        defer { zbs_profile_free(json) }
        let data = Data(bytes: json, count: strlen(json))
        rules = (try? JSONDecoder().decode([String: Binding].self, from: data)) ?? [:]
    }

    public func binding(_ control: Control, modifier: Modifier? = nil) -> Binding {
        rules[Mouse.slot(control, modifier: modifier)] ?? Binding(.passthrough)
    }

    public func hasRules(available: Set<Control>? = nil) -> Bool {
        guard let available else { return !rules.isEmpty }
        return available.contains { key in
            rules[key.rawValue] != nil
                || Modifier.allCases.contains {
                    rules[Mouse.slot(key, modifier: $0)] != nil
                }
        }
    }
}
