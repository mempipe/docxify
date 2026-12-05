// Where the editor fetches its font stylesheets from. Loading them needs a
// page, so only the address is checked here.
import { test } from "node:test";
import assert from "node:assert/strict";
import { DEFAULT_FONTS, fontStylesheet } from "./fonts.ts";

test("a face's stylesheet is under the page by default", () => {
  assert.equal(fontStylesheet(DEFAULT_FONTS, "carlito", "400"), "./node_modules/@fontsource/carlito/400.css");
});

test("a host's address takes the place of the default, with or without its last slash", () => {
  assert.equal(fontStylesheet("/assets/fonts/", "tinos", "700-italic"), "/assets/fonts/tinos/700-italic.css");
  assert.equal(fontStylesheet("/assets/fonts", "tinos", "700-italic"), "/assets/fonts/tinos/700-italic.css");
  assert.equal(
    fontStylesheet("https://static.example/fontsource", "arimo", "400"),
    "https://static.example/fontsource/arimo/400.css",
  );
});
