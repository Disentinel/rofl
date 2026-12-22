// The oracle of world js_types: TypeScript's own language service, asked "go to implementation" at the method name
// of every member call in src/, prints each answer as `ts_impl(Line, "Class.method")` and a call it finds none for
// as `ts_none(Line)`. Run: node examples/checks/types/oracle.mjs [DIR]: the calls of DIR/src (examples/checks/types), or of
// its use.ts alone where it has one
import ts from "typescript";
import { readFileSync, readdirSync } from "node:fs";
import { join, dirname, resolve, basename } from "node:path";
import { fileURLToPath } from "node:url";

const dir = resolve(process.argv[2] ?? dirname(fileURLToPath(import.meta.url)), "src");
const files = readdirSync(dir).filter((f) => f.endsWith(".ts")).map((f) => join(dir, f));
const options = { target: ts.ScriptTarget.ES2022, lib: ["lib.es2022.d.ts", "lib.dom.d.ts"], strict: true, noEmit: true };
const host = {
  getScriptFileNames: () => files,
  getScriptVersion: () => "1",
  getScriptSnapshot: (f) => ts.ScriptSnapshot.fromString(readFileSync(f, "utf8")),
  getCurrentDirectory: () => dir,
  getCompilationSettings: () => options,
  getDefaultLibFileName: (o) => ts.getDefaultLibFilePath(o),
  fileExists: ts.sys.fileExists,
  readFile: ts.sys.readFile,
};
const ls = ts.createLanguageService(host);
const out = [];
const asked = files.filter((f) => basename(f) === "use.ts");
for (const f of asked.length ? asked : files) {
  const sf = ls.getProgram().getSourceFile(f);
  const visit = (n) => {
    if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression)) {
      const name = n.expression.name;
      const line = sf.getLineAndCharacterOfPosition(name.getStart()).line + 1;
      const impls = (ls.getImplementationAtPosition(f, name.getStart()) ?? []).filter((i) => i.fileName.startsWith(dir));
      const said = new Set();
      for (const i of impls) {
        const isf = ls.getProgram().getSourceFile(i.fileName);
        let node = ts.getTokenAtPosition(isf, i.textSpan.start);
        while (node && !ts.isMethodDeclaration(node)) node = node.parent;
        if (!node) continue;
        said.add(`ts_impl(${line}, "${node.parent.name.text}.${node.name.text}").`);
      }
      if (said.size === 0) out.push(`ts_none(${line}).`);
      out.push(...said);
    }
    ts.forEachChild(n, visit);
  };
  visit(sf);
}
const diags = ls.getProgram().getSemanticDiagnostics().map((d) => ts.flattenDiagnosticMessageText(d.messageText, " "));
if (diags.length) console.error(diags.join("\n"));
console.log(out.join("\n"));
