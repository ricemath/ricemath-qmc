import { readFile } from "node:fs/promises";

/** One `R` line of the results file: a native call of the wire module. */
export interface ResultLine {
  readonly label: string;
  readonly id: number;
  readonly args: readonly string[];
  readonly result: readonly string[];
  readonly status: number;
  readonly field: string;
}

/** The first line index of a fixture file row, as `file` and one-based row number. */
export function splitLabel(label: string): { file: string; row: number } {
  const at = label.lastIndexOf(":");
  return { file: label.slice(0, at), row: Number(label.slice(at + 1)) };
}

/** A hex field list of the results file; `-` is none and is never parsed as hex. */
function slots(field: string | undefined): string[] {
  if (field === undefined || field === "-" || field === "") {
    return [];
  }
  return field.split(",");
}

/** Bits of a 64-bit slot, as an unsigned integer. */
export function slotBits(slot: string): bigint {
  if (!/^[0-9a-f]{16}$/.test(slot)) {
    throw new Error(`bad slot: ${slot}`);
  }
  return BigInt(`0x${slot}`);
}

// Synchronous conversions share scratch space to avoid an allocation per replay cell.
const bitsView = new DataView(new ArrayBuffer(8));

/** The double with the given bits. */
export function bitsToNumber(bits: bigint): number {
  bitsView.setBigUint64(0, bits);
  return bitsView.getFloat64(0);
}

/** The bits of a double. */
export function numberToBits(x: number): bigint {
  bitsView.setFloat64(0, x);
  return bitsView.getBigUint64(0);
}

/** Read the `f64` result lines of the results file; check the `END` count. */
export async function readResults(path: string): Promise<ResultLine[]> {
  const lines: ResultLine[] = [];
  let end: number | undefined;
  let total = 0;
  for (const line of (await readFile(path, "utf8")).split("\n")) {
    if (line === "") {
      continue;
    }
    if (line.startsWith("END ")) {
      end = Number(line.slice(4));
      continue;
    }
    const f = line.split("\t");
    if (f.length !== 8 || f[0] !== "R") {
      throw new Error(`bad results line: ${line}`);
    }
    total += 1;
    if (f[1] === "f64") {
      lines.push({
        label: f[3] ?? "",
        id: Number(f[2]),
        args: slots(f[4]),
        result: slots(f[5]),
        status: Number(f[6]),
        field: f[7] ?? "",
      });
    }
  }
  if (end !== total) {
    throw new Error(`results file has ${String(total)} lines, END says ${String(end)}`);
  }
  return lines;
}

/** Read a fixture file: `#` lines skipped, the first row names the tab fields. */
export async function readFixture(path: string): Promise<Record<string, string>[]> {
  const rows = (await readFile(path, "utf8"))
    .split("\n")
    .filter((s) => s !== "" && !s.startsWith("#"))
    .map((s) => s.split("\t"));
  const names = rows.shift() ?? [];
  return rows.map((r) => Object.fromEntries(names.map((n, i) => [n, r[i] ?? "-"])));
}
