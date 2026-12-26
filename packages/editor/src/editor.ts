// A ProseMirror editing view over the engine. ProseMirror does not hold the
// document: every edit becomes engine commands first, and an edit the engine
// refuses leaves the view as it was.
//
// The view is the input model. It takes the keyboard, IME composition and the
// clipboard, and the surface (surface.ts) draws its document on pages and
// steers its selection, so the view's own DOM is never seen.
//
// A contiguous typing or composition change becomes one ReplaceRange. Enter, Shift+Enter, and Backspace or Delete at a paragraph edge
// are keys, sent as SplitParagraph, InsertBreak and MergeParagraphs. Deleting,
// typing over or cutting a selection across paragraphs, Enter over a
// selection, and pasting lines are sent as ReplaceRange. Bold, italic and
// underline are sent as FormatRange over the selection, a paragraph style
// as SetParagraphStyle over it or the caret, bullets, numbering and list
// levels as SetList and ChangeListLevel over it or the caret, a link as
// SetLink over it or the link the caret is in, and a comment as AddComment
// over it, or as ReplyToComment. After any command
// that adds or removes nodes the blocks it changed are drawn again from the
// engine, so the view never guesses at structure.
//
// With Track Changes on, typing, Enter, Backspace, Delete, pasting and
// cutting are each one ReplaceRange tracked as the session's author, a
// comment is added as it is otherwise, and other changes are refused.
//
// A Session is where the commands go. ReplicaSession (collab.ts) sends them
// to a replica of the document's editing state, whether one person edits or
// several, and redraws only the blocks a change touched, here or elsewhere.

import { baseKeymap } from "prosemirror-commands";
import { keymap } from "prosemirror-keymap";
import { Fragment, Mark, NodeRange, Slice, type Node as PMNode, type ResolvedPos } from "prosemirror-model";
import {
  AllSelection,
  type Command as PMCommand,
  EditorState,
  type Plugin,
  Selection,
  TextSelection,
  type Transaction,
} from "prosemirror-state";
import { EditorView } from "prosemirror-view";
import { atomText, blocks, buildDoc, clipboardSerializer, drawn, insertionOf, invisibleInline, isHidden, leafOf, paragraphDepth, pastHidden, removedRevision, schema } from "./model.ts";
import type { Resolution, Command, EffectiveRun, Fill, InspectNode, NodeId, Pages, Point, Settings, Splice, Style, Track } from "./types.ts";

const STRUCTURE =
  "That edit adds or removes paragraphs or table parts in a way the editor cannot apply. Select text within the paragraphs you want to change.";
const ORDER = "That edit would move text or items between places, which the engine cannot express yet.";
const TABLE = "A table is next to this paragraph. No command joins a paragraph with a table yet.";
const CONTROL = "A content control is next to this paragraph. Text is not joined across its edge.";
const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });
const UNSELECTED = "Select the text to format first. Formatting the text you type next is not built yet.";
export const UNLINKED = "Select the text to link first.";
const UNTABLED = "Put the caret in a table cell first.";
const UNPLACED = "Put the caret in a paragraph first.";
const UNPASTED = "Nothing on the clipboard can be pasted here. Text and PNG, JPEG or GIF images can.";
const TRACKING =
  "Track Changes records typing and deleting. Turn it off to change formatting, styles, lists, links, tables or pictures, to fill in a form field, to update fields, or to break a line.";
const BESIDE = "A table or other object is next to this paragraph. Deleting it is not tracked yet.";
/** The images a document can hold that `add_media` takes. */
const PICTURES = /^image\/(png|jpeg|gif)$/;

export const FORMATTING = ["bold", "italic", "underline"] as const;
export type Formatting = (typeof FORMATTING)[number];

/** Whether text in `run` shows `property`. An underline is named by its style, and "none" is none. */
function shows(run: Mark | undefined, property: Formatting): boolean {
  const value = (run?.attrs.info.effective as EffectiveRun | undefined)?.[property];
  return property === "underline" ? !!value && value !== "none" : !!value;
}

/**
 * Whether all the selected text shows each property, or, with nothing
 * selected, the text at the caret. A toolbar shows these as pressed.
 */
export function formatted(state: EditorState): Record<Formatting, boolean> {
  const { from, to, empty, $from } = state.selection;
  const runs: (Mark | undefined)[] = [];
  if (empty) {
    runs.push(schema.marks.run.isInSet($from.marks()));
  } else {
    state.doc.nodesBetween(from, to, (node) => {
      if (node.isText) runs.push(schema.marks.run.isInSet(node.marks));
    });
  }
  const all = (property: Formatting) => runs.length > 0 && runs.every((run) => shows(run, property));
  return { bold: all("bold"), italic: all("italic"), underline: all("underline") };
}

/**
 * The style in effect in every paragraph the selection touches, or in the
 * caret's: "" in a document without styles, and null when they differ.
 */
export function paragraphStyle(state: EditorState): string | null {
  const { from, to } = state.selection;
  const styles = new Set<string>();
  state.doc.nodesBetween(from, to, (node) => {
    if (node.type !== schema.nodes.paragraph) return true;
    styles.add(node.attrs.info.effective_style ?? "");
    return false;
  });
  return styles.size === 1 ? [...styles][0] : null;
}

/** A link in a view: where it points, empty for nowhere, and the positions it spans in its paragraph. */
export interface Link {
  href: string;
  from: number;
  to: number;
}

const linkOf = (node: PMNode | null | undefined) => (node ? schema.marks.link.isInSet(node.marks) : undefined);

/**
 * The link holding the content from `$from` to `$to` in one paragraph, or,
 * where they are one position, the link on either side of it.
 */
export function linkAround($from: ResolvedPos, $to: ResolvedPos = $from): Link | null {
  if (!$from.sameParent($to) || !$from.parent.inlineContent) return null;
  const mark = $from.pos === $to.pos ? (linkOf($from.nodeAfter) ?? linkOf($from.nodeBefore)) : linkOf($from.nodeAfter);
  if (!mark) return null;
  // A link's content is the paragraph's children that carry its mark, side by side.
  const start = $from.start();
  let found: Link | null = null;
  let open: Link | null = null;
  $from.parent.forEach((child, offset) => {
    const at = start + offset;
    if (linkOf(child)?.attrs.id !== mark.attrs.id) {
      open = null;
      return;
    }
    if (open) open.to = at + child.nodeSize;
    else open = { href: mark.attrs.target ?? "", from: at, to: at + child.nodeSize };
    if (open.from <= $from.pos && $to.pos <= open.to) found = open;
  });
  return found;
}

/** The link holding the selection, or the one the caret is in or beside. A toolbar shows it as pressed. */
export const linkAt = (state: EditorState): Link | null => linkAround(state.selection.$from, state.selection.$to);

export const LISTS = ["bullet", "number"] as const;
export type ListKind = (typeof LISTS)[number];

export const TABLE_EDITS = [
  "row_above",
  "row_below",
  "column_left",
  "column_right",
  "remove_row",
  "remove_column",
  "remove_table",
] as const;
export type TableEdit = (typeof TABLE_EDITS)[number];

/** The table cell holding the caret, with its row and table, or null outside a table. */
export function cellAt(state: EditorState): { cell: PMNode; row: PMNode; table: PMNode } | null {
  const { $head } = state.selection;
  for (let depth = $head.depth; depth > 2; depth--) {
    if ($head.node(depth).type !== schema.nodes.cell) continue;
    return { cell: $head.node(depth), row: $head.node(depth - 1), table: $head.node(depth - 2) };
  }
  return null;
}

/**
 * Where Word types after a table edit, given the new row, or the column that
 * was added or removed: in the cell that covers the row's start, or in the
 * first that starts at the column or nearest before it. Null if none can be
 * typed in.
 */
export function tableCell(doc: PMNode, id: NodeId, to: { row: number } | { column: number }): number | null {
  const cells: { row: number; rowspan: number; column: number; at: number }[] = [];
  doc.descendants((node, pos) => {
    if (node.type !== schema.nodes.table || node.attrs.id !== id) return !node.isTextblock;
    let index = -1;
    node.forEach((row, top) => {
      // A bookmark can stand between two rows.
      if (row.type !== schema.nodes.row) return;
      index++;
      row.forEach((cell, left) => {
        const { rowspan, column } = cell.attrs;
        if (cell.type === schema.nodes.cell) cells.push({ row: index, rowspan, column, at: pos + top + left + 3 });
      });
    });
    return false;
  });
  const [cell] = "row" in to
    ? cells.filter((c) => c.row <= to.row && to.row < c.row + c.rowspan).sort((a, b) => a.column - b.column)
    : cells.filter((c) => c.column <= to.column).sort((a, b) => b.column - a.column);
  return cell?.at ?? null;
}

/** The kind of list a paragraph is in, read as the engine reads it: from its level's marker format. */
function listOf(paragraph: PMNode): ListKind | null {
  const format: string | undefined = paragraph.attrs.list?.definition?.format;
  if (format === undefined) return null;
  return format === "bullet" ? "bullet" : "number";
}

/**
 * The kind of list every paragraph the selection touches, or the caret's,
 * is in: null when one is in no list or they differ. A toolbar shows it as pressed.
 */
export function listKind(state: EditorState): ListKind | null {
  const { from, to } = state.selection;
  const kinds = new Set<ListKind | null>();
  state.doc.nodesBetween(from, to, (node) => {
    if (node.type !== schema.nodes.paragraph) return true;
    kinds.add(listOf(node));
    return false;
  });
  return kinds.size === 1 ? [...kinds][0] : null;
}

/**
 * What the table reader kept against someone's edit, in words for the person
 * looking at the table. The reader reports a reason for each table it held
 * back; a reason this list does not know is shown as the reader gave it.
 */
export function resolutionNotes(reasons: readonly Resolution[]): string[] {
  const message: Record<Resolution, string> = {
    merge_start_wrapper: "A content control is visible because a merged cell below still needs it.",
    merge_start_row: "A row is visible because a merged cell below still needs it.",
    last_row: "A table keeps its last row.",
    last_column: "A table keeps its last column.",
    source_grid: "A table shows its original columns because a row does not fit the changed ones.",
  };
  return [...new Set(reasons)].map((r) => message[r]);
}

/**
 * Word's built-in "heading N" style, found by the name Word gives it in every
 * language, or the default paragraph style for level 0.
 */
export function builtIn(styles: Style[], level: number): Style | undefined {
  const paragraph = styles.filter((s) => s.kind === "paragraph");
  if (level === 0) return paragraph.find((s) => s.is_default);
  return paragraph.find((s) => s.name?.toLowerCase() === `heading ${level}`);
}

/** The local date and time, written as `update_fields` takes it. */
function localNow(): string {
  const now = new Date();
  const two = (n: number) => String(n).padStart(2, "0");
  const date = `${String(now.getFullYear()).padStart(4, "0")}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
  return `${date}T${two(now.getHours())}:${two(now.getMinutes())}:${two(now.getSeconds())}`;
}

/** An engine error as a notice: the node's ID means nothing to a reader. */
function explain(e: unknown): string {
  const text = (e as Error).message.replace(/^n\d+: /, "").replace(/^n\d+ /, "this item ");
  return `${text[0].toUpperCase()}${text.slice(1).replace(/\.$/, "")}.`;
}


interface Located {
  node: PMNode;
  pos: number;
}

/**
 * Where a view change is: `before` from `start` to `endA` became `after`
 * from `start` to `endB`. Null if nothing changed. `caret` is where the
 * caret is in `after`: just after what was typed, or where something was
 * deleted. Comparing the two views alone puts a change among equal
 * characters at their end, so when everything after the caret is as it was,
 * the change ends at the caret. Typing with Track Changes on and off both
 * place a change with this.
 */
export function changedRange(before: PMNode, after: PMNode, caret: number): { start: number; endA: number; endB: number } | null {
  let start = before.content.findDiffStart(after.content);
  if (start == null) return null;
  let { a: endA, b: endB } = before.content.findDiffEnd(after.content)!;
  const overlap = start - Math.min(endA, endB);
  if (overlap > 0) {
    endA += overlap;
    endB += overlap;
  }
  const back = endB - caret;
  if (back > 0 && back <= start && before.content.cut(endA - back).eq(after.content.cut(endB - back))) {
    start -= back;
    endA -= back;
    endB -= back;
  }
  return { start, endA, endB };
}

/** Select editable paragraph endpoints, keeping a table or control at either edge whole. */
export function storySelection(all: AllSelection): Selection {
  const doc = all.$from.doc;
  // Section properties follow the body text and occupy one preserved block.
  const last = doc.lastChild?.attrs.node?.type === "section" ? doc.maybeChild(doc.childCount - 2) : doc.lastChild;
  if (!doc.firstChild?.isTextblock || !last?.isTextblock) return all;
  return TextSelection.create(doc, Selection.atStart(doc).from, Selection.atEnd(doc).to);
}

/** Names the inside or outside of a control edge, including an empty control's typing position. */
function controlPoint($pos: ResolvedPos): Point | null {
  const control = schema.nodes.inline_control;
  if ($pos.parent.type === control) {
    if (!$pos.nodeBefore) return { start: $pos.parent.attrs.id };
    if (!$pos.nodeAfter) return { end: $pos.parent.attrs.id };
  }
  if ($pos.nodeAfter?.type === control) return { before: $pos.nodeAfter.attrs.id };
  if ($pos.nodeBefore?.type === control) return { after: $pos.nodeBefore.attrs.id };
  return null;
}

/** The engine's name for a paragraph caret or the boundary of a whole story. */
export function pointAt($pos: ResolvedPos, after = false): Point | null {
  const paragraph = $pos.parent;
  if (paragraph.type === schema.nodes.doc) {
    if (!$pos.nodeBefore && $pos.nodeAfter) return { before: $pos.nodeAfter.attrs.id };
    if (!$pos.nodeAfter && $pos.nodeBefore) return { after: $pos.nodeBefore.attrs.id };
  }
  if (paragraph.type !== schema.nodes.paragraph && paragraph.type !== schema.nodes.inline_control) return null;
  const sided = controlPoint($pos);
  if (sided) return sided;
  const [first, second] = after ? [$pos.nodeAfter, $pos.nodeBefore] : [$pos.nodeBefore, $pos.nodeAfter];
  const leaf = leafOf(first) ?? leafOf(second);
  if (leaf) {
    let offset = 0;
    paragraph.forEach((child, at) => {
      if (leafOf(child) === leaf && at < $pos.parentOffset) {
        offset += [...child.text!.slice(0, $pos.parentOffset - at)].length;
      }
    });
    return { node: leaf, offset };
  }
  const id: NodeId = paragraph.attrs.id;
  const { nodeBefore, nodeAfter } = $pos;
  if (!nodeBefore) return { start: id };
  if (!nodeAfter) return { end: id };
  // Text without a leaf is mid-composition and not in the engine yet.
  if (nodeBefore.isText) return null;
  return { after: nodeBefore.attrs.id };
}

/**
 * Where ArrowLeft or ArrowRight takes the caret beside hidden text, which
 * Word gives no caret stop: one press crosses it and a visible character.
 * The key carries on as usual from `skip`, or stops at `stop`, before hidden
 * text, where typing stays visible as it does in Word. Null leaves the key alone.
 */
export function hiddenArrow(state: EditorState, step: -1 | 1): { skip: number } | { stop: number } | null {
  const { doc, selection: { $head } } = state;
  const skip = pastHidden(doc, $head.pos, step);
  if (skip !== $head.pos) {
    const $skip = doc.resolve(skip);
    // Word does not move past hidden text that ends the story.
    const last = step > 0 && $skip.parentOffset === $skip.parent.content.size && !Selection.findFrom(doc.resolve($skip.after()), 1, true);
    return last ? { stop: pastHidden(doc, $head.pos, -1) } : { skip };
  }
  if (step > 0) return null;
  const before = $head.nodeBefore;
  let landing: number | undefined;
  if (before?.isText) landing = $head.pos - [...graphemes.segment(before.text!)].at(-1)!.segment.length;
  else if (!before && $head.depth > 0) landing = Selection.findFrom(doc.resolve($head.before()), -1, true)?.head;
  if (landing === undefined) return null;
  const stop = pastHidden(doc, landing, -1);
  return stop === landing ? null : { stop };
}

/** Whether Backspace (`back`) or Delete at the caret would erase hidden text, which Word leaves as it is. */
export function erasesHidden(state: EditorState, back: boolean): boolean {
  const { $head, empty } = state.selection;
  return empty && isHidden(back ? $head.nodeBefore : $head.nodeAfter);
}

function rangePoints($from: ResolvedPos, $to: ResolvedPos): [Point | null, Point | null] {
  const from = pointAt($from, $from.pos !== $to.pos);
  return [from, $from.pos === $to.pos ? from : pointAt($to)];
}

/** Build the slice shared by the plain-text and HTML clipboard writers. */
export function clipboardContent(content: Fragment, fieldText?: (leaf: NodeId) => string | undefined): Fragment {
  function displayed(node: InspectNode): InspectNode {
    if (node.type === "text" && node.page_field) {
      return { ...node, text: fieldText?.(node.id) ?? node.text };
    }
    return node.children ? { ...node, children: node.children.map(displayed) } : node;
  }
  const visible: PMNode[] = [];
  content.forEach((node) => {
    if (isHidden(node)) return;
    if (node.type === schema.nodes.inline_control && node.attrs.prompt?.placeholder) {
      const prompt = atomText(displayed(node.attrs.prompt), true);
      visible.push(prompt ? node.copy(Fragment.from(schema.text(prompt))) : node);
      return;
    }
    if (fieldText && node.attrs.node) {
      visible.push(node.type.create({ ...node.attrs, node: displayed(node.attrs.node) }, null, node.marks));
    } else {
      visible.push(node.isLeaf ? node : node.copy(clipboardContent(node.content, fieldText)));
    }
  });
  return Fragment.fromArray(visible);
}

export const copiedText = (content: Fragment): string =>
  content.textBetween(0, content.size, "\n", (leaf) => atomText(leaf.attrs.node, true));

/** A selection crossing inline-content parents needs an explicit range replacement. */
function spans(state: EditorState): boolean {
  const { $from, $to, empty } = state.selection;
  return !empty && (state.selection instanceof AllSelection || !$from.sameParent($to));
}

/** A range of a view, as the engine names its ends. */
interface Span {
  from: Point;
  to: Point;
  at: [number, number];
}

/**
 * When the change `author` is making beside a range was made: typing or
 * deleting on from it then joins that change, as in Word. Otherwise now, to
 * the second, as Word writes it.
 */
function dated(author: string, nodes: (PMNode | null | undefined)[]): string {
  for (const node of nodes) {
    const inserted = insertionOf(node);
    if (inserted?.author === author && inserted.date) return inserted.date;
    const info = node?.type === schema.nodes.inline_atom ? (node.attrs.node as InspectNode) : undefined;
    if (info?.type === "revision" && info.support === "editable" && info.author === author && info.date) return info.date;
  }
  return new Date().toISOString().replace(/\.\d+Z$/, "Z");
}

/**
 * A view change as one tracked replacement: the text that replaced a range
 * of one paragraph. Null if nothing changed, and why not if it is not one.
 * `caret` is where the caret is in `after`.
 */
export function textChange(before: PMNode, after: PMNode, caret: number): (Span & { text: string }) | string | null {
  const range = changedRange(before, after, caret);
  if (range == null) return null;
  const { start, endA, endB } = range;
  const [$from, $to] = [before.resolve(start), before.resolve(endA)];
  const [$start, $end] = [after.resolve(start), after.resolve(endB)];
  if (!$from.sameParent($to) || !$start.sameParent($end) || !$from.parent.inlineContent) return STRUCTURE;
  const added = $start.parent.content.cut($start.parentOffset, $end.parentOffset);
  let text = true;
  added.forEach((node) => void (text &&= node.isText));
  if (!text) return ORDER;
  const [from, to] = rangePoints($from, $to);
  if (!from || !to) return STRUCTURE;
  return { from, to, at: [start, endA], text: added.textBetween(0, added.size) };
}

export interface EditorEvents {
  refused(reason: string): void;
  /**
   * The focused editor's selection, or the formatting it shows, may have
   * changed. `style` is as `paragraphStyle` gives it, `list` as `listKind`
   * does, and `link` is where `linkAt`'s link points, or null outside one.
   */
  formatting?(
    shown: Record<Formatting, boolean>,
    style: string | null,
    list: ListKind | null,
    link: string | null,
    inTable: boolean,
  ): void;
  /** ⌘K: someone asks to link the selection, or to change the link the caret is in. */
  linking?(): void;
  /** ⌘⌥M: someone asks to comment on the selection, or on the word at the caret. */
  commenting?(): void;
}

/** Someone else's caret, at a position in a story's view, and the other end of their selection. */
export interface Caret {
  at: number;
  anchor?: number;
  name: string;
  color: string;
}

export interface Editor {
  /** The story it shows. */
  story: NodeId;
  view: EditorView;
  /** Draws the whole story again. */
  redraw(): void;
  /** Replaces the blocks the splices name. */
  splice(splices: Splice[]): void;
  /** Where a point in one of its paragraphs is in its view, or null if the paragraph is elsewhere. */
  position(paragraph: NodeId, point: Point): number | null;
  /** Shows other people's carets and selections. */
  carets(carets: Caret[]): void;
  /** Turns a property on for the selection, or off if all of it has it. */
  format(property: Formatting): void;
  /** Gives the paragraphs the selection touches, or the caret's, the style with this ID. */
  style(style: string): void;
  /** Makes the paragraphs the selection touches, or the caret's, a list of this kind, or no list if all are. */
  list(kind: ListKind): void;
  /** Applies or removes a link over exactly this selection. */
  link(target: string | null, selection: Selection): boolean;
  /** Asks, as ⌘K does, for a link for the selection or the caret's link, or explains why there is none to ask for. */
  startLink(): void;
  /** Comments on the selection, or at the caret, as `by`. */
  comment(text: string, by: Track): boolean;
  /** Asks, as ⌘⌥M does, for a comment on the selection or on the word at the caret. */
  startComment(): void;
  /** Replies to the comment with this ID, as `by`. */
  reply(comment: string, text: string, by: Track): boolean;
  /** Sets or clears `w:updateFields` (ECMA-376 Part 1, §17.15.1.90), which asks the application that opens the file to update its fields. */
  updateFields(on: boolean): void;
  /** Fills the content control with this ID as a form does. */
  fill(control: NodeId, fill: Fill): boolean;
  /** Updates the body's fields as Word does when every field is selected and updated, as of now, with each paragraph on its page in `pages`. */
  updateFieldResults(pages: Pages): void;
  /** Adds or removes a row or column beside the caret's cell, or removes its table. */
  table(edit: TableEdit): void;
  /**
   * Puts a PNG, JPEG or GIF image this many EMUs wide and high at the supplied caret
   * or in place of the supplied range.
   */
  picture(bytes: Uint8Array, widthEmu: number, heightEmu: number, range: { anchor: number; head: number }): void;
}

/** The document the editors of its stories edit. */
export interface Session {
  readonly events: EditorEvents;
  /** Who changes are tracked as, or null while Track Changes is off. */
  tracking: string | null;
  /**
   * While true nothing changes the document: `apply` throws, and `undo` and
   * `redo` return false. Every edit goes through those three, so no input
   * path needs its own check.
   */
  viewOnly: boolean;
  inspectNode(node: NodeId): InspectNode;
  inspectChildren(parent: NodeId, start: number, end: number): InspectNode[];
  settings(): Settings;
  text(node: NodeId): string | undefined;
  /** Applies commands in order as one change, all of them or none. */
  apply(commands: Command[], media?: Uint8Array): void;
  /** Validates and names an image; apply receives its bytes with the insertion. */
  mediaName(bytes: Uint8Array): string;
  /** A caret as a token that stays beside the same content while the document changes, if the point is in the document. */
  sticky(point: Point): string | undefined;
  /** Where a caret from `sticky` is now, if it is in the document. */
  resolve(token: string): { paragraph: NodeId; point: Point } | undefined;
  /** Brings the editors up to date with a change that was applied. */
  refresh(): void;
  /** Keeps the selection from before and after the change that was applied, for undo and redo to put back. */
  record(selections: Selections): void;
  undo(): boolean;
  redo(): boolean;
  attach(editor: Editor): void;
  /** The editor is gone, and must not be redrawn again. */
  detach(editor: Editor): void;
  /** The colours people are given, in place of the editor's own. */
  readonly palette?: readonly string[];
  /** An editor's IME composition ended, and its text was applied. */
  resume(): void;
  /** Called after a change with the stories it changed that no editor shows, or "all" after a redraw of everything. */
  touched?: (stories: NodeId[] | "all") => void;
  /**
   * The focused editor's selection moved: `head` is where the caret is, and
   * `anchor` the other end when it spans content. Each is null where the
   * engine has no name for it.
   */
  selected?(head: Point | null, anchor: Point | null): void;
}

/** A selection's ends as `Session.sticky` gives them. */
export interface Held {
  anchor: string;
  head: string;
}

/** An editor's selection before and after a change, or null where it could not be held. */
export interface Selections {
  before: Held | null;
  after: Held | null;
}

/**
 * Holds a selection's place for something that finishes later, such as
 * reading a pasted image, or null where the engine has no name for an end.
 */
export function hold(selection: Selection, session: Pick<Session, "sticky">): Held | null {
  const token = ($pos: ResolvedPos) => {
    const point = pointAt($pos);
    return point && session.sticky(point);
  };
  const anchor = token(selection.$anchor);
  const head = token(selection.$head);
  return anchor && head ? { anchor, head } : null;
}

/** Where the ends of a held selection are in an editor now, or null if one is not in it. */
export function find(held: Held, editor: Editor, session: Pick<Session, "resolve">): { anchor: number; head: number } | null {
  const place = (token: string) => {
    const at = session.resolve(token);
    return at ? editor.position(at.paragraph, at.point) : null;
  };
  const anchor = place(held.anchor);
  const head = place(held.head);
  return anchor === null || head === null ? null : { anchor, head };
}

const SYNC = "docx-engine-sync";

/** Locate the end of an edit from the suffix it left alone. A placeholder
 * after the edit can give way to it, which shortens that suffix by the
 * placeholder's atoms. */
function replacementEnd(command: Command, $from: ResolvedPos, $to: ResolvedPos, doc: PMNode): number {
  // A one-time control the edit removed no longer opens before it or closes after it.
  const removed = removedAround($to, doc);
  const splitsParagraph = command.command === "split_paragraph" ||
    (command.command === "replace_range" && command.text.includes("\n"));
  if (splitsParagraph && $from.pos === $to.pos && $to.parent.type === schema.nodes.inline_control) {
    // The engine splits outside the control. Its position after redraw tells
    // which side it chose, even when the value is empty at a paragraph end.
    const before = $to.before();
    const stayed = doc.nodeAt(before - removed)?.attrs.id === $to.parent.attrs.id;
    const outside = stayed ? $to.after() : before;
    return doc.content.size - ($to.doc.content.size - outside) + removed;
  }
  const suffix = doc.content.size - ($to.doc.content.size - $to.pos) + removed;
  if (command.command === "replace_range" && !command.text) return suffix;
  let end = suffix;
  for (let i = $to.index(); i < $to.parent.childCount; i++) {
    if (!$to.parent.child(i).attrs.node?.placeholder_content) break;
    end++;
  }
  return end;
}

/** How many one-time controls around `$pos` the edit that made `doc` removed. */
function removedAround($pos: ResolvedPos, doc: PMNode): number {
  let removed = 0;
  for (let depth = $pos.depth; depth > 0; depth--) {
    const node = $pos.node(depth);
    if (node.attrs.temporary && !holds(doc, node.attrs.id)) removed++;
  }
  return removed;
}

function holds(doc: PMNode, id: unknown): boolean {
  let found = false;
  doc.descendants((node) => {
    found ||= node.attrs.id === id;
    return !found;
  });
  return found;
}

/** A copy with only node types and text: no attributes or marks. */
function shape(node: PMNode): PMNode {
  if (node.isText) return schema.text(node.text!);
  const children: PMNode[] = [];
  node.forEach((child) => children.push(shape(child)));
  return node.type.create(Object.fromEntries(Object.keys(node.attrs).map((key) => [key, null])), children);
}

/**
 * Replaces the part of `tr.doc` whose shape differs from `fresh`, comparing
 * `now` and `want`, their shapes. Blocks added or removed are inserted or
 * deleted whole, and where a single block changed the comparison goes on
 * inside it, so a caret outside the change keeps its place.
 */
function patch(tr: Transaction, now: PMNode, want: PMNode, fresh: PMNode, start: number) {
  if (fresh.inlineContent) {
    const from = now.content.findDiffStart(want.content);
    if (from == null) return;
    let { a, b } = now.content.findDiffEnd(want.content)!;
    const overlap = from - Math.min(a, b);
    if (overlap > 0) {
      a += overlap;
      b += overlap;
    }
    tr.replace(start + from, start + a, fresh.slice(from, b));
    return;
  }
  const same = (i: number, j: number) => now.child(i).eq(want.child(j));
  let head = 0;
  while (head < now.childCount && head < want.childCount && same(head, head)) head++;
  let tail = 0;
  while (
    tail < now.childCount - head &&
    tail < want.childCount - head &&
    same(now.childCount - 1 - tail, want.childCount - 1 - tail)
  ) {
    tail++;
  }
  let from = start;
  for (let i = 0; i < head; i++) from += now.child(i).nodeSize;
  const removed = now.childCount - tail - head;
  const added = want.childCount - tail - head;
  const block = now.maybeChild(head);
  if (removed === 1 && added === 1 && block && !block.isLeaf && block.sameMarkup(want.child(head))) {
    patch(tr, block, want.child(head), fresh.child(head), from + 1);
    return;
  }
  let to = from;
  for (let i = head; i < head + removed; i++) to += now.child(i).nodeSize;
  const nodes: PMNode[] = [];
  for (let i = head; i < head + added; i++) nodes.push(fresh.child(i));
  tr.replaceWith(from, to, nodes);
}

/**
 * Gives the nodes and text of `tr.doc` from `start` on the attributes and
 * marks they have in `fresh`'s content, which has the same shape.
 *
 * The two are walked side by side, so the cost follows the size of `fresh`
 * and not the document's. Blocks line up child by child; inside a paragraph
 * the text can be split into nodes differently, so it is compared by offset.
 */
function relabel(tr: Transaction, fresh: PMNode, start = 0) {
  const changes: (() => void)[] = [];
  const walk = (now: PMNode, first: number, want: PMNode, start: number) => {
    want.forEach((node, offset, index) => {
      const pos = start + offset;
      const end = pos + node.nodeSize;
      if (node.isText) {
        let same = true;
        now.nodesBetween(offset, offset + node.nodeSize, (was) => {
          if (was.isText && !Mark.sameSet(was.marks, node.marks)) same = false;
          return same;
        });
        if (!same) {
          changes.push(() => {
            tr.removeMark(pos, end, null);
            for (const mark of node.marks) tr.addMark(pos, end, mark);
          });
        }
        return;
      }
      const was = want.inlineContent ? now.nodeAt(offset)! : now.child(first + index);
      if (!was.hasMarkup(node.type, node.attrs, node.marks)) {
        changes.push(() => tr.setNodeMarkup(pos, node.type, node.attrs, node.marks));
      }
      walk(was, 0, node, pos + 1);
    });
  };
  const $start = tr.doc.resolve(start);
  walk($start.parent, $start.index(), fresh, start);
  // None of these moves a position, so each applies where it was found.
  for (const change of changes) change();
}

/** The one-time controls in `doc` that `other` does not have, each before those inside it. */
function oneTimeOnlyIn(doc: PMNode, other: PMNode): Located[] {
  const kept = new Set<NodeId>();
  other.descendants((node) => void (node.attrs.temporary && kept.add(node.attrs.id)));
  const found: Located[] = [];
  doc.descendants((node, pos) => void (node.attrs.temporary && !kept.has(node.attrs.id) && found.push({ node, pos })));
  return found;
}

/** Leaves the contents of `controls`, whose positions count from `start`, in their place. */
function unwrap(tr: Transaction, controls: Located[], start = 0): Transaction {
  for (const { pos } of [...controls].reverse()) {
    const $start = tr.doc.resolve(start + pos + 1);
    tr.lift(new NodeRange($start, tr.doc.resolve($start.end()), $start.depth), $start.depth - 1);
  }
  return tr;
}

/**
 * Makes the blocks of `tr.doc` from `start` to `end` those of `want`.
 *
 * An edit can remove a one-time control and leave its contents, and undo brings
 * it back around them. Those contents are compared without the control, so a
 * caret in them keeps its place. Any other control comes and goes with its
 * contents, so it is compared whole.
 */
export function update(tr: Transaction, start: number, end: number, want: PMNode) {
  const blocksTo = (to: number) => schema.nodes.doc.create(null, tr.doc.slice(start, to).content);
  const old = blocksTo(end);
  const gone = oneTimeOnlyIn(old, want);
  const back = oneTimeOnlyIn(want, old);
  unwrap(tr, gone, start);
  const bare = back.length ? unwrap(EditorState.create({ doc: want }).tr, back).doc : want;
  patch(tr, shape(blocksTo(end - 2 * gone.length)), shape(bare), bare, start);
  for (const { node, pos } of back) {
    const inside = back.filter((other) => other.pos > pos && other.pos < pos + node.nodeSize).length;
    const from = start + pos;
    const to = from + node.nodeSize - 2 - 2 * inside;
    const $from = tr.doc.resolve(from);
    tr.wrap(new NodeRange($from, tr.doc.resolve(to), $from.depth), [{ type: node.type, attrs: node.attrs }]);
  }
  relabel(tr, want, start);
}

/** The story, or the table cell or content control in it, a splice names, and where its content starts. */
function container(doc: PMNode, story: NodeId, flow: NodeId): Located | null {
  if (flow === story) return { node: doc, pos: 0 };
  const { table, row, cell, control } = schema.nodes;
  let found: Located | null = null;
  doc.descendants((node, pos) => {
    if (found) return false;
    if ((node.type === cell || node.type === control) && node.attrs.id === flow) found = { node, pos: pos + 1 };
    return node.type === table || node.type === row || node.type === cell || node.type === control;
  });
  return found;
}

/** Where `point` is in `paragraph`, whose content starts at `start`. */
export function inParagraph(paragraph: PMNode, start: number, point: Point, session: Pick<Session, "inspectNode">): number | null {
  if ("start" in point && point.start === paragraph.attrs.id) return start;
  if ("end" in point && point.end === paragraph.attrs.id) return start + paragraph.content.size;
  let at: number | null = null;
  let left = "node" in point ? point.offset : 0;
  paragraph.descendants((child, offset) => {
    if (at !== null) return;
    if ("start" in point && child.attrs.id === point.start) {
      at = start + offset + 1;
    } else if ("end" in point && child.attrs.id === point.end) {
      at = start + offset + child.nodeSize - 1;
    } else if ("node" in point) {
      if (leafOf(child) !== point.node) return;
      const chars = [...child.text!];
      if (left <= chars.length) at = start + offset + chars.slice(0, left).join("").length;
      else left -= chars.length;
    } else if ("after" in point && child.attrs.id === point.after) {
      at = start + offset + child.nodeSize;
    } else if ("before" in point && child.attrs.id === point.before) {
      at = start + offset;
    }
  });
  if ("start" in point || "end" in point || at !== null || ("node" in point && point.offset !== 0)) return at;

  // An empty text leaf, field delimiter or bookmark can sit at a visible edge.
  // Walk the source in order. A marker inside a control and one just outside
  // it can adjoin the same text leaf on different sides of the control edge.
  const target = "node" in point ? point.node : "after" in point ? point.after : point.before;
  const drawn = new Map<NodeId, Located>();
  paragraph.descendants((node, offset) => {
    drawn.set(leafOf(node) ?? node.attrs.id, { node, pos: start + offset });
  });
  let edge = start;
  const find = (node: InspectNode): boolean => {
    if (node.id === target) {
      return "node" in point
        ? node.type === "text" && node.support === "editable" && node.text === ""
        : invisibleInline(node);
    }
    const visible = drawn.get(node.id);
    if (!visible) return node.children?.some(find) ?? false;
    if (!visible.node.isLeaf) {
      edge = visible.pos + 1;
      if (node.children?.some(find)) return true;
    }
    edge = visible.pos + visible.node.nodeSize;
    return false;
  };
  return find(session.inspectNode(paragraph.attrs.id)) ? edge : null;
}

export interface EditorOptions {
  /** Plugins of whatever draws the view and steers its selection. */
  plugins?: Plugin[];
  /** Shows other people's carets and selections. */
  carets?(carets: Caret[]): void;
  /** The document's styles, for the keys that give a heading or the default style. */
  styles?: Style[];
  /** Text actually laid out for page-field result leaves in the story being copied. */
  clipboardFields?(): ReadonlyMap<NodeId, string>;
  /** Sizes and places an image pasted into this story. */
  pasteImage?(image: Blob): void;
}

/** A view of one story, drawn from the session's inspection of it. */
export function createEditor(mount: HTMLElement, story: InspectNode, session: Session, options: EditorOptions = {}) {
  const { events } = session;
  const draw = () => buildDoc(session.inspectNode(story.id));
  // The last state whose document the engine agrees with. Edits made while an
  // IME is composing are committed against it when the composition ends.
  let synced = EditorState.create({ doc: buildDoc(story) });
  let composingOver: EditorState | null = null;

  /** Replaces what differs from the session's story. */
  const redraw = () => {
    const fresh = draw();
    const tr = view.state.tr.setMeta(SYNC, true);
    if (!tr.doc.eq(fresh)) {
      // Only types and text are compared, and attributes and marks are set in
      // place: a list item added above renumbers the items below it, and a
      // shared session's view can renumber the nodes it created after any
      // change. Replacing a paragraph for that would move the caret out of it.
      update(tr, 0, tr.doc.content.size, fresh);
    }
    view.dispatch(tr);
  };

  /**
   * Replaces the blocks each splice names. They are compared first, as in
   * `redraw`, so a caret in a block that kept its shape keeps its place.
   */
  const splice = (splices: Splice[]) => {
    const tr = view.state.tr.setMeta(SYNC, true);
    const block = blocks();
    // A table drawn again here already shows its cells as they are now.
    const drawn = new Set<NodeId>();
    for (const { flow, at, removed, blocks: ids } of splices) {
      if (drawn.has(flow)) continue;
      const parent = container(tr.doc, story.id, flow);
      // A cell a vertical merge hides is not drawn.
      if (!parent || at + removed > parent.node.childCount) return redraw();
      let from = parent.pos;
      for (let i = 0; i < at; i++) from += parent.node.child(i).nodeSize;
      let to = from;
      for (let i = at; i < at + removed; i++) to += parent.node.child(i).nodeSize;
      const fresh = session.inspectChildren(flow, at, at + ids.length).map(block);
      for (const node of fresh) node.descendants((n) => void (n.type === schema.nodes.cell && drawn.add(n.attrs.id)));
      update(tr, from, to, schema.nodes.doc.create(null, fresh));
    }
    view.dispatch(tr);
  };

  const position = (paragraph: NodeId, point: Point) => {
    let found: number | null = null;
    view.state.doc.descendants((node, pos) => {
      if (found !== null) return false;
      if (node.type !== schema.nodes.paragraph) return !node.isAtom;
      if (node.attrs.id === paragraph) found = inParagraph(node, pos + 1, point, session);
      return false;
    });
    return found;
  };

  const carets = options.carets ?? (() => {});

  /** Whether Track Changes is off, so a change it does not record may go ahead; if not, says so. */
  const untracked = () => {
    if (session.tracking) events.refused(TRACKING);
    return !session.tracking;
  };

  const run = (command: Command | Command[]) => {
    if (untracked()) apply(Array.isArray(command) ? command : [command]);
  };

  /** Applies commands whatever Track Changes says, as a comment, which it does not record, is. */
  const apply = (commands: Command[], media?: Uint8Array, caret?: () => number | null) => {
    const before = hold(synced.selection, session);
    try {
      session.apply(commands, media);
    } catch (e) {
      events.refused(explain(e));
      return false;
    }
    finish(before, caret);
    return true;
  };

  /** Draws the change that was applied, puts the caret at `caret` if it gives a place, and keeps the selection from before and after it. */
  const finish = (before: Held | null, caret?: () => number | null) => {
    session.refresh();
    const at = caret?.() ?? null;
    if (at !== null) placeCaret(at);
    session.record({ before, after: hold(view.state.selection, session) });
  };

  const placeCaret = (at: number) => {
    const { doc } = view.state;
    const pos = Math.max(0, Math.min(at, doc.content.size));
    view.dispatch(view.state.tr.setSelection(Selection.near(doc.resolve(pos))).scrollIntoView());
  };

  const insert = (command: Command, $from: ResolvedPos, $to: ResolvedPos, media?: Uint8Array) => {
    if (!untracked()) return;
    // A surviving control edge inside the selection changes the size of the suffix.
    const crossesControl = !$from.sameParent($to) &&
      ($from.parent.type === schema.nodes.inline_control || $to.parent.type === schema.nodes.inline_control);
    const start = crossesControl && pointAt($from, true);
    const token = start && session.sticky(start);
    apply([command], media, () => {
      const caret = token && session.resolve(token);
      const pos = caret ? position(caret.paragraph, caret.point) : null;
      return pos ?? replacementEnd(command, $from, $to, view.state.doc);
    });
  };

  /**
   * Replaces the selection, or `start` to `stop`, with text whose line feeds
   * start paragraphs. Text typed over a selection takes the formatting of its
   * first character, as in Word, and pasted at a caret that of the text
   * before it.
   */
  const replace = (state: EditorState, text: string, start = state.selection.from, stop = state.selection.to): boolean => {
    const [$from, $to] = [state.doc.resolve(start), state.doc.resolve(stop)];
    const [from, to] = rangePoints($from, $to);
    if (!from || !to) return false;
    insert({ command: "replace_range", from, to, text }, $from, $to);
    return true;
  };

  /** Bold, italic or underline: off if all the selected text has it, and otherwise on, as in Word. */
  const format =
    (property: Formatting): PMCommand =>
    (state) => {
      if (state.selection.empty) {
        events.refused(UNSELECTED);
        return true;
      }
      const { $from, $to } = state.selection;
      const from = pointAt($from, true);
      const to = pointAt($to);
      // The text does not change, so the redrawn blocks keep the selection.
      if (from && to) run({ command: "format_range", from, to, format: { [property]: !formatted(state)[property] } });
      return true;
    };

  const style =
    (id: string): PMCommand =>
    (state) => {
      const { $from, $to } = state.selection;
      const from = pointAt($from, true);
      const to = pointAt($to);
      if (from && to) run({ command: "set_paragraph_style", from, to, style: id });
      return true;
    };

  /** ⌘⌥1 to ⌘⌥3 give a heading and ⌘⌥0 the default style, as in Google Docs. */
  const level =
    (n: number): PMCommand =>
    (state, dispatch, view) => {
      const found = builtIn(options.styles ?? [], n);
      if (!found) {
        events.refused(`This document has no ${n ? `Heading ${n}` : "default paragraph"} style.`);
        return true;
      }
      return style(found.id)(state, dispatch, view);
    };

  /** Bullets or numbering: off if every paragraph is already that kind of list, and otherwise on, as in Word. */
  const list =
    (kind: ListKind): PMCommand =>
    (state) => {
      const { $from, $to } = state.selection;
      const from = pointAt($from, true);
      const to = pointAt($to);
      if (from && to) run({ command: "set_list", from, to, kind: listKind(state) === kind ? null : kind });
      return true;
    };

  /**
   * Tab and Shift+Tab move list paragraphs a level in or out when the caret
   * is at the start of one or the selection spans paragraphs, as in Word.
   */
  const indent =
    (by: 1 | -1): PMCommand =>
    (state) => {
      const { $from, $to, from: start, to: end, empty } = state.selection;
      const depth = paragraphDepth($from);
      if (empty && (depth === null || start !== $from.start(depth))) return false;
      if (!empty && depth !== null && end <= $from.end(depth)) return false;
      let listed = false;
      state.doc.nodesBetween(start, end, (node) => {
        if (node.type !== schema.nodes.paragraph) return true;
        listed ||= listOf(node) !== null;
        return false;
      });
      if (!listed) return false;
      const from = pointAt($from, true);
      const to = pointAt($to);
      if (from && to) run({ command: "change_list_level", from, to, by });
      return true;
    };

  const link = (target: string | null, selection: Selection) => {
    if (!untracked()) return false;
    const from = pointAt(selection.$from, true);
    const to = pointAt(selection.$to);
    if (!from || !to || selection.empty) {
      events.refused(UNLINKED);
      return false;
    }
    return apply([{ command: "set_link", from, to, target }]);
  };

  const startLink: PMCommand = () => {
    if (untracked()) events.linking?.();
    return true;
  };

  /** A comment on the selection, or at the caret, as Word adds one at the insertion point. */
  const comment =
    (text: string, by: Track): PMCommand =>
    (state) => {
      const { $from, $to } = state.selection;
      const [from, to] = rangePoints($from, $to);
      if (from && to) return apply([{ command: "add_comment", from, to, text, by }]);
      events.refused(UNPLACED);
      return false;
    };

  const startComment: PMCommand = () => {
    events.commenting?.();
    return true;
  };

  /**
   * As Word's table menu does: a new row or column copies the caret's, and
   * a column is the grid column the caret's cell starts in, or for one to
   * its right, the last it covers.
   */
  const table =
    (edit: TableEdit): PMCommand =>
    (state) => {
      const found = cellAt(state);
      if (!found) {
        events.refused(UNTABLED);
        return true;
      }
      const row = found.row.attrs.id;
      const tableId = found.table.attrs.id;
      const { column, colspan: span } = found.cell.attrs;
      const commands: Record<TableEdit, Command> = {
        row_above: { command: "insert_row", row, below: false },
        row_below: { command: "insert_row", row, below: true },
        column_left: { command: "insert_column", table: tableId, index: column, like: column },
        column_right: { command: "insert_column", table: tableId, index: column + span, like: column + span - 1 },
        remove_row: { command: "remove_node", node: row },
        remove_column: { command: "remove_column", table: tableId, index: column },
        remove_table: { command: "remove_node", node: tableId },
      };
      const command = commands[edit];
      const caret = () => {
        const { doc } = view.state;
        if ("index" in command) return tableCell(doc, tableId, { column: command.index });
        if (command.command !== "insert_row") return null;
        const index = found.table.children.filter((child) => child.type === schema.nodes.row).indexOf(found.row);
        return tableCell(doc, tableId, { row: command.below ? index + 1 : index });
      };
      if (untracked()) apply([command], undefined, caret);
      return true;
    };

  /** One change, as in Word, so one undo takes the picture out and gives the selection back. */
  const picture =
    (bytes: Uint8Array, width_emu: number, height_emu: number, range: { anchor: number; head: number }): PMCommand =>
    (state) => {
      if (!untracked()) return true;
      const selection = TextSelection.create(state.doc, range.anchor, range.head);
      const { $from, $to, empty } = selection;
      const [from, to] = rangePoints($from, $to);
      if (!from || !to) {
        events.refused(UNPLACED);
        return true;
      }
      let media: string;
      try {
        media = session.mediaName(bytes);
      } catch (e) {
        events.refused(explain(e));
        return true;
      }
      const command: Command = { command: "insert_picture", at: from, ...(empty ? {} : { to }), media, width_emu, height_emu };
      // A selection that is no longer the range is where the person works
      // now, so it stays.
      if (selection.eq(state.selection)) insert(command, $from, $to, bytes);
      else apply([command], bytes);
      return true;
    };

  /** Takes the caret's paragraph out of its list. */
  const unlist = ($cursor: ResolvedPos) => {
    const at = pointAt($cursor);
    if (at) run({ command: "set_list", from: at, to: at, kind: null });
  };

  /**
   * Replaces a range of `before`, the view it is in, with `text`, tracked as
   * the session's author: what they inserted is removed, anything else is
   * marked deleted, and the text is marked inserted. The caret goes before
   * the range for Backspace, past the hidden text the range kept at its
   * start, and otherwise after what replaced it.
   */
  const track = (before: PMNode, { from, to, at }: Span, text: string, back = false) => {
    const author = session.tracking!;
    const [$from, $to] = [before.resolve(at[0]), before.resolve(at[1])];
    const date = dated(author, [$from.nodeBefore, $to.nodeAfter, $from.nodeAfter, $to.nodeBefore]);
    const command: Command = { command: "replace_range", from, to, text, track: { author, date } };
    const caret = () => {
      const { doc } = view.state;
      return back ? pastHidden(before, at[0], 1) - removedAround($from, doc) : replacementEnd(command, $from, $to, doc);
    };
    if (!apply([command], undefined, caret) && !view.state.doc.eq(synced.doc)) redraw();
  };

  /** Replaces `from`..`to` of the view with `text` as a tracked change, if the engine has names for both ends. */
  const typed = (from: number, to: number, text: string, back = false): boolean => {
    const { doc } = view.state;
    const [start, end] = rangePoints(doc.resolve(from), doc.resolve(to));
    if (!start || !end) return false;
    track(doc, { from: start, to: end, at: [from, to] }, text, back);
    return true;
  };

  const replaceInput = (from: number, to: number, text: string, back = false) =>
    session.tracking ? typed(from, to, text, back) : replace(view.state, text, from, to);

  /** Backspace, or Delete going `forward`: deletes the selection, or what is beside the caret, as a tracked change. */
  const erase =
    (forward: boolean): PMCommand =>
    (state) => {
      const { from, to, empty } = state.selection;
      if (!empty) return typed(from, to, "", !forward);
      // Text uses the browser's native deletion range. Move past any existing
      // deletion before letting the browser choose the character to erase.
      let pos = from;
      for (;;) {
        const $pos = state.doc.resolve(pos);
        const node = forward ? $pos.nodeAfter : $pos.nodeBefore;
        if (node?.type === schema.nodes.inline_atom && removedRevision(node.attrs.node)) {
          pos += forward ? node.nodeSize : -node.nodeSize;
          continue;
        }
        if (isHidden(node)) return true;
        if (node?.isText) {
          if (pos !== from) view.dispatch(state.tr.setSelection(TextSelection.create(state.doc, pos)));
          return false;
        }
        if (node) {
          const edge = pos + (forward ? node.nodeSize : -node.nodeSize);
          return typed(Math.min(pos, edge), Math.max(pos, edge), "", !forward);
        }
        if ($pos.parent.type !== schema.nodes.paragraph) return true;
        const parent = $pos.node(-1);
        const index = $pos.index(-1) + (forward ? 1 : -1);
        const neighbour = parent.maybeChild(index);
        if (!neighbour) return true;
        if (neighbour.type !== schema.nodes.paragraph) {
          events.refused(BESIDE);
          return true;
        }
        const [first, second] = forward ? [$pos.parent, neighbour] : [neighbour, $pos.parent];
        const across = pos + (forward ? 2 : -2);
        if (first.attrs.info.mark_revision === "del") {
          pos = across;
          continue;
        }
        track(state.doc, {
          from: { end: first.attrs.id }, to: { start: second.attrs.id },
          at: [Math.min(pos, across), Math.max(pos, across)],
        }, "", !forward);
        return true;
      }
    };

  /**
   * A key that deletes a word or to a line's edge: the browser deletes, and
   * the change is tracked when it settles. At a paragraph's edge it takes the
   * paragraph mark, as Backspace or Delete does.
   */
  const eraseFurther =
    (forward: boolean): PMCommand =>
    (state, dispatch, view) => {
      const $cursor = (state.selection as TextSelection).$cursor;
      if ($cursor && $cursor.parentOffset !== (forward ? $cursor.parent.content.size : 0)) return false;
      return erase(forward)(state, dispatch, view);
    };

  const controlArrow = (step: -1 | 1, extend = false): PMCommand => (state) => {
    const { $head, empty, anchor } = state.selection;
    if (!empty && !extend) return false;
    const next = step < 0 ? $head.nodeBefore : $head.nodeAfter;
    if (next?.type !== schema.nodes.inline_control && !(next === null && $head.parent.type === schema.nodes.inline_control)) return false;
    const pos = $head.pos + step;
    view.dispatch(state.tr.setSelection(TextSelection.create(state.doc, extend ? anchor : pos, pos)).scrollIntoView());
    return true;
  };
  const hiddenArrowKey = (step: -1 | 1, extend = false): PMCommand => (state) => {
    if (!state.selection.empty && !extend) return false;
    const to = hiddenArrow(state, step);
    if (!to) return false;
    const head = "stop" in to ? to.stop : to.skip;
    view.dispatch(state.tr.setSelection(TextSelection.create(state.doc, extend ? state.selection.anchor : head, head)).scrollIntoView());
    // Past the hidden text, the next keymaps and then the browser move the caret on.
    return "stop" in to;
  };
  const deleteInlineControl = (forward: boolean): PMCommand => (state) => {
    const { $head, empty } = state.selection;
    if (!empty) return false;
    const inside = $head.parent.type === schema.nodes.inline_control;
    const adjacent = forward ? $head.nodeAfter : $head.nodeBefore;
    if (inside && adjacent?.isText) {
      if (isHidden(adjacent)) return true;
      const value = $head.parent.textBetween(0, $head.parent.content.size, undefined, "￼");
      const cluster = graphemes.segment(value).containing($head.parentOffset - (forward ? 0 : 1))!;
      const edge = $head.start() + cluster.index + (forward ? cluster.segment.length : 0);
      const from = Math.min(edge, $head.pos), to = Math.max(edge, $head.pos);
      return replaceInput(from, to, "", !forward);
    }
    if (inside && adjacent !== null) return false;
    if (inside && $head.parent.content.size) return controlArrow(forward ? 1 : -1)(state);
    if (!inside && adjacent?.type !== schema.nodes.inline_control) return false;
    if (!inside && adjacent!.content.size) return controlArrow(forward ? 1 : -1)(state);
    const start = inside ? $head.before() : forward ? $head.pos : $head.pos - adjacent!.nodeSize;
    const control = inside ? $head.parent : adjacent!;
    return replaceInput(start, start + control.nodeSize, "", !forward);
  };

  /** The keys below, while Track Changes is on. */
  const whileTracking = (command: PMCommand): PMCommand => (state, dispatch, view) =>
    !!session.tracking && command(state, dispatch, view);

  /** A change the browser made, such as an IME's, as one tracked change. */
  const settleTracked = (next: EditorState) => {
    const change = textChange(synced.doc, next.doc, next.selection.head);
    if (change === null) return view.updateState(next);
    if (typeof change === "string") {
      events.refused(change);
      if (!view.state.doc.eq(synced.doc)) redraw();
      return;
    }
    const before = synced.doc;
    // The view shows the browser's change until the engine's replaces it.
    view.updateState(next);
    track(before, change, change.text, !change.text);
  };

  const settle = (next: EditorState) => {
    if (session.tracking) return settleTracked(next);
    const before = hold(synced.selection, session);
    const change = textChange(synced.doc, next.doc, next.selection.head);
    try {
      if (typeof change === "string") throw new Error(change);
      if (change) session.apply([{ command: "replace_range", from: change.from, to: change.to, text: change.text }]);
    } catch (error) {
      events.refused(explain(error));
      if (!view.state.doc.eq(synced.doc)) redraw();
      return;
    }
    view.updateState(next);
    synced = next;
    finish(before);
    // The engine answers a change by drawing what it changed. Where it drew
    // nothing, it changed nothing, and the view goes back to what it holds.
    if (change && view.state === next) redraw();
  };

  /** Enter and Shift+Enter: split the paragraph, or break the line, at the caret. */
  const split =
    (command: "split_paragraph" | "insert_break"): PMCommand =>
    (state, _dispatch, view) => {
      if (!view) return false;
      const $cursor = (state.selection as TextSelection).$cursor;
      // Enter in an empty list item ends the list, as in Word.
      if (command === "split_paragraph" && $cursor?.parent.content.size === 0 && listOf($cursor.parent)) {
        unlist($cursor);
        return true;
      }
      if (!state.selection.empty && command === "split_paragraph") return replace(state, "\n");
      if (!state.selection.empty) {
        const { $from, $to } = state.selection;
        const from = pointAt($from, true);
        const to = pointAt($to);
        if (from && to) insert({ command: "insert_break", at: from, to }, $from, $to);
        return true;
      }
      const { $from } = view.state.selection;
      const at = pointAt($from);
      if (at) insert({ command, at }, $from, $from);
      return true;
    };

  /** Backspace at a paragraph's start, or Delete at its end, joins it with its neighbour. */
  const join =
    (forward: boolean): PMCommand =>
    (state) => {
      if (spans(state)) return replace(state, "");
      const $cursor = (state.selection as TextSelection).$cursor;
      if (!$cursor || $cursor.parent.type !== schema.nodes.paragraph) return false;
      if ($cursor.parentOffset !== (forward ? $cursor.parent.content.size : 0)) return false;
      // Backspace at a list item's start takes it out of the list, as in Word.
      if (!forward && listOf($cursor.parent)) {
        unlist($cursor);
        return true;
      }
      const parent = $cursor.node(-1);
      const index = $cursor.index(-1) + (forward ? 1 : -1);
      const neighbour = index >= 0 && index < parent.childCount ? parent.child(index) : null;
      if (!neighbour) return true;
      if (neighbour.type === schema.nodes.block_atom) {
        // An atom nothing of which is drawn, such as a section's properties, is not removed unseen.
        if (drawn(neighbour.attrs.node)) run({ command: "remove_node", node: neighbour.attrs.id });
      } else if (neighbour.type === schema.nodes.control) {
        events.refused(CONTROL);
      } else if (neighbour.type !== schema.nodes.paragraph) {
        events.refused(TABLE);
      } else if (untracked()) {
        // The caret ends up where the first paragraph's text ended, which a
        // one-time control the join removed no longer opens before.
        const paragraph = forward ? $cursor.parent.attrs.id : neighbour.attrs.id;
        const end = forward ? $cursor.pos : $cursor.pos - 2;
        apply([{ command: "merge_paragraphs", paragraph }], undefined, () => end - removedAround($cursor, view.state.doc));
      }
      return true;
    };

  const view: EditorView = new EditorView(mount, {
    state: EditorState.create({
      doc: synced.doc,
      plugins: [
        keymap({ ArrowLeft: hiddenArrowKey(-1), ArrowRight: hiddenArrowKey(1),
          "Shift-ArrowLeft": hiddenArrowKey(-1, true), "Shift-ArrowRight": hiddenArrowKey(1, true) }),
        keymap({ ArrowLeft: controlArrow(-1), ArrowRight: controlArrow(1),
          "Shift-ArrowLeft": controlArrow(-1, true), "Shift-ArrowRight": controlArrow(1, true) }),
        keymap(
          Object.fromEntries(
            Object.entries({
              Enter: (state: EditorState) => typed(state.selection.from, state.selection.to, "\n"),
              "Shift-Enter": () => !untracked(),
              Backspace: erase(false),
              "Shift-Backspace": erase(false),
              Delete: erase(true),
              "Mod-Backspace": eraseFurther(false),
              "Alt-Backspace": eraseFurther(false),
              "Mod-Delete": eraseFurther(true),
              "Alt-Delete": eraseFurther(true),
            } satisfies Record<string, PMCommand>).map(([key, command]) => [key, whileTracking(command)]),
          ),
        ),
        keymap({
          Enter: split("split_paragraph"),
          "Shift-Enter": split("insert_break"),
          Backspace: join(false),
          Delete: join(true),
          "Mod-b": format("bold"),
          "Mod-i": format("italic"),
          "Mod-u": format("underline"),
          "Mod-Alt-0": level(0),
          "Mod-Alt-1": level(1),
          "Mod-Alt-2": level(2),
          "Mod-Alt-3": level(3),
          "Shift-Mod-8": list("bullet"),
          "Shift-Mod-7": list("number"),
          "Mod-k": startLink,
          "Mod-Alt-m": startComment,
          Tab: indent(1),
          "Shift-Tab": indent(-1),
          "Mod-z": session.undo,
          "Shift-Mod-z": session.redo,
          "Mod-y": session.redo,
        }),
        keymap(baseKeymap),
        ...(options.plugins ?? []),
      ],
    }),
    editable: () => !session.viewOnly,
    // A view that is not editable takes focus only with a tab index, and it needs focus for copy to reach it.
    attributes: { tabindex: "0" },
    handleKeyDown(view, event) {
      const forward = event.key === "Delete";
      if (!forward && event.key !== "Backspace") return false;
      const { $head } = view.state.selection;
      const modified = event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
      if (modified && session.tracking) return false;
      // Inside text, the native word or line command supplies its range in beforeinput.
      // Beside a control, ProseMirror would delete the entire node for an unhandled key.
      if ($head.parent.type === schema.nodes.inline_control && (event.altKey || event.ctrlKey || event.metaKey)) return false;
      return deleteInlineControl(forward)(view.state);
    },
    // A tab is an OOXML element, not text, so a pasted one becomes a space, and
    // characters XML cannot hold are dropped.
    handlePaste(view, event) {
      const raw = event.clipboardData?.getData("text/plain") ?? "";
      // Text comes first: an app such as Word copies a picture of the text with it.
      const image = [...(event.clipboardData?.files ?? [])].find((f) => PICTURES.test(f.type));
      if (!raw && image && options.pasteImage) {
        options.pasteImage(image);
        return true;
      }
      const text = raw
        .replace(/\r\n?/g, "\n")
        .replace(/\t/g, " ")
        .replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\uFFFE\uFFFF]/g, "");
      // A paste with nothing the document can hold is not a deletion of the selection.
      if (!text) {
        events.refused(UNPASTED);
        return true;
      }
      if (session.tracking) return typed(view.state.selection.from, view.state.selection.to, text);
      // What is pasted replaces the selection whole, as typing over it does.
      if (!replace(view.state, text)) events.refused(STRUCTURE);
      return true;
    },
    handleTextInput(view, from, to, text) {
      if (view.composing) return false;
      if (session.tracking) return typed(from, to, text);
      if (spans(view.state)) return replace(view.state, text);
      return from !== to && replace(view.state, text, from, to);
    },
    transformCopied(slice) {
      let fields: ReadonlyMap<NodeId, string> | undefined;
      const readFields = options.clipboardFields;
      const fieldText = readFields && ((id: NodeId) => {
        fields ??= readFields();
        // Subsequent result leaves of a field can have no painted text.
        return fields.get(id) ?? "";
      });
      const content = clipboardContent(slice.content, fieldText);
      return new Slice(content, slice.openStart, slice.openEnd);
    },
    clipboardSerializer,
    clipboardTextSerializer: (slice) => copiedText(slice.content),
    handleDrop: () => true,
    handleDOMEvents: {
      beforeinput(view, event) {
        const { inputType } = event;
        // The Edit menu, and undo gestures on touch keyboards.
        if (inputType === "historyUndo" || inputType === "historyRedo") {
          event.preventDefault();
          if (inputType === "historyUndo") session.undo();
          else session.redo();
          return true;
        }
        if (!event.cancelable || event.isComposing || view.composing) return false;
        if ((inputType === "deleteContentBackward" || inputType === "deleteContentForward") && erasesHidden(view.state, inputType === "deleteContentBackward")) {
          event.preventDefault();
          return true;
        }

        const selection = view.state.selection;
        let { from, to } = selection;
        const characterDeletion = inputType === "deleteContentBackward" || inputType === "deleteContentForward";
        const deleting = characterDeletion || /^delete(Word|SoftLine|HardLine)(Backward|Forward)$/.test(inputType);
        let text = "";
        if (deleting) {
          if (session.tracking && !characterDeletion) return false;
        } else {
          if (selection.empty && !controlPoint(selection.$head)) return false;
          if (inputType !== "insertText" && inputType !== "insertReplacementText") return false;
          const data = event.data ?? event.dataTransfer?.getData("text/plain");
          if (!data) return false;
          text = data;
        }

        // Plain typing replaces the selection whole, even if every letter is
        // identical. For a correction or deletion the browser names its target.
        const nativeDeletion = deleting && !session.tracking;
        if (inputType !== "insertText" && (!nativeDeletion || selection.empty)) {
          const [range] = event.getTargetRanges();
          if (!range) return false;
          // The native range can put the caret just outside a control it would empty.
          if (!nativeDeletion || inputType.endsWith("Backward"))
            from = view.posAtDOM(range.startContainer, range.startOffset);
          if (!nativeDeletion || inputType.endsWith("Forward"))
            to = view.posAtDOM(range.endContainer, range.endOffset);
        }
        if (nativeDeletion) {
          const inControl = (pos: number) => view.state.doc.resolve(pos).parent.type === schema.nodes.inline_control;
          if (!inControl(from) && !inControl(to)) return false;
        }
        event.preventDefault();
        const handled = replaceInput(from, to, text, inputType === "deleteContentBackward");
        if (!handled) events.refused(STRUCTURE);
        return true;
      },
      compositionstart(view) {
        const { state } = view;
        const { from, to, empty } = state.selection;
        if (empty) return false;
        // Compose at the original start. Removing a selection across a control
        // can leave its closing edge between that position and the remaining text.
        const tr = state.tr.deleteRange(from, to);
        const caret = Selection.near(tr.doc.resolve(tr.mapping.map(from, -1)));
        if (!(caret instanceof TextSelection)) {
          events.refused(STRUCTURE);
          view.dom.blur();
          return true;
        }
        // Only the input view changes until the engine replaces the range on commit.
        composingOver = state;
        view.updateState(state.apply(tr.setSelection(caret)));
        return false;
      },
      compositionend(view, event) {
        if (composingOver) {
          const before = composingOver;
          composingOver = null;
          view.updateState(before);
          // ProseMirror clears its composing flag after this handler. The normal
          // replacement can then publish its final caret to collaborators.
          if (event.data) queueMicrotask(() => {
            const { from, to } = before.selection;
            if (!replaceInput(from, to, event.data)) events.refused(STRUCTURE);
          });
        }
        // ProseMirror reads the composed text after this event.
        setTimeout(() => {
          if (view.composing) return;
          if (!view.state.doc.eq(synced.doc)) settle(view.state);
          session.resume();
        });
        return false;
      },
    },
    dispatchTransaction(tr: Transaction) {
      // ProseMirror has written the clipboard before it deletes a cut selection.
      if (tr.getMeta("uiEvent") === "cut" && session.tracking) {
        typed(view.state.selection.from, view.state.selection.to, "");
        return;
      }
      if (tr.getMeta("uiEvent") === "cut" && spans(view.state)) {
        replace(view.state, "");
        return;
      }
      if (tr.selectionSet && tr.selection instanceof AllSelection) tr.setSelection(storySelection(tr.selection));
      const next = view.state.apply(tr);
      if (tr.getMeta(SYNC)) {
        view.updateState(next);
        synced = next;
      } else if (!tr.docChanged || view.composing) {
        view.updateState(next);
        if (next.doc === synced.doc) synced = next;
      } else {
        settle(next);
      }
      // A local command that places the caret shares it. A remote redraw only maps it.
      if ((tr.selectionSet || (tr.docChanged && !tr.getMeta(SYNC))) && !view.composing && view.hasFocus()) {
        const { $head, $anchor, empty } = view.state.selection;
        session.selected?.(pointAt($head), empty ? null : pointAt($anchor));
      }
      if (view.hasFocus()) {
        const link = linkAt(view.state);
        events.formatting?.(
          formatted(view.state),
          paragraphStyle(view.state),
          listKind(view.state),
          link && link.href,
          cellAt(view.state) !== null,
        );
      }
    },
  });
  const editor: Editor = {
    story: story.id,
    view,
    redraw,
    splice,
    position,
    carets,
    format: (property) => format(property)(view.state, view.dispatch, view),
    style: (id) => style(id)(view.state, view.dispatch, view),
    list: (kind) => list(kind)(view.state, view.dispatch, view),
    link,
    startLink: () => startLink(view.state, view.dispatch, view),
    comment: (text, by) => comment(text, by)(view.state, view.dispatch, view),
    startComment: () => startComment(view.state, view.dispatch, view),
    reply: (id, text, by) => apply([{ command: "reply_to_comment", comment: id, text, by }]),
    // Word tracks no change to a setting.
    updateFields: (on) => apply([{ command: "set_update_fields", on }]),
    fill: (control, fill) => untracked() && apply([{ command: "fill_content_control", control, fill }]),
    updateFieldResults: (pages) => {
      if (untracked()) apply([{ command: "update_fields", now: localNow(), pages }]);
    },
    table: (edit) => table(edit)(view.state, view.dispatch, view),
    picture: (bytes, width, height, range) => picture(bytes, width, height, range)(view.state, view.dispatch, view),
  };
  session.attach(editor);
  return editor;
}
