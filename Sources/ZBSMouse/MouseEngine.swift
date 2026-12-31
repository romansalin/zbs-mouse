import AppKit
import MouseCore

extension Modifier {
    var flag: CGEventFlags {
        switch self {
        case .command: .maskCommand
        case .control: .maskControl
        case .option: .maskAlternate
        case .shift: .maskShift
        }
    }
}

@MainActor
final class MouseEngine {
    enum State: Equatable {
        case idle, running
        case blocked(String, Access.Issue)
    }
    private struct Target: Equatable {
        let pid: pid_t
        let bundle: String
    }
    var onUserDisable: (() -> Void)?
    private var port: CFMachPort?
    private var target: Target?
    private var hardware = Hardware()
    private var config = Configuration(mice: [:])
    private var router = Router()
    private static let mask = [CGEventType.scrollWheel, .otherMouseDown, .otherMouseUp, .otherMouseDragged]
        .reduce(UInt64.zero) { $0 | (UInt64(1) << $1.rawValue) }

    func stop() {
        if let port { CFMachPortInvalidate(port) }
        port = nil
        target = nil
        router = Router()
    }

    func update(config: Configuration, hardware: Hardware, paused: Bool) -> State {
        self.config = config
        self.hardware = hardware
        guard !paused,
            let app = NSWorkspace.shared.frontmostApplication,
            let id = app.bundleIdentifier, id != Bundle.main.bundleIdentifier,
            hardware.names.keys.contains(where: { key in
                guard let mouse = config.mice[key] else { return false }
                return mouse.enabled && mouse.hasRules(for: id, available: hardware.controls[key] ?? [])
            })
        else {
            stop()
            return .idle
        }
        if let issue = Access.issue(for: id) {
            stop()
            return .blocked(id, issue)
        }
        let next = Target(pid: app.processIdentifier, bundle: id)
        if target == next, let port, CFMachPortIsValid(port), CGEvent.tapIsEnabled(tap: port) {
            return .running
        }
        stop()

        // Bind to one process. No session-wide tap or keyboard subscription.
        let callback: CGEventTapCallBack = { _, type, event, info in
            guard let info else { return .passUnretained(event) }
            let engine = Unmanaged<MouseEngine>.fromOpaque(info).takeUnretainedValue()
            // The port is attached exclusively to the main run loop below.
            let handled = MainActor.assumeIsolated { engine.handle(type, event: event) }
            return handled ? nil : .passUnretained(event)
        }
        guard
            let tap = CGEvent.tapCreateForPid(
                pid: next.pid, place: .headInsertEventTap, options: .defaultTap,
                eventsOfInterest: Self.mask, callback: callback,
                userInfo: Unmanaged.passUnretained(self).toOpaque())
        else { return .blocked(id, .tap) }
        guard let source = CFMachPortCreateRunLoopSource(nil, tap, 0) else {
            CFMachPortInvalidate(tap)
            return .blocked(id, .tap)
        }
        port = tap
        target = next
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
        return CGEvent.tapIsEnabled(tap: tap) ? .running : .blocked(id, .tap)
    }

    private func handle(_ type: CGEventType, event: CGEvent) -> Bool {
        if type == .tapDisabledByUserInput {
            stop()
            onUserDisable?()
            return false
        }
        if type == .tapDisabledByTimeout {
            stop()
            return false
        }
        guard let target, let sender = MouseInput.sender(event), let key = hardware.senders[sender],
            let mouse = config.mice[key], mouse.enabled,
            let input = MouseInput(event, sender: sender, reversed: mouse.reverseTilt),
            hardware.controls[key]?.contains(input.control) == true
        else { return false }
        let binding = mouse.binding(input.control, in: target.bundle, modifier: input.modifier)
        let decision = router.route(
            sender: sender, control: input.control, phase: input.phase,
            binding: binding, bundle: target.bundle, time: Double(event.timestamp) / 1e9,
            modifier: input.modifier)
        switch decision {
        case .pass: return false
        case .consume: return true
        case .send(let shortcut):
            guard let code = Shortcut.codes[shortcut.key],
                let down = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: true),
                let up = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: false)
            else { return false }
            let flags = shortcut.modifiers.reduce(CGEventFlags()) { $0.union($1.flag) }
            down.flags = flags
            up.flags = flags
            down.postToPid(target.pid)
            up.postToPid(target.pid)
            return true
        }
    }
}
