---
status: in-progress
---

# Pictures under a host's image styles

## Problem

A host page whose base styles cap images at their container's width draws the editor's inline pictures zero wide. Tailwind's base styles do this with `img { max-width: 100% }`, so any Tailwind host is affected. Mempipe's app is one. Issue #60 reports it.

The editor sizes a picture with an inline `width`. An inline picture sits in a `.line`, which is absolutely positioned and zero wide. `max-width: 100%` resolves against that zero width and wins over the inline `width`.

On 2026-12-06 the operator asked to start work on #60. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Every picture the editor draws keeps its size under Tailwind's base image rules, with no workaround in the host.
- Other properties that base styles commonly set on images, such as `height: auto` and `display: block`, have been checked as well.
- A browser check adds those base rules to the page, and fails without the fix.

## Affected users and systems

Programs that embed `@mempipe/docxify-editor` in a page with base styles for images, first Mempipe's app. The editor's page styles.

## Constraints

- The package ships no Mempipe styling ([00013 D2](../00013-editor-demo-redesign/spec.md)).

## Open questions

None.
