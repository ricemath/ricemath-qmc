package com.ricemath.qmc;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.io.IOException;
import java.io.InputStream;
import java.util.concurrent.ConcurrentHashMap;

/** Quasi-Monte Carlo points and discrepancies through the C library.
 * Unsigned C integers use the same bits in Java int and long values.
 * Array outputs are copied back only after successful calls.
 */
public final class Qmc {
    private Qmc() {}
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    // FFM loads only the selected native library; its lifetime is the JVM lifetime.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        if (ValueLayout.ADDRESS.byteSize() != 8) throw new UnsupportedOperationException("A 64-bit C ABI is required");
        String os = System.getProperty("os.name", "unknown").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.equals("linux") ? "linux" : os;
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) { case "amd64", "x86_64" -> "x86_64"; case "arm64", "aarch64" -> "aarch64"; default -> arch; };
        String platform = os + "-" + arch;
        String file = System.mapLibraryName("ricemath_qmc_capi");
        String property = System.getProperty("ricemath.qmc.lib");
        String environment = System.getenv("RICEMATH_QMC_LIB");
        var failures = new java.util.ArrayList<Throwable>();
        for (String candidate : new String[] {property, environment}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        }
        try (InputStream packed = Qmc.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (packed != null) {
                Path directory = Files.createTempDirectory("ricemath-qmc-");
                Path extracted = directory.resolve(file);
                Arena lifetime = Arena.ofShared();
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    lifetime.close(); // Unload first so Windows can remove the DLL.
                    try { Files.deleteIfExists(extracted); Files.deleteIfExists(directory); }
                    catch (IOException ex) {
                        System.err.println("Cannot remove temporary ricemath-qmc library: " + ex.getMessage());
                    }
                }, "ricemath-qmc-cleanup"));
                Files.copy(packed, extracted);
                return SymbolLookup.libraryLookup(extracted, lifetime);
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        String search = System.getProperty("java.library.path", "");
        for (String directory : search.split(java.io.File.pathSeparator)) {
            try { return SymbolLookup.libraryLookup(Path.of(directory, file), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        }
        try { return SymbolLookup.libraryLookup(file, Arena.global()); }
        catch (IllegalArgumentException | UnsatisfiedLinkError ex) { failures.add(ex); }
        var error = new UnsatisfiedLinkError("Cannot load platform " + platform + " (native/" + platform + "/" + file + ")"
                + "; set -Dricemath.qmc.lib=/path/" + file + " or RICEMATH_QMC_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    private static MemoryLayout layout(char code) {
        return switch (code) {
            case 'I' -> ValueLayout.JAVA_INT;
            case 'J' -> ValueLayout.JAVA_LONG;
            case 'A' -> ValueLayout.ADDRESS;
            default -> throw new AssertionError(code);
        };
    }

    // Descriptors below match the repository C header; arrays live until the call returns.
    @SuppressWarnings("restricted")
    private static Object invoke(String name, String signature, char result, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] parameters = new MemoryLayout[signature.length()];
            for (int i = 0; i < parameters.length; i++) parameters[i] = layout(signature.charAt(i));
            return LINKER.downcallHandle(LIBRARY.find("rm_qmc_" + key).orElseThrow(),
                    FunctionDescriptor.of(layout(result), parameters));
        });
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error ex) { throw ex; }
        catch (Throwable ex) { throw new AssertionError("Native call failed: " + name, ex); }
    }

    private static void check(int status, MemorySegment detail) {
        if (status != 0) throw new QmcException(status, detail);
    }

    private static MemorySegment memory(Arena arena, double[] values) {
        MemorySegment result = arena.allocate(Math.max(1L, (long) values.length * 8), 8);
        MemorySegment.copy(MemorySegment.ofArray(values), 0, result, 0, (long) values.length * 8);
        return result;
    }
    private static MemorySegment memory(Arena arena, float[] values) {
        MemorySegment result = arena.allocate(Math.max(1L, (long) values.length * 4), 4);
        MemorySegment.copy(MemorySegment.ofArray(values), 0, result, 0, (long) values.length * 4);
        return result;
    }
    private static MemorySegment memory(Arena arena, long[] values) {
        MemorySegment result = arena.allocate(Math.max(1L, (long) values.length * 8), 8);
        MemorySegment.copy(MemorySegment.ofArray(values), 0, result, 0, (long) values.length * 8);
        return result;
    }
    private static void copy(MemorySegment source, double[] values) {
        MemorySegment.copy(source, 0, MemorySegment.ofArray(values), 0, (long) values.length * 8);
    }
    private static void copy(MemorySegment source, float[] values) {
        MemorySegment.copy(source, 0, MemorySegment.ofArray(values), 0, (long) values.length * 4);
    }
    private static void copy(MemorySegment source, long[] values) {
        MemorySegment.copy(source, 0, MemorySegment.ofArray(values), 0, (long) values.length * 8);
    }

    /** Exact unsigned 128-bit numerator and denominator, in low/high words.
     * @param numLo low numerator word
     * @param numHi high numerator word
     * @param denLo low denominator word
     * @param denHi high denominator word
     */
    public record Fraction(long numLo, long numHi, long denLo, long denHi) {}

    /** Caller-owned Sobol direction table; storage is copied on construction and access.
     * @param storage the 4097 native words
     */
    public record SobolTable(long[] storage) {
        /** Copy table storage.
         * @param storage the 4097 native words
         */
        public SobolTable {
            if (storage.length != 4097) throw new IllegalArgumentException("table needs 4097 words");
            storage = storage.clone();
        }
        /** Return a copy of the native words.
         * @return independent storage
         */
        @Override public long[] storage() { return storage.clone(); }
    }

    /** Decode a C diagnostic code.
     * @param code encoded diagnostic code
     * @return error kind
     */
    public static QmcException.Kind errorKind(int code) {
        return QmcException.Kind.fromCode((int) invoke("error_kind", "I", 'I', code));
    }
    /** Decode the name of a C diagnostic code.
     * @param code encoded diagnostic code
     * @return stable C kind name
     */
    @SuppressWarnings("restricted") // C returns a static, NUL-terminated string.
    public static String errorKindName(int code) {
        return ((MemorySegment) invoke("error_kind_name", "I", 'A', code)).reinterpret(256).getString(0);
    }
    /** Library version.
     * @return semantic version string
     */
    @SuppressWarnings("restricted") // C returns a static, NUL-terminated string.
    public static String version() {
        return ((MemorySegment) invoke("version", "", 'A')).reinterpret(256).getString(0);
    }
    /** Call {@code rm_qmc_radical_inverse}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double radicalInverse(long n, int base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("radical_inverse", "JIAA", 'I', n, base, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_radical_inverse_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float radicalInverseF32(long n, int base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("radical_inverse_f32", "JIAA", 'I', n, base, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_van_der_corput}; see the user page for units and input rules.
     * @param n native n value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double vanDerCorput(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("van_der_corput", "JAA", 'I', n, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_van_der_corput_f32}; see the user page for units and input rules.
     * @param n native n value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float vanDerCorputF32(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("van_der_corput_f32", "JAA", 'I', n, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_unit_from_u64}; see the user page for units and input rules.
     * @param x native x value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double unitFromU64(long x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("unit_from_u64", "JAA", 'I', x, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_unit_from_u64_f32}; see the user page for units and input rules.
     * @param x native x value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float unitFromU64F32(long x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("unit_from_u64_f32", "JAA", 'I', x, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_radical_inverse_exact}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @return exact fraction words
     * @throws QmcException when the C library rejects the inputs
     */
    public static Fraction radicalInverseExact(long n, int base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(32, 8);
            int status = (int) invoke("radical_inverse_exact", "JIAA", 'I', n, base, outMemory, detail);
            check(status, detail);

            return new Fraction(outMemory.get(ValueLayout.JAVA_LONG, 0), outMemory.get(ValueLayout.JAVA_LONG, 8), outMemory.get(ValueLayout.JAVA_LONG, 16), outMemory.get(ValueLayout.JAVA_LONG, 24));
        }
    }


    /** Call {@code rm_qmc_nth_prime}; see the user page for units and input rules.
     * @param j native j value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static int nthPrime(long j) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("nth_prime", "JAA", 'I', j, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_INT, 0);
        }
    }


    /** Call {@code rm_qmc_halton_point}; see the user page for units and input rules.
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void haltonPoint(long n, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("halton_point", "JAJA", 'I', n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_halton_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void haltonPoint(long n, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("halton_point_f32", "JAJA", 'I', n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_mix64}; see the user page for units and input rules.
     * @param x native x value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static long mix64(long x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("mix64", "JAA", 'I', x, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_LONG, 0);
        }
    }


    /** Call {@code rm_qmc_dimension_seed}; see the user page for units and input rules.
     * @param seed native seed value
     * @param j native j value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static long dimensionSeed(long seed, long j) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("dimension_seed", "JJAA", 'I', seed, j, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_LONG, 0);
        }
    }


    /** Call {@code rm_qmc_owen_van_der_corput}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double owenVanDerCorput(long n, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("owen_van_der_corput", "JJAA", 'I', n, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_owen_van_der_corput_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float owenVanDerCorputF32(long n, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("owen_van_der_corput_f32", "JJAA", 'I', n, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_owen_scramble_u64}; see the user page for units and input rules.
     * @param x native x value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static long owenScrambleU64(long x, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("owen_scramble_u64", "JJAA", 'I', x, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_LONG, 0);
        }
    }


    /** Call {@code rm_qmc_scrambled_radical_inverse}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double scrambledRadicalInverse(long n, int base, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("scrambled_radical_inverse", "JIJAA", 'I', n, base, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_scrambled_radical_inverse_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float scrambledRadicalInverseF32(long n, int base, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("scrambled_radical_inverse_f32", "JIJAA", 'I', n, base, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_scrambled_halton_point}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void scrambledHaltonPoint(long n, long seed, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("scrambled_halton_point", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_scrambled_halton_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void scrambledHaltonPoint(long n, long seed, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("scrambled_halton_point_f32", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_leaped_halton_point}; see the user page for units and input rules.
     * @param n native n value
     * @param leap native leap value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void leapedHaltonPoint(long n, long leap, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("leaped_halton_point", "JJAJA", 'I', n, leap, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_leaped_halton_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param leap native leap value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void leapedHaltonPoint(long n, long leap, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("leaped_halton_point_f32", "JJAJA", 'I', n, leap, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_permuted_radical_inverse}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double permutedRadicalInverse(long n, int base, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("permuted_radical_inverse", "JIJAA", 'I', n, base, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_permuted_radical_inverse_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param base native base value
     * @param seed native seed value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float permutedRadicalInverseF32(long n, int base, long seed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("permuted_radical_inverse_f32", "JIJAA", 'I', n, base, seed, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_permuted_halton_point}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void permutedHaltonPoint(long n, long seed, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("permuted_halton_point", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_permuted_halton_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void permutedHaltonPoint(long n, long seed, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("permuted_halton_point_f32", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_owen_sobol_point}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void owenSobolPoint(long n, long seed, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("owen_sobol_point", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_owen_sobol_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void owenSobolPoint(long n, long seed, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("owen_sobol_point_f32", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_digital_shift_sobol_point}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void digitalShiftSobolPoint(long n, long seed, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("digital_shift_sobol_point", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_digital_shift_sobol_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void digitalShiftSobolPoint(long n, long seed, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("digital_shift_sobol_point_f32", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_lms_sobol_point_u64}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void lmsSobolPointU64(long n, long seed, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("lms_sobol_point_u64", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_lms_sobol_point}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void lmsSobolPoint(long n, long seed, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("lms_sobol_point", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_lms_sobol_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param seed native seed value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void lmsSobolPoint(long n, long seed, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("lms_sobol_point_f32", "JJAJA", 'I', n, seed, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_hammersley_point}; see the user page for units and input rules.
     * @param i native i value
     * @param nPoints native nPoints value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void hammersleyPoint(long i, long nPoints, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("hammersley_point", "JJAJA", 'I', i, nPoints, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_hammersley_point_f32}; see the user page for units and input rules.
     * @param i native i value
     * @param nPoints native nPoints value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void hammersleyPoint(long i, long nPoints, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("hammersley_point_f32", "JJAJA", 'I', i, nPoints, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_halton_points}; see the user page for units and input rules.
     * @param start native start value
     * @param dim native dim value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void haltonPoints(long start, long dim, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("halton_points", "JJAJA", 'I', start, dim, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_halton_points_f32}; see the user page for units and input rules.
     * @param start native start value
     * @param dim native dim value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void haltonPoints(long start, long dim, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("halton_points_f32", "JJAJA", 'I', start, dim, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_korobov_generator}; see the user page for units and input rules.
     * @param a native a value
     * @param nPoints native nPoints value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void korobovGenerator(long a, long nPoints, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("korobov_generator", "JJAJA", 'I', a, nPoints, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_lattice_point}; see the user page for units and input rules.
     * @param n native n value
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void latticePoint(long n, long nPoints, long[] generator, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("lattice_point", "JJAJAJA", 'I', n, nPoints, generatorMemory, (long) generator.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_lattice_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void latticePoint(long n, long nPoints, long[] generator, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("lattice_point_f32", "JJAJAJA", 'I', n, nPoints, generatorMemory, (long) generator.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_shifted_lattice_point}; see the user page for units and input rules.
     * @param n native n value
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param shift caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void shiftedLatticePoint(long n, long nPoints, long[] generator, double[] shift, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment shiftMemory = memory(arena, shift);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("shifted_lattice_point", "JJAJAJAJA", 'I', n, nPoints, generatorMemory, (long) generator.length, shiftMemory, (long) shift.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_shifted_lattice_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param shift caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void shiftedLatticePoint(long n, long nPoints, long[] generator, float[] shift, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment shiftMemory = memory(arena, shift);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("shifted_lattice_point_f32", "JJAJAJAJA", 'I', n, nPoints, generatorMemory, (long) generator.length, shiftMemory, (long) shift.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_cbc_generator}; see the user page for units and input rules.
     * @param nPoints native nPoints value
     * @param weights caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double cbcGenerator(long nPoints, double[] weights, long[] out, double[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = memory(arena, out);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment criterionMemory = arena.allocate(8, 8);
            int status = (int) invoke("cbc_generator", "JAJAJAJAA", 'I', nPoints, weightsMemory, (long) weights.length, outMemory, (long) out.length, workMemory, (long) work.length, criterionMemory, detail);
            check(status, detail);
            copy(outMemory, out);
            copy(workMemory, work);
            return criterionMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_cbc_generator_f32}; see the user page for units and input rules.
     * @param nPoints native nPoints value
     * @param weights caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float cbcGenerator(long nPoints, float[] weights, long[] out, float[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = memory(arena, out);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment criterionMemory = arena.allocate(4, 8);
            int status = (int) invoke("cbc_generator_f32", "JAJAJAJAA", 'I', nPoints, weightsMemory, (long) weights.length, outMemory, (long) out.length, workMemory, (long) work.length, criterionMemory, detail);
            check(status, detail);
            copy(outMemory, out);
            copy(workMemory, work);
            return criterionMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_lattice_criterion}; see the user page for units and input rules.
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double latticeCriterion(long nPoints, long[] generator, double[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("lattice_criterion", "JAJAJAA", 'I', nPoints, generatorMemory, (long) generator.length, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_lattice_criterion_f32}; see the user page for units and input rules.
     * @param nPoints native nPoints value
     * @param generator caller array; length is passed to C
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float latticeCriterion(long nPoints, long[] generator, float[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("lattice_criterion_f32", "JAJAJAA", 'I', nPoints, generatorMemory, (long) generator.length, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_embedded_lattice_point}; see the user page for units and input rules.
     * @param i native i value
     * @param mMax native mMax value
     * @param generator caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void embeddedLatticePoint(long i, int mMax, long[] generator, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("embedded_lattice_point", "JIAJAJA", 'I', i, mMax, generatorMemory, (long) generator.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_embedded_lattice_point_f32}; see the user page for units and input rules.
     * @param i native i value
     * @param mMax native mMax value
     * @param generator caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void embeddedLatticePoint(long i, int mMax, long[] generator, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("embedded_lattice_point_f32", "JIAJAJA", 'I', i, mMax, generatorMemory, (long) generator.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_embedded_lattice_point_u64}; see the user page for units and input rules.
     * @param i native i value
     * @param mMax native mMax value
     * @param generator caller array; length is passed to C
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void embeddedLatticePointU64(long i, int mMax, long[] generator, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment generatorMemory = memory(arena, generator);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("embedded_lattice_point_u64", "JIAJAJA", 'I', i, mMax, generatorMemory, (long) generator.length, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_point}; see the user page for units and input rules.
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPoint(long n, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point", "JAJA", 'I', n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPoint(long n, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point_f32", "JAJA", 'I', n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_point_u64}; see the user page for units and input rules.
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointU64(long n, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point_u64", "JAJA", 'I', n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_interlaced_sobol_point_u64}; see the user page for units and input rules.
     * @param n native n value
     * @param alpha native alpha value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void interlacedSobolPointU64(long n, int alpha, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("interlaced_sobol_point_u64", "JIAJA", 'I', n, alpha, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_interlaced_sobol_point}; see the user page for units and input rules.
     * @param n native n value
     * @param alpha native alpha value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void interlacedSobolPoint(long n, int alpha, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("interlaced_sobol_point", "JIAJA", 'I', n, alpha, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_interlaced_sobol_point_f32}; see the user page for units and input rules.
     * @param n native n value
     * @param alpha native alpha value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void interlacedSobolPoint(long n, int alpha, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("interlaced_sobol_point_f32", "JIAJA", 'I', n, alpha, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_table_init}; see the user page for units and input rules.
     * @param dim native dim value
     * @return copied table
     * @throws QmcException when the C library rejects the inputs
     */
    public static SobolTable sobolTableInit(long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outMemory = arena.allocate(32776, 8);
            int status = (int) invoke("sobol_table_init", "JAA", 'I', dim, outMemory, detail);
            check(status, detail);

            return new SobolTable(outMemory.toArray(ValueLayout.JAVA_LONG));
        }
    }


    /** Call {@code rm_qmc_sobol_point_u64_with}; see the user page for units and input rules.
     * @param table native table value
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointU64With(SobolTable table, long n, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment tableMemory = memory(arena, table.storage());
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point_u64_with", "AJAJA", 'I', tableMemory, n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_point_with}; see the user page for units and input rules.
     * @param table native table value
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointWith(SobolTable table, long n, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment tableMemory = memory(arena, table.storage());
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point_with", "AJAJA", 'I', tableMemory, n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_point_with_f32}; see the user page for units and input rules.
     * @param table native table value
     * @param n native n value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointWith(SobolTable table, long n, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment tableMemory = memory(arena, table.storage());
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_point_with_f32", "AJAJA", 'I', tableMemory, n, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_points_with}; see the user page for units and input rules.
     * @param table native table value
     * @param start native start value
     * @param count native count value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointsWith(SobolTable table, long start, long count, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment tableMemory = memory(arena, table.storage());
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_points_with", "AJJAJA", 'I', tableMemory, start, count, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_sobol_points_with_f32}; see the user page for units and input rules.
     * @param table native table value
     * @param start native start value
     * @param count native count value
     * @param out caller array; length is passed to C
     * @throws QmcException when the C library rejects the inputs
     */
    public static void sobolPointsWith(SobolTable table, long start, long count, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment tableMemory = memory(arena, table.storage());
            MemorySegment outMemory = memory(arena, out);
            int status = (int) invoke("sobol_points_with_f32", "AJJAJA", 'I', tableMemory, start, count, outMemory, (long) out.length, detail);
            check(status, detail);
            copy(outMemory, out);
        }
    }


    /** Call {@code rm_qmc_l2_star_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double l2StarDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("l2_star_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_l2_star_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float l2StarDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("l2_star_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_centered_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double centeredDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("centered_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_centered_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float centeredDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("centered_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_wrap_around_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double wrapAroundDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("wrap_around_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_wrap_around_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float wrapAroundDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("wrap_around_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_mixture_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double mixtureDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("mixture_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_mixture_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float mixtureDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("mixture_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_symmetric_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double symmetricDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("symmetric_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_symmetric_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float symmetricDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("symmetric_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_unanchored_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double unanchoredDiscrepancySquared(double[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("unanchored_discrepancy_squared", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_unanchored_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float unanchoredDiscrepancySquared(float[] points, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("unanchored_discrepancy_squared_f32", "AJJAA", 'I', pointsMemory, (long) points.length, dim, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_weighted_l2_star_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double weightedL2StarDiscrepancySquared(double[] points, long dim, double[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("weighted_l2_star_discrepancy_squared", "AJJAJAA", 'I', pointsMemory, (long) points.length, dim, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_weighted_l2_star_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float weightedL2StarDiscrepancySquared(float[] points, long dim, float[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("weighted_l2_star_discrepancy_squared_f32", "AJJAJAA", 'I', pointsMemory, (long) points.length, dim, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_weighted_centered_discrepancy_squared}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double weightedCenteredDiscrepancySquared(double[] points, long dim, double[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("weighted_centered_discrepancy_squared", "AJJAJAA", 'I', pointsMemory, (long) points.length, dim, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_weighted_centered_discrepancy_squared_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param dim native dim value
     * @param weights caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float weightedCenteredDiscrepancySquared(float[] points, long dim, float[] weights) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment weightsMemory = memory(arena, weights);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("weighted_centered_discrepancy_squared_f32", "AJJAJAA", 'I', pointsMemory, (long) points.length, dim, weightsMemory, (long) weights.length, outMemory, detail);
            check(status, detail);

            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_star_discrepancy_1d}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double starDiscrepancy1d(double[] points, double[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("star_discrepancy_1d", "AJAJAA", 'I', pointsMemory, (long) points.length, workMemory, (long) work.length, outMemory, detail);
            check(status, detail);
            copy(workMemory, work);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_star_discrepancy_1d_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float starDiscrepancy1d(float[] points, float[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("star_discrepancy_1d_f32", "AJAJAA", 'I', pointsMemory, (long) points.length, workMemory, (long) work.length, outMemory, detail);
            check(status, detail);
            copy(workMemory, work);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }


    /** Call {@code rm_qmc_star_discrepancy_2d}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static double starDiscrepancy2d(double[] points, double[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment outMemory = arena.allocate(8, 8);
            int status = (int) invoke("star_discrepancy_2d", "AJAJAA", 'I', pointsMemory, (long) points.length, workMemory, (long) work.length, outMemory, detail);
            check(status, detail);
            copy(workMemory, work);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }


    /** Call {@code rm_qmc_star_discrepancy_2d_f32}; see the user page for units and input rules.
     * @param points caller array; length is passed to C
     * @param work caller array; length is passed to C
     * @return successful native result
     * @throws QmcException when the C library rejects the inputs
     */
    public static float starDiscrepancy2d(float[] points, float[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment pointsMemory = memory(arena, points);
            MemorySegment workMemory = memory(arena, work);
            MemorySegment outMemory = arena.allocate(4, 8);
            int status = (int) invoke("star_discrepancy_2d_f32", "AJAJAA", 'I', pointsMemory, (long) points.length, workMemory, (long) work.length, outMemory, detail);
            check(status, detail);
            copy(workMemory, work);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

}
