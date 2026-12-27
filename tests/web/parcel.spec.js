import { expect, startFight, test, walkTo } from "./fixtures.js";

test("a player opens a parcel and picks what is in it with a key", async ({ page }) => {
  test.setTimeout(60_000);
  await startFight(page);
  await page.evaluate(() => window.bringParcel(true));
  await expect(page.locator(".advice")).toContainText("A parcel for you");
  await walkTo(page, () => [1.2, 0, 3.4], 1);
  await expect(page.locator(".prompt")).toContainText("Hold to open", { timeout: 20_000 });
  const open = page.locator(".helps");
  await page.keyboard.down("KeyE");
  await expect(open).toBeVisible({ timeout: 20_000 });
  await page.keyboard.up("KeyE");

  // This player has no machine, so the first thing would do nothing.
  await page.keyboard.press("Digit1");
  await expect(page.locator(".advice")).toContainText("no machine");
  await expect(open).toBeVisible();
  await page.keyboard.press("Digit3");
  await expect(open).toBeHidden();
  await expect(page.locator(".home.yours .shelter")).toBeVisible();
});
