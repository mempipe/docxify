// Pictures keep their size under a host page's base styles, alone and in two
// shared tabs. The host rules are Tailwind's base rules for images, which cap
// an image at its container's width.
//
//   node scripts/check-browser.mjs host_styles

import { check, same } from "./harness.mjs";

export const fixture = "generated/anchored-image.docx";

export const helpers = `(() => {
  // Each painted picture's drawn size in pixels, once it has loaded.
  window.drawnPictures = async () => {
    const pictures = [...document.querySelectorAll(".pages .page img")];
    await Promise.all(pictures.map((p) => p.decode().catch(() => null)));
    return pictures.map((p) => { const r = p.getBoundingClientRect(); return [Math.round(r.width * 100) / 100, Math.round(r.height * 100) / 100]; });
  };
  window.hostStyles = () => {
    const style = document.createElement("style");
    style.textContent = "img{display:block;vertical-align:middle;max-width:100%;height:auto}";
    document.head.prepend(style);
  };
})()`;

export async function run(mode, a, b) {
  await a.front(b);
  await a.paint();
  const alone = await a.ev(`drawnPictures()`);
  check(`${mode} the fixture has an inline picture and two anchored ones`, alone.length === 3 && alone.every(([w, h]) => w > 0 && h > 0), alone);
  await a.ev(`hostStyles()`);
  await a.paint();
  const hosted = await a.ev(`drawnPictures()`);
  check(`${mode} pictures keep their size under a host's base image styles`, same(hosted, alone), { alone, hosted });
  const errors = [...a.errors, ...(b?.errors ?? [])];
  check(`${mode}: no exceptions`, errors.length === 0, errors);
}
