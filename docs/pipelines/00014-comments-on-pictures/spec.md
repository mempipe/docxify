# Comments on pictures: decisions

Word was measured on 2026-12-05 by asking it where it placed each paragraph and each comment. The measurements are of two documents:

- The operator's document, as Word had it open. It has five inline pictures in paragraphs at 1.15 line spacing, and a comment on each of the first four.
- A probe document made in Word for this purpose: paragraphs holding one inline picture 100 points tall, alone or after the letter "a", at several line spacings and font sizes. Each case stacked five such paragraphs, so a line's height is known to a fifth of a point.

The editor's pages were laid out in headless Chrome by the demo.

### D1 — A comment's range is read from pictures as well as text

Proposed: awaiting operator approval.

The layout looked for a comment's range only on pieces of text. A comment whose range held a picture and no text was found nowhere, and took the fallback for a comment that covers nothing: the top of the first page.

The layout now reads a comment from a picture as it does from text. The comment's balloon is then placed by the same rule as any other: on the page of the line that ends its range, starting at the top of that line.

Word reports a comment on a picture at the top of the picture's line, on the picture's page. In the operator's document that is page 1 at 101 points and 395 points, and page 2 at 72 points and 462 points. In the probe document a comment on the third of five 100-point pictures was at 272 points.

Not seen: where Word draws the balloon itself beside a line as tall as a picture. Word gave the comment's place in the text, not its balloon's, and a picture of Word's window could not be taken.

### D2 — Line spacing adds the font's height, and does not multiply a picture

Proposed: awaiting operator approval.

The layout took a line's natural height, picture included, and multiplied it by the paragraph's line spacing. A 277-point picture at 1.15 made a line 321 points tall. Word makes it 279.

Word adds the font's own single line height once for each whole multiple above single, whatever the line holds. The probe document, with a 100-point picture alone on each line:

| Line spacing | Font's line | Word's line | 100 + (spacing − 1) × font's line |
| --- | --- | --- | --- |
| 1.0 | 14.65 | 100.0 | 100.0 |
| 1.15 | 14.65 | 102.2 | 102.2 |
| 1.5 | 14.65 | 107.4 | 107.3 |
| 2.0 | 14.65 | 114.6 | 114.65 |
| 3.0 | 14.65 | 129.2 | 129.3 |
| 0.8 | 14.65 | 97.0 | 97.1 |
| 2.0 | 9.77 | 109.8 | 109.8 |
| 2.0 | 19.53 | 119.6 | 119.5 |
| 2.0 | 29.30 | 129.2 | 129.3 |

The font was Calibri at 12, 8, 16 and 24 points. Its single line is 1.2207 times its size.

So a line's height at a multiple is its natural height plus the font's line height times the multiple less one. For a line of text alone that is the same as multiplying, so text is laid out as before.

Not measured: the "exactly" and "at least" rules, which this change leaves as they were.

### D3 — A picture alone on its line is the whole line

Proposed: awaiting operator approval.

At single spacing Word made the line of a picture alone exactly 100.0 points, with a paragraph mark of 8, 12, 16 and 36 points. The paragraph mark adds nothing below the picture.

With the letter "a" before the picture, Word's line at single spacing was 103.4 points at 12 points and 104.6 at 16: the picture on the baseline, and the text's descent below it. At double spacing those lines grew by one font's line, as D2 says.

So on a line with a picture and no text, the picture's height is the line's natural height. The paragraph mark's font still gives the height D2 adds.

Word's descent in those two lines is about 7% more than the font's own. That difference is in how text is measured, not in pictures, and is left alone.

### D4 — A commented picture is marked with an outline in its comment's colour

Proposed: awaiting operator approval.

Commented text is shaded in its comment's colour. A picture hides a shade behind it, so a commented picture gets a thin outline in that colour, drawn inside its edge so it moves nothing.

This is the editor's own marking. The intent rules out copying how Word shows it.

## Verification

- `packages/editor/src/layout.test.ts`: a picture's line at single, 1.15, double and 0.8 spacing, alone and among text, and a comment on a picture on a later page. Both tests failed before the change.
- `apps/demo/scripts/browser/commented_pictures.mjs`, on `fixtures/generated/commented-pictures.docx`, alone and in two shared tabs: each comment is on its picture's page at the top of its line, each commented picture is marked, and each picture's line has the height D2 and D3 give. 22 checks pass. 20 of them failed against the code before the change.
- The operator's document in the demo: three pages, as in Word, and every paragraph on Word's page within one point of Word's height on it. Before the change it was four pages, and all five comments were at the top of the first.

  | | Word | The editor |
  | --- | --- | --- |
  | Page 1 | 72, 87, 101, 380, 395, 564 | 72, 87, 101, 380, 394, 564 |
  | Page 2 | 72, 302, 316, 331, 346, 360, 375, 389, 404, 418, 433, 447, 462 | 72, 302, 316, 331, 345, 360, 374, 389, 404, 418, 433, 447, 462 |
  | Page 3 | 72, 87, 101, 130, 413, 428, 442, 457 | 72, 87, 101, 130, 413, 427, 442, 457 |

- `moon check --all`: all 21 tasks pass.
- `node scripts/check-browser.mjs`: all 24 features pass, 2,394 checks.

Not checked:

- `fixtures/generated/commented-pictures.docx` in Word itself. Word asked for access to the file, which only the operator can grant. Its rules were measured on the two documents above.
- `scripts/compare-with-word.mjs` on the fixtures that hold pictures, for the same reason. D2 changes how tall their picture lines are.
