"""Generate MEX adapters and namespace wrappers from the C ABI."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
CLASSES = {"double": "mxDOUBLE_CLASS", "uint64_t": "mxUINT64_CLASS", "uint32_t": "mxUINT32_CLASS"}


def array_input(
    kind: str, pointer: str, arg: str, index: int
) -> tuple[list[str], dict[str, str], list[str]]:
    """Convert one public argument to C storage and associated length."""
    if kind == "rm_qmc_sobol_table":
        return (
            [f"    rm_qmc_sobol_table table;\n    read_table(args[{index}], &table);"],
            {arg: "&table"},
            [],
        )
    if pointer:
        cls = "mxUINT64_CLASS" if kind == "uint64_t" else "single ? mxSINGLE_CLASS : mxDOUBLE_CLASS"
        return (
            [f"    void *{arg} = vector_data(args[{index}], {cls});"],
            {arg: arg, arg + "_len": f"mxGetNumberOfElements(args[{index}])"},
            [f"    mxFree({arg});"],
        )
    limit = {"uint32_t": "UINT32_MAX", "size_t": "SIZE_MAX"}.get(kind, "UINT64_MAX")
    cast = "" if kind == "uint64_t" else f"({kind})"
    return (
        [f"    const {kind} {arg} = {cast}scalar_integer(args[{index}], {limit});"],
        {arg: arg},
        [],
    )


def array_adapter(name: str, signature: str, exports: dict[str, str]) -> tuple[list[str], str]:
    """Hide pointer lengths and scratch storage, preserving the C argument order."""
    params = re.findall(r"(const )?(\w+) (\*?)(\w+)", signature)
    types = {n: t for _, t, _, n in params}
    inputs, setup, cleanup, values = [], [], [], {}
    single = name + "_f32" in exports
    buffered = "out_len" in types
    output = types["out"]
    for _, kind, pointer, arg in params[:-1]:
        if arg.endswith("_len") or arg in ("out", "work", "criterion"):
            continue
        lines, expressions, frees = array_input(kind, pointer, arg, len(inputs))
        inputs.append(arg)
        setup.extend(lines)
        values.update(expressions)
        cleanup.extend(frees)
    for arg in (a for a in ("work", "criterion") if a in types):
        length = "n_points" if name == "cbc_generator" else "points_len"
        size = values[length] if arg == "work" else "1"
        setup.append(
            f"    void *{arg} = mxCalloc(nonzero({size}), single ? sizeof(float) : sizeof(double));"
        )
        cleanup.append(f"    mxFree({arg});")
        values[arg], values[arg + "_len"] = arg, size
    if buffered:
        source = "generator_len" if "generator_len" in values else "weights_len"
        if source in values:
            length = values[source]
        else:
            inputs.append("out_len")
            length = f"(size_t)scalar_integer(args[{len(inputs) - 1}], SIZE_MAX)"
        setup.append(f"    const size_t out_len = {length};")
        values["out_len"] = "out_len"
    cls = CLASSES.get(output, "mxUINT64_CLASS")
    if output == "double":
        cls = "single ? mxSINGLE_CLASS : mxDOUBLE_CLASS"
    length = "out_len" if buffered else "4097" if output == "rm_qmc_sobol_table" else "1"
    setup.append(f"    *result = mxCreateNumericMatrix((mwSize)({length}), 1, {cls}, mxREAL);")
    setup.append(f"    void *out = mxCalloc(nonzero({length}), mxGetElementSize(*result));")
    values["out"] = "out" if output != "rm_qmc_sobol_table" else "(rm_qmc_sobol_table *)out"
    arguments = ", ".join(values[n] for _, _, _, n in params[:-1]) + ", detail"
    call = f"rm_qmc_{name}({arguments})"
    if single:
        call = f"single ? rm_qmc_{name}_f32({arguments}) : {call}"
    setup.append(f"    const int32_t status = {call};")
    setup.append(
        f"    if (status == 0) {{ memcpy(mxGetData(*result), out, "
        f"({length}) * mxGetElementSize(*result)); }}"
    )
    if output == "rm_qmc_sobol_table":
        setup.append("    *result = table_result(*result, args[0]);")
    if name == "cbc_generator":
        setup.append("    *result = cbc_result(*result, criterion, single);")
    setup += ["    mxFree(out);", *cleanup, "    return status;"]
    adapter = (
        f"static int32_t array_{name}(const mxArray *const *args, int single,\n"
        "                            mxArray **result, rm_qmc_error_detail *detail) {\n"
        "    (void)single;\n" + "\n".join(setup) + "\n}"
    )
    return inputs, adapter


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse every numeric export, generating scalar or array adapters."""
    header = (ROOT / "capi/include/ricemath_qmc.h").read_text()
    exports = dict(re.findall(r"int32_t rm_qmc_(\w+)\(([^;]+)\);", header))
    files = {"miss_hit.cfg": "enable: false\n"}
    names, skipped, adapters, entries = ["version"], [], [], []
    array_adapters, array_entries = [], []
    for name, signature in exports.items():
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")
        if not re.fullmatch(
            r"(?:(?:uint64_t|uint32_t|size_t) \w+, )+"
            r"(?:double|uint64_t|uint32_t|rm_qmc_fraction) \*out, rm_qmc_error_detail \*detail",
            signature,
        ):
            inputs, adapter = array_adapter(name, signature, exports)
            names.append(name)
            array_adapters.append(adapter)
            array_entries.append(f'    {{"{name}", {len(inputs)}, array_{name}}},')
            arguments = ", ".join(inputs)
            files[f"+ricemath/+qmc/{name}.m"] = (
                f"function [result, err] = {name}({arguments})\n"
                f"% {name.upper()} Call the C ABI with real vectors and scalar counts.\n"
                f"% Usage: [result, err] = ricemath.qmc.{name}({arguments})\n"
                "% Slice lengths and scratch buffers are automatic; out_len counts elements.\n"
                "% Output buffers are columns; single inputs select single precision.\n"
                "% CBC returns generator and criterion; tables contain dim and storage.\n"
                "% Table inputs must be unchanged results of sobol_table_init.\n"
                "% Errors throw ricemath:qmc:<kind>, or return full C detail in err.\n"
                f"% {COPYRIGHT}\n\n"
                "    if nargout > 1\n"
                f"        [result, err] = ricemath_qmc_call('{name}', {arguments});\n"
                "    else\n"
                f"        result = ricemath_qmc_call('{name}', {arguments});\n    end\nend\n"
            )
            continue
        kind, args = params[-2].split()[0], [p.split() for p in params[:-2]]
        names.append(name)
        casts = ", ".join(f"({t})a[{i}]" for i, (t, _) in enumerate(args))
        call = f"rm_qmc_{name}({casts}, out, detail)"
        if name + "_f32" in exports:
            call = f"single ? rm_qmc_{name}_f32({casts}, out, detail) : {call}"
        adapters.append(
            f"static int32_t call_{name}(const uint64_t *a, int single,\n"
            "                         void *out, rm_qmc_error_detail *detail) {\n"
            f"    (void)single;\n    return {call};\n}}"
        )
        limits = [
            "UINT32_MAX" if t == "uint32_t" else "SIZE_MAX" if t == "size_t" else "UINT64_MAX"
            for t, _ in args
        ]
        cls = CLASSES.get(kind, "mxSTRUCT_CLASS")
        bounds = ", ".join(limits)
        entries.append(f'    {{"{name}", {len(args)}, {cls}, {{{bounds}}}, call_{name}}},')
        inputs = ", ".join(n for _, n in args)
        files[f"+ricemath/+qmc/{name}.m"] = (
            f"function [result, err] = {name}({inputs})\n"
            f"% {name.upper()} Evaluate the C library {name} function.\n"
            f"% Usage: result = ricemath.qmc.{name}({inputs})\n"
            f"% Inputs: {inputs}; real integer counts, indices or seeds (dimensionless).\n"
            "% Inputs broadcast; a single input selects single precision.\n"
            "% Output: C scalar or fraction fields, with the broadcast input shape.\n"
            "% Errors: ricemath:qmc:<C kind>, with C field and reason text.\n"
            f"% {COPYRIGHT}\n\n"
            f"    if nargout > 1\n        [result, err] = ricemath_qmc_call('{name}', {inputs});\n"
            f"    else\n        result = ricemath_qmc_call('{name}', {inputs});\n    end\nend\n"
        )
    files["+ricemath/+qmc/version.m"] = (
        "function result = version()\n% VERSION Return the C library version string.\n"
        "% Usage: result = ricemath.qmc.version(); no inputs; output is text.\n"
        f"% Errors: none.\n% {COPYRIGHT}\n\n"
        "    result = ricemath_qmc_call('version');\nend\n"
    )
    files["ricemath_qmc_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "\n".join(adapters)
        + "\nstatic const Binding bindings[] = {\n"
        + "\n".join(entries)
        + "\n};\n"
        + "\n".join(array_adapters)
        + "\nstatic const ArrayBinding array_bindings[] = {\n"
        + "\n".join(array_entries)
        + "\n};\n"
    )
    return files, names, skipped


def main() -> int:
    """Write generated files or compare their exact contents in memory."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("--check", "--list", "--list-skipped"):
        parser.add_argument(flag, action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        print(
            "\n".join(skipped if options.list_skipped else names),
            end="" if options.list_skipped and not skipped else "\n",
        )
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    different = bool(stale)
    for name in sorted(files.keys() | stale):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        different |= old != new
        if options.check and name in stale and not old:
            print(f"--- {name} (stale)\n+++ /dev/null")
        if options.check and old != new:
            print(
                "".join(
                    difflib.unified_diff(
                        old.splitlines(keepends=True),
                        new.splitlines(keepends=True),
                        fromfile=name,
                        tofile=name + " (generated)",
                    )
                ),
                end="",
            )
        elif not options.check:
            if name in stale:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
    return int(options.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
