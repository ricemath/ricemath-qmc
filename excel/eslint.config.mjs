import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const config = ts.readConfigFile(join(import.meta.dirname, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(
  {
    ...config.config,
    include: ["src/**/*.ts", "tests/**/*.ts", "../wasm/js/qmc.d.ts", "../wasm/js/qmc.forms.d.ts"],
  },
  ts.sys,
  import.meta.dirname,
  { types: ["node"], typeRoots: [join(tools, "node_modules/@types")] },
);
const program = ts.createProgram(parsed.fileNames, parsed.options);

export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      programs: [program],
      tsconfigRootDir: import.meta.dirname,
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
