import Foundation
import IOKit

/// Registry notifications are drained on the main run loop. No device is opened.
@MainActor
final class DeviceWatcher {
    private var port: IONotificationPortRef?
    private var iterators: [io_iterator_t] = []
    private let onChange: @MainActor () -> Void

    init(onChange: @escaping @MainActor () -> Void) {
        self.onChange = onChange
    }

    func start() -> Bool {
        guard let port = IONotificationPortCreate(kIOMainPortDefault) else { return false }
        self.port = port
        guard let source = IONotificationPortGetRunLoopSource(port)?.takeUnretainedValue() else {
            stop()
            return false
        }
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        let callback: IOServiceMatchingCallback = { context, iterator in
            guard let context else { return }
            let watcher = Unmanaged<DeviceWatcher>.fromOpaque(context).takeUnretainedValue()
            MainActor.assumeIsolated {
                watcher.drain(iterator)
                watcher.onChange()
            }
        }
        for type in [kIOFirstMatchNotification, kIOTerminatedNotification] {
            var iterator: io_iterator_t = 0
            guard
                IOServiceAddMatchingNotification(
                    port, type, IOServiceMatching("IOHIDDevice"), callback,
                    Unmanaged.passUnretained(self).toOpaque(), &iterator) == KERN_SUCCESS
            else {
                stop()
                return false
            }
            iterators.append(iterator)
            drain(iterator)
        }
        return true
    }

    private func drain(_ iterator: io_iterator_t) {
        while case let service = IOIteratorNext(iterator), service != 0 { IOObjectRelease(service) }
    }

    func stop() {
        for iterator in iterators { IOObjectRelease(iterator) }
        iterators.removeAll()
        if let port { IONotificationPortDestroy(port) }
        port = nil
    }
}
