import AppKit
import Testing

@testable import ZBSMouse

@MainActor
struct ApplicationTests {
    private func event(_ id: AEEventID) -> NSAppleEventDescriptor {
        NSAppleEventDescriptor(
            eventClass: AEEventClass(kCoreEventClass), eventID: id, targetDescriptor: nil,
            returnID: AEReturnID(kAutoGenerateReturnID), transactionID: AETransactionID(kAnyTransactionID))
    }

    @Test func onlyLoginLaunchStaysInBackground() {
        #expect(!ApplicationDelegate.isLoginLaunch(nil))
        let open = event(kAEOpenApplication)
        #expect(!ApplicationDelegate.isLoginLaunch(open))
        open.setParam(NSAppleEventDescriptor(enumCode: keyAELaunchedAsLogInItem), forKeyword: keyAEPropData)
        #expect(ApplicationDelegate.isLoginLaunch(open))
        let reopen = event(kAEReopenApplication)
        reopen.setParam(NSAppleEventDescriptor(enumCode: keyAELaunchedAsLogInItem), forKeyword: keyAEPropData)
        #expect(!ApplicationDelegate.isLoginLaunch(reopen))
    }

    @Test func eachReopenRequestsProfilesEvenIfOtherWindowsExist() throws {
        let delegate = ApplicationDelegate()
        let app = NSApplication.shared
        #expect(!delegate.applicationShouldTerminateAfterLastWindowClosed(app))
        for visible in [false, true, false] {
            let previous = delegate.windowRequest
            #expect(!delegate.applicationShouldHandleReopen(app, hasVisibleWindows: visible))
            guard case .profiles = delegate.windowRequest else {
                Issue.record("Reopening ZBS Mouse should show its profiles")
                return
            }
            #expect(delegate.windowRequest != previous)
        }
    }
}
