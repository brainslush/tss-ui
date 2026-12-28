// A page from the server that WebAssembly takes over: nothing a person did before is lost.
import { type Page, expect, test } from "@playwright/test";

test.use({ viewport: { width: 320, height: 568 } });

/** Opens the page and holds its WebAssembly back; the returned function lets it run. */
async function openHeldBack(page: Page): Promise<() => Promise<void>> {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route("**/*.wasm", async (route) => {
    await held;
    await route.continue();
  });
  await page.goto("/hydrated.html", { waitUntil: "commit" });
  await expect(page.locator("#end")).toBeAttached();
  return async () => {
    release();
    await expect(page.locator("html")).toHaveAttribute("data-ready");
    // The effects of the components run right after.
    await page.waitForTimeout(100);
  };
}

test("the script takes the page over without a complaint", async ({ page }) => {
  const complaints: string[] = [];
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type())) complaints.push(message.text());
  });
  page.on("pageerror", (error) => complaints.push(String(error)));
  await (await openHeldBack(page))();
  expect(complaints).toEqual([]);
  await expect(page.locator("#lines")).toHaveValue("a < b");
});

test("a tick made before the script runs stays", async ({ page }) => {
  const takeOver = await openHeldBack(page);
  const box = page.locator("input[name=sure]");
  await box.click();
  await takeOver();
  await expect(box).toBeChecked();
});

test("a menu opened before the script runs is fitted then", async ({ page }) => {
  const takeOver = await openHeldBack(page);
  const menu = page.getByTestId("menu");
  await menu.evaluate((el) => {
    Object.assign(el.style, { position: "fixed", top: "400px", left: "0" });
  });
  await menu.locator("summary").click();
  await takeOver();
  const box = (await menu.locator(".menu-list").boundingBox())!;
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.y + box.height).toBeLessThanOrEqual(568);
});

test("a dropdown with a start value and no callback can be changed in a form", async ({ page }) => {
  await (await openHeldBack(page))();
  const pick = page.locator("#pick");
  await expect(pick).toHaveValue("b");
  await pick.selectOption("a");
  await expect(pick).toHaveValue("a");
});

test("options built before their dropdown show its state, with and without a script", async ({
  page,
}) => {
  const takeOver = await openHeldBack(page);
  const speed = page.locator("#speed");
  await expect(speed).toHaveValue("b");
  await takeOver();
  await expect(speed).toHaveValue("b");
  await speed.selectOption("a");
  await expect(speed).toHaveValue("a");
});
