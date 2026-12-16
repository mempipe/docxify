# Selecting default styles

### D1 — The last declared default of each type wins

Overturns: 00025 D1, only the choice of the first table style by ID when several are marked default.

The operator approved this on 2026-12-13. [ECMA-376 Part 1, 5th edition](https://ecma-international.org/publications-and-standards/standards/ecma-376/), §17.7.4.17 gives precedence to the last declaration. The importer clears the flag on earlier defaults of the same type while reading. Inspection flags the winner, so the picker, paragraph commands, table layout and link writer agree. Export keeps the source declarations.

The default character style is the base for a generated hyperlink style. A missing or undefined `w:rStyle` still applies no character style (§17.3.2.29). Which table properties use the default is a separate question in #98.
