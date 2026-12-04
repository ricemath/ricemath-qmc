import { readFileSync } from "node:fs";
import { load, QmcError } from "./qmc.js";

const m = await load(readFileSync(process.argv[2]));
console.log(`vanDerCorput: ${m.f64.vanDerCorput(5n)}`);
console.log(`haltonPoint (f32): ${m.f32.haltonPoint(5n, 3).join(" ")}`);
console.log(`latticePoint: ${m.f64.latticePoint(3n, 89n, 2, [1n, 55n]).join(" ")}`);
console.log(`centeredDiscrepancySquared: ${m.f64.centeredDiscrepancySquared(1, [0.25, 0.75])}`);
console.log(`mix64: ${m.f64.mix64(0n)}`);
try {
  m.f64.radicalInverse(5n, 1);
  throw new Error("expected radicalInverse to reject base 1");
} catch (error) {
  if (!(error instanceof QmcError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
