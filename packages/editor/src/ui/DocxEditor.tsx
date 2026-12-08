// The editor as a React component: the pages (surface.ts) with a toolbar,
// the popups an edit asks for, a toast for what the editor refuses, and a
// status bar. Controls are Base UI's, and carry no look of their own beyond
// styles.css: a host styles them through the `docxify-*` class names and the
// `--docxify-*` custom properties. Many controls also carry a `data-docxify`
// name, such as `bold` or `linkurl`, for a host's styles and tests.

import { Button } from "@base-ui/react/button";
import { Menu } from "@base-ui/react/menu";
import { Select } from "@base-ui/react/select";
import { Toast } from "@base-ui/react/toast";
import { Toggle } from "@base-ui/react/toggle";
import { ToggleGroup } from "@base-ui/react/toggle-group";
import { Toolbar } from "@base-ui/react/toolbar";
import { Tooltip } from "@base-ui/react/tooltip";
import {
  Bold,
  Check,
  ChevronDown,
  Eye,
  Image,
  Italic,
  Link as LinkIcon,
  List,
  ListOrdered,
  MessageSquarePlus,
  Minus,
  Plus,
  Redo2,
  RefreshCw,
  Table,
  Underline,
  Undo2,
} from "lucide-react";
import { type ReactElement, type ReactNode, useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import type { ReplicaSession } from "../collab.ts";
import { builtIn, type Formatting, type ListKind, type TableEdit } from "../editor.ts";
import { type HeldSelection, Surface, SURFACE_CSS } from "../surface.ts";
import type { Fill, InspectNode } from "../types.ts";
import { linkTarget, openable } from "./links.ts";
import { CommentForm, FillForm, LinkForm, LinkView } from "./Popups.tsx";

export type Mode = "edit" | "suggest" | "view";

export interface DocxEditorProps {
  /**
   * The document, as `alone` or `connect` gives it. The host frees it. A
   * session the server made read-only is shown view-only with no mode switch,
   * whatever `mode` says.
   */
  session: ReplicaSession;
  /** Whose name goes on comments and tracked changes. */
  user: { name: string };
  /** The mode, when the host holds it. Without it the editor holds its own, starting from `defaultMode`. */
  mode?: Mode;
  defaultMode?: Mode;
  onModeChange?(mode: Mode): void;
  /** Hides the mode switch, so the person stays in the mode the host chose. */
  modeLocked?: boolean;
  /** Called in place of opening a followed link in a new tab. */
  onFollowLink?(href: string): void;
  /** The editor told the person something, such as why it refused an edit. It also shows it as a toast. */
  onNotice?(message: string): void;
  /** The pages are ready, or null when they are gone. */
  onSurface?(surface: Surface | null): void;
  /** The document could not be shown. The editor says why in place of the pages. */
  onError?(reason: string): void;
  /**
   * The address the five Fontsource packages are served under, such as
   * `/fonts/`. Without it they are fetched from `./node_modules/@fontsource/`
   * under the page's address. Read when the document opens.
   */
  fonts?: string;
  className?: string;
}

const SUGGESTING = "Suggesting records typing and deleting. Switch to Editing to use this.";
const UNSELECTED = "Select text first.";
const UNTABLED = "Put the caret in a table first.";
const ZOOMS = [0.5, 0.75, 1, 1.25, 1.5, 2];
const TABLE_ITEMS: [TableEdit, string][] = [
  ["row_above", "Insert row above"],
  ["row_below", "Insert row below"],
  ["column_left", "Insert column left"],
  ["column_right", "Insert column right"],
  ["remove_row", "Delete row"],
  ["remove_column", "Delete column"],
  ["remove_table", "Delete table"],
];

/** What the selection shows, as the editor last reported it. */
interface Shown {
  formats: Record<Formatting, boolean>;
  style: string | null;
  list: ListKind | null;
  link: string | null;
  inTable: boolean;
  collapsed: boolean;
  caret: DOMRect | null;
}

type Control = Extract<InspectNode, { type: "content_control" }>;
type Asked =
  | { kind: "link"; held: HeldSelection; address: string; at: DOMRect }
  /** `target` is a held selection for a new comment, or a thread's stable identity for a reply. */
  | { kind: "comment"; target: HeldSelection | string; at: DOMRect }
  | { kind: "fill"; node: Control; at: DOMRect };

const NOTHING: Shown = {
  formats: { bold: false, italic: false, underline: false },
  // The default style, until the editor reports. Null would read as paragraphs that differ.
  style: "",
  list: null,
  link: null,
  inTable: false,
  collapsed: true,
  caret: null,
};

/** Pressing a control must not take the keyboard, and with it the selection, from the document. */
const keepFocus = (event: { preventDefault(): void }) => event.preventDefault();

function Tool(props: { name: string; label: string; reason?: string; pressed?: boolean; onClick(): void; children: ReactNode }) {
  const why = useId();
  return (
    <Tooltip.Root>
      <Tooltip.Trigger
        render={
          <Toolbar.Button
            className="docxify-button"
            data-docxify={props.name}
            aria-label={props.label}
            aria-pressed={props.pressed}
            aria-describedby={props.reason ? why : undefined}
            disabled={!!props.reason}
            onMouseDown={keepFocus}
            onClick={props.onClick}
          />
        }
      >
        {props.children}
        {props.reason && (
          <span id={why} hidden>
            {props.reason}
          </span>
        )}
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Positioner className="docxify-positioner" sideOffset={6}>
          <Tooltip.Popup className="docxify-tooltip">{props.reason ?? props.label}</Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}

/**
 * Keeps a menu or list closed while its trigger cannot act. The trigger is
 * not disabled outright: it stays focusable, so the keyboard reaches its
 * reason as it reaches a `Tool`'s.
 */
function useGate(reason: string | undefined) {
  const [open, setOpen] = useState(false);
  // Discard the old menu state so it cannot reopen when the reason disappears.
  if (open && reason) setOpen(false);
  const why = useId();
  return {
    open: open && !reason,
    onOpenChange: (next: boolean) => setOpen(next && !reason),
    why,
    trigger: {
      "aria-disabled": reason ? true : undefined,
      "data-disabled": reason ? "" : undefined,
      "aria-describedby": reason ? why : undefined,
    },
  };
}

/** A control with the reason it cannot act as its tooltip and its description. */
function Explained(props: { reason?: string; why: string; children: ReactElement }) {
  return (
    <>
      <Tooltip.Root disabled={!props.reason}>
        <Tooltip.Trigger render={props.children} />
        <Tooltip.Portal>
          <Tooltip.Positioner className="docxify-positioner" sideOffset={6}>
            <Tooltip.Popup className="docxify-tooltip">{props.reason}</Tooltip.Popup>
          </Tooltip.Positioner>
        </Tooltip.Portal>
      </Tooltip.Root>
      {props.reason && (
        <span id={props.why} hidden>
          {props.reason}
        </span>
      )}
    </>
  );
}

function ZoomButton(props: { label: string; reason?: string; onClick(): void; children?: ReactNode }) {
  const why = useId();
  return (
    <Explained reason={props.reason} why={why}>
      <Button
        className={props.children ? "docxify-button" : "docxify-button docxify-wide"}
        aria-label={props.label}
        aria-describedby={props.reason ? why : undefined}
        disabled={!!props.reason}
        focusableWhenDisabled
        onClick={props.onClick}
      >
        {props.children ?? props.label}
      </Button>
    </Explained>
  );
}

/**
 * A row that scrolls sideways with no scrollbar. It marks each end that has
 * more out of sight, for the stylesheet to show. It lets a mouse wheel, which
 * only turns down, reach it, and brings a focused tool wholly into view.
 * `shown` is whatever decides which row is drawn.
 */
function useSideways(shown: unknown) {
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = row.current;
    if (!el) return;
    const mark = () => {
      // The fades are themselves in the row and widen it by a gap each, so an end counts as reached a few pixels early.
      el.toggleAttribute("data-more-start", el.scrollLeft > 4);
      el.toggleAttribute("data-more-end", el.scrollLeft + el.clientWidth < el.scrollWidth - 4);
    };
    const wheel = (event: WheelEvent) => {
      if (el.scrollWidth <= el.clientWidth || Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
      el.scrollLeft += event.deltaY;
      event.preventDefault();
    };
    // A browser counts a tool as in view when a sliver of it is, and leaves it under the fade. The keyboard reaches a tool by focusing it, so focus brings the whole tool in.
    const focused = (event: FocusEvent) => (event.target as Element).scrollIntoView({ block: "nearest", inline: "nearest" });
    const resized = new ResizeObserver(mark);
    resized.observe(el);
    el.addEventListener("focusin", focused);
    el.addEventListener("scroll", mark, { passive: true });
    // Not passive: the wheel is spent on this row, not passed on to the page.
    el.addEventListener("wheel", wheel, { passive: false });
    mark();
    return () => {
      resized.disconnect();
      el.removeEventListener("focusin", focused);
      el.removeEventListener("scroll", mark);
      el.removeEventListener("wheel", wheel);
    };
  }, [shown]);
  return row;
}

function Toasts() {
  const { toasts } = Toast.useToastManager();
  return (
    <Toast.Portal>
      <Toast.Viewport className="docxify-toasts">
        {toasts.map((toast) => (
          <Toast.Root key={toast.id} toast={toast} className="docxify-toast">
            <Toast.Description />
          </Toast.Root>
        ))}
      </Toast.Viewport>
    </Toast.Portal>
  );
}

export function DocxEditor(props: DocxEditorProps): ReactElement {
  const toasts = useMemo(() => Toast.createToastManager(), []);
  return (
    <Toast.Provider toastManager={toasts} timeout={5000}>
      <Tooltip.Provider delay={300}>
        <Editor
          {...props}
          notice={(description) => {
            toasts.add({ description });
            props.onNotice?.(description);
          }}
        />
        <Toasts />
      </Tooltip.Provider>
    </Toast.Provider>
  );
}

function Editor({ session, user, notice, ...props }: DocxEditorProps & { notice(message: string): void }) {
  const [surface, setSurface] = useState<Surface | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [shown, setShown] = useState<Shown>(NOTHING);
  const [asked, setAsked] = useState<Asked | null>(null);
  /** What is asked now. A key can ask and answer before the next render, so the answer reads this, not the state. */
  const asking = useRef<Asked | null>(null);
  const ask = useCallback((next: Asked | null) => {
    asking.current = next;
    setAsked(next);
  }, []);
  const [page, setPage] = useState({ at: 1, of: 1 });
  const [zoom, setZoomShown] = useState(1);
  const [updateOnOpen, setUpdateOnOpen] = useState(false);
  const [ownMode, setOwnMode] = useState<Mode>(props.defaultMode ?? "edit");
  const mode: Mode = session.canEdit ? (props.mode ?? ownMode) : "view";
  const locked = props.modeLocked || !session.canEdit;
  const scroller = useRef<HTMLDivElement>(null);
  const pictures = useRef<HTMLInputElement>(null);
  /** The surface that is open now. The state above still holds a destroyed one for a render after the session changes. */
  const alive = useRef<Surface | null>(null);
  // The surface calls back long after a render, so it reads these through a ref.
  const live = useRef({ notice, user, surface, onFollowLink: props.onFollowLink, fonts: props.fonts });
  live.current = { notice, user, surface, onFollowLink: props.onFollowLink, fonts: props.fonts };

  const setMode = (next: Mode) => {
    setOwnMode(next);
    props.onModeChange?.(next);
  };

  const locate = useCallback(() => {
    const box = scroller.current?.getBoundingClientRect();
    const opened = live.current.surface;
    if (!box || !opened) return;
    setPage({ at: opened.pageAt(box.left + box.width / 2, box.top + box.height / 3) + 1, of: Math.max(1, opened.pages.length) });
  }, []);

  useEffect(() => {
    let gone = false;
    let opened: Surface | null = null;
    // The editors keep the session's events object, so the handlers go on that object. The host's own are called too, and put back afterwards.
    const events = session.events;
    const host = { ...events };
    const askLink = () => {
      const held = opened?.holdLink();
      const at = opened?.caretRect();
      if (held && at) ask({ kind: "link", held, address: current.link ?? "", at });
    };
    const askComment = (comment: string | null, at: DOMRect | null) => {
      if (!opened) return;
      const thread = comment === null ? null : session.replica.commentIdentities()[comment];
      if (thread === undefined) return live.current.notice("This comment was removed.");
      const target = thread ?? opened.holdComment();
      const where = at ?? opened.caretRect();
      if (target && where) ask({ kind: "comment", target, at: where });
    };
    let current = NOTHING;
    events.refused = (reason) => {
      live.current.notice(reason);
      host.refused(reason);
    };
    events.formatting = (formats, style, list, link, inTable) => {
      current = { formats, style, list, link, inTable, collapsed: opened?.collapsed ?? true, caret: opened?.caretRect() ?? null };
      setShown(current);
      host.formatting?.(formats, style, list, link, inTable);
    };
    events.linking = askLink;
    events.commenting = () => askComment(null, null);

    Surface.open(session.replica, session, (message) => live.current.notice(message), { fonts: live.current.fonts }).then(
      (ready) => {
        if (gone) return ready.destroy();
        opened = ready;
        alive.current = ready;
        ready.onFollow = (href) => {
          if (live.current.onFollowLink) return live.current.onFollowLink(href);
          const url = openable(href);
          if (url) window.open(url, "_blank", "noopener,noreferrer");
          else live.current.notice(href.startsWith("#") ? "Links to places in this document do not open yet." : "Only web and email links open from here.");
        };
        ready.onReply = (comment, at) => askComment(comment, at);
        ready.onControl = (node, at) => {
          if (node.type !== "content_control") return;
          if (node.control.type === "checkbox") return void ready.fill(node.id, { checked: !node.control.checked });
          ask({ kind: "fill", node, at });
        };
        ready.onLayout = locate;
        // React owns the loading message beside the pages, and removes it itself.
        scroller.current?.append(ready.root);
        // A window narrower than the page starts with the whole page in view.
        const fit = ready.fit((scroller.current?.clientWidth ?? Infinity) - 32);
        if (fit < 1) ready.zoom = fit;
        setZoomShown(ready.zoom);
        setUpdateOnOpen(session.settings().update_fields);
        setSurface(ready);
        props.onSurface?.(ready);
      },
      (error) => {
        if (gone) return;
        setFailed(String(error));
        props.onError?.(String(error));
      },
    );
    return () => {
      gone = true;
      alive.current = null;
      opened?.destroy();
      for (const key of ["formatting", "linking", "commenting"] as const) delete events[key];
      Object.assign(events, host);
      setSurface(null);
      setFailed(null);
      ask(null);
      setShown(NOTHING);
      props.onSurface?.(null);
    };
    // The callbacks are read when the session opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [session, locate]);

  useEffect(() => {
    if (!surface || alive.current !== surface) return;
    surface.viewOnly = mode === "view";
    session.tracking = mode === "suggest" ? user.name : null;
    if (mode === "view") ask(null);
  }, [surface, session, mode, user.name]);

  useEffect(locate, [surface, locate]);

  const styles = useMemo(() => {
    const capital = (name: string) => name.charAt(0).toUpperCase() + name.slice(1);
    return (surface?.inspection.styles ?? [])
      .filter((style) => style.kind === "paragraph")
      .map((style) => ({ value: style.id, label: capital(style.name || style.id), first: !!style.is_default }))
      .sort((a, b) => Number(b.first) - Number(a.first) || a.label.localeCompare(b.label));
  }, [surface]);
  // The editor reports an empty style for the default, and null for mixed styles.
  const style = !surface || shown.style === null ? null : shown.style || builtIn(surface.inspection.styles, 0)?.id || null;

  const zoomTo = (next: number) => {
    if (!surface) return;
    surface.zoom = next;
    setZoomShown(next);
  };
  const step = (by: -1 | 1) => {
    const next = by > 0 ? ZOOMS.find((z) => z > zoom + 0.001) : [...ZOOMS].reverse().find((z) => z < zoom - 0.001);
    if (next) zoomTo(next);
  };

  const applyLink = (address: string) => {
    const asked = asking.current;
    if (asked?.kind !== "link" || !surface) return;
    const target = linkTarget(address);
    if (!target) return notice("That is not a web or email address.");
    // A refusal leaves the form open, so the address can still be read and copied.
    if (surface.link(target, asked.held)) ask(null);
  };
  const postComment = (text: string) => {
    const asked = asking.current;
    if (asked?.kind !== "comment" || !surface) return;
    if (!text) return notice("Type the comment first.");
    const by = { author: user.name, date: new Date().toISOString().replace(/\.\d+Z$/, "Z") };
    const { target } = asked;
    if (typeof target !== "string") {
      if (surface.comment(text, by, target)) ask(null);
      return;
    }
    const number = Object.entries(session.replica.commentIdentities()).find(([, id]) => id === target)?.[0];
    if (number === undefined) return notice("This comment was removed. Your draft is still here.");
    if (surface.reply(number, text, by)) ask(null);
  };
  const fill = (value: Fill) => {
    const asked = asking.current;
    if (asked?.kind === "fill" && surface?.fill(asked.node.id, value)) ask(null);
  };
  const close = () => {
    ask(null);
    surface?.focus();
  };
  /** A menu or list has closed, so the keyboard goes back to the document, where the person was typing. */
  const back = (open: boolean) => {
    if (!open) surface?.focus();
  };

  const suggesting = mode === "suggest";
  let unavailable: string | undefined;
  if (!surface) unavailable = failed ? "The document could not be opened." : "The document is loading.";
  const off = unavailable ?? (suggesting ? SUGGESTING : undefined);
  const tableOff = off ?? (shown.inTable ? undefined : UNTABLED);
  const tools = useSideways(mode === "view");
  const styleGate = useGate(off);
  const tableGate = useGate(tableOff);
  const fieldsGate = useGate(off);
  const formats: [Formatting, string, ReactNode][] = [
    ["bold", "Bold", <Bold key="b" />],
    ["italic", "Italic", <Italic key="i" />],
    ["underline", "Underline", <Underline key="u" />],
  ];
  const modes = (
    <ToggleGroup className="docxify-mode" aria-label="Mode" value={[mode]} onValueChange={(next) => next[0] && setMode(next[0] as Mode)}>
      <Toggle className="docxify-button docxify-wide" data-docxify="mode-edit" value="edit" onMouseDown={keepFocus}>
        Editing
      </Toggle>
      <Toggle className="docxify-button docxify-wide" data-docxify="mode-suggest" value="suggest" onMouseDown={keepFocus}>
        Suggesting
      </Toggle>
      <Toggle className="docxify-button docxify-wide" data-docxify="mode-view" value="view">
        Viewing
      </Toggle>
    </ToggleGroup>
  );

  return (
    <div className={props.className ? `docxify-editor ${props.className}` : "docxify-editor"} data-mode={mode}>
      {/* The pages' own rules, so a host loads one stylesheet. */}
      <style>{SURFACE_CSS}</style>
      {mode === "view" ? (
        <div className="docxify-toolbar" ref={tools}>
          <span className="docxify-badge">
            <Eye aria-hidden />
            View only
          </span>
          <span className="docxify-hint">You can select and copy. Links open in a new tab.</span>
          <span className="docxify-button docxify-strut" aria-hidden />
        </div>
      ) : (
        <Toolbar.Root className="docxify-toolbar" aria-label="Editing" ref={tools}>
          <Tool name="undo" label="Undo" reason={unavailable} onClick={() => session.undo()}>
            <Undo2 aria-hidden />
          </Tool>
          <Tool name="redo" label="Redo" reason={unavailable} onClick={() => session.redo()}>
            <Redo2 aria-hidden />
          </Tool>
          <Toolbar.Separator className="docxify-separator" />
          <Select.Root
            items={styles}
            value={style}
            modal={false}
            open={styleGate.open}
            onOpenChange={styleGate.onOpenChange}
            onValueChange={(next) => next && surface?.style(next)}
            onOpenChangeComplete={back}
          >
            <Explained reason={off} why={styleGate.why}>
              <Select.Trigger className="docxify-select" data-docxify="style" data-value={style ?? ""} aria-label="Paragraph style" {...styleGate.trigger}>
                <Select.Value>{(value: string | null) => surface ? styles.find((s) => s.value === value)?.label ?? "Mixed styles" : ""}</Select.Value>
                <Select.Icon>
                  <ChevronDown aria-hidden />
                </Select.Icon>
              </Select.Trigger>
            </Explained>
            <Select.Portal>
              <Select.Positioner className="docxify-positioner" alignItemWithTrigger={false} sideOffset={4}>
                <Select.Popup className="docxify-menu">
                  <Select.List>
                    {styles.map((item) => (
                      <Select.Item key={item.value} value={item.value} className="docxify-menu-item">
                        <Select.ItemText>{item.label}</Select.ItemText>
                      </Select.Item>
                    ))}
                  </Select.List>
                </Select.Popup>
              </Select.Positioner>
            </Select.Portal>
          </Select.Root>
          <Toolbar.Separator className="docxify-separator" />
          {formats.map(([property, label, icon]) => (
            <Tool
              key={property}
              name={property}
              label={label}
              reason={off ?? (shown.collapsed ? UNSELECTED : undefined)}
              pressed={shown.formats[property]}
              onClick={() => surface?.format(property)}
            >
              {icon}
            </Tool>
          ))}
          <Toolbar.Separator className="docxify-separator" />
          <Tool name="bullet" label="Bullets" reason={off} pressed={shown.list === "bullet"} onClick={() => surface?.list("bullet")}>
            <List aria-hidden />
          </Tool>
          <Tool name="number" label="Numbering" reason={off} pressed={shown.list === "number"} onClick={() => surface?.list("number")}>
            <ListOrdered aria-hidden />
          </Tool>
          <Toolbar.Separator className="docxify-separator" />
          <Tool name="link" label="Link" reason={off} pressed={shown.link !== null} onClick={() => surface?.startLink()}>
            <LinkIcon aria-hidden />
          </Tool>
          <Tool name="comment" label="Comment" reason={unavailable} onClick={() => surface?.startComment()}>
            <MessageSquarePlus aria-hidden />
          </Tool>
          <Tool name="picture" label="Picture" reason={off} onClick={() => pictures.current?.click()}>
            <Image aria-hidden />
          </Tool>
          <Toolbar.Separator className="docxify-separator" />
          <Menu.Root modal={false} open={tableGate.open} onOpenChange={tableGate.onOpenChange} onOpenChangeComplete={back}>
            <Explained reason={tableOff} why={tableGate.why}>
              <Menu.Trigger className="docxify-button docxify-wide" data-docxify="table" {...tableGate.trigger}>
                <Table aria-hidden />
                Table
                <ChevronDown aria-hidden />
              </Menu.Trigger>
            </Explained>
            <Menu.Portal>
              <Menu.Positioner className="docxify-positioner" sideOffset={4} align="start">
                <Menu.Popup className="docxify-menu">
                  {TABLE_ITEMS.map(([edit, label]) => (
                    <Menu.Item key={edit} className="docxify-menu-item" data-docxify={edit} onClick={() => surface?.table(edit)}>
                      {label}
                    </Menu.Item>
                  ))}
                </Menu.Popup>
              </Menu.Positioner>
            </Menu.Portal>
          </Menu.Root>
          <Menu.Root modal={false} open={fieldsGate.open} onOpenChange={fieldsGate.onOpenChange} onOpenChangeComplete={back}>
            <Explained reason={off} why={fieldsGate.why}>
              <Menu.Trigger className="docxify-button docxify-wide" data-docxify="fields" {...fieldsGate.trigger}>
                <RefreshCw aria-hidden />
                Fields
                <ChevronDown aria-hidden />
              </Menu.Trigger>
            </Explained>
            <Menu.Portal>
              <Menu.Positioner className="docxify-positioner" sideOffset={4} align="start">
                <Menu.Popup className="docxify-menu">
                  <Menu.Item className="docxify-menu-item" data-docxify="refreshfields" onClick={() => surface?.updateFieldResults()}>
                    Update fields now
                  </Menu.Item>
                  <Menu.CheckboxItem
                    className="docxify-menu-item"
                    data-docxify="updatefields"
                    checked={updateOnOpen}
                    onCheckedChange={(on) => {
                      surface?.updateFields(on);
                      setUpdateOnOpen(session.settings().update_fields);
                    }}
                  >
                    <Menu.CheckboxItemIndicator className="docxify-menu-check">
                      <Check aria-hidden />
                    </Menu.CheckboxItemIndicator>
                    Ask Word to update fields on open
                  </Menu.CheckboxItem>
                </Menu.Popup>
              </Menu.Positioner>
            </Menu.Portal>
          </Menu.Root>
        </Toolbar.Root>
      )}

      <div className="docxify-scroller" ref={scroller} onScroll={locate}>
        {failed ? (
          <p className="docxify-failed">Could not open the document. {failed}</p>
        ) : (
          !surface && (
            <p className="docxify-loading" role="status">
              Loading document…
            </p>
          )
        )}
      </div>

      <div className="docxify-status">
        {surface && (
          <span>
            Page {page.at} of {page.of}
          </span>
        )}
        {surface && mode === "edit" && <span className="docxify-hint">Double-click a header or footer to edit it</span>}
        {suggesting && (
          <span className="docxify-hint" title={`Typing and deleting are recorded as ${user.name}.`}>
            Typing and deleting are recorded as {user.name}.
          </span>
        )}
        <span className="docxify-spacer" />
        {/* The switch is here, not in the toolbar, so each mode's toolbar is one height and a change of mode leaves the page where it was. */}
        {!locked && modes}
        <ZoomButton
          label="Fit width"
          reason={unavailable}
          onClick={() => surface && zoomTo(surface.fit((scroller.current?.clientWidth ?? 0) - 32))}
        />
        <ZoomButton label="Zoom out" reason={unavailable} onClick={() => step(-1)}>
          <Minus aria-hidden />
        </ZoomButton>
        <span className="docxify-zoom" aria-label="Zoom">{surface ? `${Math.round(zoom * 100)}%` : ""}</span>
        <ZoomButton label="Zoom in" reason={unavailable} onClick={() => step(1)}>
          <Plus aria-hidden />
        </ZoomButton>
      </div>

      <input
        ref={pictures}
        data-docxify="pictures"
        type="file"
        accept="image/png,image/jpeg,image/gif"
        hidden
        onChange={(event) => {
          const file = event.target.files?.[0];
          // Choosing the same file again fires no change otherwise.
          event.target.value = "";
          if (!file || !surface) return;
          // The picker took the keyboard. The read that follows must not take it back later.
          surface.focus();
          void surface.picture(file);
        }}
      />

      {asked?.kind === "link" && <LinkForm at={asked.at} address={asked.address} onApply={applyLink} onClose={close} />}
      {asked?.kind === "comment" && (
        // A draft stays while its comment moves to another selection, and starts empty for another thread.
        <CommentForm
          key={typeof asked.target === "string" ? asked.target : "new"}
          at={asked.at}
          reply={typeof asked.target === "string"}
          onPost={postComment}
          onClose={close}
        />
      )}
      {asked?.kind === "fill" && <FillForm at={asked.at} node={asked.node} onFill={fill} onClose={close} />}
      {!asked && mode === "edit" && shown.link !== null && shown.caret && (
        <LinkView
          at={shown.caret}
          href={shown.link}
          onEdit={() => surface?.startLink()}
          onRemove={() => surface?.link(null)}
          onClose={() => setShown((now) => ({ ...now, link: null }))}
        />
      )}
    </div>
  );
}
