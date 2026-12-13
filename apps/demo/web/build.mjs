// Build the browser bundle.
//
//   node web/build.mjs
//
// Needs a built @mempipe/docxify-editor. Writes web/dist/: the page's script
// bundled with the editor, and the WebAssembly module beside it, where the
// engine looks for it, and NOTICES.txt: the licenses of the third-party work
// the page serves.

import { copyFileSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { build } from "esbuild";
import { loadDocxEngine } from "@mempipe/docxify-editor/engine";

const web = dirname(fileURLToPath(import.meta.url));
const dist = join(web, "dist");

rmSync(dist, { recursive: true, force: true });
const { metafile } = await build({
  metafile: true,
  // The browser checks import ./dist/editor.js in the page to call one of the
  // editor's functions, so the editor is an entry too. Splitting gives the
  // two entries one copy of everything they share.
  entryPoints: [
    { in: join(web, "browser-demo.tsx"), out: "browser-demo" },
    { in: "@mempipe/docxify-editor/editor", out: "editor" },
  ],
  absWorkingDir: web,
  outdir: dist,
  bundle: true,
  splitting: true,
  format: "esm",
  jsx: "automatic",
  // React's development build is several times slower to load and to run.
  define: { "process.env.NODE_ENV": '"production"' },
  minify: true,
  // The interface's fonts, which the stylesheets name by address.
  loader: { ".woff2": "file", ".woff": "file" },
  logLevel: "warning",
});
const wasm = join(dist, "docx_engine_wasm_bg.wasm");
copyFileSync(fileURLToPath(import.meta.resolve("@mempipe/docxify-editor/docx_engine_wasm_bg.wasm")), wasm);

// The packages bundled into the page, and the fonts the editor loads at run
// time from node_modules. esbuild's legal comments alone omit licenses kept in
// package files.
const packages = new Set();
for (const output of Object.values(metafile.outputs)) {
  for (const input of Object.keys(output.inputs)) {
    const dir = input.match(/^.*node_modules\/(?:@[^/]+\/)?[^/]+/)?.[0];
    if (dir) packages.add(join(web, dir));
  }
}
const { dependencies } = JSON.parse(readFileSync(join(web, "package.json"), "utf8"));
for (const name of Object.keys(dependencies).filter((name) => name.startsWith("@fontsource/"))) {
  packages.add(join(web, "node_modules", name));
}
// Each is permissive. Adding one is a decision: a copyleft license would change
// what the page's license can be.
const allowed = new Set(["0BSD", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "MIT", "OFL-1.1"]);
// The project's own license first, then the third-party work, kept apart from it.
const notices = [
  readFileSync(join(web, "../../../LICENSE.md"), "utf8").trimEnd(),
  (await loadDocxEngine(readFileSync(wasm))).notices().trimEnd(),
  "# Other third-party work this page serves\n\nThe packages bundled into the page, the fonts it loads and the sample documents it offers, each under its own license, given here.",
];
for (const dir of [...packages].sort()) {
  const { name, version, license } = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  if (!allowed.has(license)) throw new Error(`${name} ${version} is licensed ${license}, which is not in the allowed list`);
  const files = readdirSync(dir).filter((file) => /^(licen[cs]e|copying|notice)\b/i.test(file));
  if (!files.some((file) => /^(licen[cs]e|copying)\b/i.test(file))) throw new Error(`${name} ${version} ships no license file`);
  notices.push(`## ${name} ${version}\n\nLicense: ${license}`, ...files.map((file) => readFileSync(join(dir, file), "utf8").trimEnd()));
}
const samples = join(web, "../../../fixtures/real-world");
notices.push(
  "## Sample documents",
  "### opc-*.docx, from Open-Xml-PowerTools, https://github.com/OfficeDev/Open-Xml-PowerTools",
  readFileSync(join(samples, "OPEN-XML-POWERTOOLS-LICENSE"), "utf8").trimEnd(),
  "### python-docx.docx, made with python-docx 1.2.0, https://github.com/python-openxml/python-docx",
  readFileSync(join(samples, "PYTHON-DOCX-LICENSE"), "utf8").trimEnd(),
);
writeFileSync(join(dist, "NOTICES.txt"), `${notices.join("\n\n")}\n`);

const size = (path) => {
  const bytes = readFileSync(path);
  return `${(statSync(path).size / 1024).toFixed(0)} KiB raw, ${(gzipSync(bytes, { level: 9 }).length / 1024).toFixed(0)} KiB gzip`;
};
for (const name of readdirSync(dist).sort()) {
  console.log(`${name}: ${size(join(dist, name))}`);
}
