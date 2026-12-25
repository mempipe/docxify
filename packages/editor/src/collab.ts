import { Selection, TextSelection } from "prosemirror-state";
// Editing through the engine's Yrs replica (docx-engine-yrs), alone or
// together. Every edit changes the replica's editing state, and the replica
// derives the displayed document. Plain text edits can rebuild one paragraph;
// structural and formatting changes may require a full rebuild.
// Undo takes back this person's own changes.
//
// One person editing alone has a replica and nothing else (`alone`).
//
// People editing together each have a replica, kept in step through a Y.Doc
// (`connect`). A Hocuspocus provider keeps the Y.Doc in step with the server,
// which seeded it from the base DOCX (collab-server.ts). The Y.Doc only
// carries the state:
//
// - what a local edit, undo or redo wrote to the replica goes into the Y.Doc,
//   which sends it;
// - an update from elsewhere goes from the Y.Doc into the replica.
//
// Updates from elsewhere are applied once per frame, together, and undo
// leaves everyone else's changes.
//
// Awareness carries each person's name and colour, and their selection as
// positions the replica keeps beside the same content while others edit.

import { authorColor } from "./colors.ts";
import { find, hold, type Caret, type Editor, type EditorEvents, type Held, type Selections, type Session } from "./editor.ts";
import type { DocxEngine, DocxShared } from "./engine.ts";
import { HocuspocusProvider, Y } from "./collab-deps.ts";
import type { Command, NodeId, Point } from "./types.ts";

/** The client ID the server seeds with. Browsers never use it. */
export const SEEDER = 1;

const LOCAL = Symbol("replica");

export const VIEW_ONLY = "This document is view only";

export interface User {
  name: string;
}

export interface Person extends User {
  /** The colour this person's name has here, from `authorColor`. */
  color: string;
  self: boolean;
}

export interface SessionOptions {
  /** The colours people are given on balloons, carets and in `Presence`, in place of the editor's own. */
  palette?: readonly string[];
}

export interface Presence {
  status: string;
  people: Person[];
}

type Awareness = NonNullable<HocuspocusProvider["awareness"]>;

/** The selections around a change, and how many times others' updates had been applied when it was made. */
type Step = Selections & { heard: number };

/** What keeps a replica in step with the others editing the document. */
interface Link {
  ydoc: Y.Doc;
  awareness: Awareness | null;
}

export class ReplicaSession implements Session {
  readonly events: EditorEvents;
  tracking: string | null = null;
  /**
   * False when the server made this connection read-only. The server drops
   * what such a connection sends, so a change made here would only show text
   * nobody else has. The session then stays view-only whatever asks it to edit.
   */
  readonly canEdit: boolean;
  readonly palette: readonly string[] | undefined;
  readonly replica: DocxShared;
  touched?: (stories: NodeId[] | "all") => void;
  /** Absent while one person edits alone. */
  private readonly ydoc: Y.Doc | null;
  private readonly awareness: Awareness | null;
  private readonly changed: () => void;
  private editors: Editor[] = [];
  private queued: Uint8Array[] = [];
  private scheduled = false;
  private moved: ReturnType<typeof setTimeout> | undefined;
  private viewing = false;
  /** One for each change the replica keeps for undo and redo, or nothing where no editor recorded it. */
  private readonly done: (Step | undefined)[] = [];
  private readonly undone: (Step | undefined)[] = [];
  /** How many times updates from others were applied. */
  private heard = 0;

  constructor(
    replica: DocxShared,
    events: EditorEvents,
    changed: () => void,
    link?: Link,
    { canEdit = true, palette }: SessionOptions & { canEdit?: boolean } = {},
  ) {
    this.replica = replica;
    this.canEdit = canEdit;
    this.palette = palette;
    if (!link) replica.stopLocalUpdates();
    this.ydoc = link?.ydoc ?? null;
    this.awareness = link?.awareness ?? null;
    this.events = events;
    this.changed = changed;
    this.ydoc?.on("update", (update: Uint8Array, origin: unknown) => {
      if (origin === LOCAL) return;
      this.queued.push(update);
      this.schedule();
    });
    this.awareness?.on("change", () => this.showCarets());
  }

  inspectNode = (node: NodeId) => this.replica.inspectNode(node);
  inspectChildren = (parent: NodeId, start: number, end: number) => this.replica.inspectChildren(parent, start, end);
  settings = () => this.replica.settings();
  text = (node: NodeId) => this.replica.text(node);
  // Preparation is read-only; apply commits bytes with the accepted picture.
  mediaName = (bytes: Uint8Array) => this.replica.mediaName(bytes);
  sticky = (point: Point) => this.replica.sticky(point);
  resolve = (token: string) => this.replica.resolve(token);

  apply(commands: Command[], media?: Uint8Array) {
    if (this.viewOnly) throw new Error(VIEW_ONLY);
    this.send(() => {
      this.replica.apply(commands, media);
      return true;
    });
    this.align();
  }

  record(selections: Selections) {
    // An edit that wrote nothing is no change, so the last one keeps its own.
    if (this.done.length) this.done[this.done.length - 1] ??= { ...selections, heard: this.heard };
  }

  undo = () => !this.viewOnly && this.step("undo");
  redo = () => !this.viewOnly && this.step("redo");

  get viewOnly(): boolean {
    return this.viewing || !this.canEdit;
  }

  set viewOnly(on: boolean) {
    this.viewing = on;
  }

  attach(editor: Editor) {
    this.editors.push(editor);
  }

  detach(editor: Editor) {
    this.editors = this.editors.filter((attached) => attached !== editor);
  }

  /**
   * Applies updates from elsewhere. They wait while an editor is composing:
   * its text is applied against the view it started from when composition
   * ends, and a newer view would read the other edits as deleted by it.
   */
  resume() {
    if (!this.queued.length || this.composing()) return;
    const selections = this.editors.map((editor) => {
      const { selection } = editor.view.state;
      return { editor, held: selection instanceof TextSelection ? hold(selection, this) : null };
    });
    this.replica.applyUpdate(Y.mergeUpdates(this.queued.splice(0)));
    this.heard++;
    this.refresh();
    for (const { editor, held } of selections) if (held) this.restore(editor, held);
  }

  /** Puts an editor's selection back where it was held, and brings it into view if asked. False if the editor does not show both its ends. */
  private restore(editor: Editor, held: Held, seen = false): boolean {
    const at = find(held, editor, this);
    if (!at) return false;
    const { tr, selection } = editor.view.state;
    if (selection.anchor !== at.anchor || selection.head !== at.head) {
      tr.setSelection(TextSelection.create(tr.doc, at.anchor, at.head));
    }
    if (seen) tr.scrollIntoView();
    if (seen || tr.selectionSet) editor.view.dispatch(tr);
    return true;
  }

  /** Shares where this person's selection is, once it has rested briefly. */
  selected(head: Point | null, anchor: Point | null) {
    clearTimeout(this.moved);
    if (!this.awareness) return;
    // Points name this projection's nodes. Capture their stable positions
    // now: an edit may rebuild those nodes before publication is due.
    const sticky = (point: Point | null) => (point && this.replica.sticky(point)) ?? undefined;
    const at = sticky(head);
    const cursor = at ? { head: at, anchor: sticky(anchor) } : null;
    this.moved = setTimeout(() => {
      this.awareness?.setLocalStateField("cursor", cursor);
    }, 50);
  }

  /**
   * Applies updates from elsewhere at the next frame. Applying them walks
   * each story they touch in Yrs, so updates that arrive together, from one
   * person or several, are applied together. A hidden page gets no frames,
   * so it applies them when it is shown; nobody can see it meanwhile.
   */
  private schedule() {
    if (this.scheduled) return;
    this.scheduled = true;
    frame(() => {
      this.scheduled = false;
      this.resume();
    });
  }

  /** Undo puts back the selection from before the change, and redo the one after it, as in Word. */
  private step(way: "undo" | "redo"): boolean {
    const [from, to] = way === "undo" ? [this.done, this.undone] : [this.undone, this.done];
    const changed = this.send(() => this.replica[way]());
    const history = this.replica.history();
    const step = from[history[way]];
    this.align(history);
    if (!changed) return false;
    to[to.length - 1] = step;
    this.refresh();
    const held = way === "undo" ? step?.before : step?.after;
    // Text that someone else deleted and put back is new text, which a held
    // end does not find. The selection could then cover what was not selected,
    // and the next letter would replace it. A caret replaces nothing.
    const known = held && (step?.heard === this.heard ? held : { ...held, anchor: held.head });
    if (known && this.editors.some((editor) => this.restore(editor, known, true))) return true;
    // With no place to go back to, what an earlier undo selected could still
    // be selected, and the next letter would replace it.
    for (const { view } of this.editors) {
      const { selection, tr } = view.state;
      if (!selection.empty) view.dispatch(tr.setSelection(Selection.near(selection.$head)));
    }
    return true;
  }

  /** Keeps one place for each step of the replica's history, which can pass over several steps in one undo. */
  private align({ undo, redo } = this.replica.history()) {
    this.done.length = undo;
    this.undone.length = redo;
  }

  /** Makes a change to the replica, and sends what it wrote. */
  private send(change: () => boolean): boolean {
    if (!change()) return false;
    if (this.ydoc) {
      const update = this.replica.takeUpdate();
      if (update) Y.applyUpdate(this.ydoc, update, LOCAL);
    }
    return true;
  }

  private composing() {
    return this.editors.some((e) => e.view.composing);
  }

  refresh() {
    const redraw = this.replica.takeRedraw();
    for (const editor of this.editors) {
      if (redraw === "all") {
        editor.redraw();
        continue;
      }
      const mine = redraw.filter((s) => s.story === editor.story);
      if (mine.length) editor.splice(mine);
    }
    this.touched?.(redraw === "all" ? "all" : redraw.map((change) => change.story));
    this.showCarets();
    this.changed();
  }

  private showCarets() {
    if (!this.awareness || this.composing()) return;
    const carets = new Map<Editor, Caret[]>(this.editors.map((e) => [e, []]));
    for (const [client, state] of this.awareness.getStates()) {
      const cursor = state.cursor as { head?: unknown; anchor?: unknown } | null | undefined;
      if (client === this.awareness.clientID || typeof cursor?.head !== "string") continue;
      const head = this.replica.resolve(cursor.head);
      if (!head) continue;
      const anchor = typeof cursor.anchor === "string" ? this.replica.resolve(cursor.anchor) : undefined;
      const name = nameOf(state);
      const color = authorColor(name, this.palette);
      for (const editor of this.editors) {
        const at = editor.position(head.paragraph, head.point);
        if (at === null) continue;
        const from = anchor ? editor.position(anchor.paragraph, anchor.point) : null;
        carets.get(editor)!.push({ at, anchor: from ?? undefined, name, color });
        break;
      }
    }
    for (const [editor, list] of carets) editor.carets(list);
  }
}

const frame = (run: () => void) =>
  typeof requestAnimationFrame === "function" ? requestAnimationFrame(() => run()) : setTimeout(run, 0);

/** A name for someone who has none yet. */
export function guest(): User {
  const n = crypto.getRandomValues(new Uint32Array(1))[0];
  return { name: `Guest ${100 + (n % 900)}` };
}

/** Someone's name from their awareness state, which another browser sets. */
const nameOf = (state: Record<string, unknown>): string => {
  const sent = (state.user as Partial<User> | undefined)?.name;
  return (typeof sent === "string" && sent) || "Someone";
};

export interface Connection extends SessionOptions {
  /** The collaboration server's WebSocket URL. */
  url: string;
  /** The shared state's name on the server. */
  room: string;
  /** What the server asks of someone who may change the room. Without it, or with a wrong one, the server makes the connection read-only. */
  key?: string;
  base: Uint8Array;
  user: User;
  events: EditorEvents;
  /** The document changed, here or elsewhere. */
  changed: () => void;
  presence: (presence: Presence) => void;
}

// Yjs client IDs are 32-bit; one that matched another replica's would
// corrupt the shared state.
const clientId = () => SEEDER + 1 + (crypto.getRandomValues(new Uint32Array(1))[0] % (2 ** 32 - SEEDER - 1));

/** One person's session on a document nobody else is editing. */
export function alone(
  engine: DocxEngine,
  base: Uint8Array,
  events: EditorEvents,
  changed: () => void,
  options?: SessionOptions,
): ReplicaSession {
  return new ReplicaSession(engine.seed(clientId(), base), events, changed, undefined, options);
}

/**
 * Joins a shared state, and resolves once the server's state has arrived.
 * The session's `canEdit` says whether the server lets this connection
 * change the room. A room the server no longer has is reported to
 * `presence` with the status `"refused"`.
 */
export async function connect(
  engine: DocxEngine,
  { url, room, key, base, user: me, events, changed, presence, palette }: Connection,
): Promise<{ session: ReplicaSession; provider: HocuspocusProvider }> {
  const ydoc = new Y.Doc();
  const provider = new HocuspocusProvider({ url, name: room, document: ydoc, token: key ?? "" });
  // A first awareness state has clock 0, which a peer that never saw this
  // client ignores as already known, until the 15-second renewal. Setting a
  // field sends clock 1.
  provider.setAwarenessField("user", me);
  let status = "connecting";
  const report = () => {
    const states = provider.awareness?.getStates() ?? new Map();
    const self = provider.awareness?.clientID;
    const people = [...states].map(([client, state]) => {
      const name = nameOf(state);
      return { name, color: authorColor(name, palette), self: client === self };
    });
    presence({ status, people });
  };
  provider.on("status", (event: { status: string }) => {
    status = event.status;
    report();
  });
  provider.awareness?.on("change", report);
  await new Promise<void>((resolve, reject) => {
    const synced = () => {
      provider.off("synced", synced);
      resolve();
    };
    provider.on("synced", synced);
    // The server refuses a room it does not have: before the first sync, or when it comes back from a restart without the room.
    provider.on("authenticationFailed", ({ reason }: { reason: string }) => {
      provider.destroy();
      status = "refused";
      presence({ status, people: [] });
      reject(new Error(`The server refused this room: ${reason}`));
    });
  });
  const replica = engine.join(clientId(), base, Y.encodeStateAsUpdate(ydoc));
  report();
  const canEdit = provider.authorizedScope === "read-write";
  const session = new ReplicaSession(replica, events, changed, { ydoc, awareness: provider.awareness }, { canEdit, palette });
  return { session, provider };
}
