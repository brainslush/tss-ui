// What the checks and the screenshots share.
import { type Page, expect } from "@playwright/test";

export const WIDTHS = [320, 360, 768, 1280];
export const SCHEMES = ["a", "b", "c"] as const;
export type Scheme = (typeof SCHEMES)[number];

/** Opens the gallery in `scheme` and waits until it is drawn. */
export async function openGallery(page: Page, scheme: Scheme = "a") {
  await page.goto(`/?scheme=${scheme}`);
  await expect(page.locator("html")).toHaveClass(`scheme-${scheme}`);
  await expect(page.locator("#row-list")).toBeVisible();
}
