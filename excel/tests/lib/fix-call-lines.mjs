// One-off: add the worksheet name `QMC.ID` to each **Call:** line of docs/excel.md.
import { readFileSync, writeFileSync } from "node:fs";

const file = process.argv[2];
const text = readFileSync(file, "utf8");
const out = text.replace(
  /^\*\*Call:\*\* (`=QMC\.([A-Z0-9_]+)\([^`]*`\.)/gm,
  (_m, rest, id) => `**Call:** The worksheet name is \`QMC.${id}\`. Formula: ${rest}`,
);
writeFileSync(file, out);
