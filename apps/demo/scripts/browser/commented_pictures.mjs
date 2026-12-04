// Comments on pictures in the browser demo, alone and in two shared tabs:
// each comment is beside its picture, on the picture's page, the picture is
// marked, and a picture's line is as tall as Word makes it.
//
//   node scripts/check-browser.mjs commented_pictures

import { check } from "./harness.mjs";

export const windowSize = "1300,900";
export const fixture = "generated/commented-pictures.docx";

export const helpers = `(() => {
  // Each line of the laid-out pages: its page, top and height in points, and the picture it holds, if any.
  window.laidLines = () => docxDemo.surface.pages.flatMap((page, index) => page.fragments.filter((f) => f.kind === "line").map((f) => {
    const box = f.line.pieces.find((p) => p.inline?.kind === "box");
    return { page: index, y: f.y, height: f.line.height, descent: f.line.descent, picture: box ? box.inline.height : null, comments: box?.style.comments ?? null, lettered: f.line.pieces.some((p) => p.text.trim()) };
  }));
  // Each balloon as drawn: its page, its top in points and the comment it holds.
  window.drawnBalloons = () => [...document.querySelectorAll(".pages .page")].flatMap((page, index) => [...page.querySelectorAll(".balloon")].map((b) => ({ page: index, top: parseFloat(b.style.top), comment: b.querySelector(".reply")?.dataset.comment ?? null })));
  window.marked = () => [...document.querySelectorAll(".pages img[data-comments], .pages .picture[data-comments]")].map((p) => [p.dataset.comments, getComputedStyle(p).outlineStyle]);
})()`;

const close = (a, b) => Math.abs(a - b) < 0.05;

export async function run(mode, a, b) {
  await a.front(b);
  await a.paint();
  const lines = await a.ev(`laidLines()`);
  // A page is drawn when it comes into view, so each is brought into view before it is read.
  const balloons = [];
  const marked = [];
  for (let page = 0; page < 2; page++) {
    await a.ev(`document.querySelectorAll(".pages .page")[${page}].scrollIntoView()`);
    await a.paint();
    balloons.push(...(await a.ev(`drawnBalloons()`)).filter((balloon) => balloon.page === page));
    marked.push(...(await a.ev(`marked()`)).filter(([id]) => (id === "3") === (page === 1)));
  }
  const pictures = lines.filter((line) => line.picture !== null);
  check(`${mode} the fixture has four commented pictures`, pictures.length === 4 && pictures.every((p) => p.comments?.length === 1), pictures);

  for (const picture of pictures) {
    const [id] = picture.comments;
    const balloon = balloons.find((candidate) => candidate.comment === id);
    check(`${mode} comment ${id} is on its picture's page, at the top of its line`, !!balloon && balloon.page === picture.page && close(balloon.top, picture.y), { balloon, picture });
  }
  check(`${mode} the last commented picture, and its comment, are on the second page`, pictures[3].page === 1 && balloons.some((x) => x.comment === "3" && x.page === 1), [pictures[3], balloons]);
  check(`${mode} each commented picture is marked`, marked.length === 4 && marked.every(([, outline]) => outline === "solid"), marked);

  // Word adds the font's own line height for each multiple of line spacing, and does not multiply the picture's height.
  const text = lines.find((line) => line.picture === null && line.lettered);
  const [narrow, double, among, single] = pictures;
  check(`${mode} a picture alone at single spacing is the whole line`, close(single.height, single.picture), single);
  check(`${mode} a picture alone at 1.15 adds 0.15 of the font's line`, close(narrow.height, narrow.picture + 0.15 * text.height), [narrow, text.height]);
  check(`${mode} a picture alone at double adds one font's line`, close(double.height, double.picture + text.height), [double, text.height]);
  check(`${mode} a picture among text keeps the text's descent, and adds one font's line at double`, close(among.height, among.picture + text.descent + text.height), [among, text]);
}
