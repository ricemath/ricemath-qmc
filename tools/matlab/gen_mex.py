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
        line = f"    rm_qmc_sobol_table table;\n    read_table(args[{index}], &table);"
        return [line], {arg: "&table"}, []
    if pointer:
        cls = "mxUINT64_CLASS" if kind == "uint64_t" else "single ? mxSINGLE_CLASS : mxDOUBLE_CLASS"
        line = f"    void *{arg} = vector_data(args[{index}], {cls});"
        values = {arg: arg, arg + "_len": f"mxGetNumberOfElements(args[{index}])"}
        return [line], values, [f"    mxFree({arg});"]
    limit = {"uint32_t": "UINT32_MAX", "size_t": "SIZE_MAX"}.get(kind, "UINT64_MAX")
    cast = "" if kind == "uint64_t" else f"({kind})"
    line = f"    const {kind} {arg} = {cast}scalar_integer(args[{index}], {limit});"
    return [line], {arg: arg}, []
def output_length(inputs: list[str], values: dict[str, str]) -> str:
    """Build the optional or required output length without changing argument order."""
    source = "generator_len" if "generator_len" in values else "weights_len"
    if source in values:
        index = len(inputs)
        return (
            f"(nargs > {index} ? (size_t)scalar_integer(args[{index}], SIZE_MAX) : "
            f"{values[source]})"
        )
    inputs.append("out_len")
    return f"(size_t)scalar_integer(args[{len(inputs) - 1}], SIZE_MAX)"
def array_adapter(name: str, signature: str, exports: dict[str, str]) -> tuple[list[str], str, int]:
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
    optional = 0
    derived = "out_len" in types and any(k in values for k in ("generator_len", "weights_len"))
    for arg in (a for a in ("work", "criterion") if a in types):
        length = "n_points" if name == "cbc_generator" else "points_len"
        size = values[length] if arg == "work" else "1"
        if arg == "work":
            index = len(inputs) + int(derived)
            size = f"(nargs > {index} ? (size_t)scalar_integer(args[{index}], SIZE_MAX) : {size})"
            optional += 1
        setup.append(
            f"    void *{arg} = mxCalloc(nonzero({size}), single ? sizeof(float) : sizeof(double));"
        )
        cleanup.append(f"    mxFree({arg});")
        values[arg], values[arg + "_len"] = arg, size
    if buffered:
        length = output_length(inputs, values)
        optional += int(derived)
        setup.append(f"    const size_t out_len = {length};")
        values["out_len"] = "out_len"
    cls = CLASSES.get(output, "mxUINT64_CLASS")
    if output == "double":
        cls = "single ? mxSINGLE_CLASS : mxDOUBLE_CLASS"
    length = "out_len" if buffered else "4097" if output == "rm_qmc_sobol_table" else "1"
    setup.extend((
        f"    *result = mxCreateNumericMatrix((mwSize)({length}), 1, {cls}, mxREAL);",
        f"    void *out = mxCalloc(nonzero({length}), mxGetElementSize(*result));",
    ))
    values["out"] = "out" if output != "rm_qmc_sobol_table" else "(rm_qmc_sobol_table *)out"
    arguments = ", ".join(values[n] for _, _, _, n in params[:-1]) + ", detail"
    call = f"rm_qmc_{name}({arguments})"
    if single:
        call = f"single ? rm_qmc_{name}_f32({arguments}) : {call}"
    setup.extend((
        f"    const int32_t status = {call};",
        (f"    if (status == 0) {{ memcpy(mxGetData(*result), out, "
         f"({length}) * mxGetElementSize(*result)); }}"),
    ))
    if output == "rm_qmc_sobol_table":
        setup.append("    *result = table_result(*result, args[0]);")
    if name == "cbc_generator":
        setup.append("    *result = cbc_result(*result, criterion, single);")
    setup += ["    mxFree(out);", *cleanup, "    return status;"]
    adapter = (
        f"static int32_t array_{name}(const mxArray *const *args, int single, int nargs,\n"
        "                            mxArray **result, rm_qmc_error_detail *detail) {\n"
        "    (void)single;\n    (void)nargs;\n" + "\n".join(setup) + "\n}"
    )
    return inputs, adapter, optional
def wrapper(name: str, inputs: str, *, array: bool = False) -> str:
    """Render a wrapper with throwing and full-detail return forms."""
    inputs = inputs + ", varargin"
    forwarded = inputs.replace("varargin", "varargin{:}")
    shape = ("Buffers return columns; slice lengths and scratch are automatic." if array else
             "Inputs broadcast; output has the broadcast shape.")
    return (f"function [result, err] = {name}({inputs})\n"
            f"% {name.upper()} Call the C library; single inputs select single precision.\n"
            f"% Usage: [result, err] = ricemath.qmc.{name}({inputs})\n"
            "% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.\n"
            "% out_len counts elements; CBC returns generator and criterion fields.\n"
            f"% {shape}\n% Errors: ricemath:qmc:<kind>, or full C detail in err.\n"
            f"% {COPYRIGHT}\n\n    if nargout > 1\n"
            f"        [result, err] = ricemath_qmc_call('{name}', {forwarded});\n"
            f"    else\n        result = ricemath_qmc_call('{name}', {forwarded});\n    end\nend\n")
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
        plain = re.sub(r"_(?:ratio|i64)$", "", name)
        if plain != name and plain in exports:
            skipped.append(name + "\tthe forms of this language come with its own task")
            continue
        params = signature.split(", ")
        if not re.fullmatch(
            r"(?:(?:uint64_t|uint32_t|size_t) \w+, )+"
            r"(?:double|uint64_t|uint32_t|rm_qmc_fraction) \*out, rm_qmc_error_detail \*detail",
            signature,
        ):
            inputs, adapter, optional = array_adapter(name, signature, exports)
            names.append(name)
            array_adapters.append(adapter)
            array_entries.append(f'    {{"{name}", {len(inputs)}, {optional}, array_{name}}},')
            arguments = ", ".join(inputs)
            files[f"+ricemath/+qmc/{name}.m"] = wrapper(name, arguments, array=True)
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
        files[f"+ricemath/+qmc/{name}.m"] = wrapper(name, inputs)
    files["+ricemath/+qmc/version.m"] = (
        "function result = version()\n% VERSION Return the C library version string.\n"
        "% Usage: result = ricemath.qmc.version(); no inputs; output is text.\n"
        f"% Errors: none.\n% {COPYRIGHT}\n\n"
        "    result = ricemath_qmc_call('version');\nend\n"
    )
    files["ricemath_qmc_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "\n".join(adapters) + "\nstatic const Binding bindings[] = {\n"
        + "\n".join(entries) + "\n};\n"
        + "\n".join(array_adapters) + "\nstatic const ArrayBinding array_bindings[] = {\n"
        + "\n".join(array_entries) + "\n};\n"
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
        selected = skipped if options.list_skipped else names
        if selected:
            print("\n".join(selected))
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
            print("".join(difflib.unified_diff(
                old.splitlines(keepends=True), new.splitlines(keepends=True),
                                             fromfile=name, tofile=name + " (generated)")), end="")
        elif not options.check:
            if name in stale:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
    return int(options.check and different)
if __name__ == "__main__":
    raise SystemExit(main())
