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
        Array(text.utf8).withUnsafeBufferPointer { parseSlots($0[...]) }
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
        let data = try Data(contentsOf: URL(fileURLWithPath: path), options: .alwaysMapped)
        var cache: [String: (Int, [UInt64], String)] = [:]
        var covered = Set<String>()
        var count = 0
        var end = -1
        data.withUnsafeBytes { raw in
            let bytes = raw.bindMemory(to: UInt8.self)
            var lineStart = 0
            while lineStart < bytes.count {
                var lineEnd = lineStart
                while lineEnd < bytes.count && bytes[lineEnd] != 10 { lineEnd += 1 }
                defer { lineStart = lineEnd + 1 }
                let line = bytes[lineStart..<lineEnd]
                if line.isEmpty { continue }
                if end != -1 { XCTFail("data after END"); return }
                if line.starts(with: "END ".utf8) {
                    end = Int(String(decoding: line.dropFirst(4), as: UTF8.self))!
                    continue
                }
                var f: [Range<Int>] = []
                var fieldStart = lineStart
                for i in lineStart...lineEnd where i == lineEnd || bytes[i] == 9 {
                    f.append(fieldStart..<i)
                    fieldStart = i + 1
                }
                if f.count != 8 { XCTFail("bad row: \(String(decoding: line, as: UTF8.self))"); return }
                func text(_ k: Int) -> String { String(decoding: bytes[f[k]], as: UTF8.self) }
                let id = Int(text(2))!
                let f32 = text(1) == "f32"
                let key = "\(text(1)):\(id):\(text(4))"
                if cache[key] == nil {
                    do {
                        cache[key] = try outcome(names[id], f32: f32, parseSlots(bytes[f[4]]))
                    } catch { XCTFail("\(names[id]): \(error)"); return }
                }
                let actual = cache[key]!
                if actual.0 != Int(text(6))! || actual.1 != parseSlots(bytes[f[5]]) || actual.2 != text(7) {
                    XCTFail("\(text(3)) \(names[id]) \(text(1)): status \(actual.0) field \(actual.2) differ from the data")
                }
                covered.insert("\(text(1)):\(names[id])")
                count += 1
            }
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
