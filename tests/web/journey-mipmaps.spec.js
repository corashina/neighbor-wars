// Temporary: finds out what makes WebKit's driver refuse to make mipmaps. Goes before the merge.
import { test } from "@playwright/test";
import { startFight } from "./fixtures.js";

for (const name of ["plain 1", "no pictures 1", "plain 2", "no pictures 2", "plain 3", "no pictures 3", "plain 4", "no pictures 4"]) {
  test(`mipmaps: ${name}`, async ({ page }) => {
    test.setTimeout(60_000);
    page.on("console", (message) => console.log(`[${name}] ${message.text().slice(0, 230)}`));
    await page.addInitScript(() => {
      const gl = WebGL2RenderingContext.prototype;
      const make = gl.generateMipmap;
      const put = gl.texSubImage3D;
      let parts = 0;
      gl.texSubImage3D = function (...values) {
        put.apply(this, values);
        if (values[0] === this.TEXTURE_3D) {
          parts += 1;
          const error = this.getError();
          if (error) console.log(`mipmap part ${parts} error ${error}`);
        }
      };
      gl.generateMipmap = function (target) {
        const start = Math.round(performance.now());
        make.call(this, target);
        const error = this.getError();
        const unit = this.getParameter(this.ACTIVE_TEXTURE) - 33984;
        console.log(`mipmap ${target} unit ${unit} at ${start} parts ${parts} error ${error}`);
        if (!error) return;
        const texture = this.getParameter(this.TEXTURE_BINDING_3D);
        const sum = () => {
          const before = this.getParameter(this.FRAMEBUFFER_BINDING);
          const frame = this.createFramebuffer();
          this.bindFramebuffer(this.FRAMEBUFFER, frame);
          this.framebufferTextureLayer(this.FRAMEBUFFER, this.COLOR_ATTACHMENT0, texture, 0, 5);
          const status = this.checkFramebufferStatus(this.FRAMEBUFFER);
          const texels = new Uint8Array(4 * 32 * 32);
          this.readPixels(0, 0, 32, 32, this.RGBA, this.UNSIGNED_BYTE, texels);
          this.bindFramebuffer(this.FRAMEBUFFER, before);
          return `status ${status} sum ${texels.reduce((a, b) => a + b, 0)} error ${this.getError()}`;
        };
        console.log(`mipmap again: ${sum()}`);
        make.call(this, target);
        console.log(`mipmap again: second try error ${this.getError()}`);
        this.activeTexture(this.TEXTURE0 + 15);
        this.bindTexture(target, texture);
        make.call(this, target);
        console.log(`mipmap again: other unit error ${this.getError()}`);
        this.bindTexture(target, null);
        this.activeTexture(this.TEXTURE0 + unit);
        const other = this.createTexture();
        this.bindTexture(target, other);
        this.texStorage3D(target, 2, this.RG8, 2, 2, 2);
        make.call(this, target);
        console.log(`mipmap again: new texture error ${this.getError()}`);
        this.bindTexture(target, texture);
        make.call(this, target);
        console.log(`mipmap again: bound again error ${this.getError()}`);
        console.log(`mipmap again: ${this.getParameter(this.VERSION)} ${this.getExtension("WEBGL_debug_renderer_info") && this.getParameter(37446)}`);
      };
    });
    if (name.startsWith("no")) {
      await page.route(/\.avif/, (route) => route.abort());
    }
    await startFight(page);
    await page.waitForFunction(() => window.gameState().drawn);
  });
}
