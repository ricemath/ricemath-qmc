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

    func testFailedCallLeavesOutputUnchanged() {
        var out = [Double](repeating: 7, count: 3)
        XCTAssertThrowsError(try Qmc.latticePoint(n: 1, nPoints: 8, generator: [1, 3], out: &out)) { error in
            XCTAssertNotNil(error as? QmcError)
        }
        XCTAssertEqual(out, [7, 7, 7])
    }

    func testEmptyOutputIsNotANullPointer() {
        var out: [Double] = []
        XCTAssertThrowsError(try Qmc.haltonPoint(n: 1, out: &out)) { error in
            XCTAssertEqual((error as? QmcError)?.kind, .invalidInput)
        }
    }

    func testDescriptionNamesTheKind() {
        XCTAssertThrowsError(try Qmc.radicalInverse(n: 5, base: 1)) { error in
            XCTAssertTrue("\(error)".contains("invalid_input"), "\(error)")
        }
    }

    func testNegativeCountIsRefused() {
        XCTAssertThrowsError(try Qmc.nthPrime(j: -1)) { error in
            XCTAssertEqual((error as? QmcError)?.kind, .invalidInput)
        }
    }

    func testPrimeTableEnds() throws {
        XCTAssertEqual(try Qmc.nthPrime(j: 0), 2)
        XCTAssertEqual(try Qmc.nthPrime(j: 999), 7919)
        XCTAssertThrowsError(try Qmc.nthPrime(j: 1000))
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(Qmc.version.isEmpty)
    }
}
