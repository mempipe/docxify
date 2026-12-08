// Yjs and the Hocuspocus provider, exported for a host that does not list
// them itself. Yjs is a peer dependency so that the host, the editor and the
// provider share one copy: with two, a shared room stops sharing.

export * as Y from "yjs";
export { HocuspocusProvider } from "@hocuspocus/provider";
