import com.ricemath.qmc.kotlin.Fraction
import com.ricemath.qmc.kotlin.QmcException
import com.ricemath.qmc.kotlin.haltonPoint
import com.ricemath.qmc.kotlin.radicalInverse
import com.ricemath.qmc.kotlin.sobolTableInit
import java.lang.reflect.InvocationTargetException
import java.nio.file.Files
import java.nio.file.Path

private const val FACADE = "com.ricemath.qmc.kotlin.FunctionsKt"

private class Outcome(val status: Int, val values: LongArray, val field: String)

private fun fail(text: String): Nothing = throw AssertionError(text)

private fun camel(name: String): String {
    val result = StringBuilder()
    var upper = false
    for (c in name) {
        if (c == '_') upper = true else { result.append(if (upper) c.uppercaseChar() else c); upper = false }
    }
    return result.toString()
}

private fun slots(text: String): LongArray =
    if (text == "-") LongArray(0) else text.split(",").map { java.lang.Long.parseUnsignedLong(it, 16) }.toLongArray()

private fun number(values: LongArray, position: Int): Int {
    val value = java.lang.Double.longBitsToDouble(values[position])
    if (value < 0 || value > 4294967295.0 || value != Math.rint(value)) fail("Noninteger slot $value")
    return value.toLong().toInt()
}

private fun floating(slots: LongArray, start: Int, end: Int, f32: Boolean): Any =
    if (f32) FloatArray(end - start) { java.lang.Double.longBitsToDouble(slots[start + it]).toFloat() }
    else DoubleArray(end - start) { java.lang.Double.longBitsToDouble(slots[start + it]) }

private fun output(size: Int, f32: Boolean): Any = if (f32) FloatArray(size) else DoubleArray(size)

private fun bits(x: Double): Long = java.lang.Double.doubleToRawLongBits(x)

private fun emit(result: MutableList<Long>, value: Any?) {
    when (value) {
        is DoubleArray -> value.forEach { result.add(bits(it)) }
        is FloatArray -> value.forEach { result.add(bits(it.toDouble())) }
        is LongArray -> value.forEach { result.add(it) }
        is Double -> result.add(bits(value))
        is Float -> result.add(bits(value.toDouble()))
        is Int -> result.add(bits(value.toDouble()))
        is Long -> result.add(value)
        is Fraction -> { result.add(value.numLo); result.add(value.numHi); result.add(value.denLo); result.add(value.denHi) }
        else -> fail("Unknown output $value")
    }
}

private fun call(id: Int, name: String, f32: Boolean, a: LongArray): Outcome {
    val args = ArrayList<Any>()
    var out: Any? = null
    var cbc = false
    when (id) {
        0, 36 -> { args.add(a[0]); args.add(number(a, 1)) }
        1, 2, 5 -> args.add(a[0])
        3, 7 -> { args.add(a[0]); args.add(a[1]) }
        4 -> args.add(number(a, 0).toLong())
        6 -> { args.add(a[0]); args.add(number(a, 1).toLong()) }
        8, 18, 19 -> { args.add(a[0]); out = if (id == 19) LongArray(number(a, 1)) else output(number(a, 1), f32); args.add(out) }
        9, 38 -> { args.add(a[0]); args.add(number(a, 1)); args.add(a[2]) }
        10, 11, 12, 39, 40, 41, 42 -> {
            args.add(a[0]); args.add(a[1])
            out = if (id == 41) LongArray(number(a, 2)) else output(number(a, 2), f32); args.add(out)
        }
        13, 15 -> {
            args.add(a[0]); args.add(a[1])
            out = if (id == 15) LongArray(number(a, 2)) else output(number(a, 2), f32); args.add(out)
        }
        14 -> { args.add(a[0]); args.add(number(a, 1).toLong()); out = output(number(a, 2), f32); args.add(out) }
        16, 35, 37 -> {
            args.add(a[0])
            if (id == 16) args.add(a[1]) else args.add(number(a, 1))
            args.add(a.copyOfRange(3, a.size))
            out = if (id == 37) LongArray(number(a, 2)) else output(number(a, 2), f32); args.add(out)
        }
        17 -> {
            args.add(a[0]); args.add(a[1]); val stop = 4 + number(a, 3)
            args.add(a.copyOfRange(4, stop)); args.add(floating(a, stop, a.size, f32))
            out = output(number(a, 2), f32); args.add(out)
        }
        20, 21, 22 -> {
            args.add(sobolTableInit(number(a, 0).toLong())); args.add(a[1])
            if (id == 22) args.add(number(a, 2).toLong())
            out = if (id == 20) LongArray(number(a, 2)) else output(number(a, if (id == 22) 3 else 2), f32)
            args.add(out)
        }
        23, 24, 25, 26, 27, 28 -> { args.add(floating(a, 1, a.size, f32)); args.add(number(a, 0).toLong()) }
        29, 30 -> {
            val stop = 2 + number(a, 1); args.add(floating(a, 2, stop, f32))
            args.add(number(a, 0).toLong()); args.add(floating(a, stop, a.size, f32))
        }
        31, 32 -> { args.add(floating(a, 1, a.size, f32)); args.add(output(number(a, 0), f32)) }
        33 -> {
            args.add(a[0]); args.add(floating(a, 3, a.size, f32))
            out = LongArray(number(a, 1)); args.add(out); args.add(output(number(a, 2), f32)); cbc = true
        }
        34 -> {
            args.add(a[0]); val stop = 2 + number(a, 1)
            args.add(a.copyOfRange(2, stop)); args.add(floating(a, stop, a.size, f32))
        }
        43, 44 -> {
            args.add(a[0]); args.add(number(a, 1))
            out = if (id == 43) LongArray(number(a, 2)) else output(number(a, 2), f32); args.add(out)
        }
        else -> fail("Unmapped function $name")
    }
    val types = args.map {
        when (it) { is Long -> Long::class.javaPrimitiveType!!; is Int -> Int::class.javaPrimitiveType!!; else -> it.javaClass }
    }.toTypedArray()
    var methodName = camel(name)
    if (f32 && id in setOf(0, 1, 2, 3, 9, 38)) methodName += "F32"
    val method = Class.forName(FACADE).getMethod(methodName, *types)
    try {
        val returned = method.invoke(null, *args.toTypedArray())
        val result = ArrayList<Long>()
        if (out != null) emit(result, out)
        if (out == null || cbc) emit(result, returned)
        return Outcome(0, result.toLongArray(), "-")
    } catch (ex: InvocationTargetException) {
        val error = ex.cause as? QmcException ?: throw ex
        if (!error.message!!.contains(error.kind().toString())) fail("Incomplete error: $error")
        return Outcome(error.kind().ordinal + 256 * (error.argument() + 1), LongArray(0), error.field())
    }
}

private fun replay(path: String) {
    val catalog = Files.readString(Path.of("wasm/src/lib.rs")).split("names! {", limit = 2)[1].split("}", limit = 2)[0]
    val names = Regex("c\"([a-z0-9_]+)\";").findAll(catalog).map { it.groupValues[1] }.toList()
    val cache = HashMap<String, Outcome>()
    val covered = Array(2) { BooleanArray(names.size) }
    var count = 0
    var end = -1
    for (line in Files.readAllLines(Path.of(path))) {
        if (end != -1) fail("Data after END")
        if (line.startsWith("END ")) { end = line.substring(4).toInt(); continue }
        val fields = line.split("\t")
        if (fields.size != 8 || fields[0] != "R") fail(line)
        val id = fields[2].toInt()
        val f32 = fields[1] == "f32"
        val key = "${fields[1]}:$id:${fields[4]}"
        val actual = cache.getOrPut(key) { call(id, names[id], f32, slots(fields[4])) }
        // The Java replay compares exact bits; the Kotlin replay uses the same tolerance.
        if (actual.status != fields[6].toInt() || !actual.values.contentEquals(slots(fields[5])) || actual.field != fields[7])
            fail("${fields[3]} ${names[id]} ${fields[1]}: status=${actual.status} field=${actual.field} expected=${fields[5]}/${fields[6]}/${fields[7]}")
        covered[if (f32) 1 else 0][id] = true
        count++
    }
    if (count == 0 || end != count) fail("Missing or mismatched END")
    val header = Files.readString(Path.of("capi/include/ricemath_qmc.h"))
    for (i in names.indices) {
        if (!covered[0][i]) println("No replay data for ${names[i]} (f64): not a failure only when the row has no data")
        if (!covered[0][i]) fail("No f64/integer replay for ${names[i]}")
        if (header.contains("rm_qmc_${names[i]}_f32(") && !covered[1][i]) fail("No f32 replay for ${names[i]}")
    }
    println("Kotlin replay: $count rows, ${cache.size} distinct calls, both precisions, exact bits")
}

private fun coverage() {
    val header = Files.readString(Path.of("capi/include/ricemath_qmc.h"))
    val names = Regex("rm_qmc_([a-z0-9_]+)\\(").findAll(header).map { it.groupValues[1] }.toSortedSet()
    if (names.isEmpty()) fail("No function found in the C headers")
    val wrapper = Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/qmc/kotlin/Functions.kt"))
    val omitted = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith("#") }.map { it.split("\t")[0] }.toSet()
    val missing = ArrayList<String>()
    for (name in names) {
        if (name in omitted) continue
        var method = camel(name)
        if (!wrapper.contains("JavaQmc.$method(")) method = method.removeSuffix("F32")
        if (!wrapper.contains("JavaQmc.$method(")) missing.add(name)
    }
    if (missing.isNotEmpty()) fail("No Kotlin call and no line in not-in-this-package.tsv for: $missing")
    println("Kotlin coverage: every function of the C headers has a call or a reason")
}

private fun errors() {
    try {
        radicalInverse(n = 5, base = 1)
        fail("No exception")
    } catch (error: QmcException) {
        if (error.kind().toString() != "INVALID_INPUT" || error.field() != "base" || error.reason() != "must be at least 2")
            fail("Wrong error: $error")
    }
    var caught = false
    try { haltonPoint(n = 1, out = DoubleArray(0)) } catch (error: QmcException) { caught = true }
    if (!caught) fail("Empty output array was accepted")
    println("Kotlin errors: ok")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    if (text.contains("package: in preparation")) fail("Page still says in preparation")
    val wrapper = Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/qmc/kotlin/Functions.kt"))
    val table = text.substringAfter("<!-- functions-table:begin -->").substringBefore("<!-- functions-table:end -->")
    for (m in Regex("^fun (\\w+)\\(", RegexOption.MULTILINE).findAll(wrapper)) {
        val name = m.groupValues[1]
        if (name.endsWith("F32") && wrapper.contains("fun ${name.removeSuffix("F32")}(")) continue
        if (!table.contains("| `$name` |")) fail("The function table has no line for $name")
    }
    println("Kotlin page: the table has a line for each function")
}

fun main(args: Array<String>) {
    when (args.getOrNull(0)) {
        "coverage" -> coverage()
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page()
        else -> fail("Unknown test: ${args.toList()}")
    }
}
