---
status: in-progress
---

# Share a host's copy of Yjs

## Problem

`@mempipe/docxify-editor` depends on exact versions of Yjs and `y-protocols`: `yjs` 13.6.33 and `y-protocols` 1.0.7. A host that uses Yjs at another version gets two copies in one page. Yjs then warns, "Yjs was already imported. This breaks constructor checks and will lead to issues!" Issue #61 reports it.

A host on `yjs` 13.6.30 saw the warning as soon as the editor's code loaded. It had to move to exactly 13.6.33 to get one copy. Two copies also add weight, and a Yjs value passed between the host and the editor fails `instanceof` checks.

Under npm, two copies also stop sharing. npm hoists the host's Yjs to the top level, and the Hocuspocus provider takes that copy. The editor keeps its own copy beside itself and makes its shared document with it. The provider then works on a document from the other copy, and edits never reach the other people in the room. Nothing reports the failure.

On 2026-12-09 the operator asked to start work on #61. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- A host that already uses a supported Yjs version gets one copy of Yjs, shared with the editor, under npm and under pnpm. The host need not match the editor's patch version.
- Under both package managers, two people's edits reach each other through a shared room.
- A host that does not use Yjs still gets a working editor.
- The package's README says which Yjs and `y-protocols` versions a host may use.
- Every check that passed before still passes through `moon check --all`.

## Affected users and systems

Programs that install the editor package, first Mempipe's app. The demo, which uses the package from the workspace.

## Constraints

- Do not change what the editor does or how the demo behaves.
- A published version is never replaced. Releasing the change is a separate step.

## Open questions

None.
