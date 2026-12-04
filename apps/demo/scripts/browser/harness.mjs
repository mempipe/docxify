// What the browser checks share: a collaboration server and headless Chrome
// for one feature, tabs driven over the DevTools protocol, and the check
// counters. scripts/check-browser.mjs runs the features; each feature module
// exports its fixture (or fixtures, each run in turn), the helpers it adds to
// every tab, and run(mode, a, b), which runs once on a single-user tab
// ("local") and once on two tabs in one shared room ("shared").

import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { launchChrome, chromeEndpoint } from "../chrome.mjs";
const root = resolve(import.meta.dirname, "../..");

async function until(description, ready) {
  const deadline = Date.now() + 15_000;
  while (!await ready()) {
    if (Date.now() >= deadline) throw new Error(`Timed out waiting for ${description}`);
    await new Promise(resolve => setTimeout(resolve, 20));
  }
}
export const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

let checks = 0;
let failures = 0;
export const check = (label, ok, detail) => {
  checks++;
  if (!ok) failures++;
  console.log(`${ok ? "ok" : "FAIL"} ${label}${ok ? "" : ` ${JSON.stringify(detail)}`}`);
};

/** Clicks the middle of `selector` as a mouse would; the feature's helpers define `center`. */
export async function click(t, selector) {
  const [x, y] = await t.ev(`center(${JSON.stringify(selector)})`);
  for (const type of ["mousePressed", "mouseReleased"]) await t.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
}

/**
 * Opens the menu or list `trigger` names and presses the item named `item`,
 * or with that text, as a mouse would.
 */
export async function choose(t, trigger, item) {
  const [left, top] = await t.ev(`(() => { const r = $q(${JSON.stringify(trigger)}).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await t.send("Input.dispatchMouseEvent", { type, x: left, y: top, button: "left", clickCount: 1 });
  const find = `[...document.querySelectorAll('[role="menuitem"],[role="menuitemcheckbox"],[role="option"]')].find((e) => e.dataset.docxify === ${JSON.stringify(item)} || e.textContent.trim() === ${JSON.stringify(item)})`;
  // A closed list can stay in the page, so the item must be drawn where the open list puts it.
  await t.wait(`the item ${item}`, `$q(${JSON.stringify(trigger)}).getAttribute("aria-expanded") === "true" && ${find}?.getBoundingClientRect().width > 0`).catch(async (error) => {
    throw new Error(`${error.message}: ${await t.ev(`JSON.stringify({ expanded: $q(${JSON.stringify(trigger)}).getAttribute("aria-expanded"), disabled: $q(${JSON.stringify(trigger)}).disabled, focus: focusName(), at: ${JSON.stringify([left, top])}, under: document.elementFromPoint(${left}, ${top})?.outerHTML.slice(0, 160) })`)}`);
  });
  await t.paint();
  const [x, y] = await t.ev(`(() => { const r = ${find}.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  // A list ignores a press on an item the pointer never moved to, since the press that opened it can end there.
  await t.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x - 2, y });
  await t.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  for (const type of ["mousePressed", "mouseReleased"]) await t.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  // A closed list can stay in the page, so the control that opened it says when it has closed.
  await t.wait("the list to close", `$q(${JSON.stringify(trigger)}).getAttribute("aria-expanded") !== "true"`);
}

/** Keep the sender visible until its current caret is in awareness. */
export async function waitForSharedCaret(tab) {
  const head = await tab.ev(`(async () => {
    const { pointAt } = await import("./dist/editor.js");
    return docxDemo.session.sticky(pointAt(pm().state.selection.$head));
  })()`);
  if (!head) throw new Error("The selection has no shared caret");
  await tab.wait("the local caret to be shared", `docxDemo.session.awareness.getLocalState()?.cursor?.head === ${JSON.stringify(head)}`);
}

/** The helpers every feature uses, the same in all of them. */
const shared = `(() => {
  // A control of the page by its id, or of the editor by the name it carries.
  window.$id = (id) => document.getElementById(id) ?? document.querySelector('[data-docxify="' + ({ track: "mode-suggest" }[id] ?? id) + '"]');
  window.$q = (selector) => (/^#[\\w-]+$/.test(selector) ? $id(selector.slice(1)) : document.querySelector(selector));
  // A React field keeps its own value, so a check sets one as typing does: through the element's own setter, with the event React listens for.
  window.setValue = (el, value) => { const kind = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement : el instanceof HTMLSelectElement ? HTMLSelectElement : HTMLInputElement;
    Object.getOwnPropertyDescriptor(kind.prototype, "value").set.call(el, value); el.dispatchEvent(new Event(el instanceof HTMLSelectElement ? "change" : "input", { bubbles: true })); };
  window.focusName = () => document.activeElement?.dataset?.docxify || document.activeElement?.id || document.activeElement?.tagName;
  window.toggleTracking = () => docxDemo.setMode(docxDemo.session.tracking ? "edit" : "suggest");
  window.author = (name) => docxDemo.rename(name);
  // The pages scroll in the editor's own box, not the window.
  window.scroller = () => document.querySelector(".docxify-scroller");
  window.pm = () => docxDemo.surface.body;
  window.start = (i) => { let at = 0; pm().state.doc.forEach((n, offset, index) => { if (index === i) at = offset + 1; }); return at; };
  window.select = (from, to) => { const v = pm(); v.focus(); const S = v.state.selection.constructor; v.dispatch(v.state.tr.setSelection(S.create(v.state.doc, from, to))); };
  window.key = (key, mods = {}) => pm().dom.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...mods }));
})()`;

// Ports from the system, not a fixed range, so features run at once cannot
// collide and nobody's room on a well-known port is touched.
const freePort = () =>
  new Promise((done) => {
    const server = createServer().listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => done(port));
    });
  });

let running = null;
const stop = async () => {
  if (!running) return;
  const { server, chrome, profile, closed } = running;
  running = null;
  chrome.kill();
  server.kill();
  // Chrome helpers can finish a profile write after the main process closes.
  await closed;
  rmSync(profile, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
};
process.on("exit", () => {
  if (!running) return;
  running.chrome.kill();
  running.server.kill();
  // This synchronous exit hook cannot wait for helpers. Keep their profile
  // instead of racing their final writes with deletion.
  console.error(`Browser check interrupted; temporary profile retained at ${running.profile}`);
});
process.on("uncaughtException", (e) => {
  console.log(String(e.stack));
  process.exit(1);
});

/**
 * Runs `feature` on its own collaboration server and Chrome, then stops both.
 * Returns the number of checks and failures; a throw means it crashed.
 */
export async function runFeature(feature) {
  checks = 0;
  failures = 0;
  try {
    await session(feature);
  } finally {
    await stop();
  }
  return { checks, failures };
}

async function session(feature) {
  const port = await freePort();
  const server = spawn(process.execPath, ["web/collab-server.ts", "--port", String(port)], { cwd: root, stdio: ["ignore", "pipe", "inherit"] });
  const profile = mkdtempSync(join(tmpdir(), "docx-browser-check-"));
  const debug = await freePort();
  const chrome = launchChrome(profile, debug, feature.windowSize);
  // Register at spawn so an early exit cannot be missed by cleanup.
  const closed = Promise.all([once(chrome, "close"), once(server, "close")]);
  running = { server, chrome, profile, closed };
  await new Promise((ready, fail) => {
    server.stdout.on("data", (chunk) => String(chunk).includes("Collaboration demo") && ready());
    server.on("exit", (code) => fail(new Error(`collaboration server exited with ${code}`)));
  });
  await chromeEndpoint(chrome, debug);

  async function tab(url) {
    const target = await (await fetch(`http://127.0.0.1:${debug}/json/new?about:blank`, { method: "PUT" })).json();
    const ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((r) => (ws.onopen = r));
    let id = 0;
    const pending = new Map();
    const errors = [];
    ws.onmessage = (m) => {
      const msg = JSON.parse(m.data);
      if (msg.id) {
        pending.get(msg.id)?.(msg);
        pending.delete(msg.id);
      }
      if (msg.method === "Runtime.exceptionThrown") errors.push(msg.params.exceptionDetails.exception?.description);
    };
    const send = (method, params = {}) =>
      new Promise((r) => {
        const i = ++id;
        pending.set(i, r);
        ws.send(JSON.stringify({ id: i, method, params }));
      });
    const ev = async (expression) => {
      const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (r.error) throw new Error(r.error.message);
      if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.text);
      return r.result.result.value;
    };
    await send("Runtime.enable");
    await send("Page.enable");
    await send("Page.navigate", { url });
    await until("the document and its first painted line", () =>
      ev(`!!window.docxDemo?.surface && document.querySelectorAll(".pages .line").length > 0`).catch(() => false));
    const paint = () => ev(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`);
    const digest = () => ev(`crypto.subtle.digest("SHA-256", docxDemo.session.replica.export()).then(hash => Array.from(new Uint8Array(hash)).join("."))`);
    const front = async (peer) => {
      const expected = peer && await peer.digest();
      await send("Page.bringToFront");
      if (expected) await until("the visible replica to export the peer's document", async () => await digest() === expected);
      await paint();
    };
    await ev(shared);
    await ev(feature.helpers);
    return { send, ev, errors, paint, front, digest, // While one document replaces another the page has no surface, so an expression that reads it is not ready yet.
      wait: (label, expression) => until(label, () => ev(expression).catch(() => false)) };
  }

  const base = `http://127.0.0.1:${port}/web/index.html`;
  const fixtures = feature.fixtures ?? [feature.fixture];
  for (const fixture of fixtures) {
    if (fixtures.length > 1) console.log(fixture);
    // A feature may add fixture-specific parameters to the address.
    const more = feature.query ? `${feature.query}&` : "";
    await feature.run("local", await tab(`${base}?${more}fixture=${fixture}`), undefined, fixture);
    // A shared room is made on request. Both tabs open it with its key, so both may edit.
    const made = await (await fetch(`http://127.0.0.1:${port}/share?name=${encodeURIComponent(fixture.split("/").pop())}`, { method: "POST", body: readFileSync(join(root, "fixtures", fixture)) })).json();
    const room = `${base}?${more}room=${made.room}&key=${made.key}`;
    const one = await tab(room);
    const two = await tab(room);
    await one.front(two);
    await feature.run("shared", one, two, fixture);
  }
}
