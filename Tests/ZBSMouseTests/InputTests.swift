import AppKit
import MouseCore
import Testing

@testable import ZBSMouse

@MainActor
struct InputTests {
    private func wheel(_ x: Int32, _ y: Int32 = 0) throws -> CGEvent {
        let event = try #require(
            CGEvent(
                scrollWheelEvent2Source: nil, units: .line, wheelCount: 2,
                wheel1: y, wheel2: x, wheel3: 0))
        event.flags = []
        return event
    }

    @Test func unknownSourceIgnored() throws {
        let event = try wheel(1)
        #expect(MouseInput.sender(event) == nil)
    }

    @Test func tiltAndReversal() throws {
        let event = try wheel(1)
        let forward = try #require(MouseInput(event, sender: 1, reversed: false))
        let reverse = try #require(MouseInput(event, sender: 1, reversed: true))
        #expect(forward.control != reverse.control)
        event.flags = [.maskCommand, .maskAlternate]
        #expect(MouseInput(event, sender: 1, reversed: false) == nil)
    }

    @Test func rejectTrackpadAndVertical() throws {
        let vertical = try wheel(0, 2)
        #expect(MouseInput(vertical, sender: 1, reversed: false) == nil)
        let mixed = try wheel(1, 2)
        #expect(MouseInput(mixed, sender: 1, reversed: false) == nil)
        for field: CGEventField in [
            .scrollWheelEventIsContinuous, .scrollWheelEventScrollPhase, .scrollWheelEventMomentumPhase,
        ] {
            let gesture = try wheel(2)
            gesture.setIntegerValueField(field, value: 1)
            #expect(MouseInput(gesture, sender: 1, reversed: false) == nil)
        }
    }

    @Test func quartzNumbersPreserveButtonIdentityThroughRelease() throws {
        for (type, phase): (CGEventType, Phase) in [
            (.otherMouseDown, .down), (.otherMouseDragged, .drag), (.otherMouseUp, .up),
        ] {
            let e = try #require(
                CGEvent(
                    mouseEventSource: nil, mouseType: type,
                    mouseCursorPosition: .zero, mouseButton: .center))
            e.flags = []
            for index: Int64 in 0...32 {
                e.setIntegerValueField(.mouseEventButtonNumber, value: index)
                let input = MouseInput(e, sender: 42, reversed: false)
                if (2...31).contains(index) {
                    #expect(input?.control.buttonNumber == Int(index) + 1)
                    #expect(input?.phase == phase)
                } else {
                    #expect(input == nil)
                }
            }
        }
    }

    @Test func buttonAndModifiers() throws {
        let e = try #require(
            CGEvent(
                mouseEventSource: nil, mouseType: .otherMouseDown,
                mouseCursorPosition: .zero, mouseButton: .center))
        e.flags = [.maskAlternate]
        let click = try #require(MouseInput(e, sender: 42, reversed: false))
        #expect(click.modifier == .option)
        #expect(click.control == .middle)
        e.flags = [.maskControl, .maskShift]
        #expect(MouseInput(e, sender: 42, reversed: false) == nil)
    }
}
