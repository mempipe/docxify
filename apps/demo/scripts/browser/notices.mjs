// The demo's Licenses and notices link, in the panel, opens the notices the
// build writes: the module's, each bundled or served package's, and the
// samples'.
//
//   node scripts/check-browser.mjs notices

import { check } from "./harness.mjs";

export const windowSize = "1100,800";
export const fixture = "generated/simple-paragraphs.docx";

export const helpers = `(() => {
  window.noticesLink = () => [...document.querySelectorAll(".demo-panel a")].find((e) => e.textContent.trim() === "Licenses and notices");
})()`;

export async function run(mode, a) {
  if (mode !== "local") return;
  await a.ev(`!!(document.querySelector(".demo-panel") || document.querySelector(".demo-icon").click())`);
  await a.paint();
  const link = await a.ev(`(() => { const e = noticesLink(); if (!e) return null; e.focus(); return { href: e.href, focused: document.activeElement === e, shown: e.getBoundingClientRect().height > 0 }; })()`);
  check("the panel has a focusable, visible Licenses and notices link", link?.focused && link.shown, link);
  const { type, text } = await a.ev(`fetch(${JSON.stringify(link?.href ?? "")}).then(async (r) => ({ type: r.headers.get("content-type"), text: r.ok ? await r.text() : "" }))`);
  // A browser shows text it is told is text, and saves anything else as a download.
  check("the link's file is served as text, so the browser shows it", type === "text/plain; charset=utf-8", type);
  check("the notices give the project's license, then the module's third-party notices", text.startsWith("# Mempipe Source License") && text.includes("\n# Third-party notices\n") && text.includes("\n## roxmltree "), text.slice(0, 80));
  check("the notices cover the bundled packages and served fonts", ["## react ", "## prosemirror-view ", "## @fontsource/arimo "].every((s) => text.includes(s)));
  check("the notices cover the sample documents", text.includes("### python-docx.docx"));
}
