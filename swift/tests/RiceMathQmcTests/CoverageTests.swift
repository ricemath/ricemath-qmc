import Foundation
import XCTest

/// Names of the C functions that have no Swift call and no line in the reasons file.
func uncoveredFunctions(header: String, wrapperText: String, reasons: String) -> [String] {
    let names = functionNames(header)
    let excused = Set(reasons.split(separator: "\n").compactMap { line -> String? in
        let parts = line.split(separator: "\t", omittingEmptySubsequences: false)
        return parts.count == 2 ? String(parts[0]) : nil
    })
    return names.filter { !wrapperText.contains($0 + "(") && !excused.contains($0) }
}

func functionNames(_ header: String) -> [String] {
    var names: [String] = []
    for line in header.split(separator: "\n") where line.hasPrefix("int32_t ") || line.hasPrefix("const char *") {
        guard let start = line.range(of: "rm_qmc_"), let open = line.firstIndex(of: "(") else { continue }
        names.append(String(line[start.lowerBound..<open]))
    }
    return names
}

final class CoverageTests: XCTestCase {
    func wrapperText() throws -> String {
        let folder = packageRoot.appendingPathComponent("Sources/RiceMathQmc")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        var text = ""
        for name in files.sorted() where name.hasSuffix(".swift") {
            text += try readText(folder.appendingPathComponent(name))
        }
        return text
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let header = try readText(repositoryRoot.appendingPathComponent("capi/include/ricemath_qmc.h"))
        let reasons = try readText(packageRoot.appendingPathComponent("not-in-this-package.tsv"))
        XCTAssertFalse(functionNames(header).isEmpty, "the header has no function names")
        let missing = uncoveredFunctions(header: header, wrapperText: try wrapperText(), reasons: reasons)
        XCTAssertEqual(missing, [], "functions with no Swift call and no reason: \(missing)")
    }

    func testAMissingFunctionIsNamed() throws {
        let header = try readText(repositoryRoot.appendingPathComponent("capi/include/ricemath_qmc.h"))
        let extra = header + "\nint32_t rm_qmc_new_bulk_thing(uint64_t n, double *out);\n"
        let reasons = try readText(packageRoot.appendingPathComponent("not-in-this-package.tsv"))
        let missing = uncoveredFunctions(header: extra, wrapperText: try wrapperText(), reasons: reasons)
        XCTAssertEqual(missing, ["rm_qmc_new_bulk_thing"])
    }

    func testAReasonLineExcusesAFunction() {
        let header = "int32_t rm_qmc_only_here(uint64_t n);\n"
        XCTAssertEqual(uncoveredFunctions(header: header, wrapperText: "", reasons: ""), ["rm_qmc_only_here"])
        XCTAssertEqual(
            uncoveredFunctions(header: header, wrapperText: "", reasons: "rm_qmc_only_here\ta reason\n"), [])
    }

    func testANumberFormWithoutAReasonIsNamed() {
        let header = "int32_t rm_qmc_sample(void);\nint32_t rm_qmc_sample_ratio(void);\n"
        XCTAssertEqual(
            uncoveredFunctions(header: header, wrapperText: "rm_qmc_sample(", reasons: ""),
            ["rm_qmc_sample_ratio"])
    }

    func testAReasonForAFormDoesNotExcuseItsPlainFunction() {
        let header = "int32_t rm_qmc_sample(void);\nint32_t rm_qmc_sample_ratio(void);\n"
        XCTAssertEqual(
            uncoveredFunctions(
                header: header, wrapperText: "",
                reasons: "rm_qmc_sample_ratio\tthe forms of this language come with its own task\n"),
            ["rm_qmc_sample"])
    }

    func testReasonsNameRealFunctions() throws {
        let header = try readText(repositoryRoot.appendingPathComponent("capi/include/ricemath_qmc.h"))
        let reasons = try readText(packageRoot.appendingPathComponent("not-in-this-package.tsv"))
        let names = Set(functionNames(header))
        for line in reasons.split(separator: "\n") {
            let name = String(line.split(separator: "\t")[0])
            XCTAssertTrue(names.contains(name), "\(name) is not in the header")
        }
    }
}
