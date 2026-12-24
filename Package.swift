// swift-tools-version:5.7
import PackageDescription

let package = Package(
    name: "franco-arabic",
    platforms: [.iOS(.v13), .macOS(.v10_15), .tvOS(.v13), .watchOS(.v6)],
    products: [.library(name: "FrancoArabic", targets: ["FrancoArabic"])],
    targets: [
        .target(name: "FrancoArabic", resources: [.copy("words.txt")]),
        .testTarget(name: "FrancoArabicTests", dependencies: ["FrancoArabic"], resources: [.copy("cases.json")]),
    ]
)
