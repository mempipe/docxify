import assert from "node:assert/strict";
import { test } from "node:test";
import { linkTarget, openable } from "./links.ts";

test("a typed address becomes a web, email or bookmark link", () => {
  assert.equal(linkTarget("example.com/a"), "https://example.com/a");
  assert.equal(linkTarget(" http://example.com "), "http://example.com");
  assert.equal(linkTarget("ada@example.com"), "mailto:ada@example.com");
  assert.equal(linkTarget("#clause2"), "#clause2");
  assert.equal(linkTarget("two words"), null);
  assert.equal(linkTarget(""), null);
});

test("only web and email links open", () => {
  assert.equal(openable("https://example.com/"), "https://example.com/");
  assert.equal(openable("mailto:ada@example.com"), "mailto:ada@example.com");
  assert.equal(openable("javascript:alert(1)"), null);
  assert.equal(openable("#clause2"), null);
});
