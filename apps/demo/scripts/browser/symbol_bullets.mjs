import { check, same } from "./harness.mjs";

export const fixture = "generated/symbol-bullets.docx";

export const helpers = `(() => {
  window.bullets = () => [...document.querySelectorAll(".pages .page .line")]
    .map(line => line.querySelector("span")).filter(Boolean)
    .map(span => ({ text: span.textContent, font: span.style.fontFamily }));
})()`;

export async function run(mode, a) {
  await a.paint();
  const bullets = await a.ev("bullets()");
  const drawn = bullets.map(b => b.text);
  const wingdings = b => b?.font.replaceAll('"', "").toLowerCase() === "wingdings";
  const expected = ["•", "o", wingdings(bullets[2]) ? "\uF0A7" : "▪", "♦", wingdings(bullets[4]) ? "\uF0FC" : "✓"];
  check(`${mode} bullets draw the intended characters`, same(drawn, expected), { drawn, expected });
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
