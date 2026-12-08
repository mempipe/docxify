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

### D2 — A workflow publishes, and npm trusts it without a token

Proposed: awaiting operator approval.

The operator asked for npm's trusted publishing, after a first version of this decision chose a token script.

`.github/workflows/publish-editor.yml` publishes the version in `package.json`. The operator starts it by hand from the repository's Actions tab.

- **No token.** npm trusts the workflow through GitHub's OIDC identity. The repository stores no npm secret.
- **Provenance.** npm attaches a signed statement of the commit and workflow that built each version. It does this by itself for a public package published from a public repository.
- **Only from `main`.** The job does not run when started from another branch.
- **What it runs.** It installs the tools in `.prototools` and the Rust toolchain, then runs `packages/editor/publish.sh`. The script stops if the checkout has uncommitted changes or the version is already on npm. It runs `moon run editor:test editor:types`, which builds first, so what is published passed the package's checks. Then it runs `npm publish`.
- **npm, not pnpm, publishes.** npm 11.5.1 or later makes the OIDC exchange. pnpm's documentation does not say it makes the exchange.
- **`.prototools` pins npm 11.20.0.** proto runs the npm that `.prototools` names, not the one bundled with Node. Without the pin, `npm` in this repository ran npm 10.9.4, which makes no OIDC exchange. `publish.sh` prints the npm version before it publishes. The manifest has no `workspace:` dependency for pnpm to rewrite.
- **No toolchain cache.** A run that restored a cache written by another branch's run would publish what that cache holds. The cost is installing every tool and building `wasm-bindgen-cli` on each run, a few minutes.
- **The first version is published by hand.** npm sets up a trusted publisher only for a package that already exists. The operator signs in with `npm login` and runs `publish.sh`. The same script serves both, so the two paths do not drift.
- **npm reviews a new package's first version.** On 2026-12-05 npm accepted `0.1.0` with "Your package is being processed". Until it was released, about four minutes later, the package held only `0.0.0-stage`, a placeholder tagged `latest` that says a version "has been submitted for review". The placeholder stays in the package's version list.

On npmjs.com, the package's trusted publisher names the organization `mempipe`, the repository `docxify` and the workflow `publish-editor.yml`. npm does not check these when they are saved, and they are case-sensitive. A newly added publisher must publish within about two days, or it expires. A run without a working publisher fails with `ENEEDAUTH`, as if no one had logged in. When that happens, check the publisher's status on npmjs.com. The package's `repository` field must match the repository. npm advises disallowing token publishing once the workflow has published, so a leaked token cannot publish.

The npm account and the `@mempipe` organization are the operator's. On 2026-12-05 neither the package nor any other `@mempipe` package was on npm.

### D3 — A host names the address its fonts are served under

Proposed: awaiting operator approval.

- **`DocxEditor` takes `fonts`,** and `Surface.open` takes it as `options.fonts`. It is the address under which the five Fontsource packages are served, such as `/fonts/` or `https://static.example/fontsource/`. A face's stylesheet is then at `<fonts><package>/<face>.css`, as in the packages themselves, so a host copies or serves each package's directory as it is.
- **Without it nothing changes.** The address is `./node_modules/@fontsource/`, under the page's address, as [00005 D5](../00005-editor-package/spec.md) left it.
- **It is read when a document opens.** A family is loaded once for the page, from the address of the first document that asks for it. A page that opens two documents with two addresses gets each family from one of them. No host does that today.

An address was chosen over having the package depend on the fonts and import their stylesheets. That would tie the package to bundlers that handle a stylesheet imported from a dependency, and put about 8 MB of font files in every install, including a program that runs the engine with no page.

This is the change 00005 deferred "because the fix edits `fonts.ts`". 00005's rule against editing the editor's own files was set so a later sync from the prototype could replace each of them. `surface.ts` has changed here six times since the move and the component was written here, so that rule no longer holds for the editor. `fonts.ts` changes for the first time.

## Deferred

Each of these waits for the condition named.

- **A single entry point,** still waiting as in 00005. Mempipe's use will show which modules a second host imports.
- **A browser check of a host-set font address.** The address is built by one function with its own test, and the demo's browser check covers the default. A page that sets `fonts` is checked in the first host that does, Mempipe's app.
