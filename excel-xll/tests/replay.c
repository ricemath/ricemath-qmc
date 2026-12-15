/* Native f64 wire replay. Included by the harness to use its checked ABI calls. */
static const char *const wire_names[] = {
    "radical_inverse",
    "van_der_corput",
    "unit_from_u64",
    "owen_van_der_corput",
    "nth_prime",
    "mix64",
    "dimension_seed",
    "owen_scramble_u64",
    "halton_point",
    "scrambled_radical_inverse",
    "scrambled_halton_point",
    "leaped_halton_point",
    "owen_sobol_point",
    "hammersley_point",
    "halton_points",
    "korobov_generator",
    "lattice_point",
    "shifted_lattice_point",
    "sobol_point",
    "sobol_point_u64",
    "sobol_point_u64_with",
    "sobol_point_with",
    "sobol_points_with",
    "l2_star_discrepancy_squared",
    "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared",
    "mixture_discrepancy_squared",
    "symmetric_discrepancy_squared",
    "unanchored_discrepancy_squared",
    "weighted_l2_star_discrepancy_squared",
    "weighted_centered_discrepancy_squared",
    "star_discrepancy_1d",
    "star_discrepancy_2d",
    "cbc_generator",
    "lattice_criterion",
    "embedded_lattice_point",
    "radical_inverse_exact",
    "embedded_lattice_point_u64",
    "permuted_radical_inverse",
    "permuted_halton_point",
    "digital_shift_sobol_point",
    "lms_sobol_point_u64",
    "lms_sobol_point",
    "interlaced_sobol_point_u64",
    "interlaced_sobol_point",
};
static size_t words(char *text, uint64_t *out, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*end != '\0' && n < capacity) { out[n++] = strtoull(end, &end, 16); if (*end == ',') { ++end; } else { break; } }
    return n;
}
typedef struct { char *args; XLOPER12 result; XLOPER12 cells[1001]; int unavailable; } ReplayCache;
static const XLOPER12 *cached_call(HMODULE dll, unsigned id, char *encoded, uint64_t *args, int *unavailable) {
    static ReplayCache cache[45]; ReplayCache *c = &cache[id];
    if (c->args == NULL || strcmp(c->args, encoded) != 0) {
        size_t an = words(encoded, args, 500000); const XLOPER12 *actual = replay_call(dll, id, args, an, unavailable);
        free(c->args); c->args = malloc(strlen(encoded) + 1); if (c->args == NULL) { return NULL; }
        memcpy(c->args, encoded, strlen(encoded) + 1); c->unavailable = *unavailable; if (actual == NULL) { return NULL; } c->result = *actual;
        if (actual->xltype == xltypeMulti) { memcpy(c->cells, actual->val.array.lparray, (size_t)actual->val.array.columns * sizeof(XLOPER12)); c->result.val.array.lparray = c->cells; }
    }
    *unavailable = c->unavailable; return &c->result;
}
typedef struct { unsigned rows; unsigned replayed; unsigned skipped; unsigned absent; unsigned differences; unsigned seen[45]; } ReplayCounts;
static void replay_row(HMODULE dll, char *line, uint64_t *args, uint64_t *expected, ReplayCounts *c) {
    char *fields[8] = {0}; char *cursor = line;
    for (size_t i = 0; i < 8; ++i) { if (cursor == NULL) { check(0, "wire fields"); return; } fields[i] = cursor; cursor = strchr(cursor, '\t'); if (cursor != NULL) { *cursor++ = '\0'; } }
    ++c->rows; if (strcmp(fields[0], "R") != 0) { check(0, "wire marker"); return; } if (strcmp(fields[1], "f64") != 0) { return; }
    unsigned id = (unsigned)strtoul(fields[2], NULL, 10); if (id >= 45) { check(0, "wire id"); return; }
    size_t en = words(fields[5], expected, 500000);
    int status = (int)strtol(fields[6], NULL, 10); int unavailable = 0;
    const XLOPER12 *actual = cached_call(dll, id, fields[4], args, &unavailable);
    if (unavailable == 1) { ++c->skipped; return; } if (unavailable == 2) { ++c->absent; return; }
    ++c->replayed; ++c->seen[id];
    if (!replay_equal(id, actual, expected, en, status) && c->differences++ < 10) { (void)fprintf(stderr, "replay difference %s %s\n", wire_names[id], fields[3]); }
}
static void replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL, "missing results file"); if (file == NULL) { return; }
    char *line = malloc(4000000); uint64_t *args = malloc(4000000); uint64_t *expected = malloc(4000000);
    if (line == NULL || args == NULL || expected == NULL) { check(0, "replay allocation"); free(line); free(args); free(expected); (void)fclose(file); return; }
    ReplayCounts c = {0}; unsigned end_rows = 0;
    while (fgets(line, 4000000, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_rows = (unsigned)strtoul(line + 4, NULL, 10); break; }
        replay_row(dll, line, args, expected, &c);
    }
    check(c.rows == end_rows && c.rows > 0, "replay END count"); check(c.differences == 0, "replay bits/errors");
    for (size_t i = 0; i < 45; ++i) { if (i != 13 && i != 14) { check(c.seen[i] > 0, wire_names[i]); } }
    (void)printf("XLL replay: %u rows, %u replayed, %u above 2^53, %u unregistered, %u differences\n", c.rows, c.replayed, c.skipped, c.absent, c.differences);
    free(expected); free(args); free(line); check(fclose(file) == 0, "close results file");
}
