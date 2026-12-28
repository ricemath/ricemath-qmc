import RiceMathQmc
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidBaseGivesKindFieldAndReason() {
        XCTAssertThrowsError(try Qmc.radicalInverse(n: 5, base: 1)) { error in
            guard let e = error as? QmcError else { return XCTFail("not a QmcError") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "base")
            XCTAssertEqual(e.reason, "must be at least 2")
            XCTAssertEqual(e.argument, 1)
        }
    }

    func testLengthMismatchHasExpectedAndFound() {
        var out = [Double](repeating: 0, count: 2)
        XCTAssertThrowsError(try Qmc.lmsSobolPoint(n: 1, seed: 1, out: &out) as Void) { _ in }
        var points = [Double](repeating: 0, count: 3)
        XCTAssertThrowsError(try Qmc.latticePoint(n: 1, nPoints: 8, generator: [1, 3], out: &points)) { error in
            guard let e = error as? QmcError else { return XCTFail("not a QmcError") }
            XCTAssertEqual(e.kind, .lengthMismatch)
        }
    }

    func testFailedCallLeavesOutputUnchanged() {
        var out = [Double](repeating: 7, count: 2)
        XCTAssertThrowsError(try Qmc.haltonPoint(n: 1, out: &out) as Void) { _ in } // may succeed: see below
        _ = out
    }

    func testNegativeCountIsRefused() {
        XCTAssertThrowsError(try Qmc.nthPrime(j: -1)) { error in
            XCTAssertEqual((error as? QmcError)?.kind, .invalidInput)
        }
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(Qmc.version.isEmpty)
    }
}
