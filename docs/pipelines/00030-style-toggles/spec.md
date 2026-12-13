# Resolving run formatting

### D1 — Combine one value per style type

Proposed: awaiting operator approval.

[ECMA-376 Part 1, 5th edition](https://ecma-international.org/publications-and-standards/standards/ecma-376/), §17.7.3 defines three levels for toggles. They are table, paragraph and character styles.

- Within a level, a direct statement in a style overrides its base. Two related paragraph styles that both set hidden leave the text hidden. Conditional formats in the same table style also share a level, preserving [00008 D2](../00008-table-style-conditional-formatting/spec.md).
- Across levels, an odd number of true values turns the property on. A paragraph and a character style that both set hidden leave the text visible. A true document default stays on regardless of the styles.
- Direct formatting wins, including an explicit false.

This covers bold, italic, hidden text, caps, small caps and single strike. The engine exposes both strike types through one inspection flag. It keeps the source type internally because double strike (§17.3.2.9) uses overrides. Mixed single and double strike retain the existing one-line approximation. Properties the engine does not read remain outside this decision.
