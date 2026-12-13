---
status: in-progress
---

# Standards alignment, Microsoft interoperability and third-party licensing

## Problem

docxify describes itself by Microsoft Word. The editor package says it lays pages out "as Word lays them out". `docs/parity.md` is titled "Parity with Word" and tells later work to settle a choice "in Word for Mac first". Many pipelines take Word's behavior as the rule. The open standard the format is defined by, ECMA-376 / ISO/IEC 29500, is not the stated authority.

Third-party licensing does not follow what is actually distributed. The WebAssembly module, the npm package `@mempipe/docxify-editor` and the browser demo carry third-party work. Nothing generates their notices, ships them with each distribution or checks them.

The sibling project deckify settled the same questions in [mempipe/deckify#22](https://github.com/mempipe/deckify/pull/22): pipeline 00011 decisions D8 and D9, and pipeline 00010.

On 2026-12-13 the operator approved this product direction and asked for a dedicated branch, pipeline and pull request. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- **ECMA-376 is the primary specification.** A binding decision records ECMA-376 / ISO/IEC 29500 as the primary specification for DOCX, WordprocessingML, DrawingML, packaging and markup compatibility, and Word as an interoperability test. It supersedes conflicting earlier direction by name. Citations give the part, edition and clause. Compatibility exceptions are recorded separately, with evidence and justification.
- **Material divergences are identified,** each with recommended follow-up work. Existing document behavior does not change silently.
- **docxify is described as an independent DOCX engine and editor.** Unnecessary Word replication or parity claims are replaced with standards-based descriptions. Truthful interoperability references, technical identifiers, required copyright notices and provenance stay.
- **Microsoft references and intellectual property are audited** across the repository against primary sources: Microsoft's trademark guidelines, applicable software license terms and the Open Specification Promise. Copied assets, templates, fonts, mappings, symbols, sample documents and embedded resources are checked for redistribution rights. Uncertain rights are surfaced explicitly.
- **Every distribution carries the notices its third-party work requires:** the Rust crates and compiled binaries, the WebAssembly module and its JavaScript glue, the npm package, the browser demo and its bundle, and fixtures and embedded resources.
  - Notices are generated from actual dependency and build metadata, reusing authoritative license texts.
  - The WebAssembly module embeds its notices. The npm package includes required notices and exposes them to host applications.
  - The demo has an accessible Licenses and notices link.
  - Third-party licensing is preserved independently of the Mempipe Source License.
- **Automated checks fail** on an incompatible license, a missing notice or a stale generated notice.
- **The actual npm pack tarball and built browser artifacts are inspected.** The currently published npm release is audited, with remediation recommended where needed.

## Affected users and systems

- People and services that receive the WebAssembly module, the npm package or the demo.
- Later pipelines that decide how the engine reads or writes DOCX.
- Readers of the README, `docs/parity.md` and the package description.

## Constraints

- Do not publish a new version or change the project's own license without the operator's explicit approval.
- Do not merge the pull request.
- Preserve historical intents and factual investigation records.
- Do not claim full standards compliance without evidence.
- Do not copy proprietary implementation code, branding or assets without appropriate permission.
- Do not run Microsoft software automation unless its applicable license permits that use.
- Do not assume that publicly accessible material is licensed for redistribution.
- Preserve existing functionality, public contracts and supported document behavior.
- Keep the work to standards, interoperability and licensing. Add only necessary complexity: no duplicate license inventories, unnecessary abstractions, speculative compatibility layers or redundant checks.

## Open questions

None.
