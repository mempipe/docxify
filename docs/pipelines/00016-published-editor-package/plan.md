# Implementation

- Done: `fonts` takes the address the fonts are served under (D3). `FontResolver` holds it, `Surface.open` takes it as `options.fonts`, and `DocxEditor` takes it as the `fonts` prop.
- Done: the manifest is ready to publish (D1): version `0.1.0`, `license`, `repository`, `files`, `publishConfig`, and no `private`. The build copies `LICENSE.md` beside the package.
- Done: `.github/workflows/publish-editor.yml` and `packages/editor/publish.sh` (D2).
- Done: the package's README says how to install it, what a host serves, and how to publish.
- To do, by the operator, after this merges:
  1. Create the `@mempipe` organization on npm if it does not exist.
  2. From a clean checkout of `main`, run `npm login`, then `packages/editor/publish.sh`. This publishes `0.1.0`.
  3. In the package's settings on npmjs.com, add a trusted publisher: GitHub Actions, organization `mempipe`, repository `docxify`, workflow `publish-editor.yml`.
  4. After the workflow's first publish, set the package to disallow tokens.
- To do, after the first publish: install the published version in Mempipe's app and check a document opens with `fonts` set.

## Verification

Verified by command:

- `moon run editor:build`: the WebAssembly module and the modules build. The module is 3,883 KiB, 927 KiB with gzip.
- `moon run editor:test editor:types`: 66 tests pass, with two new ones for the font address, and the generated types are current.
- `moon run demo:build demo:test demo:browser`: the demo builds against the changed package, its tests pass, and the browser check passes with the default font address.
- `moon check --all`: 21 tasks pass, the crates' included.
- `pnpm pack` in `packages/editor`: the packed file holds 50 files, 4.4 MB installed: `dist/`, `LICENSE.md`, `README.md` and `package.json`. It holds `dist/pkg/docx_engine_wasm_bg.wasm` and `dist/ui/styles.css`, and no source or test file.
- Installed from the packed file into an empty project outside this repository, with npm. A Node program there imported `engine`, `collab` and `fonts` by the package's name, loaded the WebAssembly module from the package, opened a DOCX view-only and read its 18 paragraphs.

Not yet verified:

- The publish itself. `publish.sh` has not been run, since it needs the operator's token. Its check for an existing version and pnpm's own checks were not exercised against the registry.
- A page that sets `fonts`. See the spec's deferred list.
- The package under a bundler other than the demo's esbuild. Mempipe's app builds with Next.js.
