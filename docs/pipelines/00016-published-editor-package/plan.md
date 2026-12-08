# Implementation

- Done: `fonts` takes the address the fonts are served under (D3). `FontResolver` holds it, `Surface.open` takes it as `options.fonts`, and `DocxEditor` takes it as the `fonts` prop.
- Done: the manifest is ready to publish (D1): version `0.1.0`, `license`, `repository`, `files`, `publishConfig`, and no `private`. The build copies `LICENSE.md` beside the package.
- Done: `.github/workflows/publish-editor.yml` and `packages/editor/publish.sh` (D2).
- Done: the package's README says how to install it, what a host serves, and how to publish.
- Done, by the operator: `0.1.0` published by hand on 2026-12-05 with `publish.sh`, from `dbbdf0d` on this branch, before merge. Its checksum matches the dry run, `02b4d8eb72be5649bb628d304f42dbb2876fa194`.
- Done, on 2026-12-05: the package's trusted publisher on npmjs.com names `mempipe/docxify` and `publish-editor.yml`, with no environment, and allows `npm publish` as well as `npm stage publish`. npm leaves `npm publish` off unless it is ticked.
- Done, on 2026-12-08: the workflow published `0.1.1` from `3548bbd`, in the second attempt of run 48059516463, with npm 11.20.0 and a signed provenance statement. npm said the package was "being processed", and `0.1.1` was tagged `latest` within two minutes. The trusted publisher was validated by that publish.
- Two causes stopped the runs before it. Each ended with `ENEEDAUTH`:
  - `npm` in this repository ran npm 10.9.4, which makes no OIDC exchange. `.prototools` now pins npm 11.20.0, and `publish.sh` prints the version (D2).
  - The trusted publisher had expired. It passed its validation deadline of 2026-12-07 12:24 UTC unpublished. The operator's attempt to add it again on 2026-12-08 did not save, and the run with npm 11.20.0 still failed. npmjs.com showed the publisher as "Expired". It was added again at 12:34 UTC, with the same settings, and showed "Pending validation" until the publish.
- To do, by the operator: set the package's publishing access to require two-factor authentication and disallow tokens.
- To do: install `0.1.1` in Mempipe's app and check a document opens with `fonts` set.

## Verification

Verified by command:

- `moon run editor:build`: the WebAssembly module and the modules build. The module is 3,883 KiB, 927 KiB with gzip.
- `moon run editor:test editor:types`: 66 tests pass, with two new ones for the font address, and the generated types are current.
- `moon run demo:build demo:test demo:browser`: the demo builds against the changed package, its tests pass, and the browser check passes with the default font address.
- `moon check --all`: 21 tasks pass, the crates' included.
- `pnpm pack` in `packages/editor`: the packed file holds 50 files, 4.4 MB installed: `dist/`, `LICENSE.md`, `README.md` and `package.json`. It holds `dist/pkg/docx_engine_wasm_bg.wasm` and `dist/ui/styles.css`, and no source or test file.
- `packages/editor/publish.sh --dry-run`: the checks pass, `0.1.0` is not on npm, and npm would publish the 50 files above.
- `0.1.0` installed from npm into an empty project outside this repository, with npm: 29 packages. A Node program there imported `engine`, `collab` and `fonts` by the package's name, loaded the WebAssembly module from the package, opened `fixtures/real-world/opc-RP001-Tracked-Revisions-01.docx` view-only, inspected it, and had an edit refused with "This document is view only".
- `0.1.1`, published by the workflow, checked the same way on 2026-12-08: 29 packages. The document validated, opened, and had an edit refused with "This document is view only". `fontStylesheet("/fonts/", "carlito", "400")` gave `/fonts/carlito/400.css`. `npm view` shows the version's SLSA provenance statement.

Not yet verified:

- A page that sets `fonts`. See the spec's deferred list.
- The package under a bundler other than the demo's esbuild. Mempipe's app builds with Next.js.
