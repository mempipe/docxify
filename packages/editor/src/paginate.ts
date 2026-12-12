// Pages: the body flows down columns and across pages, each page with its
// header, footer and footnotes, as Word lays a document out.
//
// A paragraph's lines are cached by its content's identity and width, so only
// changed paragraphs break again. Placement starts again where the last
// layout placed the first changed block, and stops once a later unchanged
// block would be placed where it was: the pages from there on are the last
// layout's. A change to a header, a footer, a note or a section break lays
// the document out in full.
//
// Word's keep rules move content that has already been placed, so placement
// takes checkpoints and goes back to one when a rule needs it.

import {
  type Block,
  type Cell,
  EMU,
  type Float,
  type Image,
  type LayoutInput,
  type Paragraph,
  type Row,
  type Table,
  TWIP,
} from "./blocks.ts";
import { borderWidth } from "./borders.ts";
import { type Fields, type Line, LineBreaker } from "./lines.ts";
import type { Measurer } from "./measure.ts";
import { formatNumber } from "./numbering.ts";
import type { Border, Edges, NodeId, Section, StoryRef } from "./types.ts";

/** Something drawn on a page. Lengths are points from the page's top left. */
export type Fragment =
  | {
      kind: "line";
      story: NodeId | null;
      paragraph: Paragraph;
      line: Line;
      x: number;
      y: number;
      /** The line takes no room, so what follows it is laid over it. */
      roomless?: true;
    }
  | { kind: "cell"; readOnly?: boolean; x: number; y: number; width: number; height: number; borders: Edges<Border>; shading?: string }
  | { kind: "rule"; x: number; y: number; width: number }
  | { kind: "image"; x: number; y: number; width: number; height: number; image: Image; behind: boolean };

export interface Page {
  index: number;
  /** The number the page shows, which a section can restart. */
  number: number;
  /** How its section writes page numbers, as `w:pgNumType` names the format. */
  format?: string;
  width: number;
  height: number;
  margins: { top: number; right: number; bottom: number; left: number };
  fragments: Fragment[];
}

/** Content laid out without page breaks: a cell's, a header's or a note's. */
interface Stacked {
  items: Item[];
  /** Each item's foot. */
  feet: number[];
  width: number;
  /** The room after the last item. */
  after: number;
  fragments: Fragment[];
  height: number;
  notes: string[];
  /** Floats anchored in the content, each with the area it is positioned in. */
  floats: Placed[];
}

interface Placed {
  float: Float;
  x: number;
  y: number;
  width: number;
}

/**
 * A line or a group of table rows in stacked content, `gap` below the one
 * before it. The content may be cut across pages between two, and `held` of
 * the gap, which the first asks for, then stays with it.
 */
type Item = { gap: number; held: number } & (
  | { kind: "line"; fragment: Extract<Fragment, { kind: "line" }>; floats: Float[] }
  /** `first` in its table, or in the part of it here. `keep` marks header rows that stay with the row after them. */
  | { kind: "rows"; group: Group; first: boolean; keep: boolean }
);

interface GroupCell {
  cell: Cell;
  row: number;
  rows: number;
  x: number;
  width: number;
  stack: Stacked;
  /** The borders drawn around it here. */
  borders: Edges<Border>;
  /** The top and bottom borders that keep its content clear here. */
  clear: Edges<Border>;
  valign: Cell["valign"];
  /** The ends where a page break cut it between its rows. */
  cut: { top?: boolean; bottom?: boolean };
}

/** One row, or rows joined by vertically merged cells. */
interface Group {
  /** Each row's stated height. An exact one is less the border above the row. */
  rules: Row["height"][];
  heights: number[];
  /** The room borders take above each row, then below the last. `height` leaves out the first, which the row before shares. */
  bands: number[];
  /** The room in each row's height above and below its cells' content. */
  pads: { above: number; below: number }[];
  cells: GroupCell[];
  height: number;
  /** How many of its first rows repeat as header rows. */
  header: number;
  /** Which rows are set not to split across pages. */
  cantSplit: boolean[];
  notes: string[];
}

/** What sets aside the conditions a row is divided on. */
interface Break {
  /** Nothing is above the first row but header rows, so it can only be divided or run off the page. */
  fresh?: boolean;
  /** Word is dividing a row set not to split, and with it any such row of a table inside it. */
  forced?: boolean;
  /** The first row's minimum height does not count. */
  free?: boolean;
  /** Nothing fits otherwise, so a line may stay alone, and the space after a paragraph need not fit. */
  loose?: boolean;
}

/** The part of a column a line may use beside floats, from the column's left edge. */
interface Room {
  left: number;
  right: number;
}

interface Exclusion {
  left: number;
  right: number;
  top: number;
  bottom: number;
  wrap: string;
}

interface Sheet {
  page: Page;
  section: number;
  /** It is the first page of its section. */
  first: boolean;
  bodyTop: number;
  bodyBottom: number;
  notes: { key: string; stack: Stacked }[];
  noteHeight: number;
  exclusions: Exclusion[];
}

/** Columns across the page from `top` down. A continuous section break starts a new band. */
interface Band {
  top: number;
  left: number;
  count: number;
  width: number;
  space: number;
  deepest: number;
}

/**
 * How the current column began, while nothing is in it yet: after a natural
 * break, where Word drops the next paragraph's space before, or a forced one.
 */
type Top = "soft" | "hard" | null;

interface Checkpoint {
  index: number;
  sheets: number;
  fragments: number;
  notes: number;
  noteHeight: number;
  exclusions: number;
  column: number;
  y: number;
  band: Band;
  top: Top;
}

/** Where placement stood before a body block, as the block was last placed. */
interface Mark extends Checkpoint {
  section: number;
  /** How many blocks back the run of keep-with-next paragraphs before it began; 0 outside one. */
  chain: number;
}

/** A layout, kept to start the next one from. */
interface Laid {
  input: LayoutInput;
  sections: Resolved[];
  sheets: Sheet[];
  marks: Mark[];
  totalsShown: boolean;
}

/** How a layout starts again from the last one. */
interface Resume {
  laid: Laid;
  /** The first body block placed again. */
  from: number;
  /** From this block on, the blocks and the one before each are the last layout's. */
  meet: number;
  /** How many more blocks the body has than the last layout's. */
  delta: number;
}

interface Resolved {
  section: Section;
  /** Its blocks: the body's from `from` up to `to`. */
  from: number;
  to: number;
  refs: Record<"headers" | "footers", Partial<Record<StoryRef["kind"], string>>>;
}

const SLACK = 0.01;
/** The footnote separator: a short rule in a line of its own. */
const SEPARATOR = { height: 12, width: 144 };
/** Narrower room beside a float than this, and a line goes below the float instead. */
const NARROWEST = 36;

/**
 * The space between two blocks: the larger of one's space after and the
 * other's before, as ISO/IEC 29500-1 17.3.1.33 has it, and not their sum.
 * Contextual spacing drops a paragraph's own space next to one in its style.
 */
function spacing(previous: Block | null, next: Block | null): number {
  const before = next?.kind === "paragraph" && !contextual(next, previous) ? next.props.spacing.before_twips : 0;
  return Math.max(spaceAfter(previous, next), before * TWIP);
}

const contextual = (p: Paragraph, other: Block | null) => p.props.contextual_spacing && other?.kind === "paragraph" && other.style === p.style;

/** The part of the space between two blocks that the first asks for. */
const spaceAfter = (previous: Block | null, next: Block | null) =>
  previous?.kind === "paragraph" && !contextual(previous, next) ? previous.props.spacing.after_twips * TWIP : 0;

const floating = new WeakMap<object, Float[]>();

/** A paragraph's anchored floats, found once per content. */
function floatsOf(p: Paragraph): Float[] {
  let floats = floating.get(p.key);
  if (!floats) floating.set(p.key, (floats = p.inlines.flatMap((i) => (i.kind === "float" ? [i.float] : []))));
  return floats;
}

/**
 * Where a cell's content starts from its left edge, and how much narrower than
 * the cell it is. Word compares the two margins together with the borders'
 * halves inside the cell together, so an uneven cell's content can reach its
 * right border. It also starts the content clear of the cell's own left border
 * alone, so a border only the cell before states can lie under it.
 */
function insets({ margins, borders, ownBorders }: Cell) {
  return {
    left: Math.max(margins.left, borderWidth(ownBorders.left) / 2),
    both: Math.max(margins.left + margins.right, (borderWidth(borders.left) + borderWidth(borders.right)) / 2),
  };
}

const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);

/** A group with the room above and below its rows' content, and its heights, worked out from its cells and borders. */
function measured(group: Omit<Group, "pads" | "heights" | "height" | "notes">): Group {
  const { rules, bands, cells } = group;
  // Word gives all of a row's cells one top and one bottom margin. The top is the most that any one cell's border and
  // margin take together. The bottom is found the same way, less the row's widest border, which is in the band below.
  // Both count the borders a cell states itself, not a neighbour's drawn there.
  // A cell merged down has its margins in each row it covers.
  const pads = rules.map(() => ({ above: 0, below: 0 }));
  const feet = rules.map(() => 0);
  for (const { cell, row, rows, clear } of cells) {
    const last = row + rows - 1;
    for (let r = row; r <= last; r++) {
      const foot = r === last ? borderWidth(clear.bottom) : 0;
      pads[r].above = Math.max(pads[r].above, (r === row ? borderWidth(clear.top) : 0) + cell.margins.top);
      pads[r].below = Math.max(pads[r].below, foot + cell.margins.bottom);
      feet[r] = Math.max(feet[r], foot);
    }
  }
  for (const [r, pad] of pads.entries()) {
    pad.above = Math.max(0, pad.above - bands[r]);
    pad.below -= feet[r];
  }
  const content = rules.map(() => 0);
  for (const { row, rows, stack } of cells) if (rows === 1) content[row] = Math.max(content[row], stack.height);
  const heights = rules.map((rule, r) => {
    const { above, below } = pads[r];
    // An exact height holds the top margin but not the bottom one, and a minimum height neither.
    if (rule?.rule === "exact") return Math.max(above, rule.value) + below;
    return above + Math.max(content[r], rule?.value ?? 0) + below;
  });
  // A merged cell taller than the rows it spans makes the last of them taller.
  for (const c of cells) {
    if (c.rows === 1) continue;
    const last = c.row + c.rows - 1;
    const have = across({ heights, bands, pads }, c);
    if (c.stack.height > have && rules[last]?.rule !== "exact") heights[last] += c.stack.height - have;
  }
  return { ...group, pads, heights, height: sum(heights) + sum(bands.slice(1)), notes: cells.flatMap((c) => c.stack.notes) };
}

/** The room a cell's content has in the rows it covers. */
function across({ heights, bands, pads }: Pick<Group, "heights" | "bands" | "pads">, { row, rows }: GroupCell): number {
  const last = row + rows - 1;
  return sum(heights.slice(row, last + 1)) + sum(bands.slice(row + 1, last + 1)) - pads[row].above - pads[last].below;
}

/** A group as it is when a page break comes above or below it. */
function atBreak(group: Group, side: "top" | "bottom"): Group {
  const edge = side === "top" ? 0 : group.bands.length - 1;
  let band = 0;
  const cells = group.cells.map((c) => {
    if ((side === "top" ? c.row : c.row + c.rows) !== edge) return c;
    const border = { [side]: (c.cut[side] ? c.cell.middleBorders : c.cell.breakBorders)?.[side] };
    band = Math.max(band, borderWidth(border[side]));
    return { ...c, borders: { ...c.borders, ...border }, clear: { ...c.clear, ...border } };
  });
  return measured({ ...group, cells, bands: group.bands.with(edge, band) });
}

/**
 * A repeated header and the group below it, which are not neighbours in the
 * table. Word draws the stronger border where they meet, in the room the group
 * has below the row it follows in the table.
 */
function underHeader(header: Group, group: Group): [Group, Group] {
  const end = header.bands.length - 1;
  const below = group.cells.filter((c) => c.row === 0);
  const cells = header.cells.map((c) => {
    if (c.row + c.rows !== end) return c;
    // The cells below settle the border with this one, but where one reaches past it or none covers it.
    const within = below.filter((b) => b.x >= c.x - SLACK && b.x + b.width <= c.x + c.width + SLACK);
    const covered = sum(within.map((b) => b.width)) >= c.width - SLACK;
    return { ...c, borders: { ...c.borders, bottom: covered ? undefined : c.cell.ownBorders.bottom } };
  });
  return [
    measured({ ...header, cells, bands: header.bands.with(end, group.bands[0]) }),
    { ...group, cells: group.cells.map((c) => (c.row === 0 ? { ...c, borders: { ...c.borders, top: c.cut.top ? c.cell.middleBorders?.header : c.cell.headerBorder } } : c)) },
  ];
}

/**
 * A row with the room below a repeated header that Word gave it before Word
 * 2013: the wider of the borders the two state. A merged cell that goes on
 * from the page before states none there.
 */
function meeting(header: Group, group: Group): Group {
  const cells = group.cells.map((c) => (c.row === 0 ? { ...c, clear: { ...c.clear, top: c.cut.top ? undefined : c.cell.ownBorders.top } } : c));
  const borders = [
    ...header.cells.filter((c) => c.row + c.rows === header.rules.length).map((c) => c.clear.bottom),
    ...cells.filter((c) => c.row === 0).map((c) => c.clear.top),
  ];
  return measured({ ...group, cells, bands: group.bands.with(0, Math.max(...borders.map(borderWidth))) });
}

/** Whether a break above item `i` leaves one line of a paragraph alone where its widow control keeps two together. */
function lone(items: Item[], i: number): boolean {
  const [last, next] = [items[i - 1], items.at(i)];
  if (last.kind !== "line" || next?.kind !== "line") return false;
  const { paragraph } = last.fragment;
  if (next.fragment.paragraph !== paragraph || !paragraph.props.widow_control) return false;
  const before = i > 1 ? items[i - 2] : undefined;
  return before?.kind !== "line" || before.fragment.paragraph !== paragraph || next.fragment.line.end === "paragraph";
}

/** How many header rows start a table. */
const headersIn = (rows: { header: boolean | number }[]) => {
  const body = rows.findIndex((row) => !row.header);
  return body < 0 ? rows.length : body;
};

const EMPTY: Stacked = { items: [], feet: [], width: 0, after: 0, fragments: [], height: 0, notes: [], floats: [] };

/** The first `end` rows of a group. Cells that reach row `from` are cut short there and left empty. */
function clipped(group: Group, end: number, from: number): Group {
  const cells = group.cells
    .filter((c) => c.row < end)
    .map((c) => (c.row + c.rows > from ? { ...c, rows: end - c.row, stack: EMPTY, cut: { ...c.cut, bottom: c.row + c.rows > end } } : c));
  return measured({ ...group, header: Math.min(group.header, end), rules: group.rules.slice(0, end), cantSplit: group.cantSplit.slice(0, end), bands: group.bands.slice(0, end + 1), cells });
}

/** The first `end` rows of a group above a page break. */
const upper = (group: Group, end: number, from: number) => atBreak(clipped(group, end, from), "bottom");

/** A group's rows from `row` on, with what is left of the cells that a page break cut. */
function lower(group: Group, row: number, left: Map<GroupCell, Stacked>): Group {
  const cells = group.cells
    .filter((c) => c.row + c.rows > row)
    .map((c) => {
      const stack = left.get(c) ?? c.stack;
      // Text that goes on from the page before starts at the top.
      const part = { ...c, stack, valign: stack === c.stack ? c.valign : ("top" as const) };
      if (c.row >= row) return { ...part, row: c.row - row };
      // It states no border here, and an earlier page break may have given it one.
      return { ...part, row: 0, rows: c.row + c.rows - row, cut: { ...c.cut, top: true }, borders: { ...c.borders, top: undefined }, clear: { ...c.clear, top: undefined } };
    });
  return measured({ ...group, header: Math.max(0, group.header - row), rules: group.rules.slice(row), cantSplit: group.cantSplit.slice(row), bands: group.bands.slice(row), cells });
}

/** A row above a page break, with its stated height cut to the `room` its page has for it. */
function shortened(group: Group, room: number): Group {
  const upper = atBreak(group, "bottom");
  const [rule, ...others] = upper.rules;
  if (!rule || others.length) return upper;
  const fit = Math.max(0, room - upper.bands[1] - upper.pads[0].above - upper.pads[0].below);
  return measured({ ...upper, rules: [{ ...rule, value: Math.min(rule.value, fit) }] });
}

const shift = (fragment: Fragment, x: number, y: number): Fragment => ({ ...fragment, x: fragment.x + x, y: fragment.y + y });

const sameBand = (a: Band, b: Band) =>
  a.top === b.top && a.left === b.left && a.count === b.count && a.width === b.width && a.space === b.space && a.deepest === b.deepest;

const sameExclusion = (a: Exclusion, b: Exclusion) =>
  a.left === b.left && a.right === b.right && a.top === b.top && a.bottom === b.bottom && a.wrap === b.wrap;

/** Header and footer stories that are the same, block for block. */
function sameParts(a: Map<string, { blocks: Block[] }>, b: Map<string, { blocks: Block[] }>) {
  if (a.size !== b.size) return false;
  for (const [part, story] of a) if (b.get(part)?.blocks !== story.blocks) return false;
  return true;
}

/** Where an anchored float sits along one axis of the area it is positioned in. */
function along(axis: { offset_emu?: number; align?: string }, [start, end]: number[], size: number) {
  switch (axis.align) {
    case "center":
      return (start + end - size) / 2;
    case "right":
    case "bottom":
    case "outside":
      return end - size;
    case "left":
    case "top":
    case "inside":
      return start;
  }
  return start + (axis.offset_emu ?? 0) * EMU;
}

export class Paginator {
  private readonly measurer: Measurer;
  private cache = new WeakMap<object, { width: number; lines: Line[] }>();
  /** The last layout's page counts, which NUMPAGES and SECTIONPAGES show. */
  private totals = { pages: 0, sections: [] as number[] };
  private totalsShown = false;

  private input!: LayoutInput;
  private sections: Resolved[] = [];
  private current = 0;
  private defaultTab = 36;
  private sheets: Sheet[] = [];
  private band!: Band;
  private column = 0;
  private y = 0;
  private top: Top = "hard";
  /** Where the run of keep-with-next paragraphs before the current block began. */
  private chain: Checkpoint | null = null;
  private notes = new Map<string, Stacked>();
  private marks: Mark[] = [];
  private laid: Laid | null = null;
  private resume: Resume | null = null;
  /** The sheet where placement met the last layout, or -1. */
  private met = -1;

  constructor(measurer: Measurer) {
    this.measurer = measurer;
  }

  layout(input: LayoutInput): Page[] {
    const before = this.totals;
    const sections = this.resolve(input);
    let pages = this.pass(input, sections, this.resumable(input, sections));
    const changed = before.pages !== this.totals.pages || before.sections.join() !== this.totals.sections.join();
    if (this.totalsShown && changed) pages = this.pass(input, sections, null);
    return pages;
  }

  /**
   * Where this layout can start again from the last one: at the first body
   * block that changed, or the run of keep-with-next paragraphs it ends. Null
   * when anything else that places blocks changed.
   */
  private resumable(input: LayoutInput, sections: Resolved[]): Resume | null {
    const laid = this.laid;
    if (!laid) return null;
    const last = laid.input;
    if (input.body.key !== last.body.key || input.section !== last.section || input.notes !== last.notes) return null;
    if (input.settings !== last.settings || !sameParts(input.parts, last.parts)) return null;
    const before = last.body.blocks;
    const after = input.body.blocks;
    if (!before.length) return null;
    const n = Math.min(before.length, after.length);
    let head = 0;
    while (head < n && before[head] === after[head]) head++;
    let tail = 0;
    while (tail < n - head && before[before.length - 1 - tail] === after[after.length - 1 - tail]) tail++;
    const delta = after.length - before.length;

    // Section breaks stay where they were, outside the blocks that changed.
    if (sections.length !== laid.sections.length) return null;
    for (let k = 0; k < sections.length; k++) {
      const was = laid.sections[k];
      if (sections[k].section !== was.section) return null;
      if (was.to <= head ? sections[k].to !== was.to : was.to < before.length - tail || sections[k].to !== was.to + delta) return null;
    }

    let from = Math.min(head, before.length - 1);
    from -= laid.marks[from].chain;
    return { laid, from, meet: after.length - tail + 1, delta };
  }

  private pass(input: LayoutInput, sections: Resolved[], resume: Resume | null): Page[] {
    this.input = input;
    this.defaultTab = input.settings.default_tab_stop_twips * TWIP || 36;
    this.chain = null;
    this.sections = sections;
    this.resume = resume;
    this.met = -1;
    const blocks = input.body.blocks;
    let first = 0;
    let fresh = 0;
    if (resume) {
      const mark = resume.laid.marks[resume.from];
      this.restoreFrom(resume.laid, mark);
      this.totalsShown = resume.laid.totalsShown;
      this.marks = resume.laid.marks.slice(0, resume.from);
      first = mark.section;
      fresh = mark.sheets - 1;
    } else {
      this.sheets = [];
      this.notes = new Map();
      this.marks = [];
      this.totalsShown = false;
    }

    for (let index = first; index < sections.length; index++) {
      const { section, from, to } = sections[index];
      this.current = index;
      if (resume && index === first) {
        if (this.flow(blocks, input.body.key, from, resume.from, to, true)) break;
        continue;
      }
      this.start(section, index === 0);
      if (this.flow(blocks, input.body.key, from, from, to, true)) break;
    }
    const met = this.met >= 0;
    if (!met) {
      this.marks.length = blocks.length;
      const endnotes = [...input.notes].filter(([key]) => key.startsWith("endnote:")).flatMap(([, blocks]) => blocks);
      if (endnotes.length) {
        if (this.y + SEPARATOR.height > this.bottom() && this.top === null) this.nextColumn("soft");
        this.rule(this.sheet(), this.columnX(), this.y);
        this.y += SEPARATOR.height;
        this.top = null;
        this.flow(endnotes, null, 0, 0, endnotes.length, false);
      }
    }
    // A sheet taken from the last layout has its footnotes already.
    for (let k = fresh; k < (met ? this.met : this.sheets.length); k++) this.footnotes(this.sheets[k]);

    const counts = sections.map(() => 0);
    for (const sheet of this.sheets) counts[sheet.section]++;
    this.totals = { pages: this.sheets.length, sections: counts };
    this.laid = { input, sections, sheets: this.sheets, marks: this.marks, totalsShown: this.totalsShown };
    this.resume = null;
    return this.sheets.map((sheet) => sheet.page);
  }

  /** Placement as it stood at a mark of the last layout. Its sheet is copied, so the last layout's stays whole. */
  private restoreFrom(laid: Laid, mark: Mark) {
    this.sheets = laid.sheets.slice(0, mark.sheets - 1);
    const was = laid.sheets[mark.sheets - 1];
    this.sheets.push({
      ...was,
      page: { ...was.page, fragments: was.page.fragments.slice(0, mark.fragments) },
      notes: was.notes.slice(0, mark.notes),
      noteHeight: mark.noteHeight,
      exclusions: was.exclusions.slice(0, mark.exclusions),
    });
    this.current = mark.section;
    this.column = mark.column;
    this.y = mark.y;
    this.band = mark.band;
    this.top = mark.top;
  }

  /** Where placement stands before body block `index`. */
  private mark(index: number): Mark {
    const sheet = this.sheet();
    return {
      index,
      sheets: this.sheets.length,
      fragments: sheet.page.fragments.length,
      notes: sheet.notes.length,
      noteHeight: sheet.noteHeight,
      exclusions: sheet.exclusions.length,
      column: this.column,
      y: this.y,
      band: this.band,
      top: this.top,
      section: this.current,
      chain: this.chain ? index - this.chain.index : 0,
    };
  }

  /**
   * Whether placement stands before body block `index` where the last layout
   * placed it. Then everything after is placed as it was, so the rest of the
   * pages are taken from the last layout.
   */
  private meet(index: number): boolean {
    const { laid, delta } = this.resume!;
    const mark = laid.marks[index - delta];
    const sheet = this.sheet();
    if (!mark || mark.chain || this.chain || mark.section !== this.current || mark.sheets !== this.sheets.length) return false;
    if (mark.column !== this.column || mark.y !== this.y || mark.top !== this.top || !sameBand(mark.band, this.band)) return false;
    if (mark.noteHeight !== sheet.noteHeight || mark.notes !== sheet.notes.length || mark.exclusions !== sheet.exclusions.length) return false;
    const was = laid.sheets[mark.sheets - 1];
    if (was.first !== sheet.first || was.page.number !== sheet.page.number) return false;
    if (was.bodyTop !== sheet.bodyTop || was.bodyBottom !== sheet.bodyBottom) return false;
    for (let k = 0; k < mark.notes; k++) if (was.notes[k].key !== sheet.notes[k].key) return false;
    for (let k = 0; k < mark.exclusions; k++) if (!sameExclusion(was.exclusions[k], sheet.exclusions[k])) return false;

    const moved = sheet.page.fragments.length - mark.fragments;
    for (let k = mark.fragments; k < was.page.fragments.length; k++) sheet.page.fragments.push(was.page.fragments[k]);
    for (let k = mark.notes; k < was.notes.length; k++) sheet.notes.push(was.notes[k]);
    for (let k = mark.exclusions; k < was.exclusions.length; k++) sheet.exclusions.push(was.exclusions[k]);
    sheet.noteHeight = was.noteHeight;
    this.met = this.sheets.length - 1;
    for (let k = this.sheets.length; k < laid.sheets.length; k++) this.sheets.push(laid.sheets[k]);

    // The marks on this sheet count its fragments, which now start from this layout's.
    this.marks.length = index;
    let k = index - delta;
    for (; k < laid.marks.length && laid.marks[k].sheets === mark.sheets; k++) {
      const m = laid.marks[k];
      this.marks.push(moved ? { ...m, fragments: m.fragments + moved } : m);
    }
    this.marks = this.marks.concat(laid.marks.slice(k));
    return true;
  }

  /** Splits the body into its sections, each with the headers and footers it has or inherits. */
  private resolve(input: LayoutInput): Resolved[] {
    const out: Resolved[] = [];
    let from = 0;
    const close = (section: Section, to: number) => {
      const before = out.at(-1)?.refs ?? { headers: {}, footers: {} };
      const refs = { headers: { ...before.headers }, footers: { ...before.footers } };
      for (const ref of section.headers ?? []) if (ref.part) refs.headers[ref.kind] = ref.part;
      for (const ref of section.footers ?? []) if (ref.part) refs.footers[ref.kind] = ref.part;
      out.push({ section, from, to, refs });
      from = to;
    };
    const blocks = input.body.blocks;
    for (let i = 0; i < blocks.length; i++) {
      const block = blocks[i];
      if (block.kind === "paragraph" && block.section) close(block.section, i + 1);
    }
    if (from < blocks.length || !out.length) close(input.section, blocks.length);
    return out;
  }

  private sheet() {
    return this.sheets.at(-1)!;
  }

  private columnX() {
    return this.band.left + this.column * (this.band.width + this.band.space);
  }

  private bottom() {
    const sheet = this.sheet();
    return sheet.bodyBottom - sheet.noteHeight;
  }

  private bandFor(page: Page, top: number): Band {
    const columns = this.sections[this.current].section.columns;
    const count = Math.max(1, columns?.count ?? 1);
    const space = (columns?.space_twips ?? 720) * TWIP;
    const text = page.width - page.margins.left - page.margins.right;
    return { top, left: page.margins.left, count, width: (text - (count - 1) * space) / count, space, deepest: top };
  }

  /** Starts a section the way its break says: on a new page, an odd or even one, a new column, or below what is there. */
  private start(section: Section, first: boolean) {
    if (first) return this.newPage(true);
    switch (section.start) {
      case "continuous": {
        const top = Math.max(this.band.deepest, this.y);
        this.band = this.bandFor(this.sheet().page, top);
        this.column = 0;
        this.y = top;
        this.top = "hard";
        return;
      }
      case "nextColumn":
        return this.nextColumn("hard");
      case "oddPage":
      case "evenPage": {
        const number = section.page_numbers?.start ?? this.sheet().page.number + 1;
        if (number % 2 !== (section.start === "oddPage" ? 1 : 0)) this.newPage(false);
        return this.newPage(true);
      }
    }
    this.newPage(true);
  }

  private newPage(first = false) {
    const { section } = this.sections[this.current];
    const twips = (value: number | undefined, fallback: number) => (value ?? fallback) * TWIP;
    const m = section.margins ?? {};
    const width = twips(section.page_width, 12240);
    const height = twips(section.page_height, 15840);
    const margins = {
      top: Math.abs(twips(m.top, 1440)),
      right: twips(m.right, 1440),
      bottom: Math.abs(twips(m.bottom, 1440)),
      left: twips(m.left, 1440),
    };
    const previous = this.sheets.at(-1)?.page.number ?? 0;
    const number = (first ? section.page_numbers?.start : undefined) ?? previous + 1;
    const format = section.page_numbers?.format;
    const page: Page = { index: this.sheets.length, number, format, width, height, margins, fragments: [] };
    const sheet: Sheet = {
      page,
      section: this.current,
      first,
      bodyTop: margins.top,
      bodyBottom: height - margins.bottom,
      notes: [],
      noteHeight: 0,
      exclusions: [],
    };
    this.sheets.push(sheet);

    // A header or footer taller than its margin pushes the body away; a negative margin keeps it fixed.
    const text = width - margins.left - margins.right;
    const header = this.storyFor(sheet, "headers");
    if (header) {
      const at = twips(m.header, 720);
      const stack = this.stack(header.blocks, header.key, text, this.fields(sheet));
      this.put(sheet, stack, margins.left, at);
      if ((m.top ?? 0) >= 0) sheet.bodyTop = Math.max(sheet.bodyTop, at + stack.height);
    }
    const footer = this.storyFor(sheet, "footers");
    if (footer) {
      const stack = this.stack(footer.blocks, footer.key, text, this.fields(sheet));
      const at = height - twips(m.footer, 720) - stack.height;
      this.put(sheet, stack, margins.left, at);
      if ((m.bottom ?? 0) >= 0) sheet.bodyBottom = Math.min(sheet.bodyBottom, at);
    }
    this.band = this.bandFor(page, sheet.bodyTop);
    this.column = 0;
    this.y = sheet.bodyTop;
    this.top = "hard";
  }

  /** The header or footer a page shows: its section's first-page or even-page one where those apply. */
  private storyFor(sheet: Sheet, which: "headers" | "footers") {
    const { section, refs } = this.sections[sheet.section];
    let kind: StoryRef["kind"] = "default";
    if (sheet.first && section.title_page) kind = "first";
    else if (this.input.settings.even_and_odd_headers && sheet.page.number % 2 === 0) kind = "even";
    const part = refs[which][kind];
    return part ? this.input.parts.get(part) : undefined;
  }

  /** What the page fields show on a page. The totals come from the last layout and are checked after this one. */
  private fields(sheet: Sheet): Fields {
    return ({ number, format }) => {
      if (number === "page") return formatNumber(sheet.page.number, format ?? this.sections[sheet.section].section.page_numbers?.format);
      this.totalsShown = true;
      const total = number === "num_pages" ? this.totals.pages : (this.totals.sections[sheet.section] ?? 0);
      return format ? formatNumber(total, format) : String(total);
    };
  }

  private nextColumn(top: Exclude<Top, null>) {
    // A band is never changed in place, so checkpoints share it.
    this.band = { ...this.band, deepest: Math.max(this.band.deepest, this.y) };
    if (this.column + 1 < this.band.count) {
      this.column++;
      this.y = this.band.top;
    } else {
      this.newPage();
    }
    this.top = top;
  }

  /** Where placement stands, in a new checkpoint or written into `into`. */
  private checkpoint(index: number, into?: Checkpoint): Checkpoint {
    const sheet = this.sheet();
    const at = into ?? ({} as Checkpoint);
    at.index = index;
    at.sheets = this.sheets.length;
    at.fragments = sheet.page.fragments.length;
    at.notes = sheet.notes.length;
    at.noteHeight = sheet.noteHeight;
    at.exclusions = sheet.exclusions.length;
    at.column = this.column;
    at.y = this.y;
    at.band = this.band;
    at.top = this.top;
    return at;
  }

  private restore(at: Checkpoint) {
    this.sheets.length = at.sheets;
    const sheet = this.sheet();
    sheet.page.fragments.length = at.fragments;
    sheet.notes.length = at.notes;
    sheet.noteHeight = at.noteHeight;
    sheet.exclusions.length = at.exclusions;
    this.column = at.column;
    this.y = at.y;
    this.band = at.band;
    this.top = at.top;
    this.chain = null;
  }

  /**
   * Lays blocks into the body's columns and pages: from `from` up to `to`, in
   * a run that begins at `first`. For the body it marks where each block
   * starts, and returns true when it met the last layout.
   */
  private flow(blocks: Block[], story: NodeId | null, first: number, from: number, to: number, body: boolean): boolean {
    // A block placed again after a keep rule moved it keeps the mark from before
    // the move: a changed block starts from there, where it may now fit.
    for (let i = from, again = false; i < to; ) {
      if (body) {
        if (this.resume && i >= this.resume.meet && this.meet(i)) return true;
        if (!again) this.marks[i] = this.mark(i);
      }
      const block = blocks[i];
      const previous = i > first ? blocks[i - 1] : null;
      const keep = block.kind === "paragraph" && block.props.keep_next;
      const at = keep && !this.chain ? this.checkpoint(i) : null;
      const back = block.kind === "paragraph" ? this.paragraph(block, i, story, previous) : this.table(block, story, previous);
      if (back !== null) {
        i = back;
        again = true;
        continue;
      }
      this.chain = keep ? (this.chain ?? at) : null;
      i++;
      again = false;
    }
    return false;
  }

  /**
   * When the block after a run of keep-with-next paragraphs does not fit, the
   * run moves to the next column with it, unless the run already starts one.
   * Returns the block to continue from.
   */
  private keepChain(): number | null {
    const chain = this.chain;
    if (!chain || chain.top !== null || chain.sheets !== this.sheets.length || chain.column !== this.column) return null;
    this.restore(chain);
    this.nextColumn("soft");
    return chain.index;
  }

  /** Places a paragraph's lines, keeping them together as its keep rules say. Returns where to continue when it moved. */
  private paragraph(p: Paragraph, index: number, story: NodeId | null, previous: Block | null): number | null {
    if (p.props.page_break_before && !(this.column === 0 && this.top !== null)) this.newPage();
    const start = this.checkpoint(index);
    if (this.top !== "soft") this.y += spacing(previous, p);
    for (const float of floatsOf(p)) this.anchor(this.sheet(), float, this.y, this.columnX(), this.band.width);
    const source = this.source(p);
    const metrics = this.measurer.metrics(p.mark.font);
    const next = () => source(this.besideFloats(metrics.ascent + metrics.descent));

    // The line placed last, and where placement stood before it, for a
    // widowed last line to take along. One checkpoint is reused for every line.
    let last: Line | null = null;
    const before = { ...start };
    let placed = 0;
    let here = 0;
    for (let line = next(); line; ) {
      if (this.top === null && !this.fits(line.height, line.notes)) {
        const startedHere = here === placed && start.top === null;
        if (here === 0) {
          const back = this.keepChain();
          if (back !== null) return back;
          // Starting again at the next column drops the space before and puts its floats there.
          this.restore(start);
          this.nextColumn("soft");
          return index;
        }
        const widow = p.props.widow_control && line.end === "paragraph";
        if (startedHere && (p.props.keep_lines || (p.props.widow_control && here === 1) || (widow && here === 2))) {
          this.restore(start);
          this.nextColumn("soft");
          return index;
        }
        if (widow && here >= 2) {
          // The paragraph's last line takes the line before it along.
          this.restore(before);
          this.nextColumn("soft");
          this.place(last!, story, p);
          here = 1;
          continue;
        }
        this.nextColumn("soft");
        here = 0;
        continue;
      }
      last = line;
      this.checkpoint(index, before);
      this.place(line, story, p);
      placed++;
      here++;
      if (line.end === "page") {
        this.newPage();
        here = 0;
      } else if (line.end === "column") {
        this.nextColumn("hard");
        here = 0;
      }
      line = next();
    }
    return null;
  }

  /**
   * A paragraph's lines in the body, each given the room floats leave it.
   * They come from the cache unless a float on the page can narrow them or
   * the paragraph shows a page field.
   */
  private source(p: Paragraph): (room: Room | undefined) => Line | null {
    const sheet = this.sheet();
    const width = this.band.width;
    const fields = p.fields ? this.fields(sheet) : undefined;
    if (!sheet.exclusions.length) {
      const lines = this.lines(p, width, fields);
      let k = 0;
      return () => lines[k++] ?? null;
    }
    const breaker = new LineBreaker(p, this.measurer, this.defaultTab, fields);
    return (room) => breaker.next(width, room);
  }

  private lines(p: Paragraph, width: number, fields?: Fields): Line[] {
    const live = p.fields && fields;
    const cached = live ? undefined : this.cache.get(p.key);
    if (cached?.width === width) return cached.lines;
    const breaker = new LineBreaker(p, this.measurer, this.defaultTab, fields);
    const lines: Line[] = [];
    for (let line = breaker.next(width); line; line = breaker.next(width)) lines.push(line);
    if (!live) this.cache.set(p.key, { width, lines });
    return lines;
  }

  /**
   * Moves below the floats the next line cannot share a line with, and
   * returns the part of the column it may use beside the others.
   */
  private besideFloats(height: number): Room | undefined {
    const x = this.columnX();
    const width = this.band.width;
    for (;;) {
      let left = 0;
      let right = width;
      let below = -Infinity;
      for (const ex of this.sheet().exclusions) {
        if (ex.bottom <= this.y || ex.top >= this.y + height || ex.right <= x || ex.left >= x + width) continue;
        below = Math.max(below, ex.bottom);
        if (ex.wrap === "top_and_bottom") {
          left = right;
          break;
        }
        // The text takes the wider side.
        if (ex.left - x >= x + width - ex.right) right = Math.min(right, ex.left - x);
        else left = Math.max(left, ex.right - x);
      }
      if (right - left >= NARROWEST || below === -Infinity) {
        return left > 0 || right < width ? { left, right } : undefined;
      }
      this.y = below;
    }
  }

  private fits(height: number, notes: string[]) {
    return this.y + height + this.noteGrowth(notes) <= this.bottom() + SLACK;
  }

  private place(line: Line, story: NodeId | null, paragraph: Paragraph) {
    this.sheet().page.fragments.push({ kind: "line", story, paragraph, line, x: this.columnX(), y: this.y });
    this.addNotes(line.notes);
    this.y += line.height;
    this.top = null;
  }

  /** Places a table row by row, splitting rows across pages where they allow it and repeating header rows. */
  private table(table: Table, story: NodeId | null, previous: Block | null): number | null {
    if (this.top !== "soft") this.y += spacing(previous, table);
    // A row's lines are broken before it is placed, when its page is not yet
    // known, so page fields in a body table keep the result Word stored.
    const groups = this.groups(table, story, this.band.width, undefined);
    const headers = groups.slice(0, headersIn(groups)).map((group) => this.heading(group));
    /** The cells of the last header rows, which can reach into the rows below them. */
    const joined = new Set(headers.at(-1)?.cells.map((c) => c.cell));
    /** Nothing but repeated header rows is in the column yet, so a row too tall for it goes in anyway. */
    let fresh = this.top !== null;
    /** The next rows start the table or its part in a new column, so they need room for the border above them. */
    let first = true;
    /** The last rows that fit, not yet drawn: their bottom border depends on whether the next ones follow in this column. */
    let held = null as Group | null;
    const hold = (group: Group | null) => {
      if (held) {
        if (first) this.y += held.bands[0];
        first = false;
        this.putGroup(held);
      }
      held = group;
    };
    /** A group's height with a break below it, unless it ends the table. A break may follow any other, so the border the rows would have there has to fit. */
    const closed = (g: number, group: Group) => (g < groups.length - 1 ? atBreak(group, "bottom") : group).height;
    /** Moves to the next column, and returns the group as it is at its top. */
    const nextColumn = (g: number, group: Group): Group => {
      if (held) held = atBreak(held, "bottom");
      hold(null);
      this.nextColumn("soft");
      first = true;
      fresh = true;
      // Text of a cell merged from the header into the rows below it goes on without the header.
      if (!headers.length || group.header || group.cells.some((c) => joined.has(c.cell) && c.stack.items.length)) return atBreak(group, "top");
      const head = headers.at(-1)!;
      const [header, below] = underHeader(head, this.modern() ? group : meeting(head, group));
      const above = [...headers.slice(0, -1), header];
      const left = this.bottom() - this.y - above[0].bands[0] - sum(above.map((h) => h.height));
      const notes = above.flatMap((h) => h.notes);
      const stuck = closed(g, below) > left - this.noteGrowth([...notes, ...below.notes]) + SLACK && !this.splitAboveNotes(below, left, notes);
      // Word 2013 and later leave the header off where the row can neither fit nor start below it. Before, Word left
      // off only a header taller than the page, and let such a row run off the page.
      if (this.modern() ? stuck : left < -SLACK) return atBreak(group, "top");
      for (const header of above) hold(header);
      return stuck ? { ...below, cantSplit: below.cantSplit.with(0, true) } : below;
    };
    for (let g = 0; g < groups.length; g++) {
      let group = groups[g];
      for (;;) {
        const above = held;
        const used = (first ? (above ?? group).bands[0] : 0) + (above?.height ?? 0);
        const room = this.bottom() - this.y - used;
        const notes = above?.notes ?? [];
        // Word 2013 and later keep the header rows together, with the first line below them.
        const together = !!headers.length && g === 0 && !fresh && this.modern();
        const body = together ? groups.at(headers.length) : undefined;
        const spare = room - sum(headers.map((h) => h.height));
        const heads = headers.flatMap((h) => h.notes);
        const alone = together && (body
          ? closed(headers.length, body) > spare - this.noteGrowth([...heads, ...body.notes]) + SLACK && !this.splitAboveNotes(body, spare, heads)
          : spare - this.noteGrowth(heads) < -SLACK);
        const fits = !alone && closed(g, group) <= room - this.noteGrowth([...notes, ...group.notes]) + SLACK;
        const parts = alone || fits ? null : (this.splitAboveNotes(group, room, notes, { fresh }) ?? (fresh ? this.split(group, room - this.noteGrowth([...notes, ...group.notes]), { fresh, loose: true }) : null));
        if (fits || (fresh && !parts)) {
          hold(group);
          fresh = false;
          break;
        }
        if (parts) {
          hold(parts[0]);
          if (!parts[1]) {
            fresh = false;
            break;
          }
          group = parts[1];
        } else if (g === 0) {
          const back = this.keepChain();
          if (back !== null) return back;
        }
        group = nextColumn(g, group);
      }
    }
    hold(null);
    return null;
  }

  private putGroup(group: Group) {
    const sheet = this.sheet();
    const { fragments, floats } = this.emit(group, this.columnX(), this.y);
    sheet.page.fragments.push(...fragments);
    for (const f of floats) this.anchor(sheet, f.float, f.y, f.x, f.width);
    this.addNotes(group.notes);
    this.y += group.height;
    this.top = null;
  }

  /**
   * Where each row of a table starts, in a column with `spare` points beside it.
   *
   * Word 2013 puts a table's outer border inside the column. Before it, Word
   * lined up the text instead: the first row's with the table's indent, or
   * each row's end past the column by its first cell's margin. A document asks
   * for either by its compatibility mode. A table in a cell is never lined up
   * by its text.
   */
  private lefts(table: Table, spare: number, nested: boolean): number[] {
    const first = table.rows[0]?.cells ?? [];
    const older = !this.modern();
    const every = (left: number) => table.rows.map(() => left);
    const half = (side: "left" | "right") => borderWidth((side === "left" ? first[0] : first.at(-1))?.borders[side]) / 2;
    if (table.alignment === "center") return every((older ? spare : spare + half("left") - half("right")) / 2);
    if (table.alignment === "right") {
      if (!older) return every(spare - half("right"));
      return nested ? every(spare) : table.rows.map((row) => spare + (row.cells[0]?.margins.left ?? 0));
    }
    if (nested || !older) return every((table.indent ?? 0) + half("left"));
    // Without an indent to line up with, the table is not moved.
    if (table.indent === undefined) return every(0);
    return every(table.indent - Math.max(first[0]?.margins.left ?? 0, half("left")));
  }

  /** A table's rows, with every cell laid out at its width from the table grid. */
  private groups(table: Table, story: NodeId | null, width: number, fields: Fields | undefined, nested = false): Group[] {
    let grid = table.grid;
    if (!grid.some((w) => w > 0)) {
      // Without a grid, the cells share the width equally.
      const columns = Math.max(1, ...table.rows.map((r) => r.cells.reduce((end, cell) => Math.max(end, cell.column + cell.span), r.gridBefore)));
      grid = Array.from({ length: columns }, () => width / columns);
    }
    const offsets = [0];
    for (const w of grid) offsets.push(offsets.at(-1)! + w);
    const at = (column: number) => offsets[Math.min(column, offsets.length - 1)];
    const total = at(grid.length);
    const lefts = this.lefts(table, width - total, nested);

    const rows = table.rows.map((row, r) => {
      return row.cells.map((cell) => {
        const column = cell.column;
        const x = lefts[r] + at(column);
        const cellWidth = at(column + cell.span) - at(column);
        const spanned = Math.min(Math.max(1, cell.rowspan), table.rows.length - r);
        const stack = this.stack(cell.blocks, story, cellWidth - insets(cell).both, fields, true);
        return { cell, row: r, rows: spanned, x, width: cellWidth, stack, borders: cell.borders, clear: cell.ownBorders, valign: cell.valign, cut: {} };
      });
    });
    // The border between two rows takes room of its own, as wide as the widest either states, whichever is drawn.
    const bands = Array.from({ length: rows.length + 1 }, () => 0);
    for (const c of rows.flat()) {
      bands[c.row] = Math.max(bands[c.row], borderWidth(c.clear.top));
      bands[c.row + c.rows] = Math.max(bands[c.row + c.rows], borderWidth(c.clear.bottom));
    }
    const groups: Group[] = [];
    /** Every row so far is a header row. */
    let heading = true;
    for (let r = 0; r < rows.length; ) {
      let end = r;
      for (let k = r; k <= end; k++) for (const c of rows[k]) end = Math.max(end, k + c.rows - 1);
      const held = table.rows.slice(r, end + 1);
      // Before Word 2013, only the rows set as headers repeated, whatever a merged cell joined them to.
      let header: number = heading ? headersIn(held) : 0;
      if (header && this.modern()) header = held.length;
      heading = header === held.length;
      groups.push(measured({
        // Word counts the border above a row in its exact height, even where a page break gives the row another.
        rules: held.map(({ height }, k) => (height?.rule === "exact" ? { ...height, value: height.value - bands[r + k] } : height)),
        bands: bands.slice(r, end + 2),
        cells: rows.slice(r, end + 1).flat().map((c) => ({ ...c, row: c.row - r })),
        header,
        // Word divides a header row only where nothing else fits, as it does a row set not to split.
        cantSplit: held.map((row, k) => row.cantSplit || k < header),
      }));
      r = end + 1;
    }
    return groups;
  }

  /** Whether the document asks for the layout of Word 2013 and later. */
  private modern() {
    return this.input.settings.compatibility_mode >= 15;
  }

  /** A group's header rows as they repeat, with no more of the text of a cell merged below them than fits. */
  private heading(group: Group): Group {
    if (group.header === group.heights.length) return group;
    const head = clipped(group, group.header, group.header);
    return measured({ ...head, cells: head.cells.map((c, i) => {
      const { row, rows, stack } = group.cells[i];
      if (row + rows <= group.header) return c;
      const part = this.cut(stack, across(head, c), {})[0];
      const whole = part.height - part.after >= stack.height - stack.after - SLACK;
      return { ...c, stack: part, valign: whole ? c.valign : ("top" as const) };
    }) });
  }

  /**
   * Divides a group so its first part fits in `room`, in the last row that
   * starts above the break, or between two rows. Header rows joined by a
   * merged cell stay together. There is no second part where Word drew nothing
   * for what is left. With `fits`, the first part must also pass it.
   */
  private split(group: Group, room: number, how: Break = {}, fits?: (height: number, notes: string[]) => boolean): [Group, Group | null] | null {
    const { heights, bands, header } = group;
    const least = header === heights.length ? 0 : header;
    if (header > 1 && !least && !this.modern()) return null;
    let last = 0;
    for (let y = heights[0] + bands[1]; last < heights.length - 1 && y <= room + SLACK; y += heights[last] + bands[last + 1]) last++;
    const passes = (parts: [Group, Group | null]) => !fits || fits(parts[0].height, parts[0].notes);
    for (let row = last; row >= least; row--) {
      // A break in or above this row keeps the rows before the one above it whole, and each cell that ends above it.
      // Where those alone fail, it is not worth trying. A cut changes only the row it falls in.
      if (fits && !fits(sum(heights.slice(0, Math.max(0, row - 1))) + sum(bands.slice(1, Math.max(1, row - 1))), group.cells.filter((c) => c.row + c.rows <= row).flatMap((c) => c.stack.notes))) continue;
      const inside = fits ? this.splitInsideFitting(group, row, room, how, passes) : this.splitInside(group, row, room, how);
      if (inside) return inside;
      const above = row ? this.splitAbove(group, row, room, how) : null;
      if (above && passes(above)) return above;
    }
    return how.loose && heights.length > 1 ? this.splitAbove(group, Math.max(1, least), Infinity, how) : null;
  }

  /** Divides a group as `split` does, with room left for the footnotes of its first part and of `others`. */
  private splitAboveNotes(group: Group, room: number, others: string[], how: Break = {}): [Group, Group | null] | null {
    const spare = (notes: string[]) => room - this.noteGrowth([...others, ...notes]);
    const fits = (height: number, notes: string[]) => height <= spare(notes) + SLACK;
    return this.split(group, spare([]), how, group.notes.length ? fits : undefined);
  }

  /** The latest cut inside a row whose first part passes `fits`. */
  private splitInsideFitting(group: Group, row: number, room: number, how: Break, fits: (parts: [Group, Group | null]) => boolean) {
    const most = this.splitInside(group, row, room, how);
    if (most === null || (most && fits(most))) return most;
    // Within a row, more room keeps more of each cell and so more of its notes: the cut is where both just fit.
    // Below some room no cut has something of each cell above it, and above some room all of the row fits.
    let best: [Group, Group | null] | null = null;
    // A later cut may fit only in a range of room narrower than half a point.
    for (let low = 0, high = room; high - low > SLACK; ) {
      const middle = (low + high) / 2;
      const parts = this.splitInside(group, row, middle, how);
      if (parts === undefined || (parts && !fits(parts))) high = middle;
      else {
        low = middle;
        best = parts ?? best;
      }
    }
    return best;
  }

  /**
   * Divides a group inside a row, cutting each cell below a line. Word does it
   * only where the row's minimum height fits and each cell of that row alone
   * has something above the break. At a page's top, Word 2013 and later divide
   * a row without those conditions, even one set not to split. Before, Word
   * still wanted something of each cell above the break.
   *
   * A merged cell that goes on below the row is cut where the cells that end
   * in the row are, not at the page's foot.
   *
   * There is no cut where nothing of a cell can be above it (null), or where
   * all of the row is (undefined).
   */
  private splitInside(group: Group, row: number, room: number, how: Break): [Group, Group | null] | null | undefined {
    const rule = group.rules[row];
    const top = !!how.fresh && row === 0;
    const must = how.forced || group.cantSplit[row];
    if (rule?.rule === "exact" || (must && !how.forced && !(top && this.modern()))) return null;
    const above = upper({ ...group, rules: group.rules.with(row, undefined) }, row + 1, row);
    const fit = room - above.height;
    if (!top && !(how.free && row === 0) && (rule?.value ?? 0) > fit + SLACK) return null;
    const left = new Map<GroupCell, Stacked>();
    const started = group.cells.filter((c) => c.row <= row);
    let whole = true;
    const cells = [...above.cells];
    /** Cuts a cell at most `most` below the row's top, and returns where what stays above the break ends. */
    const cut = (i: number, most: number) => {
      const c = started[i];
      const { stack } = c;
      const before = across(above, cells[i]);
      const at: Break = { ...how, fresh: top, forced: must };
      let [head, tail] = this.cut(stack, before + most, at);
      // Before Word 2013, a nested row at the start of a merged cell ran off the page instead.
      if (!head.items.length && c.row === row && c.rows > 1 && stack.items[0]?.kind === "rows" && !this.modern()) [head, tail] = this.cut(stack, stack.feet[0], at);
      left.set(c, tail);
      whole &&= head.height - head.after >= stack.height - stack.after - SLACK;
      cells[i] = { ...cells[i], stack: head };
      return head.height - before;
    };
    const past = (i: number) => started[i].row + started[i].rows - row - 1;
    const ending = [...started.keys()].filter((i) => past(i) === 0);
    const reach = ending.length ? Math.max(Math.min(rule?.value ?? 0, fit), ...ending.map((i) => cut(i, fit))) : fit;
    for (const i of started.keys()) if (past(i) > 0) cut(i, reach);
    const ends = [...left.values()].every((tail) => !tail.items.length);
    // Every line is above the break only where a nested row's height was cut to the page.
    if (ends && (whole || row < group.rules.length - 1)) return undefined;
    if (!cells.some((c, i) => left.has(started[i]) && c.stack.items.length)) return null;
    if (!(top && this.modern()) && cells.some((c, i) => c.row === row && started[i].rows === 1 && !c.stack.items.length && left.get(started[i])?.items.length)) return null;
    // Each part keeps the row's minimum height, the first as far as its page has room.
    const rules = group.rules.slice(0, row + 1).with(row, rule && { ...rule, value: Math.min(rule.value, fit) });
    return [measured({ ...above, rules, cells }), ends ? null : atBreak(lower(group, row, left), "top")];
  }

  /** Divides a group above a row. A cell merged across the break fills the room its rows have above it. */
  private splitAbove(group: Group, row: number, room: number, how: Break): [Group, Group] | null {
    const above = upper(group, row, row);
    if (above.height > room + SLACK) return null;
    const left = new Map<GroupCell, Stacked>();
    const started = group.cells.filter((c) => c.row < row);
    const cells = above.cells.map((c, i) => {
      if (started[i].row + started[i].rows <= row) return c;
      const [head, tail] = this.cut(started[i].stack, across(above, c), { loose: how.loose });
      left.set(started[i], tail);
      return { ...c, stack: head };
    });
    return [measured({ ...above, cells }), lower(group, row, left)];
  }

  /** A group's cells, borders and content at `x`, its first row starting at `y` below the border above it, and the floats anchored in its cells. */
  private emit(group: Group, x: number, y: number): { fragments: Fragment[]; floats: Placed[] } {
    const fragments: Fragment[] = [];
    const floats: Placed[] = [];
    const { heights, bands, pads } = group;
    const tops = [y];
    for (const [i, h] of heights.entries()) tops.push(tops[i] + h + bands[i + 1]);
    for (const c of group.cells) {
      const end = c.row + c.rows;
      const top = tops[c.row];
      const height = tops[end] - bands[end] - top;
      const { borders, valign } = c;
      const { shading, readOnly } = c.cell;
      const { above } = pads[c.row];
      const { below } = pads[end - 1];
      // A cell's edge is the middle of its own border. Word draws a border thinner than its band at the band's top.
      const edge = top - bands[c.row] + borderWidth(borders.top) / 2;
      const foot = top + height + borderWidth(borders.bottom) / 2;
      fragments.push({ kind: "cell", x: x + c.x, y: edge, width: c.width, height: foot - edge, borders, shading, readOnly });
      const free = Math.max(0, height - above - below - c.stack.height);
      const contentX = x + c.x + insets(c.cell).left;
      const contentY = top + above + (valign === "center" ? free / 2 : valign === "bottom" ? free : 0);
      for (const fragment of c.stack.fragments) fragments.push(shift(fragment, contentX, contentY));
      for (const f of c.stack.floats) floats.push({ ...f, x: contentX + f.x, y: contentY + f.y });
    }
    return { fragments, floats };
  }

  /** Lays blocks out at `width` without page breaks. `cell` says the blocks are a table cell's. */
  private stack(blocks: Block[], story: NodeId | null, width: number, fields: Fields | undefined, cell = false): Stacked {
    const items: Item[] = [];
    let previous: Block | null = null;
    for (const [i, block] of blocks.entries()) {
      // Word gives a cell's empty last paragraph no room when a table comes before it, whatever its spacing, mark or list number, and puts its baseline at the table's foot. Its line is still laid out there, over the table's last row, so the caret and any number have a place. Hidden text is content: a paragraph holding only that keeps its line.
      const roomless = cell && i === blocks.length - 1 && previous?.kind === "table" && block.kind === "paragraph" && block.size === 0;
      let gap = roomless ? 0 : spacing(previous, block);
      let held = roomless ? 0 : spaceAfter(previous, block);
      if (block.kind === "paragraph") {
        let floats = roomless ? [] : floatsOf(block);
        for (const line of this.lines(block, width, fields)) {
          items.push({ kind: "line", gap, held, floats, fragment: { kind: "line", story, paragraph: block, line, x: 0, y: 0, ...(roomless && { roomless }) } });
          gap = held = 0;
          floats = [];
        }
      } else {
        const groups = this.groups(block, story, width, fields, cell);
        // The last header row has no row to stay with where every row is one.
        const headers = this.modern() ? Math.min(headersIn(groups), groups.length - 1) : 0;
        for (const [g, group] of groups.entries()) {
          items.push({ kind: "rows", gap, held, group, first: g === 0, keep: g < headers });
          gap = held = 0;
        }
      }
      if (roomless) return this.stacked(items, width, 0);
      previous = block;
    }
    return this.stacked(items, width, spacing(previous, null));
  }

  /** Places items one below another, with `after` points below the last. */
  private stacked(items: Item[], width: number, after: number): Stacked {
    const out: Stacked = { items, feet: [], width, after, fragments: [], height: 0, notes: [], floats: [] };
    let y = 0;
    for (const item of items) {
      y += item.gap;
      if (item.kind === "line") {
        const { line, roomless } = item.fragment;
        for (const float of item.floats) out.floats.push({ float, x: 0, y, width });
        out.fragments.push({ ...item.fragment, y: roomless ? y - line.ascent : y });
        out.notes.push(...line.notes);
        if (!roomless) y += line.height;
      } else {
        if (item.first) y += item.group.bands[0];
        const { fragments, floats } = this.emit(item.group, 0, y);
        out.fragments.push(...fragments);
        out.floats.push(...floats);
        out.notes.push(...item.group.notes);
        y += item.group.height;
      }
      out.feet.push(y);
    }
    out.height = y + after;
    return out;
  }

  /** Stacked content cut where `height` ends: below its last line or row that fits, or inside the row after that. */
  private cut(stack: Stacked, height: number, how: Break): [Stacked, Stacked] {
    const { items, feet, width, after } = stack;
    const kept = (item?: Item) => item?.kind === "rows" && item.keep;
    const body = items.findIndex((item) => !kept(item));
    /** The space after what is above item `i`, which stays there. */
    const held = (i: number) => (i < items.length ? items[i].held : after);
    /** The content with a break above item `i`, and the item before it as `last`. */
    const broken = (i: number, last: Item, space: number): [Stacked, Stacked] => {
      const next = items.at(i);
      // Before Word 2013, nothing more of the cell was drawn for an empty last paragraph after a table.
      const end = next?.kind === "line" && next.fragment.roomless && !this.modern() ? i + 1 : i;
      const below = items.slice(end);
      if (below.length) below[0] = { ...below[0], gap: below[0].gap - below[0].held, held: 0 };
      if (below[0]?.kind === "rows" && last.kind === "rows" && !below[0].first) below[0] = { ...below[0], group: atBreak(below[0].group, "top"), first: true };
      return [this.stacked([...items.slice(0, i - 1), last, ...items.slice(i, end)], width, space), this.stacked(below, width, below.length ? after : 0)];
    };
    for (let i = items.length; i >= 0; i--) {
      const last = items[i - 1];
      const next = items.at(i);
      const foot = i ? feet[i - 1] : 0;
      // A line that takes no room hangs from its baseline at a table's foot, so it goes with that table's last row.
      if (next?.kind === "line" && next.fragment.roomless) continue;
      const topmost = !!how.fresh && i <= body;
      if (next?.kind === "rows" && (topmost || !(next.keep || (this.modern() && next.group.header > 1)))) {
        const { group } = next;
        const room = height - foot - next.gap - (next.first ? group.bands[0] : 0);
        // Before Word 2013, the minimum height of the first row in a cell did not count.
        const free = !i && !this.modern();
        // Below its table's headers, a row's minimum height counts even at a page's top.
        const low = i > 0 && topmost && (shortened(group, room).rules[0]?.value ?? 0) < (group.rules[0]?.value ?? 0) - SLACK;
        const parts = room > 0 && !low && this.split(group, room, { ...how, fresh: topmost, free });
        if (parts) {
          if (!parts[1]) return broken(i + 1, { ...next, group: parts[0] }, 0);
          const above = [...items.slice(0, i), { ...next, group: parts[0] }];
          const below = [{ ...next, gap: 0, held: 0, group: atBreak(parts[1], "top"), first: true }, ...items.slice(i + 1)];
          return [this.stacked(above, width, 0), this.stacked(below, width, after)];
        }
        // A row with room for its text but not its height ends at the page's foot. Word does this to a row at a page's top,
        // and before Word 2013 to the first row in a cell wherever it is.
        if (!i && room > 0 && (how.fresh || free)) {
          const short = shortened(group, room);
          if (short.height <= room + SLACK) return broken(1, { ...next, group: short }, 0);
        }
      }
      if (!i) break;
      if ((kept(last) && !topmost) || (this.modern() && !how.loose && lone(items, i))) continue;
      const inTable = last.kind === "rows" && next?.kind === "rows" && !next.first;
      const ending = inTable ? { ...last, group: atBreak(last.group, "bottom") } : last;
      const bottom = foot + (inTable ? atBreak(last.group, "bottom").height - last.group.height : 0);
      if (bottom + (how.loose ? 0 : held(i)) > height + SLACK) continue;
      return broken(i, ending, Math.min(held(i), Math.max(0, height - bottom)));
    }
    return [this.stacked([], width, 0), stack];
  }

  /** Draws stacked content on a page at `x` and `y`, with its floats. */
  private put(sheet: Sheet, stack: Stacked, x: number, y: number) {
    for (const fragment of stack.fragments) sheet.page.fragments.push(shift(fragment, x, y));
    for (const f of stack.floats) this.anchor(sheet, f.float, y + f.y, x + f.x, f.width);
  }

  /**
   * Places a float where its anchor says, and keeps text off it unless it
   * wraps none. `paragraphTop` is where its paragraph starts, and `left` and
   * `width` the column or cell it is in.
   */
  private anchor(sheet: Sheet, float: Float, paragraphTop: number, left: number, width: number) {
    const { page } = sheet;
    const m = page.margins;
    const { horizontal, vertical, wrap, behind, distance_emu: d } = float.placement;
    const across: Record<string, number[]> = {
      page: [0, page.width],
      margin: [m.left, page.width - m.right],
      leftMargin: [0, m.left],
      rightMargin: [page.width - m.right, page.width],
      insideMargin: [0, m.left],
      outsideMargin: [page.width - m.right, page.width],
    };
    const down: Record<string, number[]> = {
      page: [0, page.height],
      margin: [m.top, page.height - m.bottom],
      topMargin: [0, m.top],
      bottomMargin: [page.height - m.bottom, page.height],
    };
    const x = along(horizontal, across[horizontal.relative_to] ?? [left, left + width], float.width);
    const y = along(vertical, down[vertical.relative_to] ?? [paragraphTop, paragraphTop], float.height);
    page.fragments.push({ kind: "image", x, y, width: float.width, height: float.height, image: float.image, behind });
    if (wrap === "none") return;
    sheet.exclusions.push({
      left: x - (d.left ?? 0) * EMU,
      right: x + float.width + (d.right ?? 0) * EMU,
      top: y - (d.top ?? 0) * EMU,
      bottom: y + float.height + (d.bottom ?? 0) * EMU,
      wrap,
    });
  }

  /** A note laid out at the width of the current page's text, kept for later pages and layouts at that width. */
  private noteStack(key: string): Stacked | undefined {
    const page = this.sheet().page;
    const width = page.width - page.margins.left - page.margins.right;
    let stack = this.notes.get(`${key}@${width}`);
    const blocks = this.input.notes.get(key);
    if (!stack && blocks) {
      stack = this.stack(blocks, null, width, undefined);
      this.notes.set(`${key}@${width}`, stack);
    }
    return stack;
  }

  /** How much taller the current page's footnotes grow with the footnotes `keys` refer to. */
  private noteGrowth(keys: string[]): number {
    if (!keys.length) return 0;
    const sheet = this.sheet();
    let height = 0;
    for (const key of new Set(keys)) {
      if (!key.startsWith("footnote:") || sheet.notes.some((n) => n.key === key)) continue;
      height += this.noteStack(key)?.height ?? 0;
    }
    return height && !sheet.notes.length ? height + SEPARATOR.height : height;
  }

  private addNotes(keys: string[]) {
    if (!keys.length) return;
    const sheet = this.sheet();
    for (const key of new Set(keys)) {
      if (!key.startsWith("footnote:") || sheet.notes.some((n) => n.key === key)) continue;
      const stack = this.noteStack(key);
      if (!stack) continue;
      if (!sheet.notes.length) sheet.noteHeight += SEPARATOR.height;
      sheet.notes.push({ key, stack });
      sheet.noteHeight += stack.height;
    }
  }

  /** Draws a page's footnotes at the bottom of its body, below a separator. */
  private footnotes(sheet: Sheet) {
    if (!sheet.notes.length) return;
    const { margins } = sheet.page;
    let y = sheet.bodyBottom - sheet.noteHeight;
    this.rule(sheet, margins.left, y);
    y += SEPARATOR.height;
    for (const { stack } of sheet.notes) {
      this.put(sheet, stack, margins.left, y);
      y += stack.height;
    }
  }

  private rule(sheet: Sheet, x: number, y: number) {
    const { margins, width } = sheet.page;
    const length = Math.min(SEPARATOR.width, width - margins.left - margins.right);
    sheet.page.fragments.push({ kind: "rule", x, y: y + SEPARATOR.height / 2, width: length });
  }
}
