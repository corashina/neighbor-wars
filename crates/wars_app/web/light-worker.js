// Follows the rays of light away from the page, because that would take a third of the work of a fight.
import { initSync, LightPlot } from "./wars_app.js";

let plot;

onmessage = ({ data }) => {
  if (data instanceof WebAssembly.Module) {
    initSync({ module: data });
    return;
  }
  const [number, numbers, cells] = data;
  if (cells) {
    plot?.free();
    plot = new LightPlot(numbers, cells);
    return;
  }
  const texels = plot.look(numbers);
  postMessage([number, texels], [texels.buffer]);
};
