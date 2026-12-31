import Foundation
import MouseCore
import Testing

struct CapabilityTests {
    private func descriptor(buttons: UInt8, pan: Bool = false) -> Data {
        var bytes: [UInt8] = [
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x19, 1, 0x29, buttons, 0x95, buttons, 0x75, 1, 0x81, 2,
        ]
        bytes += [5, 1, 9, 0x38, 0x75, 8, 0x95, 1, 0x81, 6]
        if pan { bytes += [5, 12, 0x0a, 0x38, 2, 0x81, 6] }
        return Data(bytes + [0xc0])
    }

    @Test func standardMice() {
        #expect(Capabilities.controls(in: descriptor(buttons: 2)).isEmpty)
        #expect(Capabilities.controls(in: descriptor(buttons: 3)) == [.middle])
        #expect(Capabilities.controls(in: descriptor(buttons: 4)) == [.middle, .back])
        #expect(Capabilities.controls(in: descriptor(buttons: 5)) == [.middle, .back, .forward])
        #expect(
            Capabilities.controls(in: descriptor(buttons: 5, pan: true)) == [
                .middle, .back, .forward, .tiltLeft, .tiltRight,
            ])
    }

    @Test func otherCollectionsAndMalformedData() {
        var data = descriptor(buttons: 5, pan: true)
        data[3] = 6  // keyboard
        #expect(Capabilities.controls(in: data).isEmpty)
        data[3] = 2
        for end in 0..<data.endIndex {
            #expect(Capabilities.controls(in: data.prefix(end)).isEmpty)
        }
        #expect(Capabilities.controls(in: Data([0xfe, 0xff])).isEmpty)
    }

    @Test func horizontalMappingOnlyForSupportedControls() throws {
        var config = Configuration()
        let id = "1234:5678"
        config.discover([id: "Plain"], installed: Set(Profile.presets), controls: [id: [.middle]])
        let plain = try #require(config.mice[id])
        #expect(!plain.hasRules(for: Profile.safari))
        let tilt = Mouse(name: "Wheel", installed: Set(Profile.presets), supportsTilt: true)
        #expect(!tilt.hasRules(for: Profile.chrome, available: [.middle]))
        #expect(tilt.hasRules(for: Profile.chrome, available: [.tiltRight]))
    }

    @Test func explicitButtonUsagesAndPadding() {
        let data = Data([
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x75, 1, 9, 3, 9, 4, 0x95, 2, 0x81, 2, 9, 5, 0x81, 3, 0xc0,
        ])
        #expect(Capabilities.controls(in: data) == [.middle, .back])
    }

    @Test func missingAndZeroWidthInputsDoNotAdvertiseButtons() {
        let data = Data([
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x95, 1,
            9, 3, 0x81, 2,  // No Report Size
            0x75, 1, 0xa4,  // Save a one-bit field
            0x75, 0, 0x95, 32, 0x19, 1, 0x29, 32, 0x81, 2,
            0xb4, 9, 6, 0x81, 2, 0xc0,  // Restore the one-bit field
        ])
        #expect(Capabilities.controls(in: data).compactMap(\.buttonNumber) == [6])
    }

    @Test func additionalButtonsRequireAReportedUsage() throws {
        for count: UInt8 in [3, 5, 6, 8, 12, 32, 255] {
            let keys = Capabilities.controls(in: descriptor(buttons: count))
            let expected = Array(3...min(32, Int(count)))
            #expect(keys.compactMap(\.buttonNumber).sorted() == expected)
            #expect(keys.count == expected.count)
        }
        // One usage plus two disjoint ranges. Only the first four fields are inputs.
        let sparse = Data([
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x75, 1, 9, 6,
            0x19, 8, 0x29, 9, 0x19, 12, 0x29, 20, 0x95, 4, 0x81, 2,
            9, 22, 0x95, 1, 0x81, 3, 0xc0,
        ])
        #expect(Capabilities.controls(in: sparse).compactMap(\.buttonNumber).sorted() == [6, 8, 9, 12])
    }

    @Test func hugeReportDoesNotCreateUnroutableControls() {
        let descriptor = Data([
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x75, 1, 0x19, 1, 0x2a, 0xff, 0xff,
            0x97, 0xff, 0xff, 0xff, 0xff, 0x81, 2, 0xc0,
        ])
        #expect(Capabilities.controls(in: descriptor).compactMap(\.buttonNumber).sorted() == Array(3...32))
    }
}

@Test func learnedButtonsSurviveRestartWithoutInventingOtherButtons() throws {
    var mouse = Mouse(name: "Test")
    mouse.learn(.back)
    mouse.learn(.back)
    mouse.learn(.tiltRight)
    let restored = try JSONDecoder().decode(Mouse.self, from: JSONEncoder().encode(mouse))
    #expect(restored.available(reported: [.middle]) == [.middle, .back, .tiltLeft, .tiltRight])
    #expect(restored.learnedControls?.count == 3)
    #expect(!restored.hasRules(for: Profile.safari))
}
