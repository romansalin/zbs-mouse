import MouseCore
import Testing

@testable import ZBSMouse

@MainActor
struct AccessTests {
    @Test func errorsBelongToTheSelectedProfile() {
        #expect(Model.profileIssue(Profile.safari, permission: nil, failedTaps: [Profile.chrome]) == nil)
        #expect(Model.profileIssue(Profile.safari, permission: nil, failedTaps: [Profile.safari]) == .tap)
        #expect(Model.profileIssue(Profile.safari, permission: .shortcuts, failedTaps: []) == .shortcuts)
        #expect(
            Model.profileIssue(Profile.safari, permission: .target, failedTaps: [Profile.safari]) == .target)
    }

    @Test func scopedAuthorizationIsPerTarget() {
        for id in Profile.presets {
            let route = Access.route(authorized: id == Profile.safari, canPost: false, scoped: true)
            if id == Profile.safari {
                #expect(route == .processTap)
            } else {
                #expect(route == .blocked(.target))
            }
        }
        #expect(Access.route(authorized: false, canPost: true, scoped: true) == .blocked(.target))
        #expect(Access.route(authorized: true, canPost: true, scoped: true) == .postToPID)
        #expect(Access.route(authorized: true, canPost: false, scoped: false) == .blocked(.shortcuts))
    }

    @Test func commonProfileIsNeverAnAccessTarget() {
        #expect(!Access.allowed(for: Profile.common))
        #expect(!Access.allowed(for: ""))
        #expect(Model.profileIssue(Profile.common, permission: .target, failedTaps: []) == nil)
    }

    @Test func targetedCheckAvailableOnNewSystem() {
        if #available(macOS 27.3, *) {
            #expect(Access.supportsTargetRequest)
        }
    }
}
