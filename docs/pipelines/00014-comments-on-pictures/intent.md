---
status: in-progress
---

# Comments on pictures

## Problem

A comment made on a picture does not sit with its picture. The operator opened a document of five pictures, each with a comment on it, and saw every comment stacked at the top of the first page. Two of the commented pictures are on the second page.

Looking into it turned up a second fault. A line that holds a picture is too tall wherever the paragraph's line spacing is more than single. So the pictures themselves are not where Word puts them: that document is three pages in Word and four in the editor.

On 2026-12-05 the operator asked for both to be fixed together: "fix it in one PR, make sure behavior is same as word, but do not copy word visual. show me screenshot in demo". This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

Checking the fix against Word's own print turned up a third fault. When line spacing adds room to a line, Word puts that room below what the line holds. The editor put it above, for text and pictures alike, so a picture at double spacing was drawn 14 points lower in its line than Word draws it. On 2026-12-05 the operator said: "fix it in this PR, follow word".

## Proposed outcome

The outcome is true when:

- A comment whose range covers a picture is shown beside that picture: on the picture's page, at the picture's line. This holds for a picture alone in its paragraph and for a picture among text.
- A picture with a comment on it is marked as commented text is, so a reader can tell which picture a comment is about.
- A line that holds a picture is as tall as Word makes it, for single spacing and for multiples above and below it.
- What a line holds sits in the line where Word puts it, whatever the paragraph's line spacing.
- The operator's document lays out on as many pages as in Word, with each picture on Word's page.
- A fixture with commented pictures is in the repository, and a check on it fails without the fix.
- The operator has seen a screenshot of the demo showing the result.

## Affected users and systems

People reading or reviewing documents with comments on pictures, documents with pictures in paragraphs whose line spacing is not single, and any document with line spacing that is not single, whose text moves within its lines. `@mempipe/docxify-editor` and the demo that uses it.

## Constraints

- Where the behavior is a choice, follow Word. Measure it in Word; do not guess it.
- Do not copy how Word looks. The comment keeps the editor's own balloon and marking.
- Layout and drawing only. The engine already reports which comments cover a picture.
- The operator's document is private. It does not go into the repository.

## Open questions

None.
