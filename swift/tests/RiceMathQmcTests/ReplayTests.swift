import Foundation
import RiceMathQmc
import XCTest

final class ReplayTests: XCTestCase {
    func catalog() throws -> [String] {
        let text = try readText(repositoryRoot.appendingPathComponent("wasm/src/lib.rs"))
        guard let start = text.range(of: "names! {") else { throw ReplayError.unmapped("names! block") }
        let rest = text[start.upperBound...]
        guard let stop = rest.firstIndex(of: "}") else { throw ReplayError.unmapped("names! end") }
        return rest[..<stop].components(separatedBy: "c\"").dropFirst().compactMap {
            $0.split(separator: "\"").first.map(String.init)
        }
    }

    func slots(_ text: String) -> [UInt64] {
        text == "-" ? [] : text.split(separator: ",").map { UInt64($0, radix: 16)! }
    }

    func outcome(_ name: String, f32: Bool, _ a: [UInt64]) throws -> (Int, [UInt64], String) {
        do {
            let values = try (f32 ? replayFloat(name, a) : replayDouble(name, a))
            return (0, values, "-")
        } catch let e as QmcError {
            return (Int(e.kind.rawValue) + 256 * (e.argument + 1), [], e.field)
        }
    }

    func testReplayOfTheNativeRecords() throws {
        let environment = ProcessInfo.processInfo.environment
        let path = try XCTUnwrap(environment["RICEMATH_QMC_RESULTS"], "RICEMATH_QMC_RESULTS is not set")
        let names = try catalog()
        XCTAssertFalse(names.isEmpty)
        var cache: [String: (Int, [UInt64], String)] = [:]
        var covered = Set<String>()
        var count = 0
        var end = -1
        for line in try readText(URL(fileURLWithPath: path)).split(separator: "\n") {
            XCTAssertEqual(end, -1, "data after END")
            if line.hasPrefix("END ") { end = Int(line.dropFirst(4))!; continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            XCTAssertEqual(f.count, 8, String(line))
            let id = Int(f[2])!
            let f32 = f[1] == "f32"
            let key = "\(f[1]):\(id):\(f[4])"
            if cache[key] == nil { cache[key] = try outcome(names[id], f32: f32, slots(f[4])) }
            let actual = cache[key]!
            XCTAssertEqual(actual.0, Int(f[6])!, "\(f[3]) \(names[id]) \(f[1]) status")
            XCTAssertEqual(actual.1, slots(f[5]), "\(f[3]) \(names[id]) \(f[1]) values")
            XCTAssertEqual(actual.2, f[7], "\(f[3]) \(names[id]) \(f[1]) field")
            covered.insert("\(f[1]):\(names[id])")
            count += 1
        }
        XCTAssertTrue(count > 0 && end == count, "missing or wrong END")
        let header = try readText(repositoryRoot.appendingPathComponent("capi/include/ricemath_qmc.h"))
        for name in names {
            XCTAssertTrue(covered.contains("f64:\(name)"), "no f64 or integer replay for \(name)")
            if header.contains("rm_qmc_\(name)_f32(") {
                XCTAssertTrue(covered.contains("f32:\(name)"), "no f32 replay for \(name)")
            }
        }
        let unreplayed = ["error_kind", "error_kind_name", "version"]
        print("Swift replay: \(count) rows, \(cache.count) distinct calls, exact bits")
        print("No replay data (decoder and version calls, tested in ErrorTests): \(unreplayed)")
    }
}
