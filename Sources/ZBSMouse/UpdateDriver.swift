import Foundation
import Observation
import Sparkle

/// Sparkle manages the update. Its UI callbacks use the language selected in ZBS Mouse.
@MainActor @Observable
final class UpdateDriver: NSObject, SPUUserDriver {
    enum Step: Equatable {
        case checking, downloading, extracting, ready
        case installing(canRetry: Bool)
        case current(SPUNoUpdateFoundReason)
        case failure(Failure)
        case offer(Offer)
    }

    struct Offer: Equatable {
        let version: String
        let stage: SPUUserUpdateStage
        let critical: Bool
        let informationOnly: Bool
        let details: URL?
    }

    enum Failure: Equatable {
        case verification, network, location, installation, other

        init(_ error: NSError) {
            if error.domain == NSURLErrorDomain {
                self = .network
                return
            }
            guard error.domain == SUSparkleErrorDomain else {
                self = .other
                return
            }
            switch SUError(rawValue: Int32(clamping: error.code)) {
            case .signatureError, .validationError, .appcastParseError: self = .verification
            case .downloadError, .appcastError: self = .network
            case .runningFromDiskImageError, .runningTranslocated, .installationWriteNoPermissionError:
                self = .location
            case .installationError, .fileCopyFailure, .relaunchError: self = .installation
            default: self = .other
            }
        }
    }

    private(set) var step: Step?
    private(set) var availableVersion: String?
    private(set) var progress: Double?
    @ObservationIgnored var onPresent: ((Bool) -> Void)?
    @ObservationIgnored var onDismiss: (() -> Void)?
    @ObservationIgnored private var reply: ((SPUUserUpdateChoice) -> Void)?
    @ObservationIgnored private var expected: Double = 0
    @ObservationIgnored private var received: Double = 0

    private func present(
        _ step: Step, background: Bool = false,
        reply: ((SPUUserUpdateChoice) -> Void)? = nil
    ) {
        self.step = step
        self.reply = reply
        progress = nil
        onPresent?(background)
    }

    func respond(_ choice: SPUUserUpdateChoice) {
        guard let reply else { return }
        if case .installing(canRetry: true) = step {
            reply(choice)
            return
        }
        // Clear the old reply before calling Sparkle. It can present the next step synchronously.
        dismissUpdateInstallation()
        reply(choice)
    }

    func show(_ request: SPUUpdatePermissionRequest, reply: @escaping (SUUpdatePermissionResponse) -> Void) {
        // Checks are opt-in through Settings. Never opt in from an implicit request.
        reply(SUUpdatePermissionResponse(automaticUpdateChecks: false, sendSystemProfile: false))
    }

    func showUserInitiatedUpdateCheck(cancellation: @escaping () -> Void) {
        present(.checking) { _ in cancellation() }
    }

    func showUpdateFound(
        with item: SUAppcastItem, state: SPUUserUpdateState,
        reply: @escaping (SPUUserUpdateChoice) -> Void
    ) {
        guard item.signingValidationStatus == .succeeded else {
            // Dismissing an already staged installation would allow it to finish on quit.
            let rejection: SPUUserUpdateChoice = state.stage == .installing ? .skip : .dismiss
            if state.userInitiated {
                present(.failure(.verification)) { _ in reply(rejection) }
            } else {
                reply(rejection)
            }
            return
        }
        let offer = Offer(
            version: item.displayVersionString, stage: state.stage, critical: item.isCriticalUpdate,
            informationOnly: item.isInformationOnlyUpdate, details: item.infoURL ?? item.releaseNotesURL)
        presentOffer(offer, scheduled: !state.userInitiated, reply: reply)
    }

    func presentOffer(_ offer: Offer, scheduled: Bool, reply: @escaping (SPUUserUpdateChoice) -> Void) {
        availableVersion = scheduled ? offer.version : nil
        present(.offer(offer), background: scheduled) { choice in
            reply(offer.informationOnly && choice == .install ? .dismiss : choice)
        }
    }

    // Release notes open in the browser on request. The updater delegate disables prefetching.
    func showUpdateReleaseNotes(with downloadData: SPUDownloadData) {}
    func showUpdateReleaseNotesFailedToDownloadWithError(_ error: Error) {}

    func showUpdateNotFoundWithError(_ error: Error, acknowledgement: @escaping () -> Void) {
        let number = (error as NSError).userInfo[SPUNoUpdateFoundReasonKey] as? NSNumber
        let reason = number.flatMap { SPUNoUpdateFoundReason(rawValue: $0.int32Value) } ?? .unknown
        present(.current(reason)) { _ in acknowledgement() }
    }

    func showUpdaterError(_ error: Error, acknowledgement: @escaping () -> Void) {
        present(.failure(Failure(error as NSError))) { _ in acknowledgement() }
    }

    func showDownloadInitiated(cancellation: @escaping () -> Void) {
        expected = 0
        received = 0
        present(.downloading) { _ in cancellation() }
    }

    func showDownloadDidReceiveExpectedContentLength(_ length: UInt64) {
        expected = Double(length)
    }

    func showDownloadDidReceiveData(ofLength length: UInt64) {
        received += Double(length)
        progress = expected > 0 ? min(1, received / expected) : nil
    }

    func showDownloadDidStartExtractingUpdate() {
        present(.extracting)
    }

    func showExtractionReceivedProgress(_ value: Double) {
        progress = value.isFinite ? min(1, max(0, value)) : nil
    }

    func showReady(toInstallAndRelaunch reply: @escaping (SPUUserUpdateChoice) -> Void) {
        present(.ready, reply: reply)
    }

    func showInstallingUpdate(
        withApplicationTerminated terminated: Bool, retryTerminatingApplication retry: @escaping () -> Void
    ) {
        if terminated {
            present(.installing(canRetry: false))
        } else {
            present(.installing(canRetry: true)) { _ in retry() }
        }
    }

    func showUpdateInstalledAndRelaunched(_ relaunched: Bool, acknowledgement: @escaping () -> Void) {
        dismissUpdateInstallation()
        acknowledgement()
    }

    func showUpdateInFocus() {
        if step != nil { onPresent?(false) }
    }

    func dismissUpdateInstallation() {
        reply = nil
        availableVersion = nil
        step = nil
        onDismiss?()
    }
}
