package com.ricemath.qmc;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;

/** Replay independent native records through the public Java API. */
public final class ReplayTest {
    private ReplayTest() {}
    private record Outcome(int status, long[] values, String field) {}
    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }
    private static long[] slots(String text) {
        if (text.equals("-")) return new long[0];
        return Arrays.stream(text.split(",")).mapToLong(s -> Long.parseUnsignedLong(s, 16)).toArray();
    }
    private static int number(long[] values, int position) {
        double value = Double.longBitsToDouble(values[position]);
        if (value < 0 || value > 4294967295.0 || value != Math.rint(value))
            throw new AssertionError("Noninteger slot " + value);
        return (int) (long) value;
    }
    private static Object floating(long[] slots, int start, int end, boolean f32) {
        if (f32) {
            float[] result = new float[end - start];
            for (int i = 0; i < result.length; i++) result[i] = (float) Double.longBitsToDouble(slots[start + i]);
            return result;
        }
        double[] result = new double[end - start];
        for (int i = 0; i < result.length; i++) result[i] = Double.longBitsToDouble(slots[start + i]);
        return result;
    }
    private static Object output(int size, boolean f32) {
        return f32 ? new float[size] : new double[size];
    }
    private static void emit(List<Long> result, Object value) {
        if (value instanceof double[] array) for (double x : array) result.add(Double.doubleToRawLongBits(x));
        else if (value instanceof float[] array) for (float x : array) result.add(Double.doubleToRawLongBits(x));
        else if (value instanceof long[] array) for (long x : array) result.add(x);
        else if (value instanceof Double x) result.add(Double.doubleToRawLongBits(x));
        else if (value instanceof Float x) result.add(Double.doubleToRawLongBits(x));
        else if (value instanceof Integer x) result.add(Double.doubleToRawLongBits(x));
        else if (value instanceof Long x) result.add(x);
        else if (value instanceof Qmc.Fraction x) {
            result.add(x.numLo()); result.add(x.numHi()); result.add(x.denLo()); result.add(x.denHi());
        } else throw new AssertionError("Unknown output " + value);
    }
    private static Outcome call(int id, String name, boolean f32, long[] a) throws Exception {
        List<Object> args = new ArrayList<>();
        Object out = null;
        boolean cbc = false;
        switch (id) {
            case 0, 36 -> { args.add(a[0]); args.add(number(a, 1)); }
            case 1, 2, 5 -> args.add(a[0]);
            case 3, 7 -> { args.add(a[0]); args.add(a[1]); }
            case 4 -> args.add((long) number(a, 0));
            case 6 -> { args.add(a[0]); args.add((long) number(a, 1)); }
            case 8, 18, 19 -> {
                args.add(a[0]); out = id == 19 ? new long[number(a, 1)] : output(number(a, 1), f32); args.add(out);
            }
            case 9, 38 -> { args.add(a[0]); args.add(number(a, 1)); args.add(a[2]); }
            case 10, 11, 12, 39, 40, 41, 42 -> {
                args.add(a[0]); args.add(a[1]);
                out = id == 41 ? new long[number(a, 2)] : output(number(a, 2), f32); args.add(out);
            }
            case 13, 15 -> {
                args.add(a[0]); args.add(a[1]);
                out = id == 15 ? new long[number(a, 2)] : output(number(a, 2), f32); args.add(out);
            }
            case 14 -> {
                args.add(a[0]); args.add((long) number(a, 1)); out = output(number(a, 2), f32); args.add(out);
            }
            case 16, 35, 37 -> {
                args.add(a[0]);
                if (id == 16) args.add(a[1]); else args.add(number(a, 1));
                args.add(Arrays.copyOfRange(a, 3, a.length));
                out = id == 37 ? new long[number(a, 2)] : output(number(a, 2), f32); args.add(out);
            }
            case 17 -> {
                args.add(a[0]); args.add(a[1]); int stop = 4 + number(a, 3);
                args.add(Arrays.copyOfRange(a, 4, stop)); args.add(floating(a, stop, a.length, f32));
                out = output(number(a, 2), f32); args.add(out);
            }
            case 20, 21, 22 -> {
                args.add(Qmc.sobolTableInit(number(a, 0))); args.add(a[1]);
                if (id == 22) args.add((long) number(a, 2));
                out = id == 20 ? new long[number(a, 2)] : output(number(a, id == 22 ? 3 : 2), f32);
                args.add(out);
            }
            case 23, 24, 25, 26, 27, 28 -> {
                args.add(floating(a, 1, a.length, f32)); args.add((long) number(a, 0));
            }
            case 29, 30 -> {
                int stop = 2 + number(a, 1); args.add(floating(a, 2, stop, f32));
                args.add((long) number(a, 0)); args.add(floating(a, stop, a.length, f32));
            }
            case 31, 32 -> { args.add(floating(a, 1, a.length, f32)); args.add(output(number(a, 0), f32)); }
            case 33 -> {
                args.add(a[0]); args.add(floating(a, 3, a.length, f32));
                out = new long[number(a, 1)]; args.add(out); args.add(output(number(a, 2), f32)); cbc = true;
            }
            case 34 -> {
                args.add(a[0]); int stop = 2 + number(a, 1);
                args.add(Arrays.copyOfRange(a, 2, stop)); args.add(floating(a, stop, a.length, f32));
            }
            case 43, 44 -> {
                args.add(a[0]); args.add(number(a, 1));
                out = id == 43 ? new long[number(a, 2)] : output(number(a, 2), f32); args.add(out);
            }
            default -> throw new AssertionError("Unmapped function " + name);
        }
        Class<?>[] types = args.stream().map(x -> x instanceof Long ? long.class : x instanceof Integer ? int.class : x.getClass())
                .toArray(Class<?>[]::new);
        String methodName = camel(name);
        if (f32 && (id == 0 || id == 1 || id == 2 || id == 3 || id == 9 || id == 38)) methodName += "F32";
        Method method = Qmc.class.getMethod(methodName, types);
        try {
            Object returned = method.invoke(null, args.toArray());
            List<Long> result = new ArrayList<>();
            if (out != null) emit(result, out);
            if (out == null || cbc) emit(result, returned);
            return new Outcome(0, result.stream().mapToLong(Long::longValue).toArray(), "-");
        } catch (InvocationTargetException ex) {
            if (!(ex.getCause() instanceof QmcException error)) throw ex;
            if (!error.getMessage().contains(error.kind().toString()))
                throw new AssertionError("Incomplete error", error);
            return new Outcome(error.kind().ordinal() + 256 * (error.argument() + 1), new long[0], error.field());
        }
    }

    /** Replay every row; expected results come from the repository's native reference runner.
     * @param args path of native records
     * @throws Exception on mismatch
     */
    public static void main(String[] args) throws Exception {
        String catalog = Files.readString(Path.of("wasm/src/lib.rs")).split("names! \\{", 2)[1].split("}", 2)[0];
        var matcher = Pattern.compile("c\"([a-z0-9_]+)\";").matcher(catalog);
        List<String> names = new ArrayList<>();
        while (matcher.find()) names.add(matcher.group(1));
        Map<String, Outcome> cache = new HashMap<>();
        boolean[][] covered = new boolean[2][names.size()];
        int count = 0;
        int end = -1;
        try (var lines = Files.lines(Path.of(args[0]))) {
            for (String line : (Iterable<String>) lines::iterator) {
                if (end != -1) throw new AssertionError("Data after END");
                if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); continue; }
                String[] fields = line.split("\\t", -1);
                if (fields.length != 8 || !fields[0].equals("R")) throw new AssertionError(line);
                int id = Integer.parseInt(fields[2]);
                boolean f32 = fields[1].equals("f32");
                String key = fields[1] + ":" + id + ":" + fields[4];
                Outcome actual = cache.get(key);
                if (actual == null) {
                    actual = call(id, names.get(id), f32, slots(fields[4]));
                    cache.put(key, actual);
                }
                if (actual.status != Integer.parseInt(fields[6]) || !Arrays.equals(actual.values, slots(fields[5]))
                        || !actual.field.equals(fields[7]))
                    throw new AssertionError(fields[3] + " " + names.get(id) + " " + fields[1]
                            + ": status=" + actual.status + " field=" + actual.field
                            + " values=" + Arrays.toString(actual.values) + " expected=" + fields[5] + "/" + fields[6] + "/" + fields[7]);
                covered[f32 ? 1 : 0][id] = true;
                count++;
            }
        }
        if (count == 0 || end != count) throw new AssertionError("Missing or mismatched END");
        String header = Files.readString(Path.of("capi/include/ricemath_qmc.h"));
        for (int i = 0; i < names.size(); i++) {
            if (!covered[0][i]) throw new AssertionError("No f64/integer replay for " + names.get(i));
            if (header.contains("rm_qmc_" + names.get(i) + "_f32(") && !covered[1][i])
                throw new AssertionError("No f32 replay for " + names.get(i));
        }
        System.out.println("Java replay: " + count + " rows, " + cache.size() + " distinct calls, both precisions, exact bits");
    }
}
