import Sparkle
import SwiftUI

struct UpdateDialog: View {
    let driver: UpdateDriver

    private var version: String {
        let info = Bundle.main.infoDictionary
        return info?["CFBundleVersion"] as? String ?? info?["CFBundleShortVersionString"] as? String ?? ""
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable().frame(width: 60, height: 60).accessibilityHidden(true)
            if let step = driver.step {
                content(step)
            }
        }
        .padding(24)
        .frame(width: 380, alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
    }

    @ViewBuilder private func content(_ step: UpdateDriver.Step) -> some View {
        switch step {
        case .checking:
            progress(tr("Checking for updates…"), cancellable: true)
        case .downloading:
            progress(tr("Downloading update…"), cancellable: true)
        case .extracting:
            progress(tr("Preparing update…"))
        case .installing(let canRetry):
            progress(tr("Installing update…"))
            if canRetry { button(tr("Retry restart"), .install) }
        case .current(let reason):
            Text(tr("No updates available")).font(.headline)
            Text(Self.currentMessage(reason, version: version))
            button(tr("OK"), .dismiss).keyboardShortcut(.defaultAction)
        case .failure(let failure):
            Text(tr("Update failed")).font(.headline)
            Text(Self.failureMessage(failure))
            button(tr("OK"), .dismiss).keyboardShortcut(.defaultAction)
        case .offer(let offer):
            Text(offer.critical ? tr("Important update available") : tr("Update available")).font(.headline)
            Text(String(format: tr("ZBS Mouse %@ is available. You have %@."), offer.version, version))
            if let url = Self.detailsURL(offer) {
                Link(tr("Release notes"), destination: url)
            }
            if !offer.informationOnly {
                Text(tr("After confirmation, the update can finish installing when you quit."))
                    .foregroundStyle(.secondary).font(.callout)
                button(Self.actionTitle(offer.stage), .install).keyboardShortcut(.defaultAction)
            }
            if offer.stage == .installing {
                button(tr("Install on quit"), .dismiss)
                button(tr("Cancel and skip this version"), .skip).keyboardShortcut(.cancelAction)
            } else {
                button(tr("Remind me later"), .dismiss).keyboardShortcut(.cancelAction)
                if !offer.critical { button(tr("Skip this version"), .skip) }
            }
        case .ready:
            Text(tr("The update is ready to install.")).font(.headline)
            button(tr("Install and restart"), .install).keyboardShortcut(.defaultAction)
            button(tr("Install on quit"), .dismiss)
            button(tr("Cancel update"), .skip).keyboardShortcut(.cancelAction)
        }
    }

    private func button(_ label: String, _ choice: SPUUserUpdateChoice) -> some View {
        Button {
            driver.respond(choice)
        } label: {
            Text(label).frame(maxWidth: .infinity)
        }.controlSize(.large)
    }

    @ViewBuilder private func progress(_ title: String, cancellable: Bool = false) -> some View {
        Text(title).font(.headline)
        ProgressView(value: driver.progress).progressViewStyle(.linear)
        if cancellable { button(tr("Cancel"), .dismiss).keyboardShortcut(.cancelAction) }
    }

    static func detailsURL(_ offer: UpdateDriver.Offer) -> URL? {
        if let url = offer.details, url.scheme == "https", url.host != nil { return url }
        return URL(string: "https://github.com/romansalin/zbs-mouse/releases")
    }

    static func actionTitle(_ stage: SPUUserUpdateStage) -> String {
        switch stage {
        case .notDownloaded: tr("Download and install")
        case .downloaded: tr("Install update")
        case .installing: tr("Install and restart")
        @unknown default: tr("Install update")
        }
    }

    static func currentMessage(_ reason: SPUNoUpdateFoundReason, version: String) -> String {
        switch reason {
        case .onLatestVersion:
            String(format: tr("ZBS Mouse %@ is up to date."), version)
        case .onNewerThanLatestVersion:
            tr("Your version is newer than the latest release.")
        case .systemIsTooOld, .systemIsTooNew:
            tr("The latest update is incompatible with this version of macOS.")
        case .hardwareDoesNotSupportARM64:
            tr("The latest update requires Apple silicon.")
        default:
            tr("No compatible update was found.")
        }
    }

    static func failureMessage(_ failure: UpdateDriver.Failure) -> String {
        switch failure {
        case .verification: tr("The update could not be verified. Nothing was installed.")
        case .network: tr("Could not download the update. Check your connection and try again.")
        case .location: tr("Move ZBS Mouse to a writable Applications folder and try again.")
        case .installation: tr("Installation failed. Reopen ZBS Mouse and try again.")
        case .other: tr("Could not complete the update. Try again later.")
        }
    }
}
