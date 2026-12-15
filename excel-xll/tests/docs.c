/* Document check. Included by the harness: compares the example of docs/excel-xll.md with the UDF results. */
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";
typedef XLOPER12 *(WINAPI *DocsCall1)(double a);
typedef XLOPER12 *(WINAPI *DocsCall2)(double a, double b);
static void docs_format(const XLOPER12 *value, char *line, size_t size) {
    if (value->xltype == xltypeMulti && value->val.array.rows == 1 && value->val.array.columns == 1) {
        value = value->val.array.lparray;
    }
    if (value->xltype == xltypeNum) { (void)snprintf(line, size, "%.12g", value->val.num); }
    else if (value->xltype == xltypeErr && value->val.err == xlerrNum) { (void)snprintf(line, size, "#NUM!"); }
    else { (void)snprintf(line, size, "unexpected type %u", (unsigned)value->xltype); }
}
static void docs_lines(HMODULE dll, char lines[4][96]) {
    union { FARPROC address; DocsCall1 one; DocsCall2 two; } fn;
    char text[48];
    fn.address = GetProcAddress(dll, "xll_van_der_corput");
    if (fn.address != NULL) { docs_format(fn.one(5), text, sizeof(text)); (void)snprintf(lines[0], 96, "QMC.VAN_DER_CORPUT(5) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_halton_point");
    if (fn.address != NULL) { docs_format(fn.two(3, 1), text, sizeof(text)); (void)snprintf(lines[1], 96, "QMC.HALTON_POINT(3, 1) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_owen_van_der_corput");
    if (fn.address != NULL) { docs_format(fn.two(5, 7), text, sizeof(text)); (void)snprintf(lines[2], 96, "QMC.OWEN_VAN_DER_CORPUT(5, 7) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_nth_prime");
    if (fn.address != NULL) {
        docs_format(fn.one(-1), text, sizeof(text)); (void)snprintf(lines[3], 96, "QMC.NTH_PRIME(-1) = %s", text);
    }
}
static void docs_check(HMODULE dll) {
    char lines[4][96] = {"missing", "missing", "missing", "missing"};
    docs_lines(dll, lines);
    for (size_t row = 0; row < 4; ++row) { (void)printf("%s\n", lines[row]); }
    FILE *file = fopen("docs/excel-xll.md", "rb");
    check(file != NULL, "docs/excel-xll.md exists");
    if (file == NULL) { return; }
    static char body[65536];
    size_t length = fread(body, 1, sizeof(body) - 1, file); body[length] = '\0'; (void)fclose(file);
#define UDF(name, id, shape, help) check(strstr(body, "| `QMC." #id "` |") != NULL, "document names QMC." #id);
#include "udf_list.h"
#undef UDF
    const char *at = strstr(body, docs_marker);
    check(at != NULL, "document has the example marker");
    if (at == NULL) { return; }
    at = strstr(at, "```text\n");
    check(at != NULL, "document has the example text block");
    if (at == NULL) { return; }
    at += strlen("```text\n");
    for (size_t row = 0; row < 4; ++row) {
        const char *end = strchr(at, '\n'); size_t n = end == NULL ? strlen(at) : (size_t)(end - at);
        if (n != strlen(lines[row]) || strncmp(at, lines[row], n) != 0) {
            (void)fprintf(stderr, "FAIL: document example line %u\n  document: %.*s\n  harness:  %s\n", (unsigned)(row + 1), (int)n, at, lines[row]);
            ++failures; return;
        }
        at = end == NULL ? at + n : end + 1;
    }
    check(strncmp(at, "```\n", 4) == 0, "document example ends after four lines");
}
