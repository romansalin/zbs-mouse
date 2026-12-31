import Foundation

/// Reads only the input usages needed for remapping. This is the static USB
/// HID report descriptor, never a report containing actual user input.
public enum Capabilities {
    private struct Globals {
        var page = 0
        var count = 0
        var size = 0
    }

    private struct Usage {
        let page: Int
        let id: Int
    }

    /// Explicit usages and ranges occupy consecutive fields of the same Input item.
    private struct UsageRange {
        let page: Int
        let ids: ClosedRange<Int>

        func collect(upTo count: Int, into result: inout Set<Control>) {
            let last = min(ids.upperBound, ids.lowerBound + count - 1)
            switch page {
            case 9:
                let lower = max(ids.lowerBound, Control.buttonNumbers.lowerBound)
                let upper = min(last, Control.buttonNumbers.upperBound)
                guard lower <= upper else { return }
                for number in lower...upper {
                    if let button = Control(hidButton: number) { result.insert(button) }
                }
            case 12 where ids.lowerBound <= 0x238 && last >= 0x238:
                result.formUnion([.tiltLeft, .tiltRight])  // Consumer AC Pan
            default: break
            }
        }
    }

    public static func controls(in descriptor: Data) -> Set<Control> {
        // Bound work for malformed peripheral descriptors. No report counts
        // or ranges from the device are used to allocate storage.
        guard !descriptor.isEmpty, descriptor.count <= 65535 else { return [] }
        var globals = Globals()
        var stack = [Globals]()
        var collections = [Bool]()
        var minimum: Usage?
        var usages = [UsageRange]()
        var result = Set<Control>()
        var cursor = descriptor.startIndex
        while cursor < descriptor.endIndex {
            let prefix = Int(descriptor[cursor])
            cursor += 1
            guard prefix != 0xfe else { return [] }  // Unsupported long item
            let length = [0, 1, 2, 4][prefix & 3]
            guard descriptor.endIndex - cursor >= length else { return [] }
            var value = 0
            for byte in 0..<length { value |= Int(descriptor[cursor + byte]) << (byte * 8) }
            cursor += length
            let usage = Usage(page: length == 4 ? value >> 16 : globals.page, id: value & 0xffff)
            switch prefix & 0xfc {
            case 0x04: globals.page = value
            case 0x74: globals.size = value
            case 0x94: globals.count = value
            case 0xa4: stack.append(globals)
            case 0xb4:
                guard let old = stack.popLast() else { return [] }
                globals = old
            case 0x08: usages.append(UsageRange(page: usage.page, ids: usage.id...usage.id))
            case 0x18: minimum = usage
            case 0x28:
                if let first = minimum, first.page == usage.page, first.id <= usage.id {
                    usages.append(UsageRange(page: first.page, ids: first.id...usage.id))
                }
                minimum = nil
            case 0xa0:
                let isMouse = usages.contains { $0.page == 1 && $0.ids.contains(2) }
                collections.append(value == 1 ? isMouse : collections.last ?? false)
            case 0xc0:
                guard collections.popLast() != nil else { return [] }
            case 0x80:
                if collections.last == true && value & 3 == 2 && globals.count > 0 && globals.size > 0 {
                    var remaining = globals.count
                    for entry in usages {
                        guard remaining > 0 else { break }
                        entry.collect(upTo: remaining, into: &result)
                        remaining -= entry.ids.count
                    }
                }
            default: break
            }
            if prefix & 0x0c == 0 {
                usages.removeAll(keepingCapacity: true)
                minimum = nil
            }
        }
        return collections.isEmpty && stack.isEmpty ? result : []
    }
}
