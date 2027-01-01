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
        case idle
        case running(String)
        case blocked(String, Access.Issue)
    }
    private struct Target: Equatable {
        let pid: pid_t
        let bundle: String
        let route: Access.Route
    }
    var onUserDisable: (() -> Void)?
    private var port: CFMachPort?
    private var target: Target?
    private var hardware = Hardware()
    private var profileSource: Configuration?
    private var profiles: [String: ResolvedProfile] = [:]
    private var router = Router()
    private static let mask = [CGEventType.scrollWheel, .otherMouseDown, .otherMouseUp, .otherMouseDragged]
        .reduce(UInt64.zero) { $0 | (UInt64(1) << $1.rawValue) }

    func stop() {
        if let port { CFMachPortInvalidate(port) }
        port = nil
        target = nil
        profileSource = nil
        profiles.removeAll()
        router = Router()
    }

    func update(config: Configuration, hardware: Hardware, paused: Bool) -> State {
        router.reconcileSenders(from: self.hardware.senders, to: hardware.senders)
        let sameDevices = self.hardware.names.keys == hardware.names.keys
        self.hardware = hardware
        guard !paused,
            let app = NSWorkspace.shared.frontmostApplication,
            let id = app.bundleIdentifier, id != Bundle.main.bundleIdentifier
        else {
            stop()
            return .idle
        }
        // The periodic permission check must not re-encode all profiles on
        // the main thread. Always recheck capabilities and permissions below.
        var active = profiles
        if target?.bundle != id || profileSource != config || !sameDevices {
            active = hardware.names.keys.reduce(into: [:]) { result, key in
                guard let mouse = config.mice[key], mouse.enabled else { return }
                result[key] = mouse.resolvedProfile(for: id)
            }
        }
        guard active.contains(where: { $0.value.hasRules(available: hardware.controls[$0.key] ?? []) }) else {
            stop()
            return .idle
        }
        let route = Access.route(for: id)
        if let issue = route.issue {
            stop()
            return .blocked(id, issue)
        }
        let next = Target(pid: app.processIdentifier, bundle: id, route: route)
        if target == next, let port, CFMachPortIsValid(port), CGEvent.tapIsEnabled(tap: port) {
            profileSource = config
            profiles = active
            return .running(id)
        }
        stop()
        profileSource = config
        profiles = active

        // Bind to one process. No session-wide tap or keyboard subscription.
        let callback: CGEventTapCallBack = { proxy, type, event, info in
            guard let info else { return .passUnretained(event) }
            let engine = Unmanaged<MouseEngine>.fromOpaque(info).takeUnretainedValue()
            // The port is attached exclusively to the main run loop below.
            let handled = MainActor.assumeIsolated { engine.handle(type, event: event, proxy: proxy) }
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
        guard CGEvent.tapIsEnabled(tap: tap) else {
            stop()
            return .blocked(id, .tap)
        }
        return .running(id)
    }

    #if DEBUG
        // Probe only the authorized process, without scheduling a callback or sending input.
        static func probeTap(for bundle: String) -> String {
            guard Access.allowed(for: bundle) else { return "not authorized" }
            guard let app = NSRunningApplication.runningApplications(withBundleIdentifier: bundle).first
            else { return "not running" }
            guard
                let tap = CGEvent.tapCreateForPid(
                    pid: app.processIdentifier, place: .headInsertEventTap, options: .defaultTap,
                    eventsOfInterest: mask, callback: { _, _, event, _ in .passUnretained(event) },
                    userInfo: nil)
            else { return "unavailable" }
            defer { CFMachPortInvalidate(tap) }
            return CGEvent.tapIsEnabled(tap: tap) ? "enabled" : "disabled"
        }
    #endif

    private func handle(_ type: CGEventType, event: CGEvent, proxy: CGEventTapProxy) -> Bool {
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
            let profile = profiles[key],
            let input = MouseInput(event, sender: sender, reversed: profile.reverseTilt),
            hardware.controls[key]?.contains(input.control) == true
        else { return false }
        let binding = profile.binding(input.control, modifier: input.modifier)
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == target.pid else { return false }
        let decision = router.route(
            sender: sender, control: input.control, phase: input.phase,
            binding: binding, bundle: target.bundle, time: Double(event.timestamp) / 1e9,
            modifier: input.modifier
        ) { shortcut in
            guard let code = Shortcut.codes[shortcut.key],
                let down = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: true),
                let up = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: false)
            else { return false }
            let flags = shortcut.modifiers.reduce(CGEventFlags()) { $0.union($1.flag) }
            down.flags = flags
            up.flags = flags
            switch target.route {
            case .processTap:
                // The proxy is valid only for this callback on this PID's active tap.
                down.tapPostEvent(proxy)
                up.tapPostEvent(proxy)
            case .postToPID:
                down.postToPid(target.pid)
                up.postToPid(target.pid)
            case .blocked:
                return false
            }
            return true
        }
        return decision != .pass
    }
}
