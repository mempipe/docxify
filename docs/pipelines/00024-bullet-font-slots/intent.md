---
status: in-progress
---

# Choose a bullet marker's font slot as Word does

## Problem

A numbering level's `w:rFonts` can name one font for the ASCII slot and another for the high-ANSI slot. The engine keeps one Latin font per run, preferring the ASCII slot. The editor then reads a bullet marker as a Symbol or Wingdings code whenever that one font is a symbol font.

Word chooses the slot by the marker's character. When the two slots differ, docxify can draw the wrong glyph. Issue #79 reports it:
- A level whose ASCII slot names Symbol and whose high-ANSI slot names Arial draws U+00B7 as a round bullet. Word draws a middle dot.
- The reverse split draws a middle dot where Word draws a round bullet.

Pipeline 00023 made the first case more likely, because it reads more byte values as symbol codes. That change is merged but not yet released.

On 2026-12-10 the operator asked to start work on #79. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- A bullet marker's glyph and font come from the slot Word uses for its character, in both directions of a split. This includes a level that names one slot and leaves the other to inherit. An ASCII-range marker under a level that names only the high-ANSI slot may stay as it draws today.
- ASCII-range, private-use, already-Unicode and missing-font markers still draw as Word draws them where the two slots name the same font.
- The stored numbering definition is unchanged, and the marker that is measured is the marker that is drawn.
- A regression fixture covers the split cases, and its markers are compared against Word.

## Affected users and systems

Readers and editors of DOCX documents whose bullet levels name different fonts in the two slots. The engine's run formatting, and the editor's bullet markers.

## Constraints

- Keep the change to bullet markers. Ordinary text keeps its current font.
- Keep pipeline 00023's translation of symbol-font codes.

## Open questions

None.
