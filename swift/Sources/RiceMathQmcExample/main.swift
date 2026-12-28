import RiceMathQmc

do {
    var point = [Double](repeating: 0, count: 3)
    try Qmc.haltonPoint(n: 5, out: &point)
    print(point)
    print(try Qmc.vanDerCorput(n: 6))
    _ = try Qmc.radicalInverse(n: 5, base: 1)
} catch let error as QmcError {
    print(error.kind)
    print(error.field)
    print(error.reason)
}
