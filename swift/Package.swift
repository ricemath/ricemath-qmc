// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathQmc",
    products: [
        .library(name: "RiceMathQmc", targets: ["RiceMathQmc"]),
        .executable(name: "RiceMathQmcExample", targets: ["RiceMathQmcExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathQmc", path: "Sources/CRiceMathQmc"),
        .target(name: "RiceMathQmc", dependencies: ["CRiceMathQmc"]),
        .executableTarget(name: "RiceMathQmcExample", dependencies: ["RiceMathQmc"]),
        .testTarget(
            name: "RiceMathQmcTests",
            dependencies: ["RiceMathQmc"],
            path: "tests/RiceMathQmcTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
