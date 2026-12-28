// The gallery in every scheme, and the page without a script, from phone to desktop width.
import { test } from "@playwright/test";
import { expectSoundLayout } from "./layout-check";
import { SCHEMES, WIDTHS, openGallery } from "./gallery";

for (const width of WIDTHS) {
  for (const scheme of SCHEMES) {
    test(`the gallery in scheme ${scheme} at ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await openGallery(page, scheme);
      await expectSoundLayout(page);
    });
  }

  test(`the page from the server at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto("/static.html");
    await expectSoundLayout(page);
  });
}
