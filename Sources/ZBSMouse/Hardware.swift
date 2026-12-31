import AppKit
import IOKit
import MouseCore

struct Hardware: Sendable, Equatable {
    var names: [String: String] = [:]
    var controls: [String: Set<Control>] = [:]
    var senders: [UInt64: String] = [:]

    // Read public device properties only. Do not open HID devices for raw input.
    static func scan() -> Hardware {
        var snapshot = Hardware()
        var iterator: io_iterator_t = 0
        guard
            IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("IOHIDDevice"), &iterator)
                == KERN_SUCCESS
        else {
            return snapshot
        }
        defer { IOObjectRelease(iterator) }
        while case let service = IOIteratorNext(iterator), service != 0 {
            defer { IOObjectRelease(service) }
            func property(_ key: String) -> Any? {
                IORegistryEntryCreateCFProperty(service, key as CFString, kCFAllocatorDefault, 0)?
                    .takeRetainedValue()
            }
            guard property("PrimaryUsagePage") as? Int == 1, property("PrimaryUsage") as? Int == 2,
                let vendor = property("VendorID") as? Int, let product = property("ProductID") as? Int,
                vendor > 0, product > 0, vendor <= 65535, product <= 65535
            else { continue }
            let id = Profile.deviceID(vendor: vendor, product: product)
            let name = property("Product") as? String ?? id
            guard !name.localizedCaseInsensitiveContains("trackpad") else { continue }
            snapshot.names[id] = name
            let descriptor = property("ReportDescriptor") as? Data ?? Data()
            snapshot.controls[id, default: []].formUnion(Capabilities.controls(in: descriptor))
            // Quartz may identify the interface or the HID event service under the device.
            snapshot.record(service, id: id)
            var children: io_iterator_t = 0
            if IORegistryEntryCreateIterator(
                service, kIOServicePlane, IOOptionBits(kIORegistryIterateRecursively), &children)
                == KERN_SUCCESS
            {
                defer { IOObjectRelease(children) }
                while case let child = IOIteratorNext(children), child != 0 {
                    snapshot.record(child, id: id)
                    IOObjectRelease(child)
                }
            }
        }
        return snapshot
    }

    private mutating func record(_ service: io_object_t, id: String) {
        var number: UInt64 = 0
        if IORegistryEntryGetRegistryEntryID(service, &number) == KERN_SUCCESS, number != 0 {
            senders[number] = id
        }
    }
}

struct MouseInput {
    let sender: UInt64
    let control: Control
    let phase: Phase
    let modifier: Modifier?

    // Quartz currently puts the IORegistry sender in field 87. This field is
    // undocumented. If unavailable, never guess based on the number of mice.
    static func sender(_ event: CGEvent) -> UInt64? {
        guard let field = CGEventField(rawValue: 87) else { return nil }
        let id = UInt64(bitPattern: event.getIntegerValueField(field))
        return id == 0 ? nil : id
    }

    init?(_ event: CGEvent, sender: UInt64, reversed: Bool) {
        self.sender = sender
        let flags = event.flags.intersection([.maskControl, .maskShift, .maskAlternate, .maskCommand])
        switch flags {
        case []: modifier = nil
        case .maskCommand: modifier = .command
        case .maskControl: modifier = .control
        case .maskShift: modifier = .shift
        case .maskAlternate: modifier = .option
        default:
            guard event.type == .otherMouseUp || event.type == .otherMouseDragged else { return nil }
            modifier = nil
        }
        if event.type == .scrollWheel {
            func delta(_ axis: CGEventField, _ fixed: CGEventField, _ points: CGEventField) -> Double {
                let lines = event.getDoubleValueField(axis)
                if lines != 0 { return lines }
                let fraction = event.getDoubleValueField(fixed)
                return fraction != 0 ? fraction : event.getDoubleValueField(points)
            }
            let isPhased =
                event.getIntegerValueField(.scrollWheelEventScrollPhase) != 0
                || event.getIntegerValueField(.scrollWheelEventMomentumPhase) != 0
            let natural = NSEvent(cgEvent: event)?.isDirectionInvertedFromDevice ?? false
            guard
                let tilt = Control.tilt(
                    horizontal: delta(
                        .scrollWheelEventDeltaAxis2, .scrollWheelEventFixedPtDeltaAxis2,
                        .scrollWheelEventPointDeltaAxis2),
                    vertical: delta(
                        .scrollWheelEventDeltaAxis1, .scrollWheelEventFixedPtDeltaAxis1,
                        .scrollWheelEventPointDeltaAxis1),
                    continuous: event.getIntegerValueField(.scrollWheelEventIsContinuous) != 0,
                    phased: isPhased, inverted: natural != reversed
                )
            else { return nil }
            control = tilt
            phase = .scroll
        } else {
            guard let button = Control(button: event.getIntegerValueField(.mouseEventButtonNumber)) else {
                return nil
            }
            control = button
            switch event.type {
            case .otherMouseDown: phase = .down
            case .otherMouseUp: phase = .up
            case .otherMouseDragged: phase = .drag
            default: return nil
            }
        }
    }
}
