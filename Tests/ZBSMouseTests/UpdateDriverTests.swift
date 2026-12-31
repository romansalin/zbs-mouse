import Foundation
import Sparkle
import Testing

@testable import ZBSMouse

@MainActor
struct UpdateDriverTests {
    @Test func checkAndAcknowledgeOnlyOnce() {
        let driver = UpdateDriver()
        var cancelled = false
        var acknowledged = 0
        driver.showUserInitiatedUpdateCheck { cancelled = true }
        let reason = SPUNoUpdateFoundReason.onLatestVersion
        let error = NSError(
            domain: SUSparkleErrorDomain, code: 1001,
            userInfo: [SPUNoUpdateFoundReasonKey: NSNumber(value: reason.rawValue)])
        driver.showUpdateNotFoundWithError(error) { acknowledged += 1 }
        #expect(driver.step == .current(reason))
        #expect(UpdateDialog.currentMessage(reason, version: "1.2.3").contains("1.2.3"))
        driver.respond(.dismiss)
        driver.respond(.dismiss)
        #expect(!cancelled)
        #expect(acknowledged == 1)
        #expect(driver.step == nil)
    }

    @Test func scheduledOfferWaitsForConsentAndRefocuses() {
        let driver = UpdateDriver()
        var choices: [SPUUserUpdateChoice] = []
        var background: [Bool] = []
        driver.onPresent = { background.append($0) }
        let offer = UpdateDriver.Offer(
            version: "1.2.3", stage: .notDownloaded, critical: false, informationOnly: false, details: nil)
        driver.presentOffer(offer, scheduled: true) { choices.append($0) }
        #expect(driver.availableVersion == "1.2.3")
        driver.showUpdateInFocus()
        #expect(background == [true, false])
        #expect(choices.isEmpty)
        driver.respond(.dismiss)
        #expect(choices == [.dismiss])
        #expect(driver.availableVersion == nil)
    }

    @Test func informationalUpdateNeverInstalls() {
        let driver = UpdateDriver()
        let offer = UpdateDriver.Offer(
            version: "1.0", stage: .notDownloaded, critical: false, informationOnly: true,
            details: URL(filePath: "/tmp"))
        var result: SPUUserUpdateChoice?
        driver.presentOffer(offer, scheduled: false) { result = $0 }
        driver.respond(.install)
        #expect(result == .dismiss)
        #expect(UpdateDialog.detailsURL(offer)?.scheme == "https")
    }

    @Test func downloadProgressAndInstallDecisions() {
        let driver = UpdateDriver()
        var cancelled = false
        driver.showDownloadInitiated { cancelled = true }
        driver.showDownloadDidReceiveData(ofLength: 2)
        #expect(driver.progress == nil)
        driver.showDownloadDidReceiveExpectedContentLength(8)
        driver.showDownloadDidReceiveData(ofLength: 2)
        #expect(driver.progress == 0.5)
        driver.showDownloadDidStartExtractingUpdate()
        driver.respond(.dismiss)
        #expect(!cancelled)
        driver.showExtractionReceivedProgress(0.9)
        #expect(driver.progress == 0.9)
        var choices: [SPUUserUpdateChoice] = []
        driver.showReady { choices.append($0) }
        #expect(choices.isEmpty)
        driver.respond(.skip)
        #expect(choices == [.skip])
        driver.showReady { choices.append($0) }
        driver.respond(.install)
        #expect(choices == [.skip, .install])
        var attempts = 0
        driver.showInstallingUpdate(withApplicationTerminated: false) { attempts += 1 }
        driver.respond(.install)
        driver.respond(.install)
        #expect(attempts == 2)
        driver.dismissUpdateInstallation()
        #expect(driver.step == nil)
    }

    @Test func errorsDoNotExposeSystemLanguageText() {
        let driver = UpdateDriver()
        let error = NSError(domain: SUSparkleErrorDomain, code: Int(SUError.signatureError.rawValue))
        driver.showUpdaterError(error, acknowledgement: {})
        #expect(driver.step == .failure(.verification))
        driver.respond(.dismiss)
        #expect(driver.step == nil)
    }
}
