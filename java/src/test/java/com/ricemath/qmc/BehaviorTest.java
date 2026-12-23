package com.ricemath.qmc;

import java.util.Arrays;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.List;

/** Domain errors, copy isolation, boundaries, and four-thread acceptance checks. */
public final class BehaviorTest {
    private BehaviorTest() {}
    private static void require(boolean condition) {
        if (!condition) throw new AssertionError("Java behavior check failed");
    }
    private static void errors() {
        try { Qmc.radicalInverse(5, 1); throw new AssertionError("Accepted invalid base"); }
        catch (QmcException ex) {
            require(ex.kind() == QmcException.Kind.INVALID_INPUT);
            require(ex.argument() == 1 && ex.field().equals("base") && ex.reason().equals("must be at least 2"));
        }
        double[] output = {42};
        try { Qmc.latticePoint(1, 7, new long[] {1, 3}, output); throw new AssertionError("Accepted length"); }
        catch (QmcException ex) {
            require(ex.kind() == QmcException.Kind.LENGTH_MISMATCH);
            require((ex.set() & 3) == 3 && ex.expected() == 1 && ex.found() == 2);
            require(ex.getMessage().contains("expected=1") && ex.getMessage().contains("found=2"));
            require(output[0] == 42);
        }
        try { Qmc.centeredDiscrepancySquared(new double[] {Double.NaN}, 1); throw new AssertionError("Accepted NaN"); }
        catch (QmcException ex) { require(ex.kind() == QmcException.Kind.INVALID_INPUT); }
        try { Qmc.haltonPoint(0, (double[]) null); throw new AssertionError("Accepted null"); }
        catch (NullPointerException expected) { /* Java null is rejected before entering C. */ }
        require(Qmc.vanDerCorput(1) == 0.5);
    }
    private static void isolation() {
        Qmc.SobolTable table = Qmc.sobolTableInit(3);
        long[] words = table.storage();
        words[0] = -1;
        require(table.storage()[0] != -1);
        double[] tablePoint = new double[3];
        double[] regular = new double[3];
        Qmc.sobolPointWith(table, -1, tablePoint);
        Qmc.sobolPoint(-1, regular);
        require(Arrays.equals(tablePoint, regular));
        Qmc.haltonPoints(0, 2, new double[0]);
        require(Qmc.unitFromU64F32(-1) < 1 && Qmc.unitFromU64(-1) < 1);
        require(Qmc.errorKind(513) == QmcException.Kind.INVALID_INPUT);
        require(Qmc.errorKindName(513).equals("invalid_input"));
        require(!Qmc.version().isBlank());
    }
    private static void threads() throws Exception {
        Qmc.SobolTable table = Qmc.sobolTableInit(4);
        Callable<Boolean> work = () -> {
            for (int i = 0; i < 100; i++) {
                double[] actual = new double[4];
                double[] expected = new double[4];
                Qmc.sobolPointWith(table, i, actual);
                Qmc.sobolPoint(i, expected);
                require(Arrays.equals(actual, expected));
                float[] small = new float[4];
                Qmc.haltonPoint(i, small);
                Qmc.haltonPoint(i, expected);
                for (int j = 0; j < 4; j++) require(small[j] >= 0 && small[j] < 1 && expected[j] >= small[j]);
                errors();
            }
            return true;
        };
        try (var executor = Executors.newFixedThreadPool(4)) {
            for (var result : executor.invokeAll(List.of(work, work, work, work), 20, TimeUnit.SECONDS))
                require(result.get());
        }
    }
    /** Run behavioral checks.
     * @param args unused
     * @throws Exception on a concurrent failure
     */
    public static void main(String[] args) throws Exception {
        errors(); isolation(); threads();
        System.out.println("Java behavior: detailed errors, unchanged failed output, table isolation, unsigned limits, 4 threads passed");
    }
}
