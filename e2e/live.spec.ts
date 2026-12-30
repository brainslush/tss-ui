// The components with a state of the page: they show it, and they report what a person does.
import { type Page, expect, test } from "@playwright/test";
import { openGallery } from "./gallery";

test.beforeEach(async ({ page }) => openGallery(page));

const counts = async (page: Page, presses: number, sent: number) => {
  await expect(page.getByTestId("presses")).toHaveText(String(presses));
  await expect(page.getByTestId("sent")).toHaveText(String(sent));
};

test("a button that acts itself is pressed once and sends no form", async ({ page }) => {
  const play = page.getByTestId("play");
  await expect(play).toHaveAccessibleName("Play");
  await expect(play).toHaveAttribute("aria-pressed", "false");
  await play.click();
  await expect(play).toHaveAccessibleName("Pause");
  await expect(play).toHaveAttribute("aria-pressed", "true");
  await expect(play).toHaveClass("pressed");
  await counts(page, 1, 0);
  await play.click();
  await expect(play).not.toHaveClass("pressed");
  await counts(page, 2, 0);
});

test("a symbol button is large enough to tap and says what it does", async ({ page }) => {
  const play = page.getByTestId("symbol-play");
  const box = await play.boundingBox();
  expect(Math.min(box!.width, box!.height)).toBeGreaterThanOrEqual(24);
  await expect(play).toHaveAccessibleName("Play");
  await play.click();
  await expect(play).toHaveAccessibleName("Pause");
  const more = page.getByTestId("symbol-open");
  await expect(more).toHaveAttribute("aria-expanded", "false");
  await more.click();
  await expect(more).toHaveAttribute("aria-expanded", "true");
  await expect(page.getByTestId("symbol-part")).toBeVisible();
});

// Else holding or quickly tapping one on a phone selects the text around it, or zooms.
test("a button selects no text and does not zoom", async ({ page }) => {
  const styles = (what: string) =>
    page.locator(what).first().evaluate((one) => {
      const { userSelect, touchAction } = getComputedStyle(one);
      return [userSelect, touchAction];
    });
  for (const what of ["button.symbol", "button.fill", "a.button", ".row-action"]) {
    expect(await styles(what), what).toEqual(["none", "manipulation"]);
  }
  expect(await styles("p")).toEqual(["auto", "auto"]);
});

test("Enter in a text field sends the form and presses no button", async ({ page }) => {
  await page.locator("#live-text").press("Enter");
  await counts(page, 0, 1);
});

test("a disabled button does nothing until its state changes", async ({ page }) => {
  const locked = page.getByTestId("locked");
  await expect(locked).toBeDisabled();
  await locked.click({ force: true });
  await counts(page, 0, 0);
  await page.getByTestId("unlock").click();
  await locked.click();
  await counts(page, 1, 0);
});

test("a checkbox reports a tick once, and every box of the state follows", async ({ page }) => {
  const [one, two] = [page.getByTestId("names"), page.getByTestId("names-too")];
  await one.click();
  await expect(page.getByTestId("names-state")).toHaveText("true");
  await expect(page.getByTestId("names-changes")).toHaveText("1");
  await expect(two).toBeChecked();
  await two.click();
  await expect(one).not.toBeChecked();
  await one.click();
  await expect(two).toBeChecked();
});

test("a checkbox stays as it was when the page refuses the change", async ({ page }) => {
  const box = page.getByTestId("refuses");
  await expect(box).toBeChecked();
  await box.click();
  await expect(box).toBeChecked();
  await box.click();
  await expect(box).toBeChecked();
});

test("a dropdown reports a pick once and follows the state", async ({ page }) => {
  const speed = page.locator("#speed");
  await expect(speed).toHaveValue("normal");
  await speed.selectOption("slow");
  await expect(page.getByTestId("speed-state")).toHaveText("slow");
  await expect(page.getByTestId("speed-changes")).toHaveText("1");
  await page.getByTestId("speed-normal").click();
  await expect(speed).toHaveValue("normal");
});

test("a dropdown shows the state when the page refuses or alters a pick", async ({ page }) => {
  const speed = page.locator("#speed");
  await speed.selectOption("fast");
  await expect(page.getByTestId("speed-changes")).toHaveText("1");
  await expect(speed).toHaveValue("normal");
  await speed.selectOption("any");
  await expect(speed).toHaveValue("slow");
  await speed.selectOption("any");
  await expect(speed).toHaveValue("slow");
});

test("a dropdown is empty while no option has the value of the state", async ({ page }) => {
  const speed = page.locator("#speed");
  const more = page.getByTestId("speed-more");
  await page.getByTestId("speed-late").click();
  await expect(speed).toHaveJSProperty("selectedIndex", -1);
  await more.click();
  await expect(speed).toHaveValue("late");
  await more.click();
  await expect(speed.locator("option")).toHaveCount(4);
  await expect(speed).toHaveJSProperty("selectedIndex", -1);
});

test("controls without a state behave as in any form", async ({ page }) => {
  const box = page.locator("input[name=off]");
  await box.click();
  await expect(box).toBeChecked();
  const sort = page.locator("#sort");
  await sort.selectOption("name");
  await expect(sort).toHaveValue("name");
  for (const id of ["checkbox", "select"]) {
    await page.locator(`#${id} form`).evaluate((form: HTMLFormElement) => form.reset());
  }
  await expect(box).not.toBeChecked();
  await expect(sort).toHaveValue("date");
});
