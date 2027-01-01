import CZBSCore

public enum Phase: Sendable {
    case down, up, drag, scroll

    fileprivate var value: ZbsPhase {
        switch self {
        case .down: ZBS_DOWN
        case .up: ZBS_UP
        case .drag: ZBS_DRAG
        case .scroll: ZBS_SCROLL
        }
    }
}

public enum Decision: Equatable, Sendable {
    case pass, consume
    case send(Shortcut)
}

extension Modifier {
    fileprivate var layer: ZbsLayer {
        switch self {
        case .control: ZBS_CTRL
        case .shift: ZBS_SHIFT
        case .option: ZBS_ALT
        case .command: ZBS_CMD
        }
    }
}

/// One process tap can receive events from several independent mouse senders.
public struct Router {
    public static let scrollRepeatInterval = Double(zbs_repeat_interval_ns()) / 1e9

    private final class Stream {
        let handle: OpaquePointer?
        init(copying source: Stream? = nil) { handle = zbs_stream_new(source?.handle) }
        deinit { zbs_stream_free(handle) }
    }
    private var streams: [UInt64: Stream] = [:]
    public init() {}

    public mutating func reconcileSenders(from previous: [UInt64: String], to current: [UInt64: String]) {
        guard previous != current else { return }
        streams = streams.filter { sender, _ in
            guard let old = previous[sender] else { return false }
            return current[sender] == old
        }
    }

    public mutating func route(
        sender: UInt64, control: Control, phase: Phase,
        binding: Binding, bundle: String, time: Double, modifier: Modifier? = nil,
        deliver: (Shortcut) -> Bool = { _ in true }
    ) -> Decision {
        guard let nanos = UInt64(exactly: (time * 1e9).rounded()) else { return .pass }
        var event = ZbsEvent()
        event.control = UInt8(control.buttonNumber ?? (control == .tiltLeft ? 1 : 2))
        event.phase = phase.value
        event.layer = modifier?.layer ?? ZBS_NONE
        event.time_ns = nanos
        event.action = binding.action == .disabled ? ZBS_CONSUME : ZBS_PASS
        let shortcut = binding.resolved(in: bundle)
        if let shortcut, let key = Shortcut.codes[shortcut.key] {
            // Quartz key codes fit in 16 bits. Four ordered modifiers fit in 12.
            let flags = shortcut.modifiers.reduce(UInt32.zero) { ($0 << 3) | UInt32($1.layer.rawValue) }
            event.shortcut = UInt32(key) << 16 | flags
            event.action = ZBS_SEND
        }
        // Keep the value semantics of Router when a caller copies its state.
        if !isKnownUniquelyReferenced(&streams[sender, default: Stream()]) {
            streams[sender] = Stream(copying: streams[sender])
        }
        let result = withoutActuallyEscaping(deliver) { send in
            // Rust invokes this callback synchronously, only for an accepted
            // shortcut, and records the press only if delivery succeeds.
            var callback = { shortcut.map(send) ?? false }
            return withUnsafeMutablePointer(to: &callback) { context in
                zbs_route(streams[sender]?.handle, event, context) { opaque in
                    guard let opaque else { return false }
                    return opaque.assumingMemoryBound(to: (() -> Bool).self).pointee()
                }
            }
        }
        switch result {
        case ZBS_CONSUME: return .consume
        case ZBS_SEND: return shortcut.map(Decision.send) ?? .pass
        default: return .pass
        }
    }
}
