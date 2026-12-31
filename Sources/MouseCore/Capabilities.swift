import Foundation

/// Reads only the input usages needed for remapping. This is the static USB
/// HID report descriptor, never a report containing actual user input.
public enum Capabilities {
    private struct Globals {
        var page = 0
        var count = 0
    }

    private struct Usage: Equatable {
        let page: Int
        let id: Int

        var controls: Set<Control> {
            switch (page, id) {
            case (9, 3): [.middle]
            case (9, 4): [.back]
            case (9, 5): [.forward]
            case (12, 0x238): [.tiltLeft, .tiltRight]  // Consumer AC Pan
            default: []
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
        var usages = [Usage]()
        var range: (Usage, Usage)?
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
            case 0x94: globals.count = value
            case 0xa4: stack.append(globals)
            case 0xb4:
                guard let old = stack.popLast() else { return [] }
                globals = old
            case 0x08: usages.append(usage)
            case 0x18: minimum = usage
            case 0x28:
                if let first = minimum, first.page == usage.page, first.id <= usage.id {
                    range = (first, usage)
                }
                minimum = nil
            case 0xa0:
                let isMouse = usages.contains(Usage(page: 1, id: 2))
                collections.append(value == 1 ? isMouse : collections.last ?? false)
            case 0xc0:
                guard collections.popLast() != nil else { return [] }
            case 0x80:
                if collections.last == true && value & 3 == 2 && globals.count > 0 {
                    for entry in usages.prefix(globals.count) { result.formUnion(entry.controls) }
                    if let (first, last) = range {
                        for id in [3, 4, 5, 0x238]
                        where id >= first.id && id <= last.id && id - first.id < globals.count {
                            result.formUnion(Usage(page: first.page, id: id).controls)
                        }
                    }
                }
            default: break
            }
            if prefix & 0x0c == 0 {
                range = nil
                usages.removeAll(keepingCapacity: true)
                minimum = nil
            }
        }
        return collections.isEmpty && stack.isEmpty ? result : []
    }
}
