// The layout with a fixed measurer: every character half an em wide, and a
// 12pt line 12pt tall, so expected positions are plain arithmetic.
//
//   node --test web/layout.test.ts

import assert from "node:assert/strict";
import { test } from "node:test";
import type { Node as PMNode } from "prosemirror-model";
import { type Block, Blocks, type Cell, type Float, type Inline, type LayoutInput, type Paragraph, type Row, type Table, type TextStyle, TWIP } from "./blocks.ts";
import { authorColor } from "./colors.ts";
import { caretX, type Line, LineBreaker, offsetAt } from "./lines.ts";
import { type Balloon, describe, markup, MOVE_COLOR, place, REPLY_HEIGHT } from "./markup.ts";
import { FixedMeasurer } from "./measure.ts";
import { buildDoc, insertionOf, leafOf, schema } from "./model.ts";
import { type Page, Paginator } from "./paginate.ts";
import type { EffectiveParagraph, Inspection, InspectNode, Level, Section, TabStop } from "./types.ts";

import { readFileSync } from "node:fs";
import { formatNumber } from "./numbering.ts";
import { DocxDocument, initSync } from "./pkg/docx_engine_wasm.js";
import { FontResolver } from "./fonts.ts";
initSync({ module: readFileSync(new URL("./pkg/docx_engine_wasm_bg.wasm", import.meta.url)) });

test("lettered pages repeat the letter after Z", () => {
  assert.equal(formatNumber(28, "lowerLetter"), "bb");
  assert.equal(formatNumber(28, "upperLetter"), "BB");
});

const measurer = new FixedMeasurer();
const blocks = new Blocks((family) => family);
const style = blocks.style({ font: "Test", size_half_points: 24 });
const PROPS: EffectiveParagraph = {
  alignment: "left",
  indent: { left_twips: 0, right_twips: 0, first_line_twips: 0 },
  spacing: { before_twips: 0, after_twips: 0, line: 240, line_rule: "auto" },
  contextual_spacing: false,
  keep_next: false,
  keep_lines: false,
  widow_control: false,
  page_break_before: false,
  tabs: [],
};

/** Text and tabs (`\t`) as one paragraph's inlines, each with its position. */
function inlines(text: string, textStyle = style): Inline[] {
  const out: Inline[] = [];
  let at = 0;
  for (const part of text.split(/(\t)/)) {
    if (part === "\t") out.push({ kind: "tab", style: textStyle, source: { at: at++, atom: true } });
    else if (part) {
      out.push({ kind: "text", text: part, style: textStyle, source: { at, atom: false } });
      at += part.length;
    }
  }
  return out;
}

function para(text: string, props: Partial<EffectiveParagraph> = {}, extra: Partial<Paragraph> = {}): Paragraph {
  const content = extra.inlines ?? inlines(text);
  const size = content.reduce((n, i) => n + (i.kind === "text" && !i.source?.atom ? i.text.length : 1), 0);
  return {
    kind: "paragraph",
    key: {},
    props: { ...PROPS, ...props },
    mark: style,
    inlines: content,
    start: 1,
    size,
    formatChanged: false,
    fields: false,
    ...extra,
  };
}

function lines(p: Paragraph, width: number): Line[] {
  const breaker = new LineBreaker(p, measurer, 36);
  const out: Line[] = [];
  for (let line = breaker.next(width); line; line = breaker.next(width)) out.push(line);
  return out;
}

const shown = (line: Line) => line.pieces.map((p) => p.text).join("");
const xOf = (line: Line, text: string) => line.pieces.find((p) => p.text === text)!.x;

test("lines break at spaces, and each position is on a line", () => {
  const out = lines(para("aaaa bbbb cccc"), 60);
  assert.deepEqual(out.map(shown), ["aaaa bbbb ", "cccc"]);
  assert.deepEqual(out.map((l) => [l.from, l.to]), [[0, 10], [10, 14]]);
});

test("a word longer than the line is split, and a hyphen is a place to break", () => {
  assert.deepEqual(lines(para("abcdefghijkl"), 30).map(shown), ["abcde", "fghij", "kl"]);
  assert.deepEqual(lines(para("well-known"), 36).map(shown), ["well-", "known"]);
});

test("tabs go to custom stops by their alignment, then to default stops", () => {
  const at = (align: TabStop["align"], text: string, word: string) =>
    xOf(lines(para(text, { tabs: [{ pos_twips: 72 / TWIP, align }] }), 300)[0], word);
  assert.equal(at("left", "a\tbb", "bb"), 72);
  assert.equal(at("right", "a\tbb", "bb"), 60);
  assert.equal(at("center", "a\tbb", "bb"), 66);
  assert.equal(at("decimal", "a\t12.5", "12.5"), 60);
  assert.equal(xOf(lines(para("a\tb\tc"), 300)[0], "c"), 72);
  const dotted = lines(para("a\tbb", { tabs: [{ pos_twips: 72 / TWIP, align: "left", leader: "dot" }] }), 300)[0];
  // The tab runs from 6pt to 72pt, and each dot is 6pt wide.
  assert.equal(dotted.pieces.find((p) => p.inline?.kind === "tab")!.leader, ".".repeat(11));
});

test("a hanging indent is a tab stop on the first line", () => {
  const p = para("1.\tItem", { indent: { left_twips: 720, right_twips: 0, first_line_twips: -720 } });
  assert.equal(xOf(lines(p, 300)[0], "Item"), 36);
});

test("symbol-font list markers are measured and drawn as glyphs without changing their stored text", () => {
  const source = DocxDocument.open(readFileSync(new URL("../../../fixtures/generated/symbol-bullets.docx", import.meta.url)));
  const inspection = JSON.parse(source.inspect()) as Inspection;
  source.free();
  const doc = buildDoc(inspection.stories[0]);
  const stored = ["\uF0B7", "o", "\uF0A7", "\uF0A8", "\uF0FC"];
  for (const installed of [true, false]) {
    const fonts = new FontResolver(() => installed);
    const paragraphs = new Blocks(family => fonts.resolve(family)).fromDoc(doc) as Paragraph[];
    const expected = ["•", "o", installed ? "\uF0A7" : "▪", "♦", installed ? "\uF0FC" : "✓"];
    assert.deepEqual(paragraphs.map(p => p.marker?.text), expected);
    for (const [i, p] of paragraphs.entries()) {
      const piece = lines(p, 300)[0].pieces[0];
      assert.equal(piece.text, expected[i]);
      assert.equal(piece.width, measurer.width(expected[i], p.marker!.style.font));
      if (!installed) assert.notEqual(piece.style.font.family, "Wingdings");
    }
    const markers: string[] = [];
    doc.forEach(p => { if (p.attrs.marker != null) markers.push(p.attrs.marker); });
    assert.deepEqual(markers, stored);
    assert.deepEqual(inspection.stories[0].children?.flatMap(p => p.type === "paragraph" && p.list ? [p.list.marker] : []), stored);
  }
});

test("legacy symbol-font list markers use Word's byte glyphs without changing their stored definitions", () => {
  const source = DocxDocument.open(readFileSync(new URL("../../../fixtures/generated/legacy-symbol-bullets.docx", import.meta.url)));
  const inspection = JSON.parse(source.inspect()) as Inspection;
  source.free();
  const doc = buildDoc(inspection.stories[0]);
  const stored = ["\u00b7", "\u00a8", "a", "\u00f0", "\u00a0", "•", "α", "\u00a7", "\u00fc", "J", "\u009f", "\u00ff", "\u00a0", "✓", "▪"];
  const families = [...Array(7).fill("Symbol"), ...Array(8).fill("Wingdings")];
  for (const installed of [true, false]) {
    const fonts = new FontResolver(() => installed);
    const paragraphs = new Blocks(family => fonts.resolve(family)).fromDoc(doc) as Paragraph[];
    const expected = [
      "•", "♦", "α", "ð", " ", "•", "α",
      ...(installed ? ["\uF0A7", "\uF0FC", "\uF04A", "\uF09F", "\uF0FF"] : ["▪", "✓", "☺", "•", "•"]),
      " ", "✓", "▪",
    ];
    assert.deepEqual(paragraphs.map(p => p.marker?.text), expected);
    for (const [i, p] of paragraphs.entries()) {
      const piece = lines(p, 300)[0].pieces[0];
      assert.equal(piece.text, expected[i]);
      assert.equal(piece.width, measurer.width(expected[i], p.marker!.style.font));
      assert.equal(piece.style.font.family, installed ? families[i] : "Arimo");
    }
    const markers: string[] = [];
    const markerFonts: string[] = [];
    doc.forEach(p => {
      if (p.attrs.marker == null) return;
      markers.push(p.attrs.marker);
      markerFonts.push(p.attrs.info.list.definition.run.font);
    });
    assert.deepEqual(markers, stored);
    assert.deepEqual(markerFonts, families);
    const definitions = inspection.stories[0].children?.flatMap(p => p.type === "paragraph" && p.list ? [p.list.definition] : []);
    assert.deepEqual(definitions?.map(d => d.text), stored);
    assert.deepEqual(definitions?.map(d => d.run.font), families);
  }
});

test("a bullet marker uses the font slot Word chooses for its characters", () => {
  const source = DocxDocument.open(readFileSync(new URL("../../../fixtures/generated/bullet-font-slots.docx", import.meta.url)));
  const inspection = JSON.parse(source.inspect()) as Inspection;
  source.free();
  const doc = buildDoc(inspection.stories[0]);
  const slots = ["Arial", "Symbol", "Calibri", "Symbol", "Arial", "Wingdings", "Symbol", "Arial"];
  for (const installed of [true, false]) {
    const fonts = new FontResolver(() => installed);
    const paragraphs = new Blocks(family => fonts.resolve(family)).fromDoc(doc) as Paragraph[];
    const expected = ["·", "•", "·", "•", "§", installed ? "\uF0A7" : "▪", "α", "a"];
    assert.deepEqual(paragraphs.map(p => p.marker?.text), expected);
    for (const [i, p] of paragraphs.entries()) {
      const piece = lines(p, 300)[0].pieces[0];
      assert.equal(piece.width, measurer.width(expected[i], p.marker!.style.font));
      assert.equal(piece.style.font.family, fonts.resolve(slots[i]));
    }
  }
});

test("symbol-font translation is limited to encoded bullet markers", () => {
  const mark = { font: "Arial", size_half_points: 22 };
  const fonts = new FontResolver();
  const builder = new Blocks(family => fonts.resolve(family));
  const marker = (text: string, font: string, format = "bullet") => {
    const definition: Level = { format, text, start: 1, suffix: "tab", justification: "left", run: { font, high_ansi_font: font } };
    const info = { effective: PROPS, mark, list: { definition, marker: text, num_id: "1", level: 0 } };
    const doc = schema.nodes.doc.create(null, [schema.nodes.paragraph.create({ id: "n1", info, marker: text })]);
    return (builder.fromDoc(doc)[0] as Paragraph).marker?.text;
  };
  assert.equal(marker("\uF0FF", "Symbol"), "•");
  assert.equal(marker("\uF000", "Wingdings"), "•");
  assert.equal(marker("\uF0B7", "Arial"), "\uF0B7");
  assert.equal(marker("\uF0B7", "Symbol", "decimal"), "\uF0B7");
  assert.equal(marker("•", "Symbol"), "•");
  assert.equal(marker("\uF0A8", "sYmBoL"), "♦");
  assert.equal(marker("\uF0D2", "Symbol"), "®");
  assert.equal(marker("\uF021", "Wingdings"), "\u{1F589}");
  assert.equal(marker("\u00b7", "Arial"), "\u00b7");
  assert.equal(marker("\u00b7", "Symbol", "decimal"), "\u00b7");
  assert.equal(marker("o", "Courier New"), "o");
  assert.equal(marker("a", "sYmBoL"), "α");
  assert.equal(marker("\u00ff", "Symbol"), "ÿ");
  assert.equal(marker("\u0060", "Symbol"), "•");
  assert.equal(marker("\u007f", "Wingdings"), " ");
  assert.equal(marker("\u007f\u0080\u009f", "Symbol"), "   ");
  assert.equal(marker("\u00a0", "Symbol"), " ");
  assert.equal(marker("\u00a0", "Wingdings"), " ");
});

test("justified lines stretch their spaces to the edge, except the last", () => {
  const [first, last] = lines(para("aa bb cc dd", { alignment: "justify" }), 50);
  const end = first.pieces.find((p) => p.text === "cc")!;
  assert.equal(end.x + end.width, 50);
  assert.equal(xOf(last, "dd"), 0);
});

test("centred lines share the room on both sides", () => {
  assert.equal(xOf(lines(para("ab", { alignment: "center" }), 60)[0], "ab"), 24);
});

test("line spacing: multiples, exact and at least", () => {
  const height = (line: number, line_rule: EffectiveParagraph["spacing"]["line_rule"]) =>
    lines(para("a", { spacing: { ...PROPS.spacing, line, line_rule } }), 100)[0].height;
  assert.equal(height(480, "auto"), 24);
  assert.equal(height(300, "exact"), 15);
  assert.equal(height(400, "at_least"), 20);
  assert.equal(height(100, "at_least"), 12);
});

test("a caret position and a click on it agree, at every position", () => {
  for (const line of lines(para("aaaa bbbb cccc\tdd", { alignment: "justify" }), 60)) {
    for (let at = line.from; at <= line.to; at++) {
      assert.equal(offsetAt(line, caretX(line, at, measurer), measurer).offset, at);
    }
  }
});

test("past the end of a wrapped line, the caret stays on that line", () => {
  const [first, second] = lines(para("aaaa bbbb cccc"), 60);
  assert.deepEqual(offsetAt(first, 59, measurer), { offset: 10, bias: -1 });
  assert.deepEqual(offsetAt(second, 0, measurer), { offset: 10, bias: 1 });
  assert.deepEqual(offsetAt(second, 59, measurer), { offset: 14, bias: 1 });
});

test("text set in capitals has a caret position between its letters", () => {
  const caps = blocks.style({ font: "Test", size_half_points: 24, caps: true });
  const [line] = lines(para("", {}, { inlines: inlines("hello world", caps) }), 300);
  assert.equal(shown(line), "HELLO WORLD");
  assert.equal(caretX(line, 3, measurer), 18);
  assert.equal(offsetAt(line, 19, measurer).offset, 3);
});

test("capitals that draw one letter as two keep the caret positions around it", () => {
  const caps = blocks.style({ font: "Test", size_half_points: 24, caps: true });
  const [line] = lines(para("", {}, { inlines: inlines("Straße x", caps) }), 300);
  assert.equal(shown(line), "STRASSE X");
  // Each drawn letter is six points wide, and ß is drawn as two.
  const stops = [0, 6, 12, 18, 24, 36, 42, 48, 54];
  stops.forEach((x, at) => {
    assert.equal(caretX(line, at, measurer), x, `caret at ${at}`);
    assert.equal(offsetAt(line, x, measurer).offset, at, `click at ${x}`);
  });
  assert.equal(offsetAt(line, 13, measurer).offset, 2);
  assert.equal(offsetAt(line, 29, measurer).offset, 4);
  assert.equal(offsetAt(line, 31, measurer).offset, 5);

  for (const width of [6, 12]) {
    const wrapped = lines(para("", {}, { inlines: inlines("aßz", caps) }), width);
    assert.deepEqual(wrapped.map(shown), ["A", "SS", "Z"]);
    assert.deepEqual(wrapped.map(l => [l.from, l.to]), [[0, 1], [1, 2], [2, 3]]);
  }
});

/** A page five 12pt lines tall and ten characters wide, with no margins. */
const SMALL: Section = {
  start: "nextPage",
  page_width: 60 / TWIP,
  page_height: 60 / TWIP,
  margins: { top: 0, bottom: 0, left: 0, right: 0, header: 0, footer: 0 },
};

function layout(body: Block[], more: Partial<LayoutInput> = {}): Page[] {
  return new Paginator(measurer).layout({
    body: { key: null, blocks: body },
    section: SMALL,
    parts: new Map(),
    notes: new Map(),
    comments: new Map(),
    settings: { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 12 },
    ...more,
  });
}

const texts = (page: Page) =>
  page.fragments.flatMap((f) => (f.kind === "line" ? [f.line.pieces.map((p) => p.text).join("").trim()] : []));
const many = (n: number, prefix = "p") => Array.from({ length: n }, (_, i) => para(`${prefix}${i}`));

test("lines fill each page to its bottom margin", () => {
  assert.deepEqual(layout(many(12)).map((p) => texts(p).length), [5, 5, 2]);
});

test("the space between two paragraphs is the larger of one's space after and the other's before", () => {
  const tops = (blocks: Block[]) => layout(blocks)[0].fragments.flatMap((f) => (f.kind === "line" ? [f.y] : []));
  const spaced = (after: number, before: number, more: Partial<EffectiveParagraph> = {}) => ({
    ...more,
    spacing: { ...PROPS.spacing, after_twips: after * 20, before_twips: before * 20 },
  });
  // Each line is 12pt tall, so the second starts 12pt down plus the space between.
  assert.deepEqual(tops([para("a", spaced(12, 0)), para("b", spaced(0, 4))]), [0, 24]);
  assert.deepEqual(tops([para("a", spaced(4, 0)), para("b", spaced(0, 12))]), [0, 24]);
  assert.deepEqual(tops([para("a", spaced(6, 0)), para("b", spaced(0, 6))]), [0, 18]);
  // The first paragraph's space before, and the space between each pair after it.
  assert.deepEqual(tops([para("a", spaced(6, 2)), para("b", spaced(6, 4)), para("c", spaced(0, 10))]), [2, 20, 42]);

  // Contextual spacing drops a paragraph's own space next to one in its style, and only its own.
  const contextual = { contextual_spacing: true };
  assert.deepEqual(tops([para("a", spaced(12, 0, contextual)), para("b", spaced(0, 4, contextual))]), [0, 12]);
  assert.deepEqual(tops([para("a", spaced(12, 0, contextual)), para("b", spaced(0, 4))]), [0, 16]);
  assert.deepEqual(tops([para("a", spaced(12, 0)), para("b", spaced(0, 4, contextual))]), [0, 24]);
  assert.deepEqual(tops([para("a", spaced(12, 0, contextual)), para("b", spaced(0, 4, contextual), { style: "Other" })]), [0, 24]);
});

test("a paragraph kept with the next moves to the next page with it", () => {
  const pages = layout([...many(4), para("Heading", { keep_next: true }), para("body")]);
  assert.deepEqual(texts(pages[1]), ["Heading", "body"]);
});

test("widow and orphan control keep two lines together at each end", () => {
  const three = "aaaaaaaaa bbbbbbbbb ccccccccc";
  const orphan = layout([...many(4), para(three, { widow_control: true })]);
  assert.equal(texts(orphan[0]).length, 4);
  const allowed = layout([...many(4), para(three)]);
  assert.equal(texts(allowed[0]).length, 5);
  const widow = layout([...many(2), para(`${three} ddddddddd`, { widow_control: true })]);
  assert.deepEqual(widow.map((p) => texts(p).length), [4, 2]);
});

test("page break before starts a new page, and a page break inline moves what follows", () => {
  assert.deepEqual(layout([para("a"), para("b", { page_break_before: true })]).map(texts), [["a"], ["b"]]);
  const broken = para("", {}, { inlines: [...inlines("a"), { kind: "break", type: "page", style, source: { at: 1, atom: true } }, ...inlines("b").map((i) => ({ ...i, source: { at: 2, atom: false } }))] });
  assert.deepEqual(layout([broken]).map(texts), [["a"], ["b"]]);
});

test("a footnote takes room at the bottom of the page that refers to it", () => {
  const reference = para("", {}, { inlines: [{ kind: "text", text: "a1", style, source: { at: 0, atom: false }, note: "footnote:1" }] });
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const pages = layout([reference, ...many(4)], { notes });
  // A separator and two note lines leave two lines of body.
  assert.deepEqual(texts(pages[0]), ["a1", "p0", "note one", "note two"]);
  assert.ok(pages[0].fragments.some((f) => f.kind === "rule"));
});

const cell = (content: string | Block[], rowspan = 1, column = 0): Cell => ({
  column,
  span: 1,
  rowspan,
  borders: {},
  ownBorders: {},
  breakBorders: {},
  margins: { top: 0, left: 0, bottom: 0, right: 0 },
  valign: "top",
  blocks: typeof content === "string" ? [para(content)] : content,
});

function table(rows: (string | Cell)[][], header = 0, grid = [60]): Table {
  return {
    kind: "table",
    key: {},
    grid,
    alignment: "left",
    rows: rows.map((cells, i) => ({
      header: i < header,
      cantSplit: false,
      gridBefore: 0,
      // A cell states the borders it has, there and at a page break, unless it says otherwise.
      cells: cells.map((c, i) => (typeof c === "string" ? cell(c, 1, i) : { ...c, ownBorders: { ...c.borders, ...c.ownBorders }, breakBorders: { top: c.borders.top, bottom: c.borders.bottom, ...c.breakBorders } })),
    })),
  };
}

const lineAt = (page: Page, text: string) =>
  page.fragments.find((f) => f.kind === "line" && f.line.pieces.map((p) => p.text).join("").trim() === text) as
    | Extract<Page["fragments"][number], { kind: "line" }>
    | undefined;

test("header rows repeat on each page a table continues to", () => {
  const pages = layout([table([["Head"], ...Array.from({ length: 6 }, (_, i) => [`r${i}`])], 1)]);
  assert.deepEqual(pages.map(texts), [["Head", "r0", "r1", "r2", "r3"], ["Head", "r4", "r5"]]);
});

test("a cell after a merged cell sits in the next free grid column", () => {
  const [page] = layout([table([[cell("A", 2), "B1"], [cell("B2", 1, 1)]], 0, [20, 20])]);
  assert.equal(lineAt(page, "B1")!.x, 20);
  assert.equal(lineAt(page, "B2")!.x, 20);
  assert.deepEqual(
    page.fragments.flatMap((f) => (f.kind === "cell" ? [[f.x, f.y, f.height]] : [])),
    [[0, 0, 24], [20, 0, 12], [20, 12, 12]],
  );
});

const single = (points: number) => ({ style: "single", size_eighths: points * 8 });
const ruled = (content: string | Block[], points: number, over: Partial<Cell> = {}): Cell => {
  const line = single(points);
  return { ...cell(content), borders: { top: line, left: line, bottom: line, right: line }, ...over };
};
const boxes = (page: Page) => page.fragments.flatMap((f) => (f.kind === "cell" ? [[f.x, f.y, f.width, f.height]] : []));

test("text keeps the larger of its side margin and half the border from a cell's edge, as in Word", () => {
  // Each character is 6 wide, so a cell 60 wide holds ten less its insets.
  for (const [margin, inset, lines] of [[0, 3, ["aaa bbbbb", "cccccc"]], [2, 3, ["aaa bbbbb", "cccccc"]], [5, 5, ["aaa", "bbbbb", "cccccc"]]] as const) {
    const margins = { top: 0, left: margin, bottom: 0, right: margin };
    const [page] = layout([table([[ruled("aaa bbbbb cccccc", 6, { margins })]])]);
    assert.deepEqual(texts(page), lines);
    assert.equal(lineAt(page, lines[0])!.x, inset);
  }
});

test("a cell's line is narrower by its two margins or its two half borders, whichever is more together, as in Word", () => {
  // The edges of a right-aligned line and a left-aligned one, in a cell 60 wide.
  for (const [borders, margins, left, right] of [
    [[6, 0], [2, 2], 3, 59],
    [[0, 6], [2, 2], 2, 58],
    [[6, 0], [0, 5], 3, 58],
    [[6, 6], [5, 0], 5, 59],
    [[6, 3], [2, 2], 3, 58.5],
  ]) {
    const held = { ...cell([para("a"), para("b", { alignment: "right" })]), borders: { left: single(borders[0]), right: single(borders[1]) }, margins: { top: 0, left: margins[0], bottom: 0, right: margins[1] } };
    const [page] = layout([table([[held]])]);
    const b = lineAt(page, "b")!;
    assert.deepEqual([lineAt(page, "a")!.x, b.x + b.line.pieces[0].x + b.line.pieces[0].width], [left, right]);
  }
});

test("each border between rows takes its whole width, once, and margins add to it, as in Word", () => {
  const margins = { top: 2, left: 0, bottom: 1, right: 0 };
  const [page] = layout([table([[ruled("a", 6, { margins })], [ruled("b", 6, { margins })]]), para("after")]);
  assert.equal(lineAt(page, "a")!.y, 6 + 2);
  assert.equal(lineAt(page, "b")!.y, 6 + 15 + 6 + 2);
  assert.equal(lineAt(page, "after")!.y, 6 + 15 + 6 + 15 + 6);
  // A cell's edge is the middle of its border, where the page draws it.
  assert.deepEqual(boxes(page), [[0, 3, 60, 21], [0, 24, 60, 21]]);
});

test("a row boundary is as thick as its widest border, and a thinner one lies at its top, as in Word", () => {
  const thick = { ...cell("a"), borders: { bottom: single(6) } };
  const thin = { ...cell("b", 1, 1), borders: { bottom: single(2) } };
  const under = { ...cell("c"), borders: { top: single(6) } };
  const beside = { ...cell("d", 1, 1), borders: { top: single(2) } };
  const [page] = layout([table([[thick, thin], [under, beside]], 0, [30, 30])]);
  assert.deepEqual([lineAt(page, "c")!.y, lineAt(page, "d")!.y], [18, 18]);
  assert.deepEqual(boxes(page), [[0, 0, 30, 15], [30, 0, 30, 13], [0, 15, 30, 15], [30, 13, 30, 17]]);
});

test("a double border takes three times its stated width, and a border of none takes no room", () => {
  const double = { style: "double", size_eighths: 8 };
  const none = { style: "nil", size_eighths: 48 };
  const [page] = layout([table([[{ ...cell("a"), borders: { top: double, left: double, bottom: none, right: none } }], ["b"]])]);
  const a = lineAt(page, "a")!;
  assert.deepEqual([a.x, a.y, lineAt(page, "b")!.y], [1.5, 3, 15]);
});

test("a border of several lines takes the room Word gives its lines and gaps", () => {
  for (const [style, points, room] of [
    ["triple", 1, 5],
    ["thinThickSmallGap", 3, 4.5],
    ["thickThinMediumGap", 3, 6],
    ["thinThickThinMediumGap", 1, 3],
    ["thickThinLargeGap", 3, 5.25],
    ["thinThickThinLargeGap", 6, 15],
    ["wave", 6, 3],
    ["doubleWave", 1, 5.25],
    ["dashDotStroked", 6, 3],
    ["threeDEmboss", 1, 2.5],
    ["threeDEngrave", 6, 9],
  ] as const) {
    const line = { style, size_eighths: points * 8 };
    const [page] = layout([table([[{ ...cell("a"), borders: { top: line, left: line } }]])]);
    const a = lineAt(page, "a")!;
    assert.deepEqual([style, a.x, a.y], [style, room / 2, room]);
  }
});

test("a cell's text starts clear of the border it states itself, not one only its neighbour states, as in Word", () => {
  const line = single(6);
  // The line is as narrow as the drawn border makes it either way.
  const beside = { ...cell([para("b"), para("c", { alignment: "right" })], 1, 1), borders: { left: line }, ownBorders: { left: undefined } };
  const [page] = layout([table([[{ ...cell("a"), borders: { right: line } }, beside]], 0, [30, 30])]);
  const c = lineAt(page, "c")!;
  assert.deepEqual([lineAt(page, "b")!.x, c.x + c.line.pieces[0].x + c.line.pieces[0].width], [30, 57]);

  const margins = { top: 10, left: 0, bottom: 0, right: 0 };
  const under = { ...cell("e"), borders: { top: line }, ownBorders: { top: undefined }, margins };
  const [below] = layout([table([[{ ...cell("d"), borders: { bottom: line } }], [under]])]);
  // The margin starts at the border's top, so it holds the border.
  assert.equal(lineAt(below, "e")!.y, 12 + 10);

  const foot = { ...cell("f"), borders: { bottom: single(12) }, ownBorders: { bottom: single(2) } };
  const padded = { ...cell("g", 1, 1), margins: { top: 0, left: 0, bottom: 10, right: 0 } };
  const [last] = layout([table([[foot, padded], [{ ...cell("h"), borders: { top: single(12) } }, cell("i", 1, 1)]], 0, [30, 30])]);
  assert.equal(lineAt(last, "h")!.y, 12 + 10 - 2 + 12);
});

test("a row's text starts below the largest border and top margin of any one of its cells, as in Word", () => {
  const held = (text: string, column: number, border: number, top: number) =>
    ({ ...cell(text, 1, column), borders: border ? { top: single(border) } : {}, margins: { top, left: 0, bottom: 0, right: 0 } });
  // The sums are 6, 0.5 + 10 and 2: not the widest border and the largest margin together.
  const [page] = layout([table([[held("a", 0, 6, 0), held("b", 1, 0.5, 10), held("c", 2, 0, 2)]], 0, [20, 20, 20]), para("after")]);
  assert.deepEqual(["a", "b", "c", "after"].map((text) => lineAt(page, text)!.y), [10.5, 10.5, 10.5, 22.5]);
});

test("a row's largest bottom margin is below all of its text, and overlaps its own bottom border, as in Word", () => {
  const held = (content: Block[], column: number, border: number, bottom: number) =>
    ({ ...cell(content, 1, column), borders: border ? { bottom: single(border) } : {}, margins: { top: 0, left: 0, bottom, right: 0 } });
  const row = [held(many(1, "a"), 0, 6, 0), held(many(1, "b"), 1, 0, 10), held(many(3, "c"), 2, 0, 2)];
  const [page] = layout([table([row], 0, [20, 20, 20]), para("after")]);
  assert.equal(lineAt(page, "after")!.y, 36 + 10);
  // The thick border is the last thing in the row.
  assert.deepEqual(boxes(page)[0], [0, 0, 20, 43]);
});

test("centred and bottom cells share the room between the row's margins, as in Word", () => {
  for (const [rule, value, middle, bottom, after] of [["exact", 30, 14, 18, 34], ["at_least", 30, 19, 28, 44]] as const) {
    const held = (text: string, column: number, valign: Cell["valign"], margins: [number, number]) =>
      ({ ...cell(text, 1, column), valign, margins: { top: margins[0], left: 0, bottom: margins[1], right: 0 } });
    const rows = table([[held("a", 0, "top", [10, 0]), held("b", 1, "center", [0, 0]), held("c", 2, "bottom", [0, 4])]], 0, [20, 20, 20]);
    rows.rows[0].height = { value, rule };
    const [page] = layout([rows, para("after")]);
    assert.deepEqual(["a", "b", "c", "after"].map((text) => lineAt(page, text)!.y), [10, middle, bottom, after]);
  }
});

test("an exact row height counts the border above the row, and a minimum height does not, as in Word", () => {
  for (const [rule, pitch] of [["exact", 20], ["at_least", 26]] as const) {
    const rows = table([[ruled("a", 6)], [ruled("b", 6, { valign: "bottom" })]]);
    for (const row of rows.rows) row.height = { value: 20, rule };
    const [page] = layout([rows]);
    assert.equal(lineAt(page, "a")!.y, 6);
    assert.equal(lineAt(page, "b")!.y, 6 + pitch + (pitch - 6) - 12);
  }
});

test("a cell merged down covers the border between its rows", () => {
  const [page] = layout([table([[ruled(many(3, "m"), 6, { rowspan: 2 }), ruled("a", 6, { column: 1 })], [ruled("b", 6, { column: 1 })]], 0, [30, 30]), para("after")]);
  // The merged text is 36 tall: 12 of "a", the border, and 18 left for "b"'s row.
  assert.equal(lineAt(page, "b")!.y, 6 + 12 + 6);
  assert.equal(lineAt(page, "after")!.y, 6 + 36 + 6);
});

test("a cell merged down gives each row it covers its margins, as in Word", () => {
  const margins = { top: 0, left: 0, bottom: 10, right: 0 };
  const [page] = layout([table([[{ ...cell(many(3, "m"), 2), margins }, cell("a", 1, 1)], [cell("b", 1, 1)]], 0, [30, 30])]);
  assert.equal(lineAt(page, "b")!.y, 12 + 10);
  assert.deepEqual(boxes(page).map(([, y, , height]) => y + height), [36 + 10, 22, 46]);
});

test("a table that breaks across pages draws a whole border above and below each part, as in Word", () => {
  // A page holds 60, and four rows with their borders take 2 + 4 * 14.
  const rows = table(Array.from({ length: 5 }, (_, i) => [ruled(`r${i}`, 2)]));
  const pages = layout([rows]);
  assert.deepEqual(pages.map(texts), [["r0", "r1", "r2", "r3"], ["r4"]]);
  assert.equal(lineAt(pages[1], "r4")!.y, 2);
  const under = layout([para("p"), table(Array.from({ length: 3 }, (_, i) => [ruled(`r${i}`, 4)], 0))]);
  // 12 + 4 + 3 * 16 = 64 does not fit, though it would without the last border.
  assert.deepEqual(under.map(texts), [["p", "r0", "r1"], ["r2"]]);
  const headed = layout([table([[ruled("Head", 4)], ...Array.from({ length: 4 }, (_, i) => [ruled(`r${i}`, 4)])], 1)]);
  assert.deepEqual(headed.map(texts), [["Head", "r0", "r1"], ["Head", "r2", "r3"]]);
  assert.deepEqual([lineAt(headed[1], "Head")!.y, lineAt(headed[1], "r2")!.y], [4, 20]);
});

test("a row split across pages keeps its top and bottom borders clear of both parts", () => {
  const pages = layout([table([[ruled(many(6, "t"), 6)]])]);
  assert.deepEqual(pages.map(texts), [["t0", "t1", "t2", "t3"], ["t4", "t5"]]);
  assert.deepEqual([lineAt(pages[0], "t0")!.y, lineAt(pages[1], "t4")!.y], [6, 6]);
});

test("a nested table's borders take room inside its cell, and a page break cuts it between rows", () => {
  const inner = table(Array.from({ length: 5 }, (_, i) => [ruled(`n${i}`, 2)]));
  const [page] = layout([table([[ruled([table([[ruled("in", 4)]]), para("")], 6)], ["next"]])]);
  assert.equal(lineAt(page, "in")!.y, 6 + 4);
  assert.equal(lineAt(page, "next")!.y, 6 + 4 + 12 + 4 + 6);
  const pages = layout([table([[cell([inner, para("")])]])]);
  assert.deepEqual(pages.map(texts), [["n0", "n1", "n2", "n3"], ["n4", ""]]);
  assert.deepEqual(pages.map((p) => boxes(p).length), [1 + 4, 1 + 1]);
  assert.equal(lineAt(pages[1], "n4")!.y, 2);
});

test("a nested table cut by a page break keeps a whole border below its first part, as in Word", () => {
  // A page holds 60. Four rows and their borders take 2 + 4 * 14, which leaves 2 for the outer cell's margin.
  const inner = table(Array.from({ length: 5 }, (_, i) => [ruled(`n${i}`, 2)]));
  const pages = layout([table([[{ ...cell([inner, para("")]), margins: { top: 2, left: 0, bottom: 0, right: 0 } }]])]);
  assert.deepEqual(pages.map(texts), [["n0", "n1", "n2", "n3"], ["n4", ""]]);
  const tight = layout([table([[{ ...cell([inner, para("")]), margins: { top: 3, left: 0, bottom: 0, right: 0 } }]])]);
  assert.deepEqual(tight.map(texts), [["n0", "n1", "n2"], ["n3", "n4", ""]]);
  const [[, top, , height]] = boxes(tight[0]);
  assert.equal(top + height, 3 + 2 + 3 * 14);
});

const edge = (points: number) => (points ? single(points) : undefined);
/** Rows with `inside` points between them, in a table whose outside border is `outside`. */
const framed = (content: (string | Block[])[], outside: number, inside: number): Cell[][] =>
  content.map((c, i) => [{
    ...cell(c),
    borders: { top: edge(i ? inside : outside), bottom: edge(i < content.length - 1 ? inside : outside) },
    breakBorders: { top: edge(outside), bottom: edge(outside) },
  }]);
const rules = (page: Page) => page.fragments.flatMap((f) => (f.kind === "cell" ? [[f.borders.top, f.borders.bottom].map((b) => (b ? b.size_eighths / 8 : 0))] : []));
const numbered = (count: number) => Array.from({ length: count }, (_, i) => `r${i}`);

test("a page break gives each part of a table its outside border, which counts toward what fits, as in Word", () => {
  // A page holds 60. Four rows take 6 + 4 * 12 + 3, and the outside border below them 6 more.
  const thick = layout([table(framed(numbered(5), 6, 1))]);
  assert.deepEqual(thick.map(texts), [["r0", "r1", "r2"], ["r3", "r4"]]);
  assert.deepEqual(thick.map(rules), [[[6, 1], [1, 1], [1, 6]], [[6, 1], [1, 6]]]);
  assert.deepEqual([lineAt(thick[1], "r3")!.y, lineAt(thick[1], "r4")!.y], [6, 19]);
  // With no outside border, four rows fit although the border between two would not.
  const thin = layout([table(framed(numbered(5), 0, 4))]);
  assert.deepEqual(thin.map(texts), [["r0", "r1", "r2", "r3"], ["r4"]]);
  assert.deepEqual(thin.map((page) => rules(page).at(-1)), [[4, 0], [0, 0]]);
  assert.equal(lineAt(thin[1], "r4")!.y, 0);
});

test("both parts of a split row and of a nested table have the outside border at the break, as in Word", () => {
  const split = layout([table(framed([many(6, "t"), "r1"], 6, 1))]);
  assert.deepEqual(split.map(texts), [["t0", "t1", "t2", "t3"], ["t4", "t5", "r1"]]);
  assert.deepEqual(split.map(rules), [[[6, 6]], [[6, 1], [1, 6]]]);
  const nested = layout([table([[cell([table(framed(numbered(5), 6, 1)), para("")])]])]);
  assert.deepEqual(nested.map(texts), [["r0", "r1", "r2"], ["r3", "r4", ""]]);
  assert.deepEqual(nested.map(rules), [[[0, 0], [6, 1], [1, 1], [1, 6]], [[0, 0], [6, 1], [1, 6]]]);
  assert.deepEqual([lineAt(nested[1], "r3")!.y, lineAt(nested[1], "r4")!.y], [6, 19]);
  assert.deepEqual(nested.map((page) => boxes(page)[0][3]), [6 + 3 * 12 + 2 + 6, 6 + 2 * 12 + 1 + 6]);
});

test("a row below a repeated header keeps its room, and the border it settles with the header is drawn there, in a document for the current Word", () => {
  const held = framed(["Head", ...numbered(6)], 0, 1);
  // The first row's own top border is wider than the header's bottom one, so it is drawn only between those two.
  held[0][0].borders.bottom = held[1][0].borders.top = single(4);
  held[0][0].ownBorders = { bottom: single(2) };
  for (const [row] of held.slice(1)) row.headerBorder = single(2);
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const pages = layout([table(held, 1)], { settings });
  assert.deepEqual(pages.map(texts), [["Head", "r0", "r1", "r2"], ["Head", "r3", "r4", "r5"]]);
  assert.deepEqual(pages.map((page) => rules(page).slice(0, 2)), [[[0, 4], [4, 1]], [[0, 0], [2, 1]]]);
  assert.deepEqual(pages.map((page) => lineAt(page, page === pages[0] ? "r0" : "r3")!.y), [16, 13]);
});

test("a table sits where Word puts it, by its alignment, its first row and the document's compatibility mode", () => {
  const margins = (left: number) => ({ top: 0, left, bottom: 0, right: 0 });
  // Two rows, in a column 60 wide. Their first cells have margins of 2 and 4, and only the first row has wide borders.
  const held = (over: Partial<Table>) => ({
    ...table([
      [{ ...cell("a"), margins: margins(2), borders: { left: single(6) } }, { ...cell("b", 1, 1), borders: { right: single(8) } }],
      [{ ...cell("c"), margins: margins(4) }, cell("d", 1, 1)],
    ], 0, [12, 12]),
    ...over,
  });
  const edges = (over: Partial<Table>, compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const boxed = boxes(layout([held(over)], { settings })[0]);
    return [boxed[0][0], boxed[2][0]];
  };
  for (const [over, older, current] of [
    [{}, [0, 0], [3, 3]],
    [{ indent: 0 }, [-3, -3], [3, 3]],
    [{ indent: 10 }, [7, 7], [13, 13]],
    [{ indent: 10, alignment: "center" }, [18, 18], [17.5, 17.5]],
    [{ indent: 10, alignment: "right" }, [38, 40], [32, 32]],
  ] as const) {
    assert.deepEqual([edges(over, 12), edges(over, 14), edges(over, 15)], [older, older, current], JSON.stringify(over));
  }
  const inside = (over: Partial<Table>, compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return boxes(layout([table([[cell([held(over), para("")])]])], { settings })[0])[1][0];
  };
  assert.deepEqual([inside({}, 12), inside({ indent: 10 }, 12), inside({ indent: 10 }, 15)], [3, 13, 13]);
  assert.deepEqual([inside({ alignment: "right" }, 12), inside({ alignment: "right" }, 15)], [36, 32]);
});

test("two rows are as far apart as the wider of their borders, even where the narrower one is drawn, as in Word", () => {
  const wide = single(6);
  const drawn = { style: "triple", size_eighths: 6 };
  for (const [above, below] of [[wide, drawn], [drawn, wide]]) {
    const margins = { top: 0, left: 0, bottom: 10, right: 0 };
    const [page] = layout([table([
      [{ ...cell("a"), margins, borders: { bottom: drawn }, ownBorders: { bottom: above } }],
      [{ ...cell("b"), borders: { top: drawn }, ownBorders: { top: below } }],
    ])]);
    assert.equal(lineAt(page, "b")!.y, 12 + 10 + 6);
  }
});

test("a centred table's side borders count in what is centred, in a document for the current Word", () => {
  const boxed = (compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return boxes(layout([{ ...table([[{ ...cell("a"), borders: { left: single(12), right: single(4) } }]], 0, [20]), alignment: "center" }], { settings })[0])[0][0];
  };
  assert.deepEqual([boxed(14), boxed(15)], [20, 22]);
});

test("a header row goes to the next page with the first row below it, in a document for the current Word", () => {
  const pages = (body: string | Cell, before: number, compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const rows = table([["Head"], [body], ["last"]], 1);
    rows.rows[1].cantSplit = true;
    return layout([...many(before), rows], { settings }).map(texts);
  };
  // A page holds five lines.
  const four = ["p0", "p1", "p2", "p3"];
  assert.deepEqual(pages("a", 4, 15), [four, ["Head", "a", "last"]]);
  assert.deepEqual(pages("a", 4, 14), [[...four, "Head"], ["Head", "a", "last"]]);
  assert.deepEqual(pages("a", 3, 15), [["p0", "p1", "p2", "Head", "a"], ["Head", "last"]]);
  // A row that can be split needs room for a line.
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  assert.deepEqual(layout([...many(3), table([["Head"], [cell(many(3, "t"))]], 1)], { settings }).map(texts), [["p0", "p1", "p2", "Head", "t0"], ["Head", "t1", "t2"]]);
});

test("a row of a nested table splits across pages at any depth, unless it is set not to, as in Word", () => {
  const held = (block: Block): Table => table([[cell([block, para("")])]]);
  for (const cantSplit of [false, true]) {
    const inner = table([[cell(many(3, "a"))], [cell(many(4, "b"))]]);
    inner.rows[1].cantSplit = cantSplit;
    for (const [nested, after] of [[held(inner), [""]], [held(held(inner)), ["", ""]]] as const) {
      const pages = cantSplit ? [["a0", "a1", "a2"], ["b0", "b1", "b2", "b3", ...after]] : [["a0", "a1", "a2", "b0", "b1"], ["b2", "b3", ...after]];
      assert.deepEqual(layout([nested]).map(texts), pages);
    }
  }
});

test("a repeated header and the row below it draw the stronger border between them, as in Word", () => {
  const strong = { style: "single", size_eighths: 24, color: "FF0000" };
  const held = framed(["Head", ...numbered(6)], 0, 1);
  held[0][0].ownBorders = { bottom: strong };
  for (const [row] of held.slice(1)) row.headerBorder = strong;
  const pages = layout([table(held, 1)]);
  const drawn = pages[1].fragments.flatMap((f) => (f.kind === "cell" ? [f.borders] : []));
  assert.deepEqual([drawn[0].bottom, drawn[1].top], [undefined, strong]);
});

test("a repeated header keeps its own bottom border where the cells below do not cover it, as in Word", () => {
  const line = single(3);
  const head = (column: number, span = 1) => ({ ...cell("Head", 1, column), span, borders: { bottom: line }, ownBorders: { bottom: line } });
  const body = (text: string) => ({ ...cell(text), headerBorder: line });
  const edges = (rows: Cell[][], header: Cell[]) => {
    const page = layout([table([header, ...rows], 1, [20, 20])])[1];
    return page.fragments.flatMap((f) => (f.kind === "cell" ? [f.borders] : [])).slice(0, header.length + 1);
  };
  const rows = numbered(6).map((text) => [body(text)]);
  const [left, right, below] = edges(rows, [head(0), head(1)]);
  assert.deepEqual([left.bottom, right.bottom, below.top], [undefined, line, line]);
  const [wide, under] = edges(rows, [head(0, 2)]);
  assert.deepEqual([wide.bottom, under.top], [line, line]);
});

test("a row below a repeated header has the room of the border between them in a document for an older Word", () => {
  const settings = (compatibility_mode: number) => ({ default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode });
  const gap = (rows: Cell[][], mode: number) => {
    const page = layout([table(rows, 1)], { settings: settings(mode) })[1];
    const on = texts(page);
    return lineAt(page, on[1])!.y - lineAt(page, on[0])!.y - 12;
  };
  for (const [outer, header, own, older, current] of [[6, 1, 1, 1, 6], [1, 6, 1, 6, 1], [2, 1, 4, 4, 2]]) {
    const outside = { top: single(outer), bottom: single(outer) };
    const head = { ...cell("Head"), breakBorders: outside, ownBorders: { bottom: single(header) } };
    // The rest of a split row otherwise has the room of the table's outside border.
    const split = [[head], [{ ...cell(many(6, "t")), breakBorders: outside, ownBorders: { top: single(own) } }]];
    assert.deepEqual([gap(split, 14), gap(split, 15)], [older, current]);
  }
  // A row that is not split otherwise has the room it has below the row before it.
  const whole = [[{ ...cell("Head"), ownBorders: { bottom: single(3) } }], ...numbered(6).map((text) => [{ ...cell(text), ownBorders: { top: single(1) } }])];
  assert.deepEqual([gap(whole, 14), gap(whole, 15)], [3, 1]);
  // Rows a merged cell holds together meet the header at the first of them.
  const bordered = (text: string, top: number, rowspan = 1, column = 0): Cell => ({ ...cell(text, rowspan, column), ownBorders: { top: single(top) } });
  const merged = [
    [{ ...cell("Head"), ownBorders: { bottom: single(1) } }],
    [cell(many(3, "a"))],
    [bordered("m", 1, 2), bordered("b", 1, 1, 1)],
    [bordered("c", 6, 1, 1)],
  ];
  assert.deepEqual([gap(merged, 14), gap(merged, 15)], [1, 1]);
});

test("a header row of a table in a cell goes to the next page with the first row below it, in a document for the current Word", () => {
  const held = (block: Block): Table => table([[cell([...many(1, "c"), block, para("")])]]);
  const pages = (inner: Table, before: number, compatibility_mode: number, depth = 1) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(before), depth === 1 ? held(inner) : held(held(inner))], { settings }).map((page) => texts(page).filter(Boolean));
  };
  const inner = (body: string | Cell) => {
    const rows = table([["Head"], [body], ["last"]], 1);
    rows.rows[1].cantSplit = true;
    return rows;
  };
  // A page holds five lines.
  assert.deepEqual(pages(inner("a"), 3, 15), [["p0", "p1", "p2", "c0"], ["Head", "a", "last"]]);
  assert.deepEqual(pages(inner("a"), 3, 14), [["p0", "p1", "p2", "c0", "Head"], ["a", "last"]]);
  assert.deepEqual(pages(inner("a"), 2, 15), [["p0", "p1", "c0", "Head", "a"], ["last"]]);
  assert.deepEqual(pages(inner("a"), 2, 15, 2), [["p0", "p1", "c0", "c0"], ["Head", "a", "last"]]);
  assert.deepEqual(pages(table([["Head"], [cell(many(3, "t"))]], 1), 2, 15), [["p0", "p1", "c0", "Head", "t0"], ["t1", "t2"]]);
});

test("a row splits only where each of its cells has a line above the break and its minimum height fits, as in Word", () => {
  const pages = (rows: Table, compatibility_mode = 15) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(3), rows], { settings }).map((page) => texts(page).filter(Boolean));
  };
  const before = ["p0", "p1", "p2"];
  const least = (value: number): Table => {
    const rows = table([[cell(many(4, "t"))]], 0, [40]);
    rows.rows[0].height = { rule: "at_least", value };
    return rows;
  };
  const nested = (inner: Table) => table([[cell([inner, para("")])]]);
  // A page holds 60, and 24 of it is left.
  assert.deepEqual(pages(least(24)), [[...before, "t0", "t1"], ["t2", "t3"]]);
  assert.deepEqual(pages(least(25)), [before, ["t0", "t1", "t2", "t3"]]);
  assert.deepEqual(pages(nested(least(25))), [before, ["t0", "t1", "t2", "t3"]]);
  assert.deepEqual(pages(least(25), 14), [before, ["t0", "t1", "t2", "t3"]]);
  // An older document's minimum height does not count for the first row in a cell.
  assert.deepEqual(pages(nested(least(25)), 14), [[...before, "t0", "t1"], ["t2", "t3"]]);
  const second = least(13);
  second.rows.unshift(table([["r0"]], 0, [40]).rows[0]);
  for (const mode of [14, 15]) assert.deepEqual(pages(nested(second), mode), [[...before, "r0"], ["t0", "t1", "t2", "t3"]]);
  // The first cell's first row is taller than the room left.
  const tall = table([[cell([least(48), para("")]), cell(many(3, "b"), 1, 1)]], 0, [40, 20]);
  assert.deepEqual(pages(tall)[0], before);
});

test("a header row taller than the room left goes to the next page whole in a document for an older Word", () => {
  const rows = table([[cell(many(4, "h"))], ["r0"]], 1);
  const pages = (compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(3), rows], { settings }).map(texts);
  };
  for (const mode of [14, 15]) assert.deepEqual(pages(mode), [["p0", "p1", "p2"], ["h0", "h1", "h2", "h3", "r0"]]);
  // It stays whole where every row of the table is a header too.
  rows.rows[1].header = true;
  assert.deepEqual(pages(14), [["p0", "p1", "p2"], ["h0", "h1", "h2", "h3", "r0"]]);
});

test("widow and orphan control keep two lines together in a cell, in a document for the current Word", () => {
  const wrapped = ["aaaaaaaaa", "bbbbbbbbb", "ccccccccc", "ddddddddd"];
  const lines = (count: number, before: number, compatibility_mode = 15, widow_control = true, wrap = (blocks: Block[]) => blocks) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const row = table([[cell(wrap([para(wrapped.slice(0, count).join(" "), { widow_control })]))]]);
    return layout([...many(before), row], { settings }).map((page) => texts(page).filter((text) => wrapped.includes(text.trim())).length);
  };
  // A page holds five lines.
  assert.deepEqual(lines(4, 4), [0, 4]);
  assert.deepEqual(lines(4, 3), [2, 2]);
  assert.deepEqual(lines(4, 2), [2, 2]);
  assert.deepEqual(lines(3, 3), [0, 3]);
  assert.deepEqual(lines(2, 4), [0, 2]);
  assert.deepEqual(lines(4, 4, 15, true, (blocks) => [table([[cell(blocks)]]), para("")]), [0, 4]);
  assert.deepEqual(lines(4, 4, 14), [1, 3]);
  assert.deepEqual(lines(4, 4, 15, false), [1, 3]);
  // Below a nested header at a page's top, the lines go to the next page as they do elsewhere.
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const headed = table([[cell(many(4, "h"))], [cell([para(wrapped.join(" "), { widow_control: true })])]], 1);
  assert.deepEqual(layout([table([[cell([headed, para("")])]])], { settings }).map((page) => texts(page).filter(Boolean).length), [4, 4]);
  // A line stays alone where no page holds two.
  const tall = para(wrapped.slice(0, 3).join(" "), { widow_control: true, spacing: { ...PROPS.spacing, line: 800, line_rule: "exact" } });
  assert.deepEqual(layout([table([[cell([tall])]])], { settings }).map((page) => texts(page).length), [1, 1, 1]);
  // Where one has to, the break is at the page's foot.
  tall.props.spacing.line = 480;
  assert.deepEqual(layout([table([[cell([tall])]])], { settings }).map((page) => texts(page).length), [2, 1]);
});

test("at a page break in a cell, the space after a paragraph stays above it, and the rest of the space goes below, as in Word", () => {
  const cut = (before: number, after: number, height = 0) => {
    const spacing = { ...PROPS.spacing, before_twips: before * 20, after_twips: after * 20 };
    const blocks = Array.from({ length: 4 }, (_, i) => para(`t${i}`, { spacing }));
    const pages = layout([...many(2), ...(height ? [table([[cell("x")]])] : []), table([[cell(blocks)]])]);
    return pages.map((page) => {
      const shown = texts(page).filter((text) => text.startsWith("t"));
      const [x, y, , h] = boxes(page).at(-1)!;
      return x === 0 && shown.length ? [shown.length, lineAt(page, shown[0])!.y - y, h] : [];
    });
  };
  // A page holds 60, and 36 of it is left.
  assert.deepEqual(cut(0, 4), [[2, 0, 32], [2, 0, 32]]);
  assert.deepEqual(cut(6, 0), [[2, 6, 36], [2, 6, 36]]);
  assert.deepEqual(cut(6, 4), [[1, 6, 22], [3, 2, 54]]);
  assert.deepEqual(cut(2, 4), [[2, 2, 34], [2, 0, 32]]);
  // The space after a paragraph has to fit above the break.
  assert.deepEqual(cut(0, 8)[0], [1, 0, 20]);
});

test("a page break divides rows joined by a merged cell, between two or inside one, as in Word", () => {
  const joined = (merged: string | Block[], rows: (string | Block[])[]) =>
    table([[cell(merged, rows.length), cell(rows[0], 1, 1)], ...rows.slice(1).map((content) => [cell(content, 1, 1)])], 0, [30, 30]);
  const pages = (rows: Table, before = 3, compatibility_mode = 15, blocks: Block[] = []) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(before), rows, ...blocks], { settings }).map((page) => texts(page).filter((text) => text && !text.startsWith("p")));
  };
  // A page holds five lines, and two are left.
  for (const mode of [14, 15]) {
    assert.deepEqual(pages(joined("m", numbered(4)), 3, mode), [["m", "r0", "r1"], ["r2", "r3"]]);
    // The merged cell's text fills the room its rows have above the break, or the page where they end before it.
    assert.deepEqual(pages(joined(many(3, "m"), numbered(4)), 3, mode), [["m0", "m1", "r0", "r1"], ["m2", "r2", "r3"]]);
    assert.deepEqual(pages(joined(many(6, "m"), numbered(1)), 3, mode), [["m0", "m1", "r0"], ["m2", "m3", "m4", "m5"]]);
    // A row under it splits, unless it is set not to.
    const tall = joined("m", ["r0", many(3, "t"), "r2"]);
    assert.deepEqual(pages(tall, 3, mode), [["m", "r0", "t0"], ["t1", "t2", "r2"]]);
    tall.rows[1].cantSplit = true;
    assert.deepEqual(pages(tall, 3, mode), [["m", "r0"], ["t0", "t1", "t2", "r2"]]);
  }
  // No text of the merged cell needs to be above the break.
  const wrapped = [para("aaaa bbbb cccc", { widow_control: true })];
  assert.deepEqual(pages(joined(wrapped, numbered(3)), 4, 15).map((page) => page.length), [1, 5]);
  // Rows taller than a page go on below the repeated header, and the merged cell is drawn on each.
  const long = joined("m", numbered(9));
  long.rows.unshift(...table([["Head"]], 1, [30, 30]).rows);
  const broken = layout([long]);
  assert.deepEqual(broken.map(texts), [["Head", "m", "r0", "r1", "r2", "r3"], ["Head", "r4", "r5", "r6", "r7"], ["Head", "r8"]]);
  assert.deepEqual(broken.map((page) => boxes(page).find(([x, y]) => x === 0 && y === 12)![3]), [48, 48, 12]);
  // An unsplittable row taller than a page runs off it alone in an older document.
  const over = joined("m", [many(6, "t"), "r1"]);
  over.rows[0].cantSplit = true;
  assert.deepEqual(pages(over, 0, 14), [["m", "t0", "t1", "t2", "t3", "t4", "t5"], ["r1"]]);
  assert.deepEqual(pages(over, 0, 15), [["m", "t0", "t1", "t2", "t3", "t4"], ["t5", "r1"]]);
});

test("where a row under a merged cell splits, the merged text ends with the cells that end in that row, as in Word", () => {
  const spaced = numbered(4).map((text) => para(text.replace("r", "t"), { spacing: { ...PROPS.spacing, before_twips: 200 } }));
  const pages = (merged: Block[], rows: (string | Block[])[], before = 1, compatibility_mode = 15) => {
    const rowspan = rows.length;
    const joined = table([[cell(merged, rowspan), cell(rows[0], 1, 1)], ...rows.slice(1).map((content) => [cell(content, 1, 1)])], 0, [30, 30]);
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(before), joined], { settings }).map((page) => texts(page).filter((text) => text && !text.startsWith("p")));
  };
  for (const mode of [14, 15]) {
    // Four lines are left, and two of the row's lines take 44 of their 48 points.
    assert.deepEqual(pages(many(6, "m"), [spaced, "r1"], 1, mode)[0], ["m0", "m1", "m2", "t0", "t1"]);
    // A merged cell that ends in the row goes on to the page's foot itself.
    assert.deepEqual(pages(many(6, "m"), ["r0", spaced], 1, mode)[0], ["m0", "m1", "m2", "m3", "r0", "t0"]);
  }
  // The row splits even where nothing of a merged cell that starts in it fits.
  assert.deepEqual(pages([para("aaaa bbbb cccc", { widow_control: true })], [many(3, "t"), "r1"], 4)[0], ["t0"]);
  // In an older document a nested row at its start runs off the page.
  const nested = table([["n0"]]);
  nested.rows[0] = { ...nested.rows[0], cantSplit: true, cells: [cell(many(3, "n"))] };
  assert.deepEqual(pages([nested, para("")], [many(3, "t"), "r1"], 4, 14)[0], ["n0", "n1", "n2", "t0"]);
});

test("a header cell merged into the rows below repeats them only in a document for the current Word", () => {
  const pages = (merged: number, before: number, compatibility_mode: number) => {
    const joined = table([[cell(many(merged, "m"), 3), cell("Head", 1, 1)], [cell("r1", 1, 1)], [cell("r2", 1, 1)], ["m", "r3"], ["m", "r4"], ["m", "r5"]], 1, [30, 30]);
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([...many(before), joined], { settings }).map((page) => texts(page).filter((text) => /^(Head|r|m\d)/.test(text)));
  };
  assert.deepEqual(pages(2, 0, 15), [["m0", "m1", "Head", "r1", "r2", "r3", "r4"], ["m0", "m1", "Head", "r1", "r2", "r5"]]);
  // The repeated header has room for one line of the merged cell.
  assert.deepEqual(pages(2, 0, 14), [["m0", "m1", "Head", "r1", "r2", "r3", "r4"], ["m0", "Head", "r5"]]);
  // The rows below the header part from it at a page break.
  assert.deepEqual(pages(2, 3, 15)[0], []);
  assert.deepEqual(pages(2, 3, 14), [["m0", "m1", "Head", "r1"], ["m0", "Head", "r2", "r3", "r4", "r5"]]);
  // The header is left off where the merged cell's text goes on.
  assert.deepEqual(pages(3, 3, 14), [["m0", "m1", "Head", "r1"], ["m2", "r2", "r3", "r4", "r5"]]);
  // The repeated text starts at the top of its cell, however the cell is aligned, where it is cut.
  const repeated = (valign: Cell["valign"], lines: number) => {
    const head = para("Head", { spacing: { ...PROPS.spacing, before_twips: 200 } });
    const joined = table([[{ ...cell(many(lines, "m"), 3), valign }, cell([head], 1, 1)], [cell("r1", 1, 1)], [cell("r2", 1, 1)], ["m", "r3"], ["m", "r4"], ["m", "r5"]], 1, [30, 30]);
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 14 };
    return lineAt(layout([joined], { settings })[1], "m0")!.y;
  };
  assert.equal(repeated("bottom", 2), repeated("top", 2));
  assert.equal(repeated("bottom", 1), repeated("top", 1) + 10);
});

test("in an older document, the top border of a merged header cell takes no room where the cell goes on below the repeated header", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 14 };
  const thick: Border = { style: "single", size_eighths: 48 };
  const second = (rowspan: number) => {
    const merged: Cell = { ...cell("m", rowspan), ownBorders: { top: thick } };
    const rows = [[merged, cell("Head", 1, 1)], ...["r1", "r2", "r3"].map((text, i) => (i + 1 < rowspan ? [cell(text, 1, 1)] : ["m", text]))];
    const [, page] = layout([...many(3), table(rows, 1, [30, 30])], { settings });
    return texts(page).filter((text) => text.startsWith("r")).map((text) => [text, lineAt(page, text)!.y]);
  };
  assert.deepEqual(second(4), second(1));
});

test("rows that a merged cell joins to the header split over pages where they are taller than one, as in Word", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const joined = table([[cell("m", 8), cell("r0", 1, 1)], ...["r1", "r2", "r3", "r4", "r5", "r6", "r7"].map((text) => [cell(text, 1, 1)])], 1, [30, 30]);
  const pages = (blocks: Block[]) => layout(blocks, { settings }).map((page) => texts(page).filter(Boolean));
  assert.deepEqual(pages([joined]), [["m", "r0", "r1", "r2", "r3", "r4"], ["r5", "r6", "r7"]]);
  // They start on a new page, also in a cell.
  assert.deepEqual(pages([...many(2), joined]), [["p0", "p1"], ["m", "r0", "r1", "r2", "r3", "r4"], ["r5", "r6", "r7"]]);
  assert.deepEqual(pages([...many(2), table([[cell([joined, para("")])]])]).map((page) => page.length), [2, 6, 3]);
});

test("a page break in rows joined by a merged cell leaves room only for the footnotes above it", () => {
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const rows = (at: number) => numbered(8).map((text, i) => {
    const own = i === at ? [para("", {}, { inlines: [{ kind: "text", text, style, source: { at: 0, atom: false }, note: "footnote:1" }] })] : text;
    return i ? [cell(own, 1, 1)] : [cell("m", 8), cell(own, 1, 1)];
  });
  const pages = (at: number) => layout([table(rows(at), 0, [30, 30])], { notes }).map((page) => texts(page).filter((text) => text.startsWith("r")).length);
  assert.deepEqual(pages(6), [5, 2, 1]);
  assert.deepEqual(pages(0), pages(1));
  assert.ok(pages(0)[0] < 5);
  // A row that fits only without its footnote splits.
  const late = [...numbered(3).map((text) => para(text)), para("", {}, { inlines: [{ kind: "text", text: "r3", style, source: { at: 0, atom: false }, note: "footnote:1" }] })];
  const split = layout([para("p0"), table([[cell(late)]])], { notes }).map((page) => texts(page).filter((text) => /^[pr]\d/.test(text)));
  assert.deepEqual(split[0], ["p0", "r0", "r1", "r2"]);
});

test("more room above a row with a footnote never moves the row's first line to the next page", () => {
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const thick: Border = { style: "double", size_eighths: 48 };
  const noted = para("", {}, { inlines: [{ kind: "text", text: "a1", style, source: { at: 0, atom: false }, note: "footnote:1" }] });
  const rows = [[{ ...cell([para("a0"), noted]), breakBorders: { bottom: thick } }], ["b0"]];
  const section = { ...SMALL, page_height: 120 / TWIP };
  const first = (room: number) => {
    const lead = para("lead", { spacing: { ...PROPS.spacing, line: (120 - room) * 20, line_rule: "exact" } });
    return texts(layout([lead, table(rows)], { notes, section })[0]).includes("a0");
  };
  const rooms = Array.from({ length: 50 }, (_, i) => 20 + i);
  const from = rooms.findIndex(first);
  assert.ok(from >= 0);
  assert.deepEqual(rooms.slice(from).filter((room) => !first(room)), []);
});

test("more room above rows joined by a merged cell with a footnote never puts fewer of their lines on the page", () => {
  const notes = new Map([["footnote:1", [para("note one")]], ["footnote:2", [para("note two")]]]);
  const noted = (text: string, note: string) => para("", {}, { inlines: [{ kind: "text", text, style, source: { at: 0, atom: false }, note }] });
  const merged = [noted("m0", "footnote:1"), para("m1"), noted("m2", "footnote:2"), para("m3"), para("m4")];
  const rows = [[cell(merged, 2), cell("a0", 1, 1)], [cell("b0", 1, 1)]];
  const section = { ...SMALL, page_height: 120 / TWIP };
  const kept = (room: number) => {
    const lead = para("lead", { spacing: { ...PROPS.spacing, line: (120 - room) * 20, line_rule: "exact" } });
    return texts(layout([lead, table(rows, 0, [30, 30])], { notes, section })[0]).filter((text) => /^[mab]\d/.test(text)).length;
  };
  const counts = Array.from({ length: 80 }, (_, i) => kept(12 + i));
  assert.deepEqual(counts.filter((count, i) => i && count < counts[i - 1]), []);
});

test("rows joined by a merged cell with a footnote split where the break's border is taller than the table's last", () => {
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const thick: Border = { style: "double", size_eighths: 48 };
  const noted = para("", {}, { inlines: [{ kind: "text", text: "b0", style, source: { at: 0, atom: false }, note: "footnote:1" }] });
  const rows = [[{ ...cell("m", 2), breakBorders: {} }, { ...cell("a0", 1, 1), breakBorders: { bottom: thick } }], [{ ...cell([noted], 1, 1), breakBorders: {} }]];
  const section = { ...SMALL, page_height: 120 / TWIP };
  const first = (room: number) => {
    const lead = para("lead", { spacing: { ...PROPS.spacing, line: (120 - room) * 20, line_rule: "exact" } });
    return texts(layout([lead, table(rows, 0, [30, 30])], { notes, section })[0]).filter((text) => /^[mab]\d?$/.test(text));
  };
  for (let room = 30; room < 60; room++) assert.deepEqual(first(room), ["m", "a0"], `room ${room}`);
});

test("a row with a footnote keeps a later cut that fits only in a narrow range of room", () => {
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const exact = (text: string, twips: number, note?: string) =>
    para("", { spacing: { ...PROPS.spacing, line: twips, line_rule: "exact" } }, { inlines: [{ kind: "text", text, style, source: { at: 0, atom: false }, note }] });
  const rows = [[cell([exact("l0", 300), exact("l1", 320)]), cell([exact("r0", 300), exact("r1", 321, "footnote:1")], 1, 1)]];
  const section = { ...SMALL, page_height: 120 / TWIP };
  const first = (room: number) => {
    const lead = para("lead", { spacing: { ...PROPS.spacing, line: (120 - room) * 20, line_rule: "exact" } });
    return texts(layout([lead, table(rows, 0, [30, 30])], { notes, section })[0]).filter((text) => /^[lr]\d/.test(text)).join(",");
  };
  for (let room = 31; room < 68; room++) assert.equal(first(room), "l0,l1,r0", `room ${room}`);
});

test("rows joined by a merged cell with a footnote break inside the last row rather than above it where both fit", () => {
  const notes = new Map([["footnote:1", many(4, "n")]]);
  const outer: Border = { style: "single", size_eighths: 8 };
  const inner: Border = { style: "single", size_eighths: 96 };
  const line = (text: string, points: number, note?: string) =>
    para("", { spacing: { ...PROPS.spacing, line: points * 20, line_rule: "exact" } }, { inlines: [{ kind: "text", text, style, source: { at: 0, atom: false }, note }] });
  const box = (blocks: Block[], column: number, top: Border, bottom: Border, rowspan = 1): Cell =>
    ({ ...cell(blocks, rowspan, column), borders: { top, bottom }, ownBorders: { top, bottom }, breakBorders: { top: outer, bottom: outer } });
  const merged: Cell = { ...box([line("m", 12)], 0, outer, outer, 2), margins: { top: 30, left: 0, bottom: 0, right: 0 }, middleBorders: { top: outer, bottom: outer } };
  const rows = [[merged, box([line("a0", 12)], 1, outer, inner)], [box([line("b0", 10), line("b1", 14, "footnote:1")], 1, inner, outer)]];
  const joined = table(rows, 0, [90, 90]);
  joined.rows[0].cantSplit = true;
  const section = { ...SMALL, page_height: 320 / TWIP };
  const lead = para("lead", { spacing: { ...PROPS.spacing, line: (320 - 1 - 120) * 20, line_rule: "exact" } });
  const [first] = layout([lead, joined], { notes, section, settings: { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 } });
  assert.deepEqual(texts(first).filter((text) => /^[mab]\d?$/.test(text)), ["m", "a0", "b0"]);
});

test("a row with a footnote splits where only a narrow range of room lets each cell start above the break", () => {
  const notes = new Map([["footnote:1", [para("note one"), para("note two")]]]);
  const exact = (text: string, twips: number, note?: string) =>
    para("", { spacing: { ...PROPS.spacing, line: twips, line_rule: "exact" } }, { inlines: [{ kind: "text", text, style, source: { at: 0, atom: false }, note }] });
  const rows = [[cell([exact("l0", 600)]), cell([exact("r0", 300), exact("r1", 301, "footnote:1")], 1, 1)]];
  const section = { ...SMALL, page_height: 120 / TWIP };
  const first = (room: number) => {
    const lead = para("lead", { spacing: { ...PROPS.spacing, line: (120 - room) * 20, line_rule: "exact" } });
    return texts(layout([lead, table(rows, 0, [30, 30])], { notes, section })[0]).filter((text) => /^[lr]\d/.test(text));
  };
  for (let room = 32; room <= 60; room++) assert.deepEqual(first(room), ["l0", "r0"], `room ${room}`);
});

test("a page break inside a merged cell gives it the borders of its middle rows, not those it starts and ends with", () => {
  const edge = (size_eighths: number): Border => ({ style: "single", size_eighths });
  const merged: Cell = { ...cell("m", 8), breakBorders: { top: edge(48), bottom: edge(48) }, middleBorders: { top: edge(8), bottom: edge(8), header: edge(16) } };
  const rows = [[merged, cell("r0", 1, 1)], ...["r1", "r2", "r3", "r4", "r5", "r6", "r7"].map((text) => [cell(text, 1, 1)])];
  const parts = (pages: Page[]) => pages.map((page) => page.fragments.find((f) => f.kind === "cell" && f.x < 15 && f.height > 12) as Extract<Page["fragments"][number], { kind: "cell" }>);
  const [first, second] = parts(layout([table(rows, 0, [30, 30])]));
  assert.deepEqual([first.borders.bottom, second.borders.top], [edge(8), edge(8)]);
  const [, below] = parts(layout([table([["Head", "Head"], ...rows], 1, [30, 30])]));
  assert.deepEqual(below.borders.top, edge(16));
});

test("text that goes on from the page before starts at the top of its cell, however it is aligned, as in Word", () => {
  for (const rowspan of [1, 2]) {
    const aligned: Cell = { ...cell(many(6, "a"), rowspan), valign: "bottom" };
    const rows = [[aligned, cell(many(9, "b"), 1, 1)], ...(rowspan > 1 ? [[cell("r", 1, 1)]] : [])];
    const [, second] = layout([table(rows, 0, [30, 30])]);
    assert.equal(lineAt(second, "a5")!.y, 0);
  }
});

test("a merged cell's border at one page's top takes no room below the header on the next", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const thick: Border = { style: "single", size_eighths: 48 };
  const top = (content: string | Block[], rowspan: number, column: number): Cell => ({ ...cell(content, rowspan, column), breakBorders: { top: thick } });
  const third = (rowspan: number) => {
    const first = rowspan > 1 ? [top("m", rowspan, 0)] : [];
    const rows = [["Head", "Head"], [...first, top(many(5, "t"), 1, 1)], ...["r1", "r2", "r3", "r4", "r5", "r6"].map((text) => [top(text, 1, 1)])];
    const [, , page] = layout([table(rows, 1, [30, 30])], { settings });
    return texts(page).filter((text) => text.startsWith("r")).map((text) => [text, lineAt(page, text)!.y]);
  };
  assert.deepEqual(third(7), third(1));
});

test("a table of header rows goes to the next page together, and only there splits one, in a document for the current Word", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const pages = (blocks: Block[]) => layout(blocks, { settings }).map((page) => texts(page).filter(Boolean));
  const heads = (lines: number[]) => table(lines.map((count, r) => [cell(many(count, `h${r}-`))]), lines.length);
  const nested = (inner: Table) => table([[cell([inner, para("")])]]);
  // A page holds five lines.
  for (const wrap of [(inner: Table) => inner, nested]) {
    assert.deepEqual(pages([...many(3), wrap(heads([1, 1, 1]))]), [["p0", "p1", "p2"], ["h0-0", "h1-0", "h2-0"]]);
    assert.deepEqual(pages([...many(3), wrap(heads([3]))]), [["p0", "p1", "p2"], ["h0-0", "h0-1", "h0-2"]]);
  }
  // Below a header row of its own table, one that does not fit moves whole, but not in a cell.
  assert.deepEqual(pages([heads([3, 3])]), [["h0-0", "h0-1", "h0-2"], ["h1-0", "h1-1", "h1-2"]]);
  assert.deepEqual(pages([nested(heads([3, 3]))]), [["h0-0", "h0-1", "h0-2", "h1-0", "h1-1"], ["h1-2"]]);
});

test("a nested row below its own header splits there if its minimum height fits, set not to or not, in a document for the current Word", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  const pages = (over: Partial<Row>) => {
    const inner = table([[cell(many(2, "h"))], [cell(many(5, "t"))]], 1);
    Object.assign(inner.rows[1], over);
    return layout([table([[cell([inner, para("")])]])], { settings }).map((page) => texts(page).filter(Boolean));
  };
  const split = [["h0", "h1", "t0", "t1", "t2"], ["t3", "t4"]];
  const whole = [["h0", "h1"], ["t0", "t1", "t2", "t3", "t4"]];
  // A page holds 60, and 36 of it is left below the header.
  assert.deepEqual(pages({ cantSplit: true }), split);
  assert.deepEqual(pages({ height: { rule: "at_least", value: 36 } }), split);
  assert.deepEqual(pages({ height: { rule: "at_least", value: 40 } }), whole);
  assert.deepEqual(pages({ height: { rule: "at_least", value: 40 }, cantSplit: true }), whole);
  // A row of a table in it splits too where it is all the row has.
  const deep = table([[cell(many(6, "t"))]]);
  deep.rows[0].cantSplit = true;
  const inner = table([["Head"], [cell([deep, para("")])]], 1);
  assert.deepEqual(layout([table([[cell([inner, para("")])]])], { settings }).map((page) => texts(page).filter(Boolean)), [["Head", "t0", "t1", "t2", "t3"], ["t4", "t5"]]);
});

test("header rows taller than a page are not repeated in a document for an older Word", () => {
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 14 };
  const pages = (lines: number) => layout([table([[cell(many(lines, "h"))], ["Head"], ...numbered(5).map((text) => [text])], 2)], { settings }).map(texts);
  // A page holds five lines.
  assert.deepEqual(pages(3)[1], ["h0", "h1", "h2", "Head", "r1"]);
  assert.deepEqual(pages(5), [["h0", "h1", "h2", "h3", "h4"], ["Head", "r0", "r1", "r2", "r3"], ["r4"]]);
});

test("a row with a minimum height that neither fits nor splits below a repeated header runs off the page in a document for an older Word", () => {
  const pages = (compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const rows = table([["Head"], ["r0"], [cell(many(6, "t"))], ["r1"]], 1);
    rows.rows[2].height = { rule: "at_least", value: 55 };
    return layout([rows], { settings }).map(texts);
  };
  assert.deepEqual(pages(14), [["Head", "r0"], ["Head", "t0", "t1", "t2", "t3", "t4", "t5"], ["Head", "r1"]]);
  assert.deepEqual(pages(15), [["Head", "r0"], ["t0", "t1", "t2", "t3", "t4"], ["t5"], ["Head", "r1"]]);
});

test("a nested row with room for its text but not its height ends at the page's foot, and what follows goes to the next page, as in Word", () => {
  const pages = (value: number, before: number, compatibility_mode: number, rule: "at_least" | "exact" = "at_least") => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const inner = table([["r0"], ["r1"]]);
    inner.rows[0].height = { rule, value };
    return layout([...many(before), table([[cell([inner, para("z")])]])], { settings });
  };
  // At the top of a page, the row is taller than the page.
  for (const mode of [14, 15]) {
    for (const rule of ["at_least", "exact"] as const) {
      const tall = pages(80, 0, mode, rule);
      assert.deepEqual(tall.map(texts), [["r0"], ["r1", "z"]]);
      assert.equal(boxes(tall[0])[0][3], 60);
    }
  }
  // Lower down, an older Word does it for the first row in a cell. A page holds 60, and 24 of it is left.
  assert.deepEqual(pages(30, 3, 14).map(texts), [["p0", "p1", "p2", "r0"], ["r1", "z"]]);
  assert.deepEqual(pages(30, 3, 15).map(texts), [["p0", "p1", "p2"], ["r0", "r1", "z"]]);
  // Where only an empty paragraph would follow, an older Word drew nothing more of the outer row, and the current one draws a part of it.
  const last = (compatibility_mode: number) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const inner = table([["r0"]]);
    inner.rows[0].height = { rule: "at_least", value: 80 };
    const outer = table([[cell([inner, para("")])], ["next"]]);
    outer.rows[0].height = { rule: "at_least", value: 30 };
    return lineAt(layout([outer], { settings })[1], "next")!.y;
  };
  assert.deepEqual([last(14), last(15)], [0, 30]);
});

test("a repeated header is left off a page where the row can neither fit nor start below it, in a document for the current Word", () => {
  const pages = (row: Cell | string, over: Partial<Row>, compatibility_mode = 15) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    const rows = table([["Head"], ["r0"], [row], ["r1"]], 1);
    Object.assign(rows.rows[2], over);
    return layout([rows], { settings }).map(texts);
  };
  // A page holds five lines, or 60. This row runs over three pages.
  const long = cell(many(12, "t"));
  assert.deepEqual(pages(long, { cantSplit: true }), [["Head", "r0"], ["t0", "t1", "t2", "t3", "t4"], ["t5", "t6", "t7", "t8", "t9"], ["Head", "t10", "t11", "r1"]]);
  assert.deepEqual(pages(long, {}), [["Head", "r0", "t0", "t1", "t2"], ["Head", "t3", "t4", "t5", "t6"], ["Head", "t7", "t8", "t9", "t10"], ["Head", "t11", "r1"]]);
  // A cell that has already ended does not keep the rest of the row from starting.
  const uneven = table([["Head", ""], [cell(many(12, "t")), cell("x", 1, 1)]], 1, [40, 20]);
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 15 };
  assert.deepEqual(layout([uneven], { settings }).map((page) => texts(page).filter((t) => t === "Head" || t.startsWith("t")).length), [5, 5, 5]);
  for (const rule of ["at_least", "exact"] as const) {
    assert.deepEqual(pages("t0", { height: { rule, value: 60 } }), [["Head", "r0"], ["t0"], ["Head", "r1"]]);
    assert.deepEqual(pages("t0", { height: { rule, value: 48 } }), [["Head", "r0"], ["Head", "t0"], ["Head", "r1"]]);
    assert.deepEqual(pages("t0", { height: { rule, value: 60 } }, 14), [["Head", "r0"], ["Head", "t0"], ["Head", "r1"]]);
  }
});

test("each part of a split row keeps its minimum height, as in Word", () => {
  const rows = table([[cell(many(4, "t"))], ["r1"]]);
  rows.rows[0].height = { rule: "at_least", value: 30 };
  const [first, second] = layout([...many(2), rows]);
  assert.deepEqual([texts(first), texts(second)], [["p0", "p1", "t0", "t1", "t2"], ["t3", "r1"]]);
  assert.deepEqual(boxes(second).map(([, y, , height]) => [y, height]), [[0, 30], [30, 12]]);
  // The first part takes no more than its page has left.
  const tall = table([[cell(many(7, "t"))]]);
  tall.rows[0].height = { rule: "at_least", value: 80 };
  assert.deepEqual(layout([tall]).map((page) => [texts(page).length, boxes(page)[0][3]]), [[5, 60], [2, 80]]);
});

test("a row that cannot split and is taller than a page splits in a document for the current Word, and goes in whole in older ones", { timeout: 2000 }, () => {
  const tall = (compatibility_mode: number, block: Block) => {
    const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode };
    return layout([block], { settings }).map((page) => texts(page).filter(Boolean));
  };
  const rows = table([["Head"], ["r0"], [cell(many(6, "t"))]], 1);
  rows.rows[2].cantSplit = true;
  assert.deepEqual(tall(14, rows), [["Head", "r0"], ["Head", "t0", "t1", "t2", "t3", "t4", "t5"]]);
  // Word then leaves the header off the page the row starts on, as it does where the row fits only without it.
  assert.deepEqual(tall(15, rows), [["Head", "r0"], ["t0", "t1", "t2", "t3", "t4"], ["Head", "t5"]]);
  const full = table([["Head"], ["r0"], [cell(many(5, "t"))], ["r1"]], 1);
  full.rows[2].cantSplit = true;
  assert.deepEqual(tall(15, full), [["Head", "r0"], ["t0", "t1", "t2", "t3", "t4"], ["Head", "r1"]]);
  // Nor does an older Word leave one cell of the row behind.
  const whole = table([[cell(many(6, "t"))]]);
  whole.rows[0].cantSplit = true;
  const beside = table([[cell([whole, para("")]), cell("b", 1, 1)]], 0, [40, 20]);
  assert.deepEqual(tall(14, beside).map((page) => page.length), [7]);
  const inner = table([["r0"], [cell(many(6, "t"))]]);
  inner.rows[1].cantSplit = true;
  assert.deepEqual(tall(15, table([[cell([inner, para("")])]])), [["r0"], ["t0", "t1", "t2", "t3", "t4"], ["t5"]]);
  // Once Word splits such a row, the rows of the tables in it split too, set not to or not.
  const outer = table([[cell([inner, para("")])]]);
  outer.rows[0].cantSplit = true;
  assert.deepEqual(tall(15, outer), [["r0", "t0", "t1", "t2", "t3"], ["t4", "t5"]]);
});

test("a float anchored in a table cell is drawn", () => {
  const float: Float = {
    width: 10,
    height: 10,
    image: {},
    placement: {
      kind: "anchor",
      horizontal: { relative_to: "column", align: "right" },
      vertical: { relative_to: "paragraph" },
      wrap: "none",
      behind: false,
      distance_emu: {},
    },
  };
  const holder = para("x", {}, { inlines: [...inlines("x"), { kind: "float", float, source: { at: 1, atom: true } }] });
  const [page] = layout([para("p0"), table([["a", cell([holder], 1, 1)]], 0, [20, 40])]);
  const image = page.fragments.find((f) => f.kind === "image");
  assert.deepEqual(image && [image.x, image.y], [50, 12]);
});

test("a cell's empty last paragraph after a table inside it takes no room, as in Word, and keeps its line", () => {
  const nested = (...after: Paragraph[]) => cell([table([["in"]]), ...after]);
  const [page] = layout([table([[nested(para(""))], ["next"]]), table([[nested(para(""), para("last"))]])]);
  assert.equal(lineAt(page, "next")!.y, 12);
  // The caret still has a line to sit on, with its baseline at the foot of the table, as Word draws a number there.
  assert.ok(page.fragments.some((f) => f.kind === "line" && f.y + f.line.ascent === 12 && f.paragraph.inlines.length === 0));
  // An empty paragraph that is not the cell's last keeps its room.
  assert.equal(lineAt(page, "last")!.y, 24 + 12 + 12);
});

test("an empty last paragraph after a table inside a cell takes no room with a number, and keeps its line with hidden text, as in Word", () => {
  const level = { format: "decimal", justification: "left", start: 1, suffix: "nothing", text: "%1." } as Level;
  const numbered = para("", {}, { marker: { text: "1.", style, level } });
  const [page] = layout([table([[cell([table([["in"]]), numbered])], ["next"]])]);
  const number = lineAt(page, "1.")!;
  assert.equal(number.y + number.line.ascent, 12);
  assert.equal(lineAt(page, "next")!.y, 12);
  // Hidden text lays nothing out, but it is content.
  const hidden = para("", {}, { inlines: [], size: 6 });
  const [other] = layout([table([[cell([table([["in"]]), hidden])], ["next"]])]);
  assert.equal(lineAt(other, "next")!.y, 24);
});

test("when a taller cell splits the row, an empty last paragraph after a table stays with that table", () => {
  const pages = layout([table([[cell([table([["in"]]), para("")]), cell(many(7, "b"), 1, 1)], ["next"]], 0, [30, 30])]);
  assert.deepEqual(pages.map(texts), [["in", "", "b0", "b1", "b2", "b3", "b4"], ["b5", "b6", "next"]]);
});

test("a nested table across a page break repeats the outer table's header rows, not its own, as Word does", () => {
  const inner = table([["ih"], ...Array.from({ length: 6 }, (_, i) => [`n${i}`])], 1);
  const pages = layout([table([["Head"], [cell([inner, para("")])]], 1)]);
  assert.deepEqual(pages.map(texts), [["Head", "ih", "n0", "n1", "n2"], ["Head", "n3", "n4", "n5", ""]]);
});

test("when a nested table splits, an empty last paragraph after it goes with its last row, however large its mark", () => {
  const inner = table(Array.from({ length: 6 }, (_, i) => [`n${i}`]));
  const tail = para("", {}, { mark: blocks.style({ font: "Test", size_half_points: 48 }) });
  const pages = layout([table([[cell([inner, tail])]])]);
  assert.deepEqual(pages.map(texts), [["n0", "n1", "n2", "n3", "n4"], ["n5", ""]]);
});

test("a row taller than the room left splits between lines", () => {
  const tall = "aaaaaaaaa bbbbbbbbb ccccccccc ddddddddd";
  const pages = layout([...many(3), table([[tall]])]);
  assert.deepEqual(pages.map(texts), [["p0", "p1", "p2", "aaaaaaaaa", "bbbbbbbbb"], ["ccccccccc", "ddddddddd"]]);
});

test("headers show page fields, with the total from a second pass", () => {
  // "9/9" with the page number and the page count as fields, as Word stores their last results.
  const header = para("", {}, {
    inlines: [
      { kind: "text", text: "9", style: { ...style, pageField: { field: "n1", number: "page" } }, source: { at: 0, atom: true } },
      { kind: "text", text: "/", style, source: { at: 1, atom: false } },
      { kind: "text", text: "9", style: { ...style, pageField: { field: "n2", number: "num_pages" } }, source: { at: 2, atom: true } },
    ],
    fields: true,
  });
  const section: Section = { ...SMALL, page_height: 84 / TWIP, headers: [{ kind: "default", relationship: "rId1", part: "h" }] };
  const pages = layout(many(10), { section, parts: new Map([["h", { key: null, blocks: [header] }]]) });
  assert.deepEqual(pages.map((p) => texts(p)[0]), ["1/2", "2/2"]);
});

test("each page field is drawn once, in its own format, and other results stay as stored", () => {
  const text = (text: string, at: number, pageField?: TextStyle["pageField"]): Inline => (
    { kind: "text", text, style: pageField ? { ...style, pageField } : style, source: { at, atom: !!pageField } }
  );
  const header = para("", {}, {
    inlines: [
      // Two fields with the same instruction, with a tab between them.
      text("9", 0, { field: "n1", number: "page" }),
      { kind: "tab", style, source: { at: 1, atom: false } },
      text("9", 2, { field: "n2", number: "page" }),
      text(" ", 3),
      // One result in two runs.
      text("x", 4, { field: "n3", number: "page", format: "lowerRoman" }),
      text("x", 5, { field: "n3", number: "page", format: "lowerRoman" }),
      text(" ", 6),
      // A locked field's result is ordinary text to a layout.
      text("42", 7),
    ],
    fields: true,
  });
  const section: Section = { ...SMALL, page_height: 84 / TWIP, headers: [{ kind: "default", relationship: "rId1", part: "h" }] };
  const pages = layout(many(10), { section, parts: new Map([["h", { key: null, blocks: [header] }]]) });
  // The header wraps onto a second line.
  assert.deepEqual(pages.map((p) => texts(p).slice(0, 2)), [["11 i", "42"], ["22 ii", "42"]]);
});

test("a title page shows the first-page header, and later pages the default one", () => {
  const section: Section = {
    ...SMALL,
    page_height: 84 / TWIP,
    title_page: true,
    headers: [
      { kind: "first", relationship: "rId1", part: "first" },
      { kind: "default", relationship: "rId2", part: "default" },
    ],
  };
  const parts = new Map([
    ["first", { key: null, blocks: [para("First")] }],
    ["default", { key: null, blocks: [para("Default")] }],
  ]);
  const pages = layout(many(10), { section, parts });
  assert.deepEqual(pages.map((p) => texts(p)[0]), ["First", "Default"]);
});

test("text flows down one column and then the next", () => {
  const section: Section = { ...SMALL, page_width: 130 / TWIP, columns: { count: 2, space_twips: 10 / TWIP } };
  const [page] = layout(many(8), { section });
  const x = page.fragments.flatMap((f) => (f.kind === "line" ? [f.x] : []));
  assert.deepEqual(x, [0, 0, 0, 0, 0, 70, 70, 70]);
});

/** An inline picture `height` points tall, at position `at` of its paragraph. */
const picture = (height: number, at = 0, extra: Partial<TextStyle> = {}): Inline => ({
  kind: "box",
  width: 20,
  height,
  image: {},
  style: { ...style, ...extra },
  source: { at, atom: true },
});

test("line spacing adds to a picture's line by the font's height, not the picture's, as Word does", () => {
  // The font's line is 12pt: 9.6 above the baseline and 2.4 below.
  const spaced = (line: number, content: Inline[]) => lines(para("", { spacing: { ...PROPS.spacing, line } }, { inlines: content }), 300)[0];
  const alone = [picture(40)];
  // A picture alone on its line is the line: the paragraph mark below the baseline adds nothing.
  assert.equal(spaced(240, alone).height, 40);
  assert.equal(spaced(276, alone).height, 40 + 0.15 * 12);
  assert.equal(spaced(480, alone).height, 40 + 12);
  assert.equal(spaced(192, alone).height, 40 - 0.2 * 12);
  // Among text, the picture sits on the baseline and the text's descent is below it.
  const among = [...inlines("a"), picture(40, 1)];
  assert.equal(spaced(240, among).height, 40 + 2.4);
  assert.equal(spaced(480, among).height, 40 + 2.4 + 12);
  // A picture shorter than the text changes nothing, and neither does any of this for text alone.
  assert.equal(spaced(480, [...inlines("a"), picture(5, 1)]).height, 24);
  assert.equal(spaced(480, inlines("a")).height, 24);
});

test("what a line holds sits where Word puts it under each line rule", () => {
  // The font's line is 12pt: 9.6 above the baseline and 2.4 below.
  const line = (spacing: Partial<EffectiveParagraph["spacing"]>, content: Inline[]) => {
    const { ascent, height } = lines(para("", { spacing: { ...PROPS.spacing, ...spacing } }, { inlines: content }), 300)[0];
    return [ascent, height].map((n) => Number(n.toFixed(6)));
  };
  const text = inlines("a");
  const alone = [picture(40)];
  // The room a multiple adds goes below, so the text and the picture stay at the top of the line.
  assert.deepEqual(line({ line: 480 }, text), [9.6, 24]);
  assert.deepEqual(line({ line: 276 }, text), [9.6, 13.8]);
  assert.deepEqual(line({ line: 480 }, alone), [40, 52]);
  assert.deepEqual(line({ line: 480 }, [...text, picture(40, 1)]), [40, 54.4]);
  // What a multiple below single removes comes off above and below the baseline as the font divides them.
  assert.deepEqual(line({ line: 120 }, text), [4.8, 6]);
  assert.deepEqual(line({ line: 192 }, text), [7.68, 9.6]);
  // A picture alone has nothing below it, so it stays at the line's foot.
  assert.deepEqual(line({ line: 192 }, alone), [37.6, 37.6]);
  // "At least" puts its room above.
  assert.deepEqual(line({ line: 800, line_rule: "at_least" }, text), [37.6, 40]);
  assert.deepEqual(line({ line: 1040, line_rule: "at_least" }, alone), [52, 52]);
  // "Exactly" puts the baseline at four fifths of the line's height, whatever the line holds.
  assert.deepEqual(line({ line: 800, line_rule: "exact" }, text), [32, 40]);
  assert.deepEqual(line({ line: 200, line_rule: "exact" }, text), [8, 10]);
  assert.deepEqual(line({ line: 800, line_rule: "exact" }, alone), [32, 40]);
  assert.deepEqual(line({ line: 800, line_rule: "exact" }, [...text, picture(20, 1)]), [32, 40]);
});

test("a picture shorter than the font's line, alone on its line, leaves the line as tall as the font's line, as in Word", () => {
  const alone = (height: number, spacing: Partial<EffectiveParagraph["spacing"]> = {}) =>
    lines(para("", { spacing: { ...PROPS.spacing, ...spacing } }, { inlines: [picture(height)] }), 300)[0];
  // Word's line is the font's 12pt line, until the picture is taller than that.
  assert.equal(alone(5).height, 12);
  assert.equal(alone(1).height, 12);
  assert.equal(alone(12).height, 12);
  assert.equal(alone(13).height, 13);
  assert.equal(alone(5, { line: 480 }).height, 12 + 12);
  // The picture sits at the foot of that line, with nothing below it.
  assert.deepEqual([alone(5).ascent, alone(5).descent], [12, 0]);
  // "At least" starts from the same natural height, and "exactly" sets the height whatever the line holds.
  assert.equal(alone(40, { line: 240, line_rule: "at_least" }).height, 40);
  assert.equal(alone(5, { line: 400, line_rule: "at_least" }).height, 20);
  assert.equal(alone(40, { line: 480, line_rule: "exact" }).height, 24);
});

test("a comment on a picture is beside the picture, on its page", () => {
  const section = { ...SMALL, page_width: 300 / TWIP, page_height: 60 / TWIP };
  const body = [
    para("one"),
    para("two"),
    para("three"),
    para("four"),
    para("five"),
    // A picture alone in its paragraph, with room above it, and a picture among text, each the whole of a comment's range.
    para("", { spacing: { ...PROPS.spacing, line: 1040, line_rule: "at_least" } }, { start: 30, inlines: [picture(40, 0, { comments: ["0"] })] }),
    para("", {}, { start: 40, inlines: [...inlines("see "), picture(20, 4, { comments: ["1"] }), { ...inlines(" there")[0], source: { at: 5, atom: false } }] }),
  ];
  const comments = new Map([
    ["0", { author: "Carol", blocks: [para("Crop this", {}, { start: null })] }],
    ["1", { author: "Dan", blocks: [para("And this", {}, { start: null })] }],
  ]);
  const pages = layout(body, { section });
  const m = markup(pages, comments, measurer, (run) => blocks.style(run));
  // Five lines of 12pt fill the first page. The first picture opens the second, and the next opens the third.
  assert.deepEqual(m.pages.map((list) => list.map((b) => b.comment)), [[], ["0"], ["1"]]);
  const [alone] = m.pages[1];
  const [among] = m.pages[2];
  assert.deepEqual([alone.top, alone.from, alone.to], [0, 30, 31]);
  // The balloon starts at the top of the line, as for text. "At least 52 points" puts 12pt above the picture, and the connector meets the picture, not that room.
  assert.deepEqual(alone.anchor, { x: 20, y: 12 });
  assert.deepEqual([among.top, among.from, among.to, among.anchor], [0, 44, 45, { x: 4 * 6 + 20, y: 0 }]);
  assert.deepEqual([...m.comments.keys()], ["0", "1"]);
});

test("balloons say what changes removed, moved and reformatted, and what comments say, in Word's words", () => {
  const text = (t: string, at: number, extra: Partial<typeof style> = {}): Inline => ({
    kind: "text",
    text: t,
    style: { ...style, ...extra },
    source: { at, atom: false },
  });
  const removed = (change: string, author: string, t: string | Inline[], at: number, move?: string): Inline => ({
    kind: "anchor",
    removed: { revision: { change, author, move }, inlines: typeof t === "string" ? inlines(t) : t },
    style,
    source: { at, atom: true },
  });
  const moveTo = { change: "moveTo", author: "Bob", move: "m" };
  const bold = { by: { author: "Alice" }, before: {}, after: { bold: true } };
  const body = [
    // Part of what moved was deleted later, inside the move: the balloon quotes it all.
    para("", {}, { start: 0, inlines: [text("a", 0), removed("moveFrom", "Bob", [...inlines("moved "), removed("del", "Bob", "here", 0)], 1, "m")] }),
    para("", {}, { start: 10, inlines: [text("b", 0), removed("del", "Alice", "gone", 1)] }),
    // A moved run is one atom: its pieces share the atom's one position. This one was made bold too.
    para("", {}, { start: 20, inlines: [{ ...text("moved here", 0, { revision: moveTo, formatted: bold }), source: { at: 0, atom: true } }] }),
    para("", {}, { start: 30, inlines: [text("x ", 0, { formatted: bold }), text("y", 2, { formatted: bold })] }),
    para("", {}, { start: 40, inlines: [text("see ", 0, { comments: ["0"] }), text("note", 4, { comments: ["0"] })] }),
    para("end", {}, { start: 50, markRevision: { change: "del", author: "Alice" } }),
  ];
  const comments = new Map([["0", { author: "Carol", blocks: [para("Nice", {}, { start: null })] }]]);
  const pages = layout(body, { section: { ...SMALL, page_width: 300 / TWIP, page_height: 600 / TWIP } });
  const m = markup(pages, comments, measurer, (run) => blocks.style(run));
  const words = (b: Balloon) => b.lines.map((l) => shown(l.line).trim());

  assert.deepEqual(m.pages[0].map(words), [
    ["Bob", "Moved down [1]: moved here"],
    ["Alice", "Deleted: gone"],
    ["Bob", "Moved (insertion) [1]"],
    ["Alice", "Formatted: Font: Bold"],
    ["Alice", "Formatted: Font: Bold"],
    ["Carol", "Nice"],
    ["Alice", "Deleted: ¶"],
  ]);
  const [alice, carol] = [authorColor("Alice"), authorColor("Carol")];
  assert.deepEqual([...m.colors], [["Bob", authorColor("Bob")], ["Alice", alice], ["Carol", carol]]);
  assert.deepEqual(m.pages[0].map((b) => b.color), [MOVE_COLOR, alice, MOVE_COLOR, alice, alice, carol, alice]);
  // Someone new, changing text before everyone else's, moves nobody's colour.
  const earlier = [para("", {}, { start: 60, inlines: [text("z", 0), removed("del", "Zed", "first", 1)] }), ...body];
  const withZed = markup(layout(earlier, { section: { ...SMALL, page_width: 300 / TWIP, page_height: 600 / TWIP } }), comments, measurer, (run) => blocks.style(run));
  for (const [author, color] of m.colors) assert.equal(withZed.colors.get(author), color);
  const [from, , to, , formatted, comment] = m.pages[0];
  assert.deepEqual([from.partner, to.partner], [20, 1]);
  assert.deepEqual([formatted.from, formatted.to], [30, 33]);
  // A comment's connector starts after the last text it covers.
  assert.deepEqual([comment.anchor, comment.from, comment.to], [{ x: 48, y: 48 }, 40, 48]);
  const tops = m.pages[0].map((b) => b.top);
  tops.slice(1).forEach((top, i) => assert.ok(top >= tops[i] + m.pages[0][i].height));
});

test("a reply is drawn in the balloon of the comment it answers, which offers to reply", () => {
  const covered = { ...style, comments: ["0", "1"] };
  const body = [para("", {}, { start: 0, inlines: [{ kind: "text", text: "see", style: covered, source: { at: 0, atom: false } }] })];
  const comments = new Map([
    ["0", { author: "Carol", blocks: [para("Nice", {}, { start: null })] }],
    ["1", { author: "Dan", parent: "0", blocks: [para("Agreed", {}, { start: null })] }],
  ]);
  const pages = layout(body, { section: { ...SMALL, page_height: 600 / TWIP } });
  const m = markup(pages, comments, measurer, (run) => blocks.style(run));
  assert.deepEqual(
    m.pages[0].map((b) => [b.comment, b.lines.map((l) => shown(l.line).trim())]),
    [["0", ["Carol", "Nice", "Dan", "Agreed"]]],
  );
  const [balloon] = m.pages[0];
  const last = balloon.lines.at(-1)!;
  assert.ok(balloon.height - (last.y + last.line.height) >= REPLY_HEIGHT, "room for the Reply button");
  assert.deepEqual([...m.comments.keys()], ["0", "1"]);
});

test("a move's arrows lead from each paragraph it took to where it went, and back", () => {
  const revision = (change: string) => ({ change, author: "Bob", move: "m" });
  const removed = (t: string): Inline => ({ kind: "anchor", removed: { revision: revision("moveFrom"), inlines: inlines(t) }, style, source: { at: 0, atom: true } });
  const moved = { kind: "text" as const, text: "one two", style: { ...style, revision: revision("moveTo") }, source: { at: 0, atom: true } };
  const body = [para("", {}, { start: 0, inlines: [removed("one")] }), para("", {}, { start: 5, inlines: [removed("two")] }), para("", {}, { start: 10, inlines: [moved] })];
  const pages = layout(body, { section: { ...SMALL, page_height: 600 / TWIP } });
  const balloons = markup(pages, new Map(), measurer, (run) => blocks.style(run)).pages[0];
  assert.deepEqual(balloons.map((b) => b.partner), [10, 10, 0]);
});

test("balloons sit level with their lines, and a crowd of them is centred on where they want to be", () => {
  assert.deepEqual(place([{ top: 10, height: 5 }, { top: 40, height: 5 }], 100, 0), [10, 40]);
  // Both want to be 5 above where they can be together: they split the difference.
  assert.deepEqual(place([{ top: 10, height: 10 }, { top: 12, height: 10 }], 100, 0), [6, 16]);
  // A run pushed into the one above it joins it, and the whole run is centred again.
  assert.deepEqual(place([{ top: 0, height: 10 }, { top: 10, height: 10 }, { top: 12, height: 10 }], 100, 0), [0, 10, 20]);
  assert.deepEqual(place([{ top: 95, height: 10 }], 100, 0), [90]);
  // What cannot fit on the page runs off its bottom, not its top.
  assert.deepEqual(place([{ top: 0, height: 60 }, { top: 0, height: 60 }], 100, 0), [0, 60]);
});

test("a formatting change is described as Word describes it", () => {
  assert.equal(describe({}, { bold: true }), "Font: Bold");
  assert.equal(describe({ italic: true, size_half_points: 22 }, { size_half_points: 24 }), "Font: 12 pt, Not Italic");
  assert.equal(describe({}, { underline: "single", color: "FF0000" }), "Font: Underline, Font color: #FF0000");
});

/** A small seeded generator, so a failing run repeats. */
function random(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

test("a layout started again from the last one equals a layout in full, edit after edit", () => {
  const notes = new Map([
    ["footnote:1", [para("note one")]],
    ["footnote:2", [para("note two"), para("more")]],
    ["footnote:3", [para("note three")]],
  ]);
  const numbered = para("", {}, {
    inlines: [
      { kind: "text", text: "9", style: { ...style, pageField: { field: "n1", number: "page" } }, source: { at: 0, atom: true } },
      { kind: "text", text: "/", style, source: { at: 1, atom: false } },
      { kind: "text", text: "9", style: { ...style, pageField: { field: "n2", number: "num_pages" } }, source: { at: 2, atom: true } },
    ],
    fields: true,
  });
  const parts = new Map([["h", { key: null, blocks: [numbered] }]]);
  const section: Section = { ...SMALL, page_height: 120 / TWIP, headers: [{ kind: "default", relationship: "rId1", part: "h" }] };
  const columns: Section = { ...section, start: "continuous", columns: { count: 2, space_twips: 0 } };
  const restart: Section = { ...section, page_numbers: { start: 1 } };
  const settings = { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 12 };
  for (let seed = 1; seed <= 100; seed++) {
    const rand = random(seed);
    const pick = (n: number) => Math.floor(rand() * n);
    const block = (): Block => {
      if (rand() < 0.08) return table([["Head"], ...Array.from({ length: 1 + pick(4) }, (_, i) => [`r${i} ${"w".repeat(pick(12))}`])], pick(2));
      const words = Array.from({ length: 1 + pick(8) }, () => "x".repeat(1 + pick(6))).join(" ");
      const props = {
        keep_next: rand() < 0.2,
        keep_lines: rand() < 0.1,
        widow_control: rand() < 0.5,
        page_break_before: rand() < 0.03,
        spacing: { ...PROPS.spacing, before_twips: pick(3) * 60, after_twips: pick(3) * 60 },
      };
      const r = rand();
      if (r < 0.04) return para("", props, { section: columns });
      if (r < 0.06) return para("", props, { section: restart });
      if (r < 0.16) {
        const note = `footnote:${1 + pick(3)}`;
        return para("", props, { inlines: [{ kind: "text", text: words, style, source: { at: 0, atom: false }, note }] });
      }
      return para(words, props);
    };
    const input = (blocks: Block[]): LayoutInput => ({
      body: { key: null, blocks },
      section,
      parts: seed % 2 ? parts : new Map(),
      notes,
      comments: new Map(),
      settings,
    });
    let body = Array.from({ length: 20 + pick(60) }, block);
    const incremental = new Paginator(measurer);
    incremental.layout(input(body));
    for (let step = 0; step < 40; step++) {
      body = body.slice();
      const at = pick(body.length + 1);
      const r = rand();
      if (r < 0.4 && body.length) body.splice(Math.min(at, body.length - 1), 1, block());
      else if (r < 0.7 || body.length < 2) body.splice(at, 0, ...Array.from({ length: 1 + pick(3) }, block));
      else body.splice(Math.min(at, body.length - 1), 1 + pick(3));
      assert.deepEqual(incremental.layout(input(body)), new Paginator(measurer).layout(input(body)), `seed ${seed}, step ${step}`);
    }
  }
});

test("an edit that keeps its paragraph's lines leaves the other pages as they were", () => {
  const fixed = { section: SMALL, parts: new Map(), notes: new Map(), comments: new Map(), settings: { default_tab_stop_twips: 720, even_and_odd_headers: false, update_fields: false, compatibility_mode: 12 } };
  const paginator = new Paginator(measurer);
  const body = many(200);
  const before = paginator.layout({ body: { key: null, blocks: body }, ...fixed });
  const edited = body.slice();
  edited[52] = para("q52");
  const after = paginator.layout({ body: { key: null, blocks: edited }, ...fixed });
  assert.equal(after.length, 40);
  assert.deepEqual(texts(after[10]), ["p50", "p51", "q52", "p53", "p54"]);
  assert.deepEqual(after.flatMap((page, i) => (page === before[i] ? [] : [i])), [10]);
});

test("an edited story keeps the blocks an edit left alone, at their new positions", () => {
  const info = { effective: PROPS, mark: { font: "Test", size_half_points: 24 } };
  let id = 0;
  const p = (text: string) => schema.nodes.paragraph.create({ id: `p${id++}`, info }, text ? schema.text(text) : null);
  const inspection = { stories: [{ type: "story", story: "body", id: "body", part: "document.xml" }], settings: {} } as unknown as Inspection;
  const rand = random(7);
  const pick = (n: number) => Math.floor(rand() * n);
  let doc: PMNode = schema.nodes.doc.create(null, Array.from({ length: 30 }, (_, i) => p(`paragraph ${i}`)));
  const editing = new Blocks((family) => family);
  const read = () => editing.layout(inspection, () => doc).body.blocks;
  let last = read();
  for (let step = 0; step < 200; step++) {
    const children: PMNode[] = [];
    doc.forEach((child) => children.push(child));
    const at = pick(children.length);
    const r = rand();
    if (r < 0.5) children[at] = p(`${children[at].textContent}${"x".repeat(1 + pick(5))}`);
    else if (r < 0.75 || children.length < 3) children.splice(at, 0, p("new ".repeat(pick(3))));
    else children.splice(at, 1 + pick(2));
    const kept = new Set(children);
    doc = schema.nodes.doc.create(null, children);
    const blocks = read();
    assert.deepEqual(blocks, new Blocks((family) => family).fromDoc(doc), `step ${step}`);
    // Each node the edit kept keeps its block object.
    const before = new Map(last.map((b) => [(b as Paragraph).key, b]));
    for (const b of blocks) if (kept.has((b as Paragraph).key as PMNode) && before.has(b.key)) assert.equal(b, before.get(b.key));
    last = blocks;
  }
});

test("hidden run content takes no page space and the next visible text keeps its caret offsets", () => {
  const effective = { font: "Test", size_half_points: 24 };
  const hidden = { type: "run", id: "n2", effective: { ...effective, hidden: true }, children: [
    { type: "text", id: "n3", support: "editable", text: "secret" },
    { type: "break", id: "n4", break_type: "page" },
    { type: "drawing", id: "n5", width_emu: 12700, height_emu: 12700 },
  ] };
  const visible = { type: "run", id: "n6", effective, children: [{ type: "text", id: "n7", support: "editable", text: "OK" }] };
  // In the input view the run takes eight positions, or one when held inside a field.
  for (const [first, offset] of [[hidden, 8], [{ type: "field", id: "n8", children: [hidden] }, 1]] as const) {
    const paragraph = { type: "paragraph", id: "n1", effective: PROPS, mark: effective, children: [first, visible] };
    const doc = buildDoc({ type: "story", id: "n0", children: [paragraph] } as unknown as InspectNode);
    const body = blocks.fromDoc(doc);
    const pages = layout(body);
    assert.deepEqual(pages.map(texts), [["OK"]]);
    const line = lines(body[0] as Paragraph, 60)[0];
    assert.ok(line.pieces.every(p => p.inline?.kind !== "box"));
    assert.equal(offsetAt(line, 6, measurer).offset, offset + 1);
  }
});

test("an insertion an edit made is text to edit, drawn as inserted, and a deletion or a document's own insertion is whole", () => {
  const effective = { font: "Test", size_half_points: 24 };
  const run = (id: string, child: object) => ({ type: "run", id, support: "editable", effective, children: [child] });
  const made = { support: "editable", author: "Alice", date: "2026-11-16T09:30:00Z" };
  const story = {
    type: "story",
    id: "n0",
    children: [
      {
        type: "paragraph",
        id: "n1",
        effective: PROPS,
        mark: effective,
        children: [
          run("n2", { type: "text", id: "n3", support: "editable", text: "kept " }),
          { type: "revision", id: "n4", change: "ins", ...made, children: [run("n5", { type: "text", id: "n6", support: "editable", text: "typed" })] },
          { type: "revision", id: "n7", change: "del", ...made, children: [run("n8", { type: "deleted_text", id: "n9", text: "gone" })] },
          { type: "revision", id: "n10", change: "ins", support: "read_only", author: "Bob", children: [run("n11", { type: "text", id: "n12", text: "base" })] },
        ],
      },
    ],
  } as unknown as InspectNode;
  const doc = buildDoc(story);
  const children: PMNode[] = [];
  doc.child(0).forEach((child) => children.push(child));
  assert.deepEqual(children.map(leafOf), ["n3", "n6", undefined, undefined]);
  assert.deepEqual(children.map((c) => c.text ?? c.attrs.id), ["kept ", "typed", "n7", "n10"]);
  assert.deepEqual({ ...insertionOf(children[1]) }, { id: "n4", author: "Alice", date: "2026-11-16T09:30:00Z" });
  assert.equal(insertionOf(children[0]), undefined);

  const [paragraph] = new Blocks((family) => family).fromDoc(doc) as Paragraph[];
  const typed = paragraph.inlines.find((i) => i.kind === "text" && i.text === "typed");
  assert.deepEqual(typed?.kind === "text" && typed.style.revision, { change: "ins", author: "Alice", date: "2026-11-16T09:30:00Z" });
  const anchor = paragraph.inlines.find((i) => i.kind === "anchor");
  assert.equal(anchor?.kind === "anchor" && anchor.removed.revision.change, "del");
});

test("a read-only wrapped merge start draws both rows without a typing position", () => {
  const paragraph = {
    type: "paragraph", id: "p", effective: PROPS, mark: {},
    children: [{ type: "run", id: "run", effective: {}, children: [{ type: "text", id: "text", support: "read_only", text: "Locked" }] }],
  };
  const cell = { type: "cell", id: "head", grid_span: 1, margins_twips: { left: 0, right: 0, top: 0, bottom: 0 }, children: [paragraph] };
  const wrapper = { type: "content_control", id: "wrap", support: "read_only", control: { type: "rich_text" }, children: [cell] };
  const table = {
    type: "table", id: "table", grid: [2000], cells: { head: { column: 0, rows: 2 }, tail: { column: 0, rows: 0 } },
    children: [{ type: "row", id: "first", children: [wrapper] }, { type: "row", id: "second", children: [{ ...cell, id: "tail" }] }],
  };
  const doc = buildDoc({ children: [table] } as unknown as InspectNode);
  const [layout] = blocks.fromDoc(doc) as Table[];
  assert.deepEqual(layout.rows.map(row => row.cells.map(c => [c.column, c.rowspan])), [[[0, 2]], []]);
  const [locked] = layout.rows[0].cells[0].blocks as Paragraph[];
  assert.equal(locked.start, null);
  assert.equal(locked.inlines.map(i => i.kind === "text" && i.text).join(""), "Locked");
});
