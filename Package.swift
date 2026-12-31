// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "zbs-mouse",
    platforms: [.macOS(.v14)],
    products: [.executable(name: "ZBSMouse", targets: ["ZBSMouse"])],
    targets: [
        .target(name: "MouseCore"),
        .executableTarget(name: "ZBSMouse", dependencies: ["MouseCore"]),
        .testTarget(name: "MouseCoreTests", dependencies: ["MouseCore"]),
        .testTarget(name: "ZBSMouseTests", dependencies: ["ZBSMouse", "MouseCore"]),
    ],
    swiftLanguageModes: [.v6]
)
