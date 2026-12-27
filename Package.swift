// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "verify-macos-occlusion",
    platforms: [.macOS(.v11)],
    targets: [
        .executableTarget(name: "verify-macos-occlusion", path: "tools/verify-macos-occlusion")
    ]
)
