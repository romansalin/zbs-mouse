import AppKit
import MouseCore
import Observation

@Observable @MainActor
final class Model {
    /// A dialog can outlive the selection that opened it, including on hot-plug.
    struct EditTarget: Identifiable, Hashable {
        let device: String
        let profile: String
        let layer: Modifier?
        let connected: Bool
        let revision: UUID
        var id: Self { self }
    }

    let updates = Updates()
    private(set) var config = Configuration(mice: [:])
    private var revision = UUID()
    private(set) var hardware = Hardware()
    private(set) var state: MouseEngine.State = .idle
    let login = LoginItem()
    private(set) var accessIssue: Access.Issue?
    @ObservationIgnored private var failedTaps: Set<String> = []
    private var configError: Error?
    var loadError: String? {
        guard let error = configError else { return nil }
        if let problem = error as? Configuration.Problem { return tr(problem.localizedDescription) }
        if error is DecodingError { return tr("Check the JSON format and values in your configuration.") }
        if let io = error as? CocoaError, io.code == .fileReadNoSuchFile {
            return tr("The configuration file is missing.")
        }
        return tr("Cannot access the configuration file. Check its location and permissions.")
    }
    var notice: String?
    var paused = false { didSet { refresh() } }
    var device = "" {
        didSet {
            if device != oldValue {
                detected = nil
                checkProfile()
            }
        }
    }
    var profile = Profile.safari {
        didSet { if profile != oldValue { checkProfile() } }
    }
    var layer: Modifier?
    var editTarget: EditTarget {
        EditTarget(
            device: device, profile: profile, layer: layer, connected: hardware.names[device] != nil,
            revision: revision)
    }
    struct Detection: Equatable {
        let control: Control
        let time: TimeInterval
    }
    var detected: Detection?
    @ObservationIgnored private var lastScroll: (sender: UInt64, time: TimeInterval)?
    var available: Set<Control> {
        guard hardware.names[device] != nil else { return [] }
        return mouse?.available(reported: hardware.controls[device] ?? []) ?? []
    }
    var wheelControls: [Control] {
        let controls = available
        return [Control.tiltLeft, .tiltRight, .middle].filter(controls.contains)
    }
    var additionalButtons: [Control] {
        let controls = available
        return Control.additionalButtons.filter(controls.contains)
    }
    func title(for control: Control) -> String {
        mouse?.controlNames?[control.rawValue] ?? control.title
    }
    func rename(_ control: Control, to name: String?, at target: EditTarget) {
        guard available.contains(control) else { return }
        edit(at: target) { $0.rename(control, to: name) }
    }
    var supportsTilt: Bool {
        !available.isDisjoint(with: [.tiltLeft, .tiltRight])
    }
    @ObservationIgnored private let engine = MouseEngine()
    @ObservationIgnored private var file: ConfigFile
    @ObservationIgnored private var observers: [Any] = []
    @ObservationIgnored private var watcher: DeviceWatcher?
    @ObservationIgnored private var scan: Task<Void, Never>?
    @ObservationIgnored private var monitor: Any?
    @ObservationIgnored private var task: Task<Void, Never>?

    init(configURL: URL = Model.url) {
        file = ConfigFile(url: configURL)
    }

    static var url: URL {
        #if DEBUG
            FileManager.default.homeDirectoryForCurrentUser.appending(
                path: ".config/zbs-mouse-debug/config.json")
        #else
            FileManager.default.homeDirectoryForCurrentUser.appending(path: ".config/zbs-mouse/config.json")
        #endif
    }

    func start() {
        guard task == nil else { return }
        login.start(hasConfiguration: FileManager.default.fileExists(atPath: file.url.path))
        updates.start()
        engine.onUserDisable = { [weak self] in self?.paused = true }
        reload(firstRun: true)
        let workspace = NSWorkspace.shared.notificationCenter
        observers = [NSWorkspace.didActivateApplicationNotification, NSWorkspace.didWakeNotification].map {
            name in
            workspace.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated {
                    if name == NSWorkspace.didWakeNotification { self?.scanDevices() }
                    self?.refresh()
                }
            }
        }
        let watcher = DeviceWatcher { [weak self] in self?.scanDevices() }
        self.watcher = watcher
        let watching = watcher.start()
        scanDevices()
        task = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(5), tolerance: .seconds(1))
                guard !Task.isCancelled, let self else { return }
                if !watching { scanDevices() }
                // Recover from invalidated taps or a changed permission.
                if state != .idle || NSApp.isActive { refresh() }
            }
        }
    }

    private func scanDevices() {
        scan?.cancel()
        scan = Task { [weak self] in
            // Let the event driver attach before collecting its sender IDs.
            try? await Task.sleep(for: .milliseconds(300))
            guard !Task.isCancelled else { return }
            let snapshot = await Task.detached(priority: .utility) { Hardware.scan() }.value
            guard !Task.isCancelled, let self else { return }
            updateHardware(snapshot)
        }
    }

    func updateHardware(_ snapshot: Hardware) {
        hardware = snapshot
        discover()
        if let detected, !available.contains(detected.control) { self.detected = nil }
        refresh()
    }

    func stop() {
        task?.cancel()
        task = nil
        scan?.cancel()
        watcher?.stop()
        watcher = nil
        for observer in observers { NSWorkspace.shared.notificationCenter.removeObserver(observer) }
        observers.removeAll()
        inspect(false)
        engine.stop()
    }

    // Only events in this app's own windows. Useful before granting any permissions.
    func inspect(_ enabled: Bool) {
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
        detected = nil
        guard enabled else { return }
        checkProfile()
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.scrollWheel, .otherMouseDown]) {
            [weak self] incoming in
            guard let self, let event = incoming.cgEvent,
                let sender = MouseInput.sender(event),
                let input = MouseInput(event, sender: sender, reversed: mouse?.reverseTilt ?? false)
            else {
                return incoming
            }
            identify(input)
            return incoming
        }
    }

    func identify(_ input: MouseInput, at time: TimeInterval = ProcessInfo.processInfo.systemUptime) {
        guard hardware.senders[input.sender] == device, hardware.names[device] != nil,
            input.phase == .down || input.phase == .scroll
        else { return }
        if input.phase == .scroll {
            let previous = lastScroll
            lastScroll = (input.sender, time)
            if let previous, previous.sender == input.sender, detected?.control == input.control,
                time >= previous.time, time - previous.time < Router.scrollRepeatInterval
            {
                return
            }
        }
        if !available.contains(input.control) {
            guard edit(at: editTarget, { $0.learn(input.control) }) else { return }
        }
        detected = Detection(control: input.control, time: time)
    }

    func refresh() {
        login.refresh()
        var active = hardware
        for id in hardware.names.keys {
            if let mouse = config.mice[id] {
                active.controls[id] = mouse.available(reported: hardware.controls[id] ?? [])
            }
        }
        let result = engine.update(config: config, hardware: active, paused: paused || loadError != nil)
        state = result
        switch result {
        case .idle:
            break
        case .running(let bundle):
            failedTaps.remove(bundle)
        case .blocked(let bundle, let issue):
            if issue == .tap { failedTaps.insert(bundle) } else { failedTaps.remove(bundle) }
        }
        if NSApp?.isActive == true || monitor != nil { checkProfile() }
    }

    private func checkProfile() {
        guard !paused, loadError == nil, let mouse, mouse.enabled,
            mouse.hasRules(for: profile, available: available)
        else {
            accessIssue = nil
            return
        }
        if profile == Profile.common {
            // Common rules inherit the foreground application's permission.
            accessIssue = nil
        } else {
            accessIssue = Self.profileIssue(
                profile, permission: Access.route(for: profile).issue, failedTaps: failedTaps)
        }
    }

    static func profileIssue(
        _ profile: String, permission: Access.Issue?, failedTaps: Set<String>
    ) -> Access.Issue? {
        guard profile != Profile.common else { return nil }
        return permission ?? (failedTaps.contains(profile) ? .tap : nil)
    }

    func reload(firstRun: Bool = false) {
        do {
            if firstRun && !FileManager.default.fileExists(atPath: file.url.path) {
                try file.save(Configuration())
            }
            config = try file.load()
            detected = nil
            revision = UUID()
            configError = nil
            discover()
        } catch { configError = error }
        refresh()
    }

    private func discover() {
        guard loadError == nil else { return }
        if hardware.names.keys.contains(where: { config.mice[$0] == nil }) {
            var next = config
            next.discover(hardware.names, installed: installedPresets, controls: hardware.controls)
            do {
                try file.save(next)
                config = next
            } catch {
                configError = error
                return
            }
        }
        if hardware.names[device] == nil, let connected = hardware.names.keys.sorted().first {
            device = connected
        }
        if mouse == nil { device = ids.first ?? "" }
        if let mouse, mouse.profiles[profile] == nil { profile = Profile.common }
    }

    private var installedPresets: Set<String> {
        Set(Profile.presets.filter { NSWorkspace.shared.urlForApplication(withBundleIdentifier: $0) != nil })
    }

    var mouse: Mouse? { config.mice[device] }
    var ids: [String] { Set(config.mice.keys).union(hardware.names.keys).sorted() }
    var profiles: [String] {
        (mouse?.profiles.keys.map { $0 } ?? []).sorted { lhs, rhs in
            if lhs == Profile.common || rhs == Profile.common { return lhs == Profile.common && rhs != lhs }
            return lhs < rhs
        }
    }

    @discardableResult
    func edit(at target: EditTarget, _ body: (inout Mouse) -> Void) -> Bool {
        guard target == editTarget, loadError == nil, var updated = mouse else { return false }
        var next = config
        body(&updated)
        next.mice[target.device] = updated
        do {
            try file.save(next)
            config = next
        } catch { configError = error }
        refresh()
        return loadError == nil
    }

    func binding(_ key: Control) -> Binding? {
        mouse?.profiles[profile]?[Mouse.slot(key, modifier: layer)]
    }

    var namedShortcuts: [String: Shortcut] { mouse?.namedShortcuts?[profile] ?? [:] }
    var shortcutNames: [String] {
        namedShortcuts.keys.sorted { $0.localizedStandardCompare($1) == .orderedAscending }
    }

    func saveShortcut(
        _ shortcut: Shortcut, name: String, for control: Control, at target: EditTarget
    ) {
        guard available.contains(control) else { return }
        let key = Mouse.slot(control, modifier: target.layer)
        edit(at: target) { mouse in
            if name.isEmpty {
                mouse.profiles[target.profile]?[key] = Binding(.custom, shortcut: shortcut)
            } else if mouse.saveShortcut(shortcut, named: name, in: target.profile) {
                mouse.profiles[target.profile]?[key] = Binding(named: name)
            }
        }
    }

    func bind(_ control: Control, to value: Binding?, at target: EditTarget) {
        guard available.contains(control) else { return }
        if let name = value?.shortcutName, namedShortcuts[name] == nil { return }
        let key = Mouse.slot(control, modifier: target.layer)
        edit(at: target) { $0.profiles[target.profile]?[key] = value }
    }

    func removeProfile(at target: EditTarget) {
        guard target.profile != Profile.common else { return }
        if edit(at: target, { $0.removeProfile(target.profile) }) { profile = Profile.common }
    }

    func addApplication() {
        let target = editTarget
        let picker = NSOpenPanel()
        picker.prompt = tr("Add app")
        picker.allowedContentTypes = [.application]
        picker.directoryURL = URL(filePath: "/Applications")
        picker.allowsMultipleSelection = false
        picker.canChooseDirectories = false
        guard picker.runModal() == .OK, target == editTarget else { return }
        guard let url = picker.url, let id = Bundle(url: url)?.bundleIdentifier,
            id != Bundle.main.bundleIdentifier
        else {
            notice = tr("Choose another application.")
            return
        }
        addProfile(id, at: target)
    }

    func addProfile(_ id: String, at target: EditTarget) {
        guard target == editTarget, loadError == nil else { return }
        if mouse?.profiles[id] == nil {
            edit(at: target) { $0.addProfile(id, supportsTilt: supportsTilt) }
        }
        if mouse?.profiles[id] != nil { profile = id }
    }
}
