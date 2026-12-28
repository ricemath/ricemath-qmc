import Dispatch
import RiceMathQmc
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResultsAsOne() throws {
        var points: [[Double]] = []
        for n in 0..<200 {
            var p = [Double](repeating: 0, count: 5)
            try Qmc.haltonPoint(n: UInt64(n), out: &p)
            points.append(p)
        }
        let expected = points
        let table = try SobolTable(dimension: 4)
        let group = DispatchGroup()
        let results = LockedBox<[Int]>([])
        for worker in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                var bad = 0
                for n in 0..<200 {
                    var p = [Double](repeating: 0, count: 5)
                    var s = [Double](repeating: 0, count: 4)
                    do {
                        try Qmc.haltonPoint(n: UInt64(n), out: &p)
                        try Qmc.sobolPointWith(table: table, n: UInt64(n), out: &s)
                    } catch { bad += 1 }
                    if p != expected[n] { bad += 1 }
                }
                results.append(bad + worker * 0)
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(results.value, [0, 0, 0, 0])
    }
}

final class LockedBox<T: Sendable>: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: T
    init(_ value: T) { stored = value }
    var value: T { lock.lock(); defer { lock.unlock() }; return stored }
}

extension LockedBox where T == [Int] {
    func append(_ x: Int) { lock.lock(); stored.append(x); lock.unlock() }
}
