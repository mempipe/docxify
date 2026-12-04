---
status: in-progress
---

# Objects inserted beside hidden text

## Problem

[Issue #43](https://github.com/mempipe/docxify/issues/43): Shift+Enter just after hidden text inserts a line break that is hidden too. The person presses Shift+Enter and the text does not move to a new line. The break is in the document, but it is not drawn.

Pipeline 00010 made text typed at a hidden run's edge visible, as Word does. That rule is in `ReplaceRange`. A line break, tab or picture inserted with `InsertInline` still takes the hidden property of the run beside it. Shift+Enter in the editor inserts its break with `InsertInline`. A line break inside `ReplaceRange` text already follows the rule.

00010 is closed, so this finding opens a new pipeline. On 2026-12-04 the operator started work on issue #43. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- An object inserted at a hidden run's edge is visible, and keeps the run's other formatting.
- An object inserted between two hidden characters stays hidden.
- These are 00010's D2 rules for text. Shift+Enter just after hidden text moves the text after it to a new line.

## Affected users and systems

People editing a document with hidden text in the browser editor, `@mempipe/docxify-editor`, and the demo that uses it. API callers of the engine's break and picture commands.

## Constraints

- Where the behavior is a choice, follow Word. Word was not checked for breaks, tabs or pictures; check it before building.
- The decisions behind this are in `docs/pipelines/00010-edits-beside-hidden-text/spec.md`, under D2 and Limits.
