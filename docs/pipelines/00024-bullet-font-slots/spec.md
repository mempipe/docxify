# Bullet font slot decisions

### D1 — Choose a bullet marker's font slot by its characters

Proposed: awaiting operator approval.

Word draws a bullet marker's characters up to U+007F in the ASCII slot's font, and the Latin-1, private-use and U+2022 markers measured below in the high-ANSI slot's font. Each slot inherits on its own: a level that leaves a slot out takes that slot from the paragraph mark. The measurements below establish this.

This resolves the split-slot limitation recorded at the end of 00023 D1.

- The engine keeps the high-ANSI slot as its own run property, `high_ansi_font`, with theme fonts resolved at import. Each layer overrides it separately from `font`.
- `font` keeps its meaning: the ASCII slot, or the high-ANSI slot when a layer names only that. Ordinary text still uses it.
- The editor draws a bullet marker that has a character above U+007F in the level's high-ANSI slot. When the level leaves that slot out, it uses the paragraph mark's. The symbol-font translation from 00019 D1 and 00023 D1 then runs with that slot's family. Other markers keep the font they used before.

Tolerated cases:

- A level that names only the high-ANSI slot still draws an ASCII-range marker in that slot's font. Word uses the inherited ASCII slot. The engine cannot tell this level from one that names both slots, and fixing it needs a third font field. Word writes both slots on the levels it creates, so this needs a hand-made level. It was wrong before this change too.
- A marker that mixes ASCII-range and higher characters draws in the high-ANSI slot. Bullet markers are a single character in practice.
- When no layer names a high-ANSI slot, the marker falls back to `font`. Word's choice here was not measured.
- A private-use marker whose high-ANSI slot is not a symbol font is drawn as stored, as 00019 D1 does for other fonts. Chrome shows it as a missing-glyph box, and Word draws it blank. In 0.2.0, a level whose ASCII slot named Symbol or Wingdings drew such a marker as that font's translated glyph, such as a round bullet for U+F0B7 in Symbol. No document in the fixture corpus has such a level.
- The East Asian and complex-script slots and `w:hint` are not modelled. A marker that Word draws from one of those slots uses the high-ANSI slot, as it used the ASCII slot before.

### D2 — A resolved run leaves out a high-ANSI slot that matches its font

Proposed: awaiting operator approval.

Nearly every resolved run has the same family in both slots. Repeating it on every run grew the inspection JSON of the fixture corpus by 5.0%, from 1,224,633 to 1,286,339 bytes. Leaving it out when it equals `font` brings the growth to 2,694 bytes, or 0.22%. A reader of a resolved run uses `font` when `high_ansi_font` is absent. Layers such as a level's run keep the field whenever the XML names the slot, because a layer's absence means "inherit".

The sizes are the compact `inspect` output for the 40 `.docx` files under `fixtures/generated` and `fixtures/real-world`, summed. The baseline was measured from the same tree with the fixture of this pipeline already added and the engine unchanged.

## Word measurements

On 2026-12-10, a probe document had one bullet level per case. Each level's `w:lvlText` held one marker, and its `w:rFonts` named the ASCII and high-ANSI slots as the case said. The document defaults named Calibri in both slots. The cases crossed:

- 10 markers: U+00B7, U+00A7, U+00A8, U+00FC, U+0061, U+004A, U+F0B7, U+F0A7, U+F0FC and U+2022.
- 5 slot layouts, for each of Symbol and Wingdings: both slots the symbol font; ASCII only; ASCII symbol font and high-ANSI Arial; ASCII Arial and high-ANSI symbol font; high-ANSI only.

Word exported the probe to PDF, and its markers were checked visually from rasterized crops. The results:

- U+0061 and U+004A followed the ASCII slot. With the ASCII slot absent, they drew in the inherited Calibri.
- The markers above U+007F followed the high-ANSI slot. With the high-ANSI slot absent, they drew in the inherited Calibri.
- The private-use markers drew blank when the high-ANSI slot was Arial or Calibri.
- U+2022 drew in Times New Roman when the high-ANSI slot was a symbol font.

`fixtures/generated/bullet-font-slots.docx` keeps eight of these cases. Its labels name what Word draws. Word's export of the fixture matched all eight labels.
