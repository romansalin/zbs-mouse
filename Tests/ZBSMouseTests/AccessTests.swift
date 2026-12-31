import MouseCore
import Testing

@testable import ZBSMouse

@MainActor
struct AccessTests {
    @Test func errorsBelongToTheSelectedProfile() {
        #expect(Model.profileIssue(Profile.safari, permission: nil, failedTap: Profile.chrome) == nil)
        #expect(Model.profileIssue(Profile.safari, permission: nil, failedTap: Profile.safari) == .tap)
        #expect(Model.profileIssue(Profile.safari, permission: .shortcuts, failedTap: nil) == .shortcuts)
        #expect(Model.profileIssue(Profile.safari, permission: .target, failedTap: Profile.safari) == .target)
    }

    @Test func commonProfileIsNeverAnAccessTarget() {
        #expect(!Access.allowed(for: Profile.common))
        #expect(!Access.allowed(for: ""))
        #expect(Model.profileIssue(Profile.common, permission: .target, failedTap: nil) == nil)
    }

    @Test func targetedCheckAvailableOnNewSystem() {
        if #available(macOS 27.3, *) {
            #expect(Access.supportsTargetRequest)
        }
    }
}
