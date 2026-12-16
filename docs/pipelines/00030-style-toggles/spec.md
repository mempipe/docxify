# Resolving run formatting

### D1 — Combine one value per style type

[ECMA-376 Part 1, 5th edition](https://ecma-international.org/publications-and-standards/standards/ecma-376/), §17.7.3 defines three levels for toggles. They are table, paragraph and character styles.

- Within a level, a direct statement in a style overrides its base. Two related paragraph styles that both set hidden leave the text hidden. Conditional formats in the same table style also share a level, preserving [00008 D2](../00008-table-style-conditional-formatting/spec.md).
- With the document default off or omitted, an odd number of true style levels turns the property on. A paragraph and a character style that both set hidden leave the text visible. D2 covers an enabled document default.
- Direct formatting wins, including an explicit false.

This covers bold, italic, hidden text, caps, small caps and single strike. The engine exposes both strike types through one inspection flag. It keeps the source type internally because double strike (§17.3.2.9) uses overrides. Mixed single and double strike retain the existing one-line approximation. Properties the engine does not read remain outside this decision.

### D2 — Interoperability exception for toggles enabled by default

The operator approved this exception on 2026-12-13. ECMA-376 Part 1, 5th edition, §17.7.3 keeps a true document default on when combining styles. That can hide text Word shows.

For interoperability with Word, docxify starts with the document default. Each resolved style level flips the value only when it explicitly differs from that default. With hidden text on by default, one style setting `w:vanish w:val="0"` shows the text. Two levels setting it to zero hide it again. An omitted property leaves the current value alone. Direct formatting still wins.

The [Word comparison](plan.md#word-interoperability) covers all six supported toggles. The inline fixture in `toggles_with_enabled_document_defaults_match_word` checks all nine paragraph and character combinations for bold and hidden text.

### D3 — A run takes only a character style

A `w:rStyle` that names a paragraph or table style applies nothing to the run. Paragraphs already ignore a `w:pStyle` of another type. Counting such a style as the character level would let a run that names its own paragraph style cancel that style's toggles. Word 16.115.3 ignores both wrong-type references, as the [Word comparison](plan.md#word-interoperability) records.

### D4 — A style inherits only from a style of its own type

The operator approved this on 2026-12-16. ECMA-376 Part 1, 5th edition, §17.7.4.3 says a `w:basedOn` that names a style of another type shall be ignored for paragraph, character and table styles. The engine stops a style chain at such a parent. Before this, a character style based on a paragraph style counted that paragraph style at two levels and cancelled its toggles.

The rule applies wherever the engine follows `w:basedOn`, so paragraph and table styles also stop inheriting from a parent of another type. Word 16.115.3 ignores these parents in all six combinations, as the [Word comparison](plan.md#word-interoperability) records.

The same clause says a numbering style ignores `w:basedOn`. The engine resolves no formatting from numbering styles, so that part needs no code yet. It applies once a reader follows a numbering style's parent.

### D5 — A table takes only a table style

Proposed: awaiting operator approval.

A `w:tblStyle` that names a paragraph or character style applies no table style to the table. Counting such a style as the table level would let a cell paragraph in that same paragraph style cancel the style's toggles. The table also takes no table or cell properties from that style. Its indent and cell margins fall back to the default table style, as they do when the reference is absent.

ECMA-376 Part 1, 5th edition, §17.4.62 defines `w:tblStyle` as naming a table style. It does not say what a style of another type does. Word 16.115.3 applies nothing, as the [Word comparison](plan.md#word-interoperability) records.
