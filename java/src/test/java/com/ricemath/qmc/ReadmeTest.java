package com.ricemath.qmc;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compile and execute the user page's complete example and error example. */
public final class ReadmeTest {
    private ReadmeTest() {}
    private static void example(String code, String name, String expected) throws Exception {
        Path source = Path.of("target/java", name + ".java");
        Files.writeString(source, code);
        String classes = System.getProperty("java.class.path");
        int result = ToolProvider.getSystemJavaCompiler().run(null, null, null,
                "--release", "22", "-Xlint:all", "-Werror", "-cp", classes, "-d", classes, source.toString());
        if (result != 0) throw new AssertionError("User example did not compile");
        ProcessBuilder builder = new ProcessBuilder(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.qmc.lib=" + System.getProperty("ricemath.qmc.lib"),
                "-cp", classes, name)).redirectErrorStream(true);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("Example timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8)
                .replace("\r\n", "\n");
        if (process.exitValue() != 0 || !output.equals(expected))
            throw new AssertionError("User example output: " + output + " expected: " + expected);
    }
    /** Check both displayed outputs directly from the page.
     * @param args unused
     * @throws Exception on mismatch
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var examples = Pattern.compile("```java\\n(.*?)```.*?```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!examples.find()) throw new AssertionError("No complete example");
        example(examples.group(1), "Example", examples.group(2));
        if (!examples.find()) throw new AssertionError("No error example");
        example("import com.ricemath.qmc.Qmc;\npublic class ErrorExample { public static void main(String[] args) {\n"
                + examples.group(1) + "\n}}\n", "ErrorExample", examples.group(2));
        System.out.println("Java README: complete example and error example match displayed output");
    }
}
