import { check, same } from "./harness.mjs";

export const fixtures = [
  "generated/symbol-bullets.docx",
  "generated/legacy-symbol-bullets.docx",
  "generated/bullet-font-slots.docx",
];

export const helpers = `(() => {
  window.bullets = () => [...document.querySelectorAll(".pages .page .line")]
    .map(line => line.querySelector("span")).filter(Boolean)
    .map(span => ({ text: span.textContent, font: span.style.fontFamily }));
})()`;

export async function run(mode, a, _b, fixture) {
  await a.paint();
  const bullets = await a.ev("bullets()");
  const drawn = bullets.map(b => b.text);
  const wingdings = b => b?.font.replaceAll('"', "").toLowerCase() === "wingdings";
  const expected = fixture.endsWith("/bullet-font-slots.docx")
    ? ["·", "•", "·", "•", "§", wingdings(bullets[5]) ? "\uF0A7" : "▪", "α", "a"]
    : fixture.endsWith("/legacy-symbol-bullets.docx")
    ? [
        "•", "♦", "α", "ð", " ", "•", "α",
        ...(wingdings(bullets[7]) ? ["\uF0A7", "\uF0FC", "\uF04A", "\uF09F", "\uF0FF"] : ["▪", "✓", "☺", "•", "•"]),
        " ", "✓", "▪",
      ]
    : ["•", "o", wingdings(bullets[2]) ? "\uF0A7" : "▪", "♦", wingdings(bullets[4]) ? "\uF0FC" : "✓"];
  check(`${mode} bullets draw the intended characters`, same(drawn, expected), { drawn, expected });
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
