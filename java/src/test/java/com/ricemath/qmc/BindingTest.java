package com.ricemath.qmc;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Pattern;

/** Executable acceptance checks for the Java binding. */
public final class BindingTest {
    private BindingTest() {}

    /** Check every export against public methods or a documented number form exclusion.
     * @param args unused
     * @throws Exception if coverage fails
     */
    public static void main(String[] args) throws Exception {
        Class<?> api = Class.forName("com.ricemath.qmc.Qmc");
        var names = Arrays.stream(api.getMethods()).map(m -> m.getName()).toList();
        var exports = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_qmc_\\w+)\\(")
                .matcher(Files.readString(Path.of("capi/include/ricemath_qmc.h")));
        String page = Files.readString(Path.of("java/README.md"));
        Set<String> headerNames = new HashSet<>();
        exports.results().forEach(match -> headerNames.add(match.group(1)));
        exports.reset();
        Set<String> excluded = new HashSet<>();
        var exclusions = Pattern.compile(
                "(?m)^\\| `(rm_qmc_\\w+)` \\| the forms of this language come with its own task \\|$")
                .matcher(page);
        while (exclusions.find()) {
            String export = exclusions.group(1);
            String plain = export.replaceFirst("_(?:f32|ratio|i64)$", "");
            if (plain.equals(export) || !headerNames.contains(plain) || !headerNames.contains(export)) {
                throw new AssertionError("Invalid number form exclusion: " + export);
            }
            if (!excluded.add(export)) throw new AssertionError("Duplicate exclusion: " + export);
        }
        int count = 0;
        while (exports.find()) {
            if (excluded.contains(exports.group(1))) continue;
            String c = exports.group(1).substring(7);
            StringBuilder name = new StringBuilder();
            boolean upper = false;
            for (char ch : c.toCharArray()) {
                if (ch == '_') upper = true;
                else { name.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
            }
            String java = name.toString();
            boolean present = names.contains(java);
            if (java.endsWith("F32") && !present) {
                String overload = java.substring(0, java.length() - 3);
                present = Arrays.stream(api.getDeclaredMethods()).anyMatch(m -> m.getName().equals(overload)
                        && Arrays.asList(m.getParameterTypes()).contains(float[].class));
                java = overload;
            }
            if (!page.contains(java + "(")) throw new AssertionError("Undocumented export: " + exports.group(1));
            if (!present) {
                throw new AssertionError("Missing export: " + exports.group(1));
            }
            count++;
        }
        if (count < 80) throw new AssertionError("Header parser missed exports: " + count);
        System.out.println("Java coverage: " + count + " exports, " + excluded.size()
                + " documented number forms reserved for their own task");
    }
}
