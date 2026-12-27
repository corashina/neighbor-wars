// Temporary: checks the fix of lost textures in WebKit. Goes before the merge.
import { test } from "@playwright/test";
import { startFight } from "./fixtures.js";

for (let round = 1; round <= 8; round += 1) {
  test(`mipmaps: ${round}`, async ({ page }) => {
    test.setTimeout(60_000);
    page.on("console", (message) => console.log(`[${round}] ${message.text().slice(0, 230)}`));
    await page.addInitScript(() => {
      const gl = WebGL2RenderingContext.prototype;
      const make = gl.generateMipmap;
      gl.generateMipmap = function (target) {
        make.call(this, target);
        const error = this.getError();
        if (target === this.TEXTURE_2D) return;
        const flat = target === this.TEXTURE_2D_ARRAY;
        const texture = this.getParameter(flat ? this.TEXTURE_BINDING_2D_ARRAY : this.TEXTURE_BINDING_3D);
        const sum = (level, layer, size) => {
          const before = this.getParameter(this.FRAMEBUFFER_BINDING);
          const frame = this.createFramebuffer();
          this.bindFramebuffer(this.FRAMEBUFFER, frame);
          this.framebufferTextureLayer(this.FRAMEBUFFER, this.COLOR_ATTACHMENT0, texture, level, layer);
          const texels = new Uint8Array(4 * size * size);
          this.readPixels(0, 0, size, size, this.RGBA, this.UNSIGNED_BYTE, texels);
          this.bindFramebuffer(this.FRAMEBUFFER, before);
          return texels.reduce((a, b) => a + b, 0);
        };
        const layers = flat ? [0, 1, 2, 3, 4, 5, 6, 7] : [0, 20, 40, 60, 63];
        const size = flat ? 256 : 32;
        console.log(`mipmap ${target} error ${error} whole ${layers.map((l) => sum(0, l, size)).join(" ")}`);
        console.log(`mipmap ${target} half ${layers.map((l) => sum(1, flat ? l : l >> 1, size / 2)).join(" ")}`);
      };
    });
    await startFight(page);
    await page.waitForFunction(() => window.gameState().drawn);
    if (round < 3) {
      await page.waitForTimeout(3000);
      const picture = await page.screenshot({ type: "jpeg", quality: 60 });
      console.log(`picture ${round} ${test.info().project.name} ${picture.toString("base64")}`);
    }
  });
}
