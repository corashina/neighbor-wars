// Temporary: finds out what makes WebKit's driver refuse to make mipmaps. Goes before the merge.
import { test } from "@playwright/test";
import { startFight } from "./fixtures.js";

for (const name of ["plain 1", "spare 1", "plain 2", "spare 2", "plain 3", "spare 3", "plain 4", "spare 4", "spare 5", "spare 6"]) {
  test(`mipmaps: ${name}`, async ({ page }) => {
    test.setTimeout(60_000);
    page.on("console", (message) => console.log(`[${name}] ${message.text().slice(0, 230)}`));
    await page.addInitScript((spare) => {
      const gl = WebGL2RenderingContext.prototype;
      const make = gl.generateMipmap;
      const put = gl.texSubImage3D;
      const spares = {};
      // Makes the driver bind the texture for real, whatever happened to its state.
      const bind = (on, target) => {
        if (!spare || target === on.TEXTURE_2D) return;
        const flat = target === on.TEXTURE_2D_ARRAY;
        const now = on.getParameter(flat ? on.TEXTURE_BINDING_2D_ARRAY : on.TEXTURE_BINDING_3D);
        const fresh = !spares[target];
        spares[target] ??= on.createTexture();
        on.bindTexture(target, spares[target]);
        if (fresh) on.texStorage3D(target, 1, on.RGBA8, 1, 1, 1);
        put.call(on, target, 0, 0, 0, 0, 1, 1, 1, on.RGBA, on.UNSIGNED_BYTE, new Uint8Array(4));
        on.bindTexture(target, now);
      };
      gl.texSubImage3D = function (...values) {
        bind(this, values[0]);
        put.apply(this, values);
      };
      gl.generateMipmap = function (target) {
        const at = Math.round(performance.now());
        bind(this, target);
        make.call(this, target);
        const error = this.getError();
        const said = `mipmap ${target} at ${at} error ${error}`;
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
        const layers = flat ? [0, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18] : [0, 20, 40, 60, 63];
        const size = flat ? 256 : 32;
        console.log(`${said} whole ${layers.map((l) => sum(0, l, size)).join(" ")}`);
        console.log(`${said} half ${layers.map((l) => sum(1, flat ? l : l >> 1, size / 2)).join(" ")}`);
      };
    }, name.startsWith("spare"));
    await startFight(page);
    await page.waitForFunction(() => window.gameState().drawn);
  });
}
