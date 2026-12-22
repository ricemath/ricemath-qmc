package com.ricemath.qmc;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Executable acceptance checks for the Java binding. */
public final class BindingTest {
    private BindingTest() {}

    /** Check every export against the public methods, with no exclusion list.
     * @param args unused
     * @throws Exception if coverage fails
     */
    public static void main(String[] args) throws Exception {
        Class<?> api = Class.forName("com.ricemath.qmc.Qmc");
        var names = Arrays.stream(api.getMethods()).map(m -> m.getName()).toList();
        var exports = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_qmc_\\w+)\\(")
                .matcher(Files.readString(Path.of("capi/include/ricemath_qmc.h")));
        int count = 0;
        while (exports.find()) {
            String c = exports.group(1).substring(7);
            StringBuilder name = new StringBuilder();
            boolean upper = false;
            for (char ch : c.toCharArray()) {
                if (ch == '_') upper = true;
                else { name.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
            }
            String java = name.toString();
            if (!names.contains(java) && !(java.endsWith("F32")
                    && names.contains(java.substring(0, java.length() - 3)))) {
                throw new AssertionError("Missing export: " + exports.group(1));
            }
            count++;
        }
        if (count < 80) throw new AssertionError("Header parser missed exports: " + count);
        System.out.println("Java coverage: " + count + " exports");
    }
}
