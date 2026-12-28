// `mise run shots`: pictures of the gallery to look at, per scheme and width, and one with an
// open menu. The checks find broken geometry, not a wrong look.
import { rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "@playwright/test";
import { SCHEMES, WIDTHS, openGallery } from "./gallery";

const OUT = resolve(__dirname, "../target/shots");

test("shots", async ({ page }) => {
  test.setTimeout(5 * 60_000);
  rmSync(OUT, { recursive: true, force: true });
  for (const scheme of SCHEMES) {
    for (const width of WIDTHS) {
      await page.setViewportSize({ width, height: 800 });
      await openGallery(page, scheme);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: join(OUT, `${scheme}-${width}.png`), fullPage: true });
    }
    await page.setViewportSize({ width: 360, height: 640 });
    await openGallery(page, scheme);
    const menu = page.getByTestId("long-menu");
    await menu.locator("summary").click();
    await page.screenshot({ path: join(OUT, `${scheme}-menu.png`) });
  }
  console.log(`screenshots in ${OUT}`);
});
