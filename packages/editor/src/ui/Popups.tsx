// The small popups the editor opens at the caret or at what was clicked: a
// link's address, a comment or a reply, and a form field's value.

import { Popover } from "@base-ui/react/popover";
import { type FormEvent, type ReactNode, useMemo, useState } from "react";
import { atomText } from "../model.ts";
import type { Fill, InspectNode } from "../types.ts";
import { openable } from "./links.ts";

interface PopupProps {
  name: string;
  /** Where on screen the popup points. */
  at: DOMRect;
  onClose(): void;
  /** False for a popup that must leave the keyboard in the document. */
  takesFocus?: boolean;
  /** A popup with a draft stays when the document is clicked. */
  keepOnOutsidePress?: boolean;
  children: ReactNode;
}

function Popup({ name, at, onClose, takesFocus = true, keepOnOutsidePress = false, children }: PopupProps) {
  const anchor = useMemo(() => ({ getBoundingClientRect: () => at }), [at]);
  return (
    <Popover.Root
      open
      modal={false}
      onOpenChange={(open, details) => {
        if (open) return;
        if (keepOnOutsidePress && (details.reason === "outside-press" || details.reason === "focus-out")) return;
        onClose();
      }}
    >
      <Popover.Portal>
        <Popover.Positioner className="docxify-positioner" anchor={anchor} side="bottom" align="start" sideOffset={6} collisionPadding={16}>
          <Popover.Popup className="docxify-popup" data-docxify={name} initialFocus={takesFocus} finalFocus={false}>
            {children}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}

/** Keeps the document's selection and focus while a control in a popup is pressed. */
const keepFocus = (event: { preventDefault(): void }) => event.preventDefault();

export function LinkView(props: { at: DOMRect; href: string; onEdit(): void; onRemove(): void; onClose(): void }) {
  const url = openable(props.href);
  return (
    <Popup name="linkview" at={props.at} onClose={props.onClose} takesFocus={false}>
      <div className="docxify-popup-row">
        <a
          className="docxify-link-address"
          data-docxify="linkopen"
          href={url ?? undefined}
          target="_blank"
          rel="noopener noreferrer"
          title={url ? "Open in a new tab" : "This link does not open from here"}
          onMouseDown={keepFocus}
        >
          {props.href || "(no address)"}
        </a>
        <button type="button" className="docxify-button docxify-wide" data-docxify="linkedit" onMouseDown={keepFocus} onClick={props.onEdit}>
          Edit
        </button>
        <button type="button" className="docxify-button docxify-wide" data-docxify="linkremove" onMouseDown={keepFocus} onClick={props.onRemove}>
          Remove
        </button>
      </div>
    </Popup>
  );
}

export function LinkForm(props: { at: DOMRect; address: string; onApply(address: string): void; onClose(): void }) {
  const [address, setAddress] = useState(props.address);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    props.onApply(address);
  };
  return (
    <Popup name="linkform" at={props.at} onClose={props.onClose}>
      <form className="docxify-popup-row" onSubmit={submit}>
        <input
          className="docxify-input"
          data-docxify="linkurl"
          // Typing follows ⌘K at once, so the field takes the keyboard as it appears, before the popup settles.
          autoFocus
          type="text"
          inputMode="url"
          autoComplete="off"
          spellCheck={false}
          placeholder="Paste or type a link"
          aria-label="Link address"
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          onFocus={(event) => event.target.select()}
          onKeyDown={(event) => event.key === "Escape" && props.onClose()}
        />
        <button type="submit" className="docxify-button docxify-primary" data-docxify="linkapply" onMouseDown={keepFocus}>
          Apply
        </button>
      </form>
    </Popup>
  );
}

export function CommentForm(props: { at: DOMRect; reply: boolean; onPost(text: string): void; onClose(): void }) {
  const [text, setText] = useState("");
  const submit = (event: FormEvent) => {
    event.preventDefault();
    props.onPost(text.trim());
  };
  return (
    <Popup name="commentbar" at={props.at} onClose={props.onClose} keepOnOutsidePress={text.trim() !== ""}>
      <form className="docxify-popup-row docxify-popup-end" onSubmit={submit}>
        <textarea
          className="docxify-input"
          data-docxify="commenttext"
          autoFocus
          rows={2}
          placeholder={props.reply ? "Reply" : "Add a comment (Shift+Enter for a new line)"}
          aria-label={props.reply ? "Reply" : "Comment"}
          value={text}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") return props.onClose();
            // Enter posts, as in a chat box, and Shift+Enter starts a new line.
            if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
            event.preventDefault();
            event.currentTarget.form?.requestSubmit();
          }}
        />
        <button type="submit" className="docxify-button docxify-primary" data-docxify="commentpost" onMouseDown={keepFocus}>
          {props.reply ? "Reply" : "Comment"}
        </button>
      </form>
    </Popup>
  );
}

type Control = Extract<InspectNode, { type: "content_control" }>;

/** The value a control shows now, and the fill a new value makes, or null for a control a popup cannot fill. */
function field(node: Control): { kind: "text" | "lines" | "list" | "date"; value: string; fill(value: string): Fill } | null {
  const { control } = node;
  switch (control.type) {
    case "text":
    case "rich_text":
      return {
        kind: control.type === "rich_text" || control.multi_line ? "lines" : "text",
        value: node.placeholder ? "" : atomText(node),
        fill: (text) => ({ text }),
      };
    case "drop_down":
    case "combo_box":
      return { kind: "list", value: control.last_value ?? "", fill: (item) => ({ item }) };
    case "date":
      return { kind: "date", value: control.full_date?.slice(0, 10) ?? "", fill: (date) => ({ date }) };
    default:
      return null;
  }
}

export function FillForm(props: { at: DOMRect; node: Control; onFill(fill: Fill): void; onClose(): void }) {
  const shape = useMemo(() => field(props.node), [props.node]);
  const [value, setValue] = useState(shape?.value ?? "");
  if (!shape) return null;
  const label = props.node.alias ?? "Form field";
  const { control } = props.node;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    props.onFill(shape.fill(value));
  };
  return (
    <Popup name="fillbar" at={props.at} onClose={props.onClose}>
      <form className="docxify-popup-row docxify-popup-end" onSubmit={submit} onKeyDown={(event) => event.key === "Escape" && props.onClose()}>
        {shape.kind === "list" && (control.type === "drop_down" || control.type === "combo_box") ? (
          <select className="docxify-input" data-docxify="fillfield" autoFocus aria-label={label} value={value} onChange={(event) => setValue(event.target.value)}>
            {control.items.map((item) => (
              <option key={item.value} value={item.value}>
                {item.display_text || item.value}
              </option>
            ))}
          </select>
        ) : shape.kind === "lines" ? (
          <textarea className="docxify-input" data-docxify="fillfield" autoFocus aria-label={label} rows={2} value={value} onChange={(event) => setValue(event.target.value)} />
        ) : (
          <input
            className="docxify-input"
            data-docxify="fillfield"
            autoFocus
            aria-label={label}
            type={shape.kind === "date" ? "date" : "text"}
            value={value}
            onChange={(event) => setValue(event.target.value)}
          />
        )}
        <button type="submit" className="docxify-button docxify-primary" data-docxify="fillapply" onMouseDown={keepFocus}>
          Fill
        </button>
      </form>
    </Popup>
  );
}
