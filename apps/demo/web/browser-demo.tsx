// The demo page: the editor (@mempipe/docxify-editor/react) with what a host
// adds around it. It opens a sample or a file alone, shares the open document
// through collab-server.ts, and downloads the exported DOCX.
//
// The address says what is open: `fixture=` names a sample, opened alone.
// `room=` names a shared room, with `key=` for someone who may change it.
// Without the key the server makes the connection read-only, and the page
// opens view-only. `mode=view` opens a document alone, view-only.

import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import "@mempipe/docxify-editor/styles.css";
import "./theme.css";

import { alone, connect, guest, type Presence, type ReplicaSession, type User } from "@mempipe/docxify-editor/collab";
import { resolutionNotes } from "@mempipe/docxify-editor/editor";
import { loadDocxEngine } from "@mempipe/docxify-editor/engine";
import { DocxEditor, type Mode } from "@mempipe/docxify-editor/react";
import type { Surface } from "@mempipe/docxify-editor/surface";
import { Download, Link, PanelLeft, Upload } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";

const SAMPLES = [
  "generated/complex-mixed.docx",
  "generated/tracked-changes.docx",
  "generated/comments.docx",
  "generated/content-controls.docx",
  "generated/table-styles.docx",
  "generated/header-footer.docx",
  "generated/fields.docx",
  "generated/notes.docx",
  "generated/lists.docx",
  "real-world/python-docx.docx",
];
const DOCX = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const NAME = "docx-engine-demo.user";

const engine = await loadDocxEngine();
const noEvents = { refused() {} };
/** The browser checks read the last thing the editor said here. People see it as a toast. */
const said = (message: string) => (document.getElementById("notice")!.textContent = message);

/** This browser's name, kept between visits. */
function me(): User {
  try {
    const saved = JSON.parse(localStorage.getItem(NAME) ?? "null") as User | null;
    if (saved?.name) return saved;
  } catch {}
  const fresh = guest();
  try {
    localStorage.setItem(NAME, JSON.stringify(fresh));
  } catch {}
  return fresh;
}

interface Opened {
  session: ReplicaSession;
  name: string;
  /** The sample it came from, if it is one. */
  sample: string | null;
  /** The room it is shared in, and the key if this person may change it. */
  shared: { room: string; key: string | null; leave(): void; rename(user: User): void } | null;
}

async function fetchBytes(path: string): Promise<Uint8Array> {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${path}: ${response.status} ${await response.text()}`);
  return new Uint8Array(await response.arrayBuffer());
}

/** A room's document as it was shared, and the name it was shared with. */
async function fetchRoom(room: string): Promise<{ base: Uint8Array; name: string }> {
  const response = await fetch(`/room/${room}.docx`);
  if (!response.ok) throw new Error(await response.text());
  const name = decodeURIComponent(response.headers.get("X-Document-Name") ?? "") || "document.docx";
  return { base: new Uint8Array(await response.arrayBuffer()), name };
}

const initials = (name: string) =>
  name
    .split(/\s+/)
    .map((word) => word[0] ?? "")
    .join("")
    .slice(0, 2)
    .toUpperCase();

function App() {
  const params = useRef(new URLSearchParams(location.search)).current;
  const [opened, setOpened] = useState<Opened | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [mode, setMode] = useState<Mode>(params.get("mode") === "view" ? "view" : "edit");
  const [presence, setPresence] = useState<Presence>({ status: "", people: [] });
  const [user, setUser] = useState(me);
  const [notes, setNotes] = useState<string[]>([]);
  const [counts, setCounts] = useState<{ preserved: number; diagnostics: number } | null>(null);
  const [panel, setPanel] = useState(() => innerWidth >= 1024);
  const [status, setStatus] = useState<string | null>(null);
  /** A room is being made for the open document. */
  const [making, setMaking] = useState(false);
  const picker = useRef<HTMLInputElement>(null);
  const current = useRef<Opened | null>(null);
  const surfaceRef = useRef<Surface | null>(null);
  const settled = useRef<(() => void) | null>(null);

  const changed = useCallback(() => {
    const session = current.current?.session;
    if (session) setNotes(resolutionNotes(session.replica.resolutions()));
  }, []);

  /** Shows a document in place of the one open. */
  const show = useCallback((next: Opened, address: string) => {
    current.current = next;
    setOpened(next);
    setFailed(null);
    history.replaceState(null, "", address);
  }, []);

  useEffect(() => {
    if (!status) return;
    const timer = setTimeout(() => setStatus(null), 5000);
    return () => clearTimeout(timer);
  }, [status]);

  // A document that is replaced is closed here. The editor is a child, so its own cleanup, which destroys the pages that read the replica, has run first.
  useEffect(
    () => () => {
      opened?.shared?.leave();
      opened?.session.replica.free();
    },
    [opened],
  );

  /** Resolves when the editor has drawn the document just shown, or has said it cannot. */
  const drawn = useCallback(() => new Promise<void>((resolve) => (settled.current = resolve)), []);

  const openAlone = useCallback(
    (bytes: Uint8Array, name: string, sample: string | null) => {
      const session = alone(engine, bytes, noEvents, () => changed());
      setPresence({ status: "", people: [] });
      show({ session, name, sample, shared: null }, sample ? `?fixture=${sample}` : "?");
      return drawn();
    },
    [changed, show, drawn],
  );

  const join = useCallback(
    async (room: string, key: string | null, sample: string | null) => {
      const { base, name } = await fetchRoom(room);
      const scheme = location.protocol === "https:" ? "wss" : "ws";
      setPresence({ status: "connecting", people: [] });
      const { session, provider } = await connect(engine, {
        url: `${scheme}://${location.host}/collab`,
        room: `${engine.roomPrefix}${room}`,
        key: key ?? undefined,
        base,
        user: me(),
        events: noEvents,
        changed: () => changed(),
        presence: setPresence,
      });
      const { canEdit } = session;
      show(
        {
          session,
          name,
          sample,
          shared: {
            room,
            key: canEdit ? key : null,
            leave: () => provider.destroy(),
            rename: (to) => provider.setAwarenessField("user", to),
          },
        },
        `?room=${room}${canEdit && key ? `&key=${key}` : ""}`,
      );
      await drawn();
    },
    [changed, show, drawn],
  );

  /** Runs one open at a time, and says why when it fails. */
  const attempt = useCallback(async (what: string, run: () => Promise<void>) => {
    setBusy(true);
    try {
      await run();
    } catch (error) {
      const message = `Could not open ${what}. ${String(error)}`;
      // With a document open, a failed open leaves it open and says why. With none, the reason takes the pages' place.
      if (current.current) {
        said(message);
        setStatus(message);
      } else {
        setFailed(message);
      }
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    const room = params.get("room");
    const sample = params.get("fixture") ?? SAMPLES[0];
    if (room) void attempt("the shared document", () => join(room, params.get("key"), null));
    else void attempt(sample, async () => await openAlone(await fetchBytes(`../fixtures/${sample}`), sample.split("/").pop()!, sample));
    // Runs once: the address is read when the page loads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const share = () =>
    attempt("a shared room", async () => {
      if (!opened) return;
      // The room starts from the document as it is now. What was typed while the room is made would stay behind in this session, so the editor is held at Viewing, with no switch, until the room opens. It is applied before the export, not at the next render.
      flushSync(() => setMaking(true));
      try {
        const response = await fetch(`/share?name=${encodeURIComponent(opened.name)}`, { method: "POST", body: opened.session.replica.export() as BodyInit });
        if (!response.ok) throw new Error(await response.text());
        const { room, key } = (await response.json()) as { room: string; key: string };
        await join(room, key, opened.sample);
      } finally {
        setMaking(false);
      }
    });

  const leave = () => {
    if (!opened?.shared) return;
    void attempt(opened.name, () => openAlone(opened.session.replica.export(), opened.name, null));
  };

  const download = () => {
    if (!opened) return;
    const blob = new Blob([opened.session.replica.export() as BlobPart], { type: DOCX });
    const a = Object.assign(document.createElement("a"), {
      href: URL.createObjectURL(blob),
      download: opened.name.replace(/(\.docx)?$/i, ".edited.docx"),
    });
    a.click();
    URL.revokeObjectURL(a.href);
  };

  const copy = async (withKey: boolean) => {
    const shared = opened?.shared;
    if (!shared) return;
    const address = `${location.origin}${location.pathname}?room=${shared.room}${withKey && shared.key ? `&key=${shared.key}` : ""}`;
    await navigator.clipboard.writeText(address);
    setStatus(withKey ? "Editing link copied" : "View-only link copied");
  };

  const rename = (name: string) => {
    const next = { name: name.trim() || user.name };
    setUser(next);
    try {
      localStorage.setItem(NAME, JSON.stringify(next));
    } catch {}
    opened?.shared?.rename(next);
  };

  const onSurface = useCallback((surface: Surface | null) => {
    surfaceRef.current = surface;
    if (!surface) return setCounts(null);
    settled.current?.();
    const { unsupported, diagnostics } = surface.inspection;
    setCounts({ preserved: unsupported.reduce((n, u) => n + u.count, 0), diagnostics: diagnostics.length });
  }, []);

  // For the browser checks, and for poking at the engine from the console.
  Object.assign(globalThis, {
    docxDemo: {
      engine,
      get surface() {
        return surfaceRef.current;
      },
      get session() {
        return current.current?.session;
      },
      // The checks set these and act in the same breath, so they are applied before returning.
      setMode: (next: Mode) => flushSync(() => setMode(next)),
      rename: (name: string) => flushSync(() => rename(name)),
    },
  });

  const viewer = !!opened?.shared && opened.shared.key === null;
  // The server came back without the room, as it does after a restart.
  const gone = !!opened?.shared && presence.status === "refused";
  const sharing = !!opened?.shared && !gone;
  const people = sharing && presence.status === "connected" ? presence.people : [];
  let note = "Kept in this tab only. Download to keep your changes.";
  if (gone) note = "This room is gone. Download keeps this copy, and Shared starts a new room.";
  else if (viewer) note = "You are viewing a shared document.";
  else if (sharing) note = "Shared. Your edits reach everyone in this room.";

  return (
    <div className="demo">
      <header className="demo-header">
        <button type="button" className="demo-button demo-icon" aria-label="Samples and session" aria-pressed={panel} onClick={() => setPanel(!panel)}>
          <PanelLeft aria-hidden />
        </button>
        <span className="demo-brand">docxify</span>
        <span className="demo-tag">demo</span>
        <span className="demo-slash">/</span>
        <span className="demo-name" id="name">
          {opened?.name ?? ""}
        </span>
        <span className={gone ? "demo-status" : "demo-note"} id="note" role={gone ? "status" : undefined}>
          {note}
        </span>
        <span className="demo-spacer" />
        {people.length > 0 && (
          <span className="demo-people" id="people" aria-label={`${people.length} here`}>
            {people.map((person, index) => (
              <span key={index} className="demo-person" style={{ background: person.color }} title={person.self ? `${person.name} (you)` : person.name}>
                {initials(person.name)}
              </span>
            ))}
          </span>
        )}
        {sharing && presence.status !== "connected" && <span className="demo-note">{presence.status}</span>}
        {status && (
          <span className="demo-status" role="status">
            {status}
          </span>
        )}
        {sharing && (
          <button type="button" className="demo-button" onClick={() => void copy(false)}>
            <Link aria-hidden />
            Copy view link
          </button>
        )}
        {sharing && opened?.shared?.key && (
          <button type="button" className="demo-button" onClick={() => void copy(true)}>
            <Link aria-hidden />
            Copy edit link
          </button>
        )}
        <button type="button" className="demo-button" disabled={busy} onClick={() => picker.current?.click()}>
          <Upload aria-hidden />
          Open
        </button>
        <button type="button" className="demo-button demo-primary" id="download" disabled={!opened} onClick={download}>
          <Download aria-hidden />
          Download
        </button>
        <input
          ref={picker}
          id="file"
          type="file"
          accept=".docx"
          hidden
          disabled={busy}
          onChange={(event) => {
            const file = event.target.files?.[0];
            // Selecting this same file again must fire change, including after a failed read.
            event.target.value = "";
            if (file) void attempt(file.name, async () => await openAlone(new Uint8Array(await file.arrayBuffer()), file.name, null));
          }}
        />
      </header>

      <div className="demo-body">
        {panel && (
          <nav className="demo-panel" aria-label="Documents">
            {opened && !opened.sample && (
              <section>
                <h2>Opened</h2>
                <span className="demo-row" aria-current="true">
                  {opened.name}
                </span>
              </section>
            )}
            <section>
              <h2>Samples</h2>
              {SAMPLES.map((sample) => (
                <a key={sample} className="demo-row" href={`?fixture=${sample}`} aria-current={opened?.sample === sample ? "true" : undefined}>
                  {sample.split("/").pop()}
                </a>
              ))}
            </section>
            <section>
              <h2>Session</h2>
              <div className="demo-segments" role="group" aria-label="Session">
                <button type="button" className="demo-button" aria-pressed={!sharing} disabled={busy || !opened} onClick={leave}>
                  Just me
                </button>
                <button type="button" className="demo-button" id="share" aria-pressed={sharing} disabled={busy || !opened || sharing} onClick={() => void share()}>
                  Shared
                </button>
              </div>
              <label htmlFor="author">Your name, on your caret, comments and changes</label>
              <input
                id="author"
                className="demo-input"
                type="text"
                maxLength={40}
                autoComplete="off"
                defaultValue={user.name}
                onBlur={(event) => rename(event.target.value)}
                onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
              />
            </section>
            {counts && (
              <section>
                <h2>Engine</h2>
                <span className="demo-meta">{counts.preserved} preserved elements not editable</span>
                <span className="demo-meta">{counts.diagnostics} diagnostics</span>
                {notes.map((note) => (
                  <span key={note} className="demo-meta">
                    {note}
                  </span>
                ))}
              </section>
            )}
            <section>
              <a className="demo-row" href="./dist/NOTICES.txt" target="_blank" rel="noreferrer">
                Licenses and notices
              </a>
            </section>
          </nav>
        )}
        <main className="demo-main" id="view">
          {failed && <p className="demo-failed">{failed}</p>}
          {opened && !failed && (
            <DocxEditor
              session={opened.session}
              user={user}
              mode={making ? "view" : mode}
              onModeChange={setMode}
              modeLocked={making}
              onSurface={onSurface}
              onError={() => settled.current?.()}
              onNotice={said}
            />
          )}
        </main>
      </div>
    </div>
  );
}

createRoot(document.getElementById("app")!).render(<App />);
