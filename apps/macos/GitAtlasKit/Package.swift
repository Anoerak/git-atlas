// swift-tools-version: 6.2
import PackageDescription

let package = Package(
  name: "GitAtlasKit",
  defaultLocalization: "en",
  platforms: [.macOS("27.0")],
  products: [.library(name: "GitAtlasKit", targets: ["GitAtlasKit"])],
  targets: [
    .target(name: "GitAtlasKit", resources: [.process("Resources")]),
    .testTarget(name: "GitAtlasKitTests", dependencies: ["GitAtlasKit"]),
  ]
)
