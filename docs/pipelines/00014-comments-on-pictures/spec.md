# Comments on pictures: decisions

Word was measured on 2026-12-05 in two ways:

- **By asking it** where it placed each paragraph and each comment. Word answers with the top of what a line holds, not the top of the line. The two differ when the line has room above what it holds: a picture shorter than its line, or a line under "at least" spacing. D5 depends on this.
- **By printing to PDF**, where the place of each line of text, each picture and each balloon can be read.

The measurements are of these documents:

- The operator's document, as Word had it open. It has five inline pictures in paragraphs at 1.15 line spacing, and a comment on each of the first four.
- A probe document made in Word for this purpose, in Aptos: paragraphs holding one inline picture, alone or after the letter "a", at several line spacings, font sizes and picture heights. Each case stacked five such paragraphs, so a line's height is known to a fifth of a point.
- A second probe document, in Arial at 11 points: pictures 100 and 6 points tall, at several line spacings, each case between two lines of text. Word gave its places to the whole point.
- `fixtures/generated/commented-pictures.docx`, printed with its comments. Word shrinks the page to make room for the balloons, so its places are known to about half a point.
- A page of text alone, in Aptos at 12 points, printed: lines at double spacing, at "at least 40 points" and at "exactly 40 points".
- A probe of line rules, printed: text and pictures in Arial under each line rule, each case between two single-spaced lines of text, so a case's line starts where the line above it ends. It was printed twice, once marked as a document of the current Word and once without that mark. The two prints were the same. The print's places are in steps of 0.24 points.
- The same probe in Courier New. Arial's baseline is at 0.81 of its line, too near four fifths to tell two readings of Word apart. Courier New's is at 0.73.

The editor's pages were laid out in headless Chrome by the demo.

The operator approved D1 to D4 on 2026-12-05. D5 came from review, with more measurements. Its first rule was a misreading of those measurements and was replaced the same day, as D5 says. The operator approved D5 as it now stands on 2026-12-05. D6 is the operator's, given the same day. D7 is the builder's reading of it, and the operator approved it the same day.

Two statements of fact inside D2 were corrected after its approval, and its rule was not: the probe document's font is Aptos, where D2 first said Calibri, and the "exactly" and "at least" rules are covered in D5, where D2 first said this change left them as they were.

### D1 — A comment's range is read from pictures as well as text

The layout looked for a comment's range only on pieces of text. A comment whose range held a picture and no text was found nowhere, and took the fallback for a comment that covers nothing: the top of the first page.

The layout now reads a comment from a picture as it does from text. The comment's balloon is then placed by the same rule as any other: on the page of the line that ends its range, starting at the top of that line.

Word reports a comment on a picture at the top of the picture's line, on the picture's page. In the operator's document that is page 1 at 101 points and 395 points, and page 2 at 72 points and 462 points. In the probe document a comment on the third of five 100-point pictures was at 272 points.

In the fixture's print, Word draws each balloon with its top at the top of the picture's line. The balloon's first line of text was 2 points below that top in all four cases: a picture alone at 1.15 and at double spacing, a picture among text, and a picture on the second page. The editor's balloon starts at the same place.

### D2 — Line spacing adds the font's height, and does not multiply a picture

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

The font was the probe document's own, Aptos, at 12, 8, 16 and 24 points. Its single line measured 1.22 times its size.

So a line's height at a multiple is its natural height plus the font's line height times the multiple less one. For a line of text alone that is the same as multiplying, so text is laid out as before.

The "exactly" and "at least" rules are in D5.

### D3 — A picture alone on its line is the whole line

At single spacing Word made the line of a picture alone exactly 100.0 points, with a paragraph mark of 8, 12, 16 and 36 points. The paragraph mark adds nothing below the picture.

With the letter "a" before the picture, Word's line at single spacing was 103.4 points at 12 points and 104.6 at 16: the picture on the baseline, and the text's descent below it. At double spacing those lines grew by one font's line, as D2 says.

So on a line with a picture and no text, the picture's height is the line's natural height. The paragraph mark's font still gives the height D2 adds.

Word's descent in those two lines is about 7% more than the font's own. That difference is in how text is measured, not in pictures, and is left alone.

### D4 — A commented picture is marked with an outline in its comment's colour

Commented text is shaded in its comment's colour. A picture hides a shade behind it, so a commented picture gets a thin outline in that colour, drawn inside its edge so it moves nothing.

This is the editor's own marking. The intent rules out copying how Word shows it.

### D5 — A picture shorter than the font's line leaves the line as tall as the font's line

D3 says a picture alone on its line is the whole line. Its measurements were all of a picture taller than the font's line. Review asked what Word does with a shorter one.

Word makes that line as tall as the font's line, and puts the picture at its foot. So a line that holds a picture and no text is as tall as the picture or the font's line, whichever is more, and nothing is below the picture. D2 then adds for line spacing as before.

Measured three ways:

- **The Arial probe.** Its font's line is 12.65 points. Five paragraphs, each a 6-point picture alone, sat between two lines of text. Word put the text before at 1033 points, the pictures' tops at 1053, 1065, 1078, 1090 and 1103, and the text after at 1109.
  - From text to text is 76 points: six lines of 12.65.
  - The first picture's top is 6.65 points below its line's top, so the picture is at the line's foot.
  - The text after starts where the last picture ends.
- **The same probe at double spacing.** Text at 1109, the pictures' tops at 1128, 1154, 1179, 1204 and 1230, text at 1248. Each line is 25.3 points: two of the font's lines, as D2 says.
- **The fixture's print.** Its font's line is 13.43 points. From the line of text before its 4.5-point picture to the line of text after was 26.85 points: two lines of 13.43. The picture's foot was level with the top of the line after.

The Aptos probe agrees. It stacked five such pictures and gave the distance from the first picture's top to the text after, divided by five. That is the font's line, less a fifth of the gap above the first picture:

| Font size | Font's line | Picture | Word's distance ÷ 5 | Font's line − (font's line − picture) ÷ 5 |
| --- | --- | --- | --- | --- |
| 12 | 14.65 | 5 | 12.6 | 12.7 |
| 24 | 29.3 | 5 | 24.4 | 24.4 |
| 36 | 43.95 | 5 | 36.2 | 36.2 |
| 48 | 58.6 | 5 | 47.8 | 47.9 |
| 36 | 43.95 | 20 | 39.2 | 39.2 |
| 36 | 43.95 | 30 | 41.2 | 41.2 |
| 36 | 43.95 | 40 | 43.2 | 43.2 |
| 12 | 14.65 | 20 | 20.0 | the picture is taller than the font's line |
| 12 | 14.65 | 100 | 100.0 | the picture is taller than the font's line |

Rejected: "four fifths of the font's line and a fifth of the picture". That was this decision's first rule. It read the fourth column as the line's height, which is the same arithmetic as the fifth column and the wrong meaning. It made the fixture's small picture's line 11.6 points where Word's is 13.4. Measuring one such line between two lines of text showed the mistake.

Among text, a 5-point picture left the line at the text's own height: 14.6 points at 12, and 44.0 at 36.

The other line rules, for a 100-point picture alone on its line at 12 points:

- **At least 12 points:** Word's line was 100.0 points. The rule starts from the same natural height, so the picture alone is the line here too. Before this change the editor added the paragraph mark's descent.
- **Exactly 24 points:** Word's line was 24.0 points, as the editor makes it. D7 says where the picture is drawn in it.

### D6 — The room a multiple adds goes below what the line holds

The operator's, on 2026-12-05: "fix it in this PR, follow word".

When a multiple of line spacing adds room to a line, Word puts the room below what the line holds. The editor put it above. A line's top and height were already Word's, so every line and page started where Word's did. Inside the line the content was drawn lower than in Word, by the room added: 2 points at 1.15 and 13.4 points at double spacing, for 11-point text.

The editor now leaves the content at the top of its line with the room below, for text and pictures alike. "At least" keeps its room above the content, which is where Word puts it.

Word, in the Arial probe's print at 11 points, where the font's line is 12.65 points:

| Case | Where Word drew it, in points below the line's top |
| --- | --- |
| Text at single spacing | The text's box starts at 0.3 |
| Text at 1.15, double and triple | The text's box starts at 0.4 in each |
| Two lines at double spacing | The second line's text is 25.2 below the first's |
| A 6-point picture alone, at double spacing | From 6.6 to 12.8: the foot of the font's line, with the room below |
| A 20-point picture among text, at double spacing | The picture from 0.1 to 20.3, and the text's baseline at its foot |
| Text at "at least 40 points" | The text's box starts at 27.8: the room is above |
| A 20-point picture alone at "at least 40 points" | From 20.2 to 40.2 |

The fixture's print against the editor, where each picture is drawn on its page, top and foot in points:

| Picture | Word's print | The editor before | The editor now |
| --- | --- | --- | --- |
| Alone at 1.15 | 85.3 to 193.4 | 87.5 to 195.5 | 85.5 to 193.4 |
| Alone at double spacing | 208.4 to 352.6 | 222.4 to 366.3 | 208.9 to 352.9 |
| Among text at double spacing | 379.1 to 415.5 | 393.2 to 429.2 | 379.8 to 415.8 |
| Shorter than a line of text | 453.8 to 458.6 | 454.6 to 459.1 | 454.6 to 459.1 |
| On the second page | 72.0 to 143.9 | 72.0 to 144.0 | 72.0 to 144.0 |

What it changes for a reader: in every paragraph whose line spacing is a multiple above single, the text sits higher in its lines than it did, by the room added. No line or page starts anywhere else.

### D7 — "Exactly" puts the baseline at four fifths of the line, and a multiple below single shrinks the font's line about its baseline

D6's words were about the room a multiple adds. Two other line rules also place what a line holds, and the editor differed from Word in both. They are decided here on the builder's reading of "follow word".

**"Exactly".** Word puts the baseline at four fifths of the line's height, whatever the font and whatever the line holds. The editor put the text's descent at the line's foot.

| The line holds | "Exactly" | Word's baseline, below the line's top | Four fifths of the height |
| --- | --- | --- | --- |
| Arial, 11 points | 10 | 8.0 | 8 |
| Arial, 11 points | 12.65 | 10.1 | 10.1 |
| Arial, 11 points | 20 | 16.1 | 16 |
| Arial, 11 points | 40 | 32.0 | 32 |
| Arial, 11 points | 80 | 64.1 | 64 |
| Arial, 24 points | 40 | 32.2 | 32 |
| Courier New, 11 points | 40 | 32.2 | 32 |
| Courier New, 48 points | 40 | 32.0 | 32 |
| Courier New, 48 points | 100 | 80.2 | 80 |
| A 20-point picture alone | 40 | 32.2, the picture's foot | 32 |
| A 60-point picture alone | 40 | 32.1, the picture's foot | 32 |
| A 20-point picture among text | 40 | 32.2 for the text, 32.1 for the picture's foot | 32 |

Word cuts off the part of a picture that rises above the line's top. The editor draws the whole picture, as it did before.

**A multiple below single.** Word shrinks the font's line about its baseline: the part above the baseline and the part below it both shrink by the multiple. The editor took all of it from above.

| The line holds | Multiple | Word's text box, from the line's top | The rule gives |
| --- | --- | --- | --- |
| Courier New, 48 points | 1 | −0.1 | 0 |
| Courier New, 48 points | 0.8 | −8.0 | −8.0 |
| Courier New, 48 points | 0.5 | −20.0 | −20.0 |
| Courier New, 48 points, second of two lines | 0.5 | −19.8 | −20.0 |
| Arial, 48 points | 0.5 | −20.8 | −21.0 |
| Arial, 11 points | 0.8 | −1.8 | −1.7 |

Courier New at 48 points has 39.97 points above its baseline. Rejected: taking all of it from above, which puts the Courier New text at 0.5 at −27.2, and the baseline at four fifths of the line's height, as under "exactly", which puts it at −18.2.

A picture alone has nothing below it, so it stays at the line's foot. Word's print agrees as far as it shows: a 20-point picture at 0.8 filled its 17.6-point line from top to foot, with its top cut off.

Not measured: a picture among text at a multiple below single. The rule places it.

## Deferred

- **Cutting off a picture that rises above its line.** Under "exactly", and under a multiple below single, a picture can be taller than its line. Word cuts off the part above the line's top. The editor draws the whole picture, over the line above, as it did before this pipeline. The condition that brings it back: a document shows it.
- **A comment on a floating picture.** This pipeline covers inline pictures, which is what the intent names and the operator's document holds. A comment whose range holds only a floating picture still goes to the top of the first page, and the picture is not marked. A floating picture is placed by the page, not on a line, so it needs its own way to carry a comment. The condition that brings it back: the operator asks for it, or a document shows it.

## Verification

- `packages/editor/src/layout.test.ts`: a picture's line at single, 1.15, double and 0.8 spacing, alone and among text; a picture shorter than the font's line, with the "at least" and "exactly" rules; where text and pictures sit in a line under each line rule; and a comment on a picture on a later page, with where its connector starts. Each test failed before the change it covers.
- `apps/demo/scripts/browser/commented_pictures.mjs`, on `fixtures/generated/commented-pictures.docx`, alone and in two shared tabs: each comment is on its picture's page at the top of its line, each commented picture is marked, a connector meets its picture at the top of a double-spaced line, and each picture's line has the height D2, D3 and D5 give. 26 checks pass. Against the code before the change, 20 of the first 22 failed.
- The operator's document in the demo: three pages, as in Word, and every paragraph on Word's page within one point of Word's height on it. Before the change it was four pages, and all five comments were at the top of the first.

  | | Word | The editor |
  | --- | --- | --- |
  | Page 1 | 72, 87, 101, 380, 395, 564 | 72, 87, 101, 380, 394, 564 |
  | Page 2 | 72, 302, 316, 331, 346, 360, 375, 389, 404, 418, 433, 447, 462 | 72, 302, 316, 331, 345, 360, 374, 389, 404, 418, 433, 447, 462 |
  | Page 3 | 72, 87, 101, 130, 413, 428, 442, 457 | 72, 87, 101, 130, 413, 427, 442, 457 |

- The fixture in Word: two pages, as in the editor, with the fourth commented picture on the second. Where each line of text on the first page starts, in points:

  | Line of text | Word's print | The editor |
  | --- | --- | --- |
  | After the picture at 1.15 | 195.2 | 195.5 |
  | After the picture at double spacing | 365.9 | 366.4 |
  | After the picture among text | 431.6 | 432.2 |
  | After the picture shorter than a line of text | 458.5 | 459.1 |

  The print's scale was set from two lines: the first line of the first page at 72 points, and the line under the second page's 72-point picture at 144. `scripts/compare-with-word.mjs` reports this fixture as differing, with 6 of 12 lines the same, for two reasons. Word's print holds the balloons' text as lines of the page. And the print's text reads the line with a picture among text as two pieces, one on each side of the picture. Neither is a difference in layout. Its page counts agree.
- `scripts/compare-with-word.mjs` on the other fixtures that hold pictures, whose picture lines D2 makes shorter. Each has Word's page count, and each result is the same with main's layout as with this change:

  | Fixture | Pages, Word and the editor | Lines the same |
  | --- | --- | --- |
  | `generated/image.docx` | 1 and 1 | 2 of 2 |
  | `generated/anchored-image.docx` | 1 and 1 | 4 of 20 |
  | `generated/complex-mixed.docx` | 3 and 3 | 22 of 31 |
  | `real-world/python-docx.docx` | 1 and 1 | 17 of 21 |

  The last three are outside the script's tolerance of 95% of lines, on main as here. Their lines differ in where text wraps beside a floating picture, and in how the print's text reads bullets and table cells. Neither is a line's height.
- `moon check --all`: all 21 tasks pass.
- `node scripts/check-browser.mjs`: all 24 features pass, 2,398 checks.

Not checked:

- A picture among text at a multiple below single, in Word.
- The operator's document after D6 and D7. They change where content sits in a line and no line's height, so its pages and paragraphs stay where the table above has them.
