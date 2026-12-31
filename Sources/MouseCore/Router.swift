import Foundation

public enum Phase: Sendable { case down, up, drag, scroll }
public enum Decision: Equatable, Sendable {
    case pass, consume
    case send(Shortcut)
}

/// One instance per active process. Times are monotonic, in seconds.
public struct Router {
    public static let scrollRepeatInterval: TimeInterval = 0.16
    private struct Press: Hashable {
        let sender: UInt64
        let button: Control
    }
    private var consumed: Set<Press> = []
    private var lastTilt: [UInt64: (Control, Modifier?, Decision, Double)] = [:]
    public init() {}

    /// A process tap may survive a disconnect while another mouse is still in use.
    public mutating func reconcileSenders(from previous: [UInt64: String], to current: [UInt64: String]) {
        guard previous != current else { return }
        func unchanged(_ sender: UInt64) -> Bool {
            guard let id = current[sender] else { return false }
            return previous[sender] == id
        }
        consumed = consumed.filter { unchanged($0.sender) }
        lastTilt = lastTilt.filter { unchanged($0.key) }
    }

    public mutating func route(
        sender: UInt64, control: Control, phase: Phase,
        binding: Binding, bundle: String, time: Double, modifier: Modifier? = nil,
        deliver: (Shortcut) -> Bool = { _ in true }
    ) -> Decision {
        let press = Press(sender: sender, button: control)
        switch phase {
        case .up: return consumed.remove(press) != nil ? .consume : .pass
        case .drag: return consumed.contains(press) ? .consume : .pass
        case .down: consumed.remove(press)
        case .scroll: break
        }
        // A passthrough or failed tilt also ends the previous burst for this mouse.
        let last = phase == .scroll ? lastTilt.removeValue(forKey: sender) : nil
        guard binding.action != .passthrough else { return .pass }
        let command: Decision
        if binding.action == .disabled {
            command = .consume
        } else if let shortcut = binding.resolved(in: bundle) {
            command = .send(shortcut)
        } else {
            return .pass
        }

        // Consume rapid wheel repeats until release (a quiet gap).
        if let (previous, layer, action, stamp) = last, previous == control, layer == modifier,
            action == command, time >= stamp, time - stamp < Self.scrollRepeatInterval
        {
            lastTilt[sender] = (control, modifier, command, time)
            return .consume
        }
        // Only suppress subsequent mouse events if the initial action was handled.
        if case .send(let shortcut) = command, !deliver(shortcut) { return .pass }
        if phase == .scroll {
            lastTilt[sender] = (control, modifier, command, time)
        } else {
            consumed.insert(press)
        }
        return command
    }
}
