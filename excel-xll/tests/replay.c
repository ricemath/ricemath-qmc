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
static void replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL, "missing results file"); if (file == NULL) { return; }
    char *line = malloc(4000000); uint64_t *args = malloc(4000000); uint64_t *expected = malloc(4000000);
    if (line == NULL || args == NULL || expected == NULL) { check(0, "replay allocation"); free(line); free(args); free(expected); (void)fclose(file); return; }
    unsigned rows = 0, replayed = 0, skipped = 0, absent = 0, differences = 0; unsigned seen[45] = {0}; unsigned end_rows = 0;
    while (fgets(line, 4000000, file) != NULL) {
        if (sscanf(line, "END %u", &end_rows) == 1) { break; }
        char *fields[8]; char *cursor = line;
        for (size_t i = 0; i < 8; ++i) { fields[i] = cursor; cursor = strchr(cursor, '\t'); if (cursor == NULL) { break; } *cursor++ = '\0'; }
        ++rows; if (strcmp(fields[1], "f64") != 0) { continue; }
        unsigned id = (unsigned)strtoul(fields[2], NULL, 10); if (id >= 45) { check(0, "wire id"); continue; }
        size_t an = words(fields[4], args, 500000); size_t en = words(fields[5], expected, 500000);
        int status = (int)strtol(fields[6], NULL, 10); int unavailable = 0;
        XLOPER12 *actual = replay_call(dll, id, args, an, &unavailable);
        if (unavailable == 1) { ++skipped; continue; } if (unavailable == 2) { ++absent; continue; }
        ++replayed; ++seen[id]; int equal = replay_equal(id, actual, expected, en, status);
        if (!equal && differences++ < 10) { (void)fprintf(stderr, "replay difference %s %s\n", wire_names[id], fields[3]); }
    }
    check(rows == end_rows && rows > 0, "replay END count"); check(differences == 0, "replay bits/errors");
    for (size_t i = 0; i < 45; ++i) { if (i != 13 && i != 14) { check(seen[i] > 0, wire_names[i]); } }
    (void)printf("XLL replay: %u rows, %u replayed, %u above 2^53, %u unregistered, %u differences\n", rows, replayed, skipped, absent, differences);
    free(expected); free(args); free(line); check(fclose(file) == 0, "close results file");
}
