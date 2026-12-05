# Decisions

### D1 — The package publishes to npm with its built files inside

Proposed: awaiting operator approval.

The operator chose npm over a GitHub release file and over copying built files into the host's repository.

- **Name and access.** `@mempipe/docxify-editor`, public. `publishConfig.access` says so, because a scoped package is private by default.
- **Version.** `0.1.0`, the first published version. While the version is below `1.0.0`, a change that breaks a host raises the second number, and anything else raises the third. A published version is never published again.
- **What ships.** `dist/` and `LICENSE.md`, named in `files`. npm adds `README.md` and `package.json` itself. The sources, the tests and `src/pkg/` stay out.
- **The WebAssembly module ships inside,** at `dist/pkg/docx_engine_wasm_bg.wasm`. This answers the question [00005](../00005-editor-package/spec.md) left with publishing. A host needs the file to run the engine at all, and building it needs Rust, the WebAssembly target and `wasm-bindgen-cli`. It is 3,883 KiB, or 927 KiB compressed with gzip.
- **License.** `"license": "SEE LICENSE IN LICENSE.md"`, which is npm's form for a license that has no SPDX name. The build copies the repository's `LICENSE.md` beside the package, so the text ships with it. The copy is not committed.
- **The demo is unchanged.** It still depends on the package as `workspace:*`.

Measured on the packed file: 50 files, 4.4 MB installed. A project that installs it with npm gets 29 packages in all, 98 MB, most of it ProseMirror, Yjs, the Hocuspocus provider, Base UI and the icons.

### D2 — The operator publishes with one script

Proposed: awaiting operator approval.

`packages/editor/publish.sh` publishes the version in `package.json`:

```sh
NPM_TOKEN=<token> packages/editor/publish.sh
```

- It stops if that version is already on npm.
- It runs `moon run editor:test editor:types`, which builds first, so what is published passed the package's checks.
- It passes the token to pnpm through a configuration file that lasts as long as the run. Nothing is written to the repository or to the operator's own npm configuration.
- pnpm itself refuses to publish from a branch other than `main` or from a checkout with uncommitted changes.

A script was chosen over a workflow because this repository has no workflows. A workflow would add a hosted build of the WebAssembly module, a stored secret and a trigger, to save one command that runs a few times a year. It waits for publishing to become frequent, or for npm's provenance to be wanted.

The npm account, the `@mempipe` organization and the token are the operator's. On 2026-12-05 neither the package nor any other `@mempipe` package was on npm.

### D3 — A host names the address its fonts are served under

Proposed: awaiting operator approval.

- **`DocxEditor` takes `fonts`,** and `Surface.open` takes it as `options.fonts`. It is the address under which the five Fontsource packages are served, such as `/fonts/` or `https://static.example/fontsource/`. A face's stylesheet is then at `<fonts><package>/<face>.css`, as in the packages themselves, so a host copies or serves each package's directory as it is.
- **Without it nothing changes.** The address is `./node_modules/@fontsource/`, under the page's address, as [00005 D5](../00005-editor-package/spec.md) left it.
- **It is read when a document opens.** A family is loaded once for the page, from the address of the first document that asks for it. A page that opens two documents with two addresses gets each family from one of them. No host does that today.

An address was chosen over having the package depend on the fonts and import their stylesheets. That would tie the package to bundlers that handle a stylesheet imported from a dependency, and put about 8 MB of font files in every install, including a program that runs the engine with no page.

This is the change 00005 deferred "because the fix edits `fonts.ts`". 00005's rule against editing the editor's own files was set so a later sync from the prototype could replace each of them. `surface.ts` has changed here six times since the move and the component was written here, so that rule no longer holds for the editor. `fonts.ts` changes for the first time.

## Deferred

Each of these waits for the condition named.

- **Publishing from a workflow, with provenance.** D2 says why. It waits for publishing to be frequent or for a host to ask for provenance.
- **A single entry point,** still waiting as in 00005. Mempipe's use will show which modules a second host imports.
- **A browser check of a host-set font address.** The address is built by one function with its own test, and the demo's browser check covers the default. A page that sets `fonts` is checked in the first host that does, Mempipe's app.
