// The collaboration demo's server: Hocuspocus relays each document's shared
// state between browsers, and the same port serves the demo page, the
// fixtures and uploaded files.
//
//   node web/build.mjs
//   node web/collab-server.ts [--host 127.0.0.1] [--port 8766]
//
// Then open http://<host>:<port>/. The page opens a document alone. Sharing
// it asks this server for a room: POST /share?name=<file name>, with the
// document as the body, answers a random room name and a random edit key. The
// server seeds a room's shared state from its base the first time it is
// opened, so no two browsers race to seed it.
//
// Whoever connects with a room's key may change it. Anyone else who knows
// the room's name may read it, and the server drops what they send. Anyone
// who can reach the port can make rooms.
//
// Everything is in memory: rooms and their shared states are lost when the
// server stops.

import { Server } from "@hocuspocus/server";
import { randomBytes, timingSafeEqual } from "node:crypto";
import { readFile } from "node:fs/promises";
import type { IncomingMessage, ServerResponse } from "node:http";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import * as Y from "yjs";
import { SEEDER } from "@mempipe/docxify-editor/collab";
import { loadDocxEngine } from "@mempipe/docxify-editor/engine";

const { values } = parseArgs({
  options: { host: { type: "string", default: "127.0.0.1" }, port: { type: "string", default: "8766" } },
});
const root = fileURLToPath(new URL("..", import.meta.url));
const wasm = await readFile(fileURLToPath(import.meta.resolve("@mempipe/docxify-editor/docx_engine_wasm_bg.wasm")));
const engine = await loadDocxEngine(wasm);

const MAX_UPLOAD = 32 * 1024 * 1024;
const rooms = new Map<string, { base: Uint8Array; key: string; name: string }>();
const states = new Map<string, Uint8Array>();
const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json",
  ".css": "text/css; charset=utf-8",
  ".txt": "text/plain; charset=utf-8",
  ".wasm": "application/wasm",
  ".docx": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
};

/** The room a shared state's name is for, or undefined if this server has no such room. */
const roomOf = (documentName: string) =>
  documentName.startsWith(engine.roomPrefix) ? rooms.get(documentName.slice(engine.roomPrefix.length)) : undefined;

const sameKey = (a: string, b: string) => a.length === b.length && timingSafeEqual(Buffer.from(a), Buffer.from(b));

/** A file under one of `dirs` of the engine's directory, refusing any path out of them. */
async function file(name: string, dirs: string[]): Promise<Uint8Array | undefined> {
  const path = normalize(join(root, name));
  if (!dirs.some((dir) => path.startsWith(join(root, dir) + sep))) return undefined;
  try {
    return await readFile(path);
  } catch {
    return undefined;
  }
}

async function body(request: IncomingMessage): Promise<Uint8Array | undefined> {
  const chunks: Buffer[] = [];
  let size = 0;
  for await (const chunk of request) {
    size += chunk.length;
    if (size > MAX_UPLOAD) return undefined;
    chunks.push(chunk);
  }
  return Buffer.concat(chunks);
}

function send(response: ServerResponse, status: number, type: string, content: string | Uint8Array, headers: Record<string, string> = {}) {
  response.writeHead(status, { "Content-Type": type, "Cache-Control": "no-store", ...headers });
  response.end(content);
}

async function handle(request: IncomingMessage, response: ServerResponse) {
  const url = new URL(request.url ?? "/", "http://localhost");
  const path = decodeURIComponent(url.pathname).slice(1);
  if (request.method === "POST" && path === "share") {
    const bytes = await body(request);
    if (!bytes) return send(response, 413, "text/plain", `Uploads are limited to ${MAX_UPLOAD / 1024 / 1024} MiB.`);
    try {
      engine.open(bytes).free();
    } catch (e) {
      return send(response, 400, "text/plain", `Not a DOCX the engine opens: ${(e as Error).message}`);
    }
    // The name lets someone read the room and the key lets them change it, so neither may be guessable.
    const room = randomBytes(16).toString("hex");
    const key = randomBytes(16).toString("hex");
    // Everyone who opens the room sees the name it was shared with.
    const name = (url.searchParams.get("name") ?? "").slice(0, 200) || "document.docx";
    rooms.set(room, { base: bytes, key, name });
    return send(response, 200, "application/json", JSON.stringify({ room, key }));
  }
  if (request.method !== "GET" && request.method !== "HEAD") return send(response, 405, "text/plain", "Not allowed.");
  if (path === "") {
    response.writeHead(302, { Location: "/web/index.html" });
    return response.end();
  }
  const room = /^room\/([0-9a-f]{32})\.docx$/.exec(path);
  if (room) {
    const shared = rooms.get(room[1]);
    if (!shared) return send(response, 404, "text/plain", "This room is gone. The server keeps rooms only while it runs.");
    return send(response, 200, TYPES[".docx"], shared.base, { "X-Document-Name": encodeURIComponent(shared.name) });
  }
  const content = await file(path, ["web", "fixtures"]);
  if (!content) return send(response, 404, "text/plain", "Not found.");
  send(response, 200, TYPES[extname(path)] ?? "application/octet-stream", content);
}

const server = new Server({
  address: values.host,
  port: Number(values.port),
  quiet: true,
  async onRequest({ request, response }) {
    try {
      await handle(request, response);
    } catch (e) {
      console.error(e);
      if (!response.headersSent) send(response, 500, "text/plain", "Server error.");
    }
    // Rejecting with no error stops Hocuspocus answering the request itself.
    throw null;
  },
  async onAuthenticate({ documentName, token, connectionConfig }) {
    const room = roomOf(documentName);
    if (!room) throw new Error("This room is gone. The server keeps rooms only while it runs.");
    connectionConfig.readOnly = !sameKey(token, room.key);
  },
  async onLoadDocument({ documentName }) {
    const state = states.get(documentName);
    if (state) return state;
    const bytes = roomOf(documentName)?.base;
    if (!bytes) throw new Error(`no room named ${documentName}`);
    // The seeder's ID is one no browser takes, so nothing a browser writes can be mistaken for the seed.
    const seeded = engine.seed(SEEDER, bytes);
    try {
      return seeded.snapshot();
    } finally {
      seeded.free();
    }
  },
  async onStoreDocument({ documentName, document }) {
    states.set(documentName, Y.encodeStateAsUpdate(document));
  },
});
await server.listen();
console.log(`Collaboration demo: http://${values.host}:${values.port}/`);
