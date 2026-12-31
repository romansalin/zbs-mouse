import Foundation
import ServiceManagement
import Testing

@testable import ZBSMouse

@MainActor
struct LoginItemTests {
    private let id = "dev.romansalin.zbs-mouse"
    private let installed = URL(filePath: "/Applications/ZBS Mouse.app")

    @Test func loginControlsRequireAnInstalledCopy() {
        #expect(LoginItem.isInstalled(at: installed))
        #expect(
            LoginItem.isInstalled(
                at: FileManager.default.homeDirectoryForCurrentUser
                    .appending(path: "Applications/ZBS Mouse.app")))
        for path in [
            "/Volumes/ZBS Mouse/ZBS Mouse.app", "/Users/test/Downloads/ZBS Mouse.app",
            "/tmp/Applications/ZBS Mouse.app", "/Applications/../tmp/ZBS Mouse.app",
        ] {
            #expect(!LoginItem.isInstalled(at: URL(filePath: path)))
        }
    }

    @Test func registersOnceAfterMovingIntoApplications() throws {
        let suite = "test.zbsmouse.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        var calls = 0
        func launch(_ bundle: String, _ url: URL) throws {
            try LoginItem.registerOnce(
                bundleID: bundle, location: url, status: .notRegistered, defaults: defaults,
                hasConfiguration: url == installed
            ) { calls += 1 }
        }
        try launch(id + ".debug", installed)
        try launch(id + ".scopedtest", installed)
        try launch(id, URL(filePath: "/Volumes/ZBS Mouse/ZBS Mouse.app"))
        try launch(id, URL(filePath: "/tmp/.build/ZBS Mouse.app"))
        #expect(calls == 0)
        try launch(id, installed)
        #expect(calls == 1)
        // The user has removed the login item in System Settings.
        try launch(id, installed)
        #expect(calls == 1)
    }

    @Test func respectsExistingRegistrationAndSystemApproval() throws {
        for state in [SMAppService.Status.enabled, .requiresApproval] {
            let suite = "test.zbsmouse.\(UUID().uuidString)"
            let defaults = try #require(UserDefaults(suiteName: suite))
            defer { defaults.removePersistentDomain(forName: suite) }
            let location = FileManager.default.homeDirectoryForCurrentUser.appending(
                path: "Applications/ZBS Mouse.app")
            var calls = 0
            for current in [state, .notRegistered] {
                try LoginItem.registerOnce(
                    bundleID: id, location: location, status: current, defaults: defaults,
                    hasConfiguration: false
                ) { calls += 1 }
            }
            #expect(calls == 0)
        }
    }

    @Test func previousInstallKeepsItsOptOut() throws {
        let suite = "test.zbsmouse.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        for hasConfig in [true, false] {
            try LoginItem.registerOnce(
                bundleID: id, location: installed, status: .notRegistered, defaults: defaults,
                hasConfiguration: hasConfig
            ) { Issue.record("An existing installation must keep its login preference") }
        }
    }

    @Test func freshInstallationRegistersOnceEvenWhenRegistrationFails() throws {
        let suite = "test.zbsmouse.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        var calls = 0
        for _ in 0..<2 {
            try? LoginItem.registerOnce(
                bundleID: id, location: installed, status: .notRegistered, defaults: defaults,
                hasConfiguration: false
            ) {
                calls += 1
                throw CocoaError(.userCancelled)
            }
        }
        #expect(calls == 1)
    }
}
