import { copyFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { defineConfig, type Plugin } from 'vite';

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, '..');
const wasmTargetPath = resolve(
  repoRoot,
  'target/wasm32-unknown-unknown/release/colorful_wasm.wasm',
);

function colorfulWasmAssetPlugin(): Plugin {
  const basePath = '/colorful-language/';
  return {
    name: 'colorful-wasm-asset',
    configureServer(server) {
      server.middlewares.use(`${basePath}colorful_wasm.wasm`, (_req, res, next) => {
        if (!existsSync(wasmTargetPath)) {
          next();
          return;
        }
        res.setHeader('Content-Type', 'application/wasm');
        res.end(readFileSync(wasmTargetPath));
      });
    },
    writeBundle(options) {
      if (!existsSync(wasmTargetPath)) {
        throw new Error(
          `Missing WASM artifact at ${wasmTargetPath}. Build it first with: cargo build --locked --release -p colorful-wasm --target wasm32-unknown-unknown`,
        );
      }
      const outDir = options.dir ?? resolve(here, 'dist');
      mkdirSync(outDir, { recursive: true });
      copyFileSync(wasmTargetPath, resolve(outDir, 'colorful_wasm.wasm'));
    },
  };
}

export default defineConfig({
  base: '/colorful-language/',
  plugins: [vue(), tailwindcss(), colorfulWasmAssetPlugin()],
  resolve: {
    alias: {
      '@': resolve(here, 'src'),
    },
  },
  worker: {
    format: 'es',
  },
});
