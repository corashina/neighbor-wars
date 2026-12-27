// Temporary: finds out what makes WebKit's driver refuse to make mipmaps. Goes before the merge.
import { test } from "@playwright/test";
import { state } from "./fixtures.js";

const variants = {
  plain: async () => {},
  "no filters": async (page) => {
    await page.addInitScript(() => {
      addEventListener("DOMContentLoaded", () => {
        const style = document.createElement("style");
        style.textContent = ".wars-ui *, .wars-ui { filter: none !important; }";
        document.head.append(style);
      });
    });
  },
  "no boards": async (page) => {
    await page.addInitScript(() => {
      addEventListener("DOMContentLoaded", () => {
        const style = document.createElement("style");
        style.textContent = ".wars-ui * { border-image: none !important; }";
        document.head.append(style);
      });
    });
  },
  "no scenes": (page) => page.route(/scenes|houses|ruins/, (route) => route.abort()),
  "no pictures": (page) => page.route(/\.avif/, (route) => route.abort()),
  "stays in the first menu": async () => {},
};

for (const [name, prepare] of Object.entries(variants)) {
  test(`mipmaps: ${name}`, async ({ page }) => {
    test.setTimeout(60_000);
    page.on("console", (message) => console.log(`[${name}] ${message.text().slice(0, 170)}`));
    await page.addInitScript(() => {
      Element.prototype.requestPointerLock = () => {};
      const gl = WebGL2RenderingContext.prototype;
      const make = gl.generateMipmap;
      gl.generateMipmap = function (target) {
        const start = performance.now();
        make.call(this, target);
        const unit = this.getParameter(this.ACTIVE_TEXTURE) - 33984;
        const menu = document.querySelector("h1")?.textContent;
        const size = [this.drawingBufferWidth, this.drawingBufferHeight];
        console.log(`mipmap ${target} unit ${unit} at ${Math.round(start)} error ${this.getError()} in ${menu} ${size}`);
      };
    });
    await prepare(page);
    await page.goto("./");
    const press = (button) => page.locator(".layer:not(.behind)").getByRole("button", { name: button }).first();
    await press("Pick a house").waitFor();
    if (name !== "stays in the first menu") {
      await press("Pick a house").press("Enter");
      await press("Get ready").click();
      await press("Start the fight").click();
      await page.waitForFunction(() => window.gameState().drawn);
      await page.keyboard.press("Escape");
      await press("Leave this fight").click();
      await press("Leave this fight").click();
    }
    await page.waitForTimeout(8000);
    console.log(`[${name}] ${JSON.stringify(await state(page)).slice(0, 60)}`);
  });
}
