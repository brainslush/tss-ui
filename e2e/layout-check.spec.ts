// The layout checks of layout-check.ts against hand-made pages: each kind of problem is found,
// and layouts used on purpose are not reported.
import { expect, test } from "@playwright/test";
import { axeProblems, fontProblems, geometryProblems } from "./layout-check";

test.use({ viewport: { width: 320, height: 600 } });

const page = (body: string) =>
  "<!doctype html><html><head><style>body{margin:0;font:16px monospace}</style></head>" +
  `<body>${body}</body></html>`;

test("a title squeezed by its neighbour in a flex row is reported", async ({ page: p }) => {
  // The neighbour's width is fixed: `monospace` is a different font on each machine (about
  // 7.6 to 9.6 px a character at 16 px), so its text alone would leave the title 22 to 80 px.
  await p.setContent(
    page(`<div style="display:flex;width:300px">
      <h1 style="min-width:0;overflow-wrap:anywhere;font-size:16px">Longertitle</h1>
      <span style="flex:none;width:280px;white-space:nowrap">closed · 0 / 10 · Cancelled ·</span>
    </div>`),
  );
  const problems = await geometryProblems(p);
  expect(problems).toHaveLength(1);
  expect(problems[0]).toMatch(/^squeezed: .*h1 "Longertitle" on \d+ lines$/);
});

test("prose that wraps normally is not reported", async ({ page: p }) => {
  await p.setContent(
    page(`<p style="width:300px">
      A paragraph long enough to wrap over several lines at this width.
    </p>`),
  );
  expect(await geometryProblems(p)).toEqual([]);
});

test("a page wider than the window is reported", async ({ page: p }) => {
  await p.setContent(page(`<div style="width:400px;height:10px"></div>`));
  expect(await geometryProblems(p)).toEqual(["overflow: page is 400px wide in 320px"]);
});

test("siblings drawn over each other are reported", async ({ page: p }) => {
  await p.setContent(
    page(`<div>
      <div class="a" style="height:40px"></div>
      <div class="b" style="height:40px;margin-top:-20px;margin-left:20px"></div>
    </div>`),
  );
  const problems = await geometryProblems(p);
  expect(problems).toHaveLength(1);
  expect(problems[0]).toMatch(/^overlap: div > div\.a and div\.b by 300×20px$/);
});

test("a link wrapping beside text and a tab on its rule are fine", async ({ page: p }) => {
  await p.setContent(
    page(`<p style="width:200px">
        <a href="#">a link that wraps onto the next line</a> <span>by someone</span>
      </p>
      <nav style="display:flex;border-bottom:1px solid">
        <a href="#" style="margin-bottom:-2px;padding:4px">Tab</a>
        <a href="#" style="padding:4px">Other</a>
      </nav>`),
  );
  expect(await geometryProblems(p)).toEqual([]);
});

test("fixed bars over the content are not reported", async ({ page: p }) => {
  await p.setContent(
    page(`<main style="height:1000px"></main>
      <nav style="position:fixed;bottom:0;left:0;right:0;height:50px"></nav>`),
  );
  expect(await geometryProblems(p)).toEqual([]);
});

test("a sticky bar over scrolled content is not reported", async ({ page: p }) => {
  await p.setContent(
    // Wider than the content (a bar that runs to the panel border), so the content
    // does not contain it.
    page(`<div style="padding:0 20px">
      <nav style="position:sticky;top:0;height:60px;margin:0 -20px;background:#000">bar</nav>
      <main style="height:3000px"><p>text under the bar</p></main></div>`),
  );
  await p.evaluate(() => window.scrollTo(0, 500));
  expect(await geometryProblems(p)).toEqual([]);
});

test("overlapping boxes inside a sticky bar are reported", async ({ page: p }) => {
  await p.setContent(
    page(`<nav style="position:sticky;top:0;display:flex;width:200px">
      <span style="flex:none;width:120px">first</span>
      <span style="flex:none;width:120px;margin-left:-60px">second</span></nav>`),
  );
  const problems = await geometryProblems(p);
  expect(problems.some((x) => x.startsWith("overlap:"))).toBe(true);
});

test("axe-core reports a tiny tap target and faint text", async ({ page: p }) => {
  await p.setContent(
    page(`<main>
      <button id="tiny" style="width:12px;height:12px;padding:0"></button>
      <button id="next" style="width:12px;height:12px;padding:0"></button>
      <p id="faint" style="color:#777;background:#888">faint</p></main>`),
  );
  const problems = await axeProblems(p);
  expect(problems).toContain("color-contrast: #faint");
  expect(problems.filter((x) => x.startsWith("target-size:"))).not.toEqual([]);
});

test("a font that fails to download is reported", async ({ page: p }) => {
  await p.setContent(
    "<!doctype html><html><head><style>" +
      '@font-face{font-family:"Commit Mono";font-weight:400;src:url(/no-such-font.woff2)}' +
      'body{font-family:"Commit Mono",monospace}</style></head><body>text</body></html>',
  );
  expect(await fontProblems(p)).toEqual([
    "font: Commit Mono 400 failed to load",
    "font: Commit Mono not loaded",
  ]);
});

test("a page that never asks for the font is reported", async ({ page: p }) => {
  await p.setContent(page("<p>text</p>"));
  expect(await fontProblems(p)).toEqual(["font: Commit Mono not loaded"]);
});
