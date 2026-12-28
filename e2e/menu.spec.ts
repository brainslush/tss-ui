// A menu never leaves the screen, however long it is and wherever its button stands.
import { type Locator, type Page, expect, test } from "@playwright/test";
import { openGallery } from "./gallery";

const PHONE = { width: 320, height: 568 };

test.use({ viewport: PHONE });

const menu = (page: Page) => page.getByTestId("long-menu");
const button = (menu: Locator) => menu.locator("summary");
const list = (menu: Locator) => menu.locator(".menu-list");

/** Scrolls the page until the button of the menu stands `top` px under the top of the screen. */
const standAt = (menu: Locator, top: number) =>
  button(menu).evaluate((el, top) => {
    window.scrollTo(0, window.scrollY + el.getBoundingClientRect().top - top);
  }, top);

/** Keeps the menu at the top of the screen, as in a bar that stays there. */
const pinToTop = (menu: Locator) =>
  menu.evaluate((el) => {
    Object.assign(el.parentElement!.style, { position: "fixed", top: "0", left: "0" });
  });

const expectOnScreen = async (page: Page, list: Locator) => {
  const { width, height } = page.viewportSize()!;
  await expect(async () => {
    const box = (await list.boundingBox())!;
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(width);
    expect(box.y + box.height).toBeLessThanOrEqual(height);
    expect(box.height).toBeGreaterThan(80);
  }).toPass({ timeout: 2000 });
};

for (const [place, top] of [["top", 0], ["middle", 270], ["bottom", 530], ["bar", null]] as const) {
  test(`every entry can be reached with the button at the ${place}`, async ({ page }) => {
    await openGallery(page);
    if (top === null) await pinToTop(menu(page));
    else await standAt(menu(page), top);
    await button(menu(page)).click();
    await expectOnScreen(page, list(menu(page)));

    // Far more turns of the wheel than the list needs: the page behind it stays.
    const scrolled = await page.evaluate(() => window.scrollY);
    await list(menu(page)).hover();
    for (let i = 0; i < 12; i++) {
      await page.mouse.wheel(0, 400);
      await page.waitForTimeout(40);
    }
    expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);

    const last = page.getByTestId("entry-40");
    // Not 1: the positions are fractions of a pixel.
    await expect(last).toBeInViewport({ ratio: 0.99 });
    await last.click();
    await expect(page.getByTestId("picked")).toHaveText("40");
    await expect(menu(page)).not.toHaveAttribute("open");
    await expect(button(menu(page))).toBeFocused();
  });
}

test("a bar over the bottom of the screen covers no entry", async ({ page }) => {
  await openGallery(page);
  await page.evaluate(() => {
    document.documentElement.style.setProperty("--covered-bottom", "3.25rem");
    const bar = document.createElement("div");
    bar.id = "bar";
    bar.style.cssText = "position:fixed;bottom:0;left:0;right:0;height:3.25rem;z-index:9";
    document.body.append(bar);
  });
  for (const top of [100, 400]) {
    await standAt(menu(page), top);
    await button(menu(page)).click();
    await expectOnScreen(page, list(menu(page)));
    const box = (await list(menu(page)).boundingBox())!;
    const bar = (await page.locator("#bar").boundingBox())!;
    expect(box.y + box.height).toBeLessThanOrEqual(bar.y);
    await page.getByTestId("entry-40").click({ timeout: 2000 });
    await expect(page.getByTestId("picked")).toHaveText("40");
    await page.getByTestId("picked").evaluate((el) => el.scrollIntoView());
  }
});

test("an open list still fits after the screen turns", async ({ page }) => {
  await openGallery(page);
  // In a bar: elsewhere the turned page may move the button itself off the screen.
  await pinToTop(menu(page));
  await button(menu(page)).click();
  await expectOnScreen(page, list(menu(page)));
  await page.setViewportSize({ width: PHONE.height, height: PHONE.width });
  await expectOnScreen(page, list(menu(page)));
});

test("a list at the right edge stays on the screen", async ({ page }) => {
  await openGallery(page);
  await menu(page).evaluate((el) => {
    Object.assign(el.style, { position: "fixed", top: "10px", right: "0" });
  });
  await list(menu(page)).evaluate((el) => (el.style.width = "250px"));
  await button(menu(page)).click();
  await expectOnScreen(page, list(menu(page)));
});

test("Escape closes the menu and leaves the focus on its button", async ({ page }) => {
  await openGallery(page);
  await button(menu(page)).click();
  await page.getByTestId("entry-1").focus();
  await page.keyboard.press("Escape");
  await expect(menu(page)).not.toHaveAttribute("open");
  await expect(button(menu(page))).toBeFocused();
});

test("a click outside closes the menu, and so does opening another one", async ({ page }) => {
  await openGallery(page);
  const other = page.getByTestId("short-menu");
  await button(menu(page)).click();
  await page.locator("h1").first().click();
  await expect(menu(page)).not.toHaveAttribute("open");
  await button(menu(page)).press("Enter");
  await expect(menu(page)).toHaveAttribute("open");
  await button(other).press("Enter");
  await expect(other).toHaveAttribute("open");
  await expect(menu(page)).not.toHaveAttribute("open");
  await other.getByText("Testserver").click();
  await expect(other).not.toHaveAttribute("open");
});

test("Tab goes through every entry", async ({ page }) => {
  await openGallery(page);
  await button(menu(page)).press("Enter");
  for (let n = 1; n <= 40; n++) await page.keyboard.press("Tab");
  await expect(page.getByTestId("entry-40")).toBeFocused();
  await expect(page.getByTestId("entry-40")).toBeInViewport();
});

test.describe("without a script", () => {
  test.use({ javaScriptEnabled: false });

  test("the menu opens and every entry can be reached", async ({ page }) => {
    await page.goto("/static.html");
    const menu = page.getByTestId("menu");
    await button(menu).click();
    await expectOnScreen(page, list(menu));
    expect((await list(menu).boundingBox())!.height).toBeLessThanOrEqual(PHONE.height / 2 + 1);
    await menu.getByText("Entry 40").click();
    await expect(page).toHaveURL(/#end$/);
  });
});
