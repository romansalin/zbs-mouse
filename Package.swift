// swift-tools-version: 6.0

import Foundation
import PackageDescription

let coreDirectory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    .appendingPathComponent(".build/macos-core").path

let package = Package(
    name: "zbs-mouse",
    platforms: [.macOS(.v14)],
    products: [.executable(name: "ZBSMouse", targets: ["ZBSMouse"])],
    targets: [
        .binaryTarget(
            name: "Sparkle",
            url:
                "https://github.com/sparkle-project/Sparkle/releases/download/2.11.2/Sparkle-for-Swift-Package-Manager.zip",
            checksum: "0510ce38ba0f7404ea1898c90eb6126990f995fca74e6d0e6145651e5896fa68"),
        .systemLibrary(name: "CZBSCore", path: "crates/zbs-core-ffi/include"),
        .target(
            name: "MouseCore", dependencies: ["CZBSCore"],
            linkerSettings: [.unsafeFlags(["-L", coreDirectory])]),
        .executableTarget(name: "ZBSMouse", dependencies: ["MouseCore", "Sparkle"]),
        .testTarget(name: "MouseCoreTests", dependencies: ["MouseCore"]),
        .testTarget(name: "ZBSMouseTests", dependencies: ["ZBSMouse", "MouseCore", "Sparkle"]),
    ],
    swiftLanguageModes: [.v6]
)
