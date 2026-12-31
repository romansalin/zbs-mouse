import CryptoKit
import Foundation
import Sparkle
import Testing

@testable import ZBSMouse

struct UpdateTests {
    private let root = URL(filePath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

    private func settings() throws -> [String: Any] {
        let data = try Data(contentsOf: root.appending(path: "Resources/Info.plist"))
        return try #require(
            PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any])
    }

    @MainActor @Test func onlyVersionedReleaseBundlesCanStartSparkle() throws {
        var info = try settings()
        #expect(!Updates.supportsUpdates(info))
        info["ZBSReleaseBuild"] = true
        #expect(Updates.supportsUpdates(info))
        info["CFBundleIdentifier"] = "dev.romansalin.zbs-mouse.debug"
        #expect(!Updates.supportsUpdates(info))
        info["CFBundleIdentifier"] = "dev.romansalin.zbs-mouse.scopedtest"
        #expect(!Updates.supportsUpdates(info))
    }

    @Test func stableUpdatesFollowPrereleases() {
        let versions = ["0.1.0a1", "0.1.0b1", "0.1.0b2", "0.1.0fc1", "0.1.0", "0.1.1"]
        for (earlier, later) in zip(versions, versions.dropFirst()) {
            #expect(
                SUStandardVersionComparator.default.compareVersion(earlier, toVersion: later)
                    == .orderedAscending)
        }
    }

    @Test func privateAndInteractiveByDefault() throws {
        let info = try settings()
        for key in [
            "SUEnableAutomaticChecks", "SUAutomaticallyUpdate", "SUAllowsAutomaticUpdates",
            "SUEnableSystemProfiling", "SUAllowsPackageUpdates",
        ] {
            #expect(info[key] as? Bool == false)
        }
        for key in ["SUVerifyUpdateBeforeExtraction", "SURequireSignedFeed", "SURequireFeedBundleIdentifier"] {
            #expect(info[key] as? Bool == true)
        }
        #expect(info["SUSignedFeedFailureExpirationInterval"] as? Int == 0)
        #expect(info["SUScheduledCheckInterval"] as? Int == 86400)
        #expect(
            info["SUFeedURL"] as? String
                == "https://raw.githubusercontent.com/romansalin/zbs-mouse/main/updates/appcast.xml")
    }

    @Test func appcastMatchesEmbeddedKey() throws {
        let info = try settings()
        let encoded = try #require(info["SUPublicEDKey"] as? String)
        let key = try Curve25519.Signing.PublicKey(rawRepresentation: #require(Data(base64Encoded: encoded)))
        let feed = try Data(contentsOf: root.appending(path: "updates/appcast.xml"))
        let marker = try #require(feed.range(of: Data("<!-- sparkle-signatures:".utf8)))
        let footer = String(decoding: feed[marker.upperBound...], as: UTF8.self)
        let line = try #require(footer.split(separator: "\n").first { $0.hasPrefix("edSignature: ") })
        let signature = try #require(Data(base64Encoded: String(line.dropFirst("edSignature: ".count))))
        let xml = feed.prefix(upTo: marker.lowerBound)
        #expect(key.isValidSignature(signature, for: xml))
        let id = try #require(info["CFBundleIdentifier"] as? String)
        #expect(
            String(decoding: xml, as: UTF8.self).contains(
                "<sparkle:bundleIdentifier>\(id)</sparkle:bundleIdentifier>"))
    }
}
