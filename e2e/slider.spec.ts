// The slider shows the state of the page and tells what a person does.
import { type Page, expect, test } from "@playwright/test";
import { openGallery } from "./gallery";

test.beforeEach(async ({ page }) => openGallery(page));

/** The place on the screen of a share of the slider's scale. */
async function place(page: Page, testid: string, share: number) {
  const slider = page.getByTestId(testid);
  await slider.scrollIntoViewIfNeeded();
  const box = (await slider.boundingBox())!;
  return { x: box.x + 12 + (box.width - 24) * share, y: box.y + box.height / 2 };
}

const number = async (page: Page, testid: string) => Number(await page.getByTestId(testid).textContent());

test("moving tells every step and letting go once", async ({ page }) => {
  const [from, to] = [await place(page, "time", 0.25), await place(page, "time", 0.75)];
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps: 8 });
  expect(await number(page, "time-inputs")).toBeGreaterThan(1);
  expect(await number(page, "time-changes")).toBe(0);
  await page.mouse.up();
  await expect(page.getByTestId("time-changes")).toHaveText("1");
  expect(Math.abs((await number(page, "time-value")) - 750)).toBeLessThan(10);
  await expect(page.getByTestId("time")).toHaveAttribute("aria-valuetext", / of 1000$/);
});

test("a refused move jumps back", async ({ page }) => {
  const to = await place(page, "time-refuses", 0.9);
  await page.mouse.click(to.x, to.y);
  await expect(page.getByTestId("time-refused")).toHaveText("1");
  await expect(page.getByTestId("time-refuses")).toHaveValue("5");
});

test("a disabled slider tells nothing", async ({ page }) => {
  const to = await place(page, "time-disabled", 0.9);
  await page.mouse.click(to.x, to.y);
  await page.keyboard.press("ArrowRight");
  await expect(page.getByTestId("time-refused")).toHaveText("0");
  await expect(page.getByTestId("time-disabled")).toHaveValue("5");
});

test("a mark stands where a click gives its value", async ({ page }) => {
  // The thumb goes under the finger, so the middle of a mark has to give the mark's value.
  const marks = page.locator(".slider-marks").first().locator("i");
  for (const [index, value] of [[0, 0], [1, 500], [3, 1000]]) {
    await page.getByTestId("time").scrollIntoViewIfNeeded();
    const box = (await marks.nth(index).boundingBox())!;
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    expect(Math.abs((await number(page, "time-value")) - value), `mark ${index}`).toBeLessThanOrEqual(3);
  }
});

test("a slider without length stands at its start", async ({ page }) => {
  await expect(page.getByTestId("time-short")).toHaveValue("3");
});

test("letting go is told also where the move began, and off the slider", async ({ page }) => {
  // The browser itself tells nothing here: to it, nothing has changed.
  const [from, away] = [await place(page, "time-runs", 0), await place(page, "time-runs", 0.8)];
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(away.x, away.y, { steps: 4 });
  await page.mouse.move(from.x, from.y + 60, { steps: 4 });
  await expect(page.getByTestId("time-let-go")).toHaveText("");
  await page.mouse.up();
  await expect(page.getByTestId("time-let-go")).toHaveText("0");
});

test("letting go tells the person's value, not that of the page", async ({ page }) => {
  const [from, to] = [await place(page, "time-runs", 0.1), await place(page, "time-runs", 0.8)];
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps: 4 });
  // The page changes the value meanwhile, as a clock does.
  await page.getByTestId("time-tick").dispatchEvent("click");
  await expect(page.getByTestId("time-runs")).toHaveValue("1");
  await page.mouse.up();
  await expect(page.getByTestId("time-let-go")).toHaveText(/^(79|80|81)$/);
});

test("the thumb is wide enough for a finger", async ({ page }) => {
  const thumb = await page.locator(".slider").first().evaluate((slider) => {
    const marks = slider.querySelector(".slider-marks")!;
    return slider.getBoundingClientRect().width - marks.getBoundingClientRect().width;
  });
  expect(thumb).toBeGreaterThanOrEqual(24);
});

test("track, thumb and marks show in the high contrast mode", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  const slider = page.locator(".slider").first();
  const [input, marks] = [slider.locator("input"), slider.locator(".slider-marks")];
  const all = await slider.screenshot();
  await marks.evaluate((marks: HTMLElement) => (marks.style.visibility = "hidden"));
  const without = await slider.screenshot();
  expect(without.equals(all), "no marks").toBe(false);
  await input.evaluate((input: HTMLInputElement) => (input.value = "700"));
  const moved = await slider.screenshot();
  expect(moved.equals(without), "no thumb").toBe(false);
  const track = await input.evaluate((input) => getComputedStyle(input).backgroundImage);
  expect(track, "no track").not.toBe("none");
});
