// Layout checks that find what a person spots at a glance: a page that scrolls sideways, text
// squeezed to a few characters per line, boxes drawn over each other, tap targets that are too
// small, text without enough contrast, and a page drawn in a fallback font.
import AxeBuilder from "@axe-core/playwright";
import { type Page, expect } from "@playwright/test";

/** Fewer characters per line than this, over two or more lines, counts as squeezed. */
const MIN_CHARS_PER_LINE = 6;
/** Overlaps up to this many pixels either way are drawing details (a tab over its rule). */
const OVERLAP_TOLERANCE_PX = 2;

/**
 * The geometry problems of the page as shown: horizontal overflow, squeezed text and visible
 * siblings that overlap without one containing the other. Each entry names the element.
 */
export async function geometryProblems(page: Page): Promise<string[]> {
  return page.evaluate(
    ({ minChars, tolerance }) => {
      const problems: string[] = [];

      const describe = (el: Element): string => {
        const testid = el.getAttribute("data-testid");
        const classes = [...el.classList].map((c) => `.${c}`).join("");
        const id = testid ? `[data-testid=${testid}]` : "";
        const own = `${el.tagName.toLowerCase()}${id}${classes}`;
        const parent = el.parentElement;
        return parent && parent !== document.body ? `${describeShort(parent)} > ${own}` : own;
      };
      const describeShort = (el: Element): string =>
        `${el.tagName.toLowerCase()}${[...el.classList].map((c) => `.${c}`).join("")}`;

      // Fixed and absolute boxes (bars, open menus) lie over the
      // page on purpose; elements inside them are not checked.
      const outOfFlow = (el: Element): boolean => {
        for (let e: Element | null = el; e && e !== document.body; e = e.parentElement) {
          const pos = getComputedStyle(e).position;
          if (pos === "fixed" || pos === "absolute") return true;
        }
        return false;
      };
      const shown = (el: Element): boolean =>
        el.checkVisibility({ opacityProperty: true, visibilityProperty: true });

      const root = document.documentElement;
      if (root.scrollWidth > root.clientWidth) {
        problems.push(`overflow: page is ${root.scrollWidth}px wide in ${root.clientWidth}px`);
      }

      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const text = node.textContent?.trim() ?? "";
        const el = node.parentElement;
        if (text.length < minChars || !el || !shown(el) || outOfFlow(el)) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        const tops = new Set(
          [...range.getClientRects()].filter((r) => r.width > 0).map((r) => Math.round(r.top)),
        );
        if (tops.size >= 2 && text.length / tops.size < minChars) {
          problems.push(`squeezed: ${describe(el)} "${text.slice(0, 40)}" on ${tops.size} lines`);
        }
      }

      // An inline element that wraps has one bounding box over all its lines, which covers its
      // neighbours on those lines; its line boxes are what is drawn.
      const boxesOf = (el: Element): DOMRect[] =>
        (getComputedStyle(el).display === "inline"
          ? [...el.getClientRects()]
          : [el.getBoundingClientRect()]
        ).filter((r) => r.width > 0 && r.height > 0);
      const contains = (o: DOMRect, n: DOMRect) =>
        o.left <= n.left && o.top <= n.top && o.right >= n.right && o.bottom >= n.bottom;
      const overlap = (as: DOMRect[], bs: DOMRect[]): [number, number] | undefined => {
        for (const a of as) {
          for (const b of bs) {
            const w = Math.min(a.right, b.right) - Math.max(a.left, b.left);
            const h = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
            if (w > tolerance && h > tolerance && !contains(a, b) && !contains(b, a)) return [w, h];
          }
        }
        return undefined;
      };

      for (const parent of document.body.querySelectorAll("*")) {
        // A sticky box lies over the content scrolled under it on purpose:
        // it is not compared with its siblings, but what is inside it is checked.
        const kids = [...parent.children].filter(
          (k) => shown(k) && !outOfFlow(k) && getComputedStyle(k).position !== "sticky",
        );
        const boxes = kids.map(boxesOf);
        for (let i = 0; i < kids.length; i++) {
          for (let j = i + 1; j < kids.length; j++) {
            const hit = overlap(boxes[i], boxes[j]);
            if (!hit) continue;
            problems.push(
              `overlap: ${describe(kids[i])} and ${describeShort(kids[j])} ` +
                `by ${Math.round(hit[0])}×${Math.round(hit[1])}px`,
            );
          }
        }
      }
      return problems;
    },
    { minChars: MIN_CHARS_PER_LINE, tolerance: OVERLAP_TOLERANCE_PX },
  );
}

/**
 * The axe-core violations of tap target size (WCAG 2.2 2.5.8, 24 px) and colour contrast,
 * one entry per rule and element.
 */
export async function axeProblems(
  page: Page,
  rules: string[] = ["target-size", "color-contrast"],
): Promise<string[]> {
  const results = await new AxeBuilder({ page }).withRules(rules).analyze();
  return results.violations.flatMap((v) =>
    v.nodes.map((n) => `${v.id}: ${n.target.join(" ")}`),
  );
}

/** The font every page is drawn in; it comes with the stylesheet. */
const FONT = "Commit Mono";

/**
 * Whether the font of the library is what the page is drawn in: a face of it that failed to download,
 * or none that loaded (a fallback font changes every width the other checks measure).
 */
export async function fontProblems(page: Page): Promise<string[]> {
  return page.evaluate(async (family) => {
    await document.fonts.ready;
    const faces = [...document.fonts].filter((f) => f.family.replace(/^["']|["']$/g, "") === family);
    const problems = faces
      .filter((f) => f.status === "error")
      .map((f) => `font: ${family} ${f.weight} failed to load`);
    if (!faces.some((f) => f.status === "loaded")) problems.push(`font: ${family} not loaded`);
    return problems;
  }, FONT);
}

/** Every layout problem of the page as shown: the font, geometry and axe-core. */
export async function layoutProblems(page: Page): Promise<string[]> {
  return [
    ...(await fontProblems(page)),
    ...(await geometryProblems(page)),
    ...(await axeProblems(page)),
  ];
}

/** Fails with the list of problems unless the page as shown has none. */
export async function expectSoundLayout(page: Page) {
  expect(await layoutProblems(page), `layout problems on ${page.url()}`).toEqual([]);
}
