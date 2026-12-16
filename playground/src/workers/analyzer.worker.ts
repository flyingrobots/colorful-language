import { instantiate, ColorfulWasmError } from '../../../crates/colorful-wasm/js/colorful-wasm.mjs';

let instancePromise: ReturnType<typeof instantiate> | null = null;
let cachedVersion: string | null = null;

function getInstance(wasmUrl: string) {
  if (!instancePromise) {
    instancePromise = instantiate(fetch(wasmUrl))
      .then((mod) => {
        cachedVersion = mod.version().trim();
        return mod;
      })
      .catch((err) => {
        instancePromise = null;
        throw err;
      });
  }
  return instancePromise;
}

self.addEventListener('message', async (event: MessageEvent<{ id: number; text: string; wasmUrl: string }>) => {
  const { id, text, wasmUrl } = event.data;
  try {
    const mod = await getInstance(wasmUrl);
    const t0 = performance.now();
    const rawJson = mod.ir(text);
    const syntacticSpans = typeof mod.syntacticRoles === 'function' ? mod.syntacticRoles(text) : [];
    const elapsedMs = performance.now() - t0;
    const analysis = JSON.parse(rawJson);
    self.postMessage({
      id,
      ok: true,
      analysis,
      syntacticSpans,
      rawJson,
      version: cachedVersion,
      elapsedMs,
    });
  } catch (err) {
    const code = err instanceof ColorfulWasmError ? err.code : 'E_WORKER';
    const message = err instanceof Error ? err.message : String(err);
    // Reset instance promise if the module trapped so a subsequent request can re-instantiate cleanly.
    if (code === 'E_TRAPPED') {
      instancePromise = null;
    }
    self.postMessage({
      id,
      ok: false,
      code,
      message,
    });
  }
});
