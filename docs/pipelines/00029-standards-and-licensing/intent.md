---
status: in-progress
---

# Standards alignment and third-party notices

## Problem

docxify aims to follow the standard that defines DOCX: ECMA-376 / ISO/IEC 29500. It also aims to interoperate with Microsoft Word. Its docs and decisions do not yet put the standard first, or cite it.

The WebAssembly module, the npm package `@mempipe/docxify-editor` and the browser demo include open-source work under its own licenses. Nothing yet ships those licenses with each distribution or checks that they stay complete.

The sibling project deckify settled the same questions in [mempipe/deckify#22](https://github.com/mempipe/deckify/pull/22): pipeline 00011 decisions D8 and D9, and pipeline 00010.

On 2026-12-13 the operator approved this direction and asked for a dedicated branch, pipeline and pull request. This records that approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- **ECMA-376 is the reference.** A binding decision records ECMA-376 / ISO/IEC 29500 as the specification docxify follows. Citations give the part, edition and clause. Interoperability with Microsoft Word is tested, not treated as the reference. A departure from the standard for interoperability is recorded separately, with its evidence and reason.
- **Gaps against the standard are identified,** each with recommended follow-up work. Existing document behavior does not change silently.
- **The docs describe docxify by the standard first,** then state its interoperability with Microsoft Word.
- **Every distribution carries the licenses of the open-source work it includes:** the WebAssembly module, the npm package, the browser demo and the fixtures.
  - The notices are generated from dependency and build metadata, using each project's own license text.
  - The WebAssembly module embeds them. The npm package includes them and gives them to host applications.
  - The demo has an accessible Licenses and notices link.
  - They stay separate from the Mempipe Source License.
- **Automated checks fail** on a disallowed license, a missing notice or a stale notice.
- **The packed npm tarball and the built demo are inspected,** and the published release is checked, with remediation recommended where needed.

## Affected users and systems

- People and services that receive the WebAssembly module, the npm package or the demo.
- Later pipelines that decide how the engine reads or writes DOCX.

## Constraints

- Releases and the project's own license change only with the operator's approval. The pull request is not merged here.
- Historical intents and records stay as written.
- Claims about the standard rest on evidence.
- Material whose license is unclear is flagged, not assumed.
- Existing behavior and public contracts stay as they are.
- The work stays on standards and licensing, with only the complexity it needs.

## Open questions

None.
