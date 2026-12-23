package com.ricemath.qmc;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Check loader precedence in separate JVMs, including a packed library. */
public final class LoaderTest {
    private LoaderTest() {}
    private static void probe(String classpath, String property, String environment, String system, String expected) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "loader-tmp-");
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
                "-Djava.io.tmpdir=" + temporary.toAbsolutePath(), "-Djava.library.path=" + system));
        if (property != null) command.add("-Dricemath.qmc.lib=" + property);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_QMC_LIB");
        if (environment != null) builder.environment().put("RICEMATH_QMC_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("Loader timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (expected == null) {
            if (process.exitValue() != 0 || !output.startsWith("version=")) throw new AssertionError(output);
        } else if (process.exitValue() == 0 || !output.contains(expected) || !output.contains("ricemath.qmc.lib")) {
            throw new AssertionError("Missing platform/property diagnostic: " + output);
        }
        try (var entries = Files.list(temporary)) {
            if (entries.findAny().isPresent()) throw new AssertionError("Native extraction was not cleaned up: " + temporary);
        }
        Files.delete(temporary);
    }
    /** Run isolated loader checks.
     * @param args native library file, or probe for a child JVM
     * @throws Exception on a loader failure
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("probe")) { System.out.println("version=" + Qmc.version()); return; }
        Path library = Path.of(args[0]).toAbsolutePath();
        String classes = System.getProperty("java.class.path");
        String missing = Path.of("target/java/absent-library").toAbsolutePath().toString();
        probe(classes, library.toString(), missing, missing, null);
        probe(classes, missing, library.toString(), missing, null);
        probe(classes, null, null, library.getParent().toString(), null);
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch");
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        probe(classes, null, null, missing, os + "-" + arch);
        Path packed = Path.of("target/java/loader-test.jar");
        try (JarOutputStream jar = new JarOutputStream(Files.newOutputStream(packed));
                var files = Files.walk(Path.of(classes))) {
            for (Path file : (Iterable<Path>) files.filter(p -> p.toString().endsWith(".class"))::iterator) {
                jar.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace('\\', '/')));
                Files.copy(file, jar); jar.closeEntry();
            }
            jar.putNextEntry(new JarEntry("native/" + os + "-" + arch + "/" + System.mapLibraryName("ricemath_qmc_capi")));
            Files.copy(library, jar); jar.closeEntry();
        }
        probe(packed.toString(), null, null, missing, null);
        System.out.println("Java loader: property, environment fallback, packed jar, system path, platform diagnostic and cleanup passed");
    }
}
