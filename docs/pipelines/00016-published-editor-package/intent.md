---
status: in-progress
---

# Published editor package

## Problem

The editor is a package, `@mempipe/docxify-editor`, but only this repository can use it. Two things stop any other program:

- **It is not published.** It is `private`, at version `0.0.0`, and its built files are not in the repository. Building it needs Rust, the WebAssembly target and `wasm-bindgen-cli`. A web application that only wants to show a document should not need that toolchain in its own build.
- **It fetches its fonts from one fixed place.** The `fonts` module loads its stylesheets from `./node_modules/@fontsource/` under the page's address. That suits the demo, which is one page at the root of its server. A host whose pages sit at nested addresses, such as `/team/space/files/report.docx`, has nothing at that place.

[Pipeline 00005](../00005-editor-package/spec.md) deferred both, each until a second user of the package appeared.

That user is Mempipe's app. On 2026-12-05 the operator asked there: "bring in docxify editor in to use to display the original in view only mode?" Asked how Mempipe should get the package, the operator chose "Publish to npm", and asked for the changes to be made here and brought as pull requests. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- `@mempipe/docxify-editor` can be installed from npm at a real version, by a program with no Rust toolchain.
- The published package holds the built modules with their types, the stylesheet, and the WebAssembly module.
- It states its license, and the license text ships inside it.
- A host can say where the fonts are served. Without that, the editor fetches them from where it does today, and the demo is unchanged.
- Publishing a new version is one documented step that the operator runs, with the credentials passed in and never stored in the repository.
- A project outside this repository that installs the package can open a document through it. The spec says how that was checked.
- Every check that passed before still passes through `moon check --all`.

## Affected users and systems

Programs that build on the editor, first Mempipe's app. The npm registry, where the package becomes public. The demo, which keeps using the package from the workspace.

## Constraints

- The package is public once published. It must hold nothing private: no credentials, no customer documents, no internal addresses.
- Publishing is the operator's act. The builder prepares the package and the step; the operator holds the npm account and runs it.
- The package's license is this repository's source-available license. A dependency must stay compatible with it.
- The package ships no Mempipe styling ([00013 D2](../00013-editor-demo-redesign/spec.md)).
- Do not change what the editor does or how the demo behaves.
- A published version is never replaced. A fix is a new version.

## Open questions

None about the requested outcome. The version scheme, what ships inside the package, and how a host names its font address are implementation decisions.
