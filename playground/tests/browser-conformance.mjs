import assert from 'node:assert/strict';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, extname, join, resolve, sep } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { chromium } from 'playwright-core';

const here = dirname(fileURLToPath(import.meta.url));
const playgroundDir = resolve(here, '..');
const distDir = join(playgroundDir, 'dist');
const BASE_PATH = '/colorful-language/';

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
};

function findBrowserExecutable() {
  const candidates = [
    process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH,
    process.env.CHROMIUM_PATH,
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Chromium.app/Contents/MacOS/Chromium',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
    '/usr/bin/google-chrome',
  ].filter(Boolean);

  return candidates.find((p) => existsSync(p));
}

function startStaticServer() {
  return new Promise((resolvePromise, rejectPromise) => {
    const server = createServer((req, res) => {
      const reqPath = (req.url || '/').split('?')[0];
      if (!reqPath.startsWith(BASE_PATH)) {
        res.writeHead(404);
        res.end('Not under /colorful-language/');
        return;
      }
      const rel = reqPath.slice(BASE_PATH.length) || 'index.html';
      const safePath = resolve(distDir, rel);
      if (safePath !== distDir && !safePath.startsWith(`${distDir}${sep}`)) {
        res.writeHead(403);
        res.end('Forbidden');
        return;
      }
      if (!existsSync(safePath) || !statSync(safePath).isFile()) {
        res.writeHead(404);
        res.end('Not Found');
        return;
      }
      const ext = extname(safePath);
      res.writeHead(200, { 'Content-Type': MIME_TYPES[ext] || 'application/octet-stream' });
      res.end(readFileSync(safePath));
    });
    server.on('error', rejectPromise);
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolvePromise({ server, url: `http://127.0.0.1:${addr.port}${BASE_PATH}` });
    });
  });
}

let server;
let baseUrl;
let browser;

before(async () => {
  assert.ok(existsSync(join(distDir, 'index.html')), 'playground/dist/index.html must exist; run npm run build first');
  assert.ok(existsSync(join(distDir, 'colorful_wasm.wasm')), 'playground/dist/colorful_wasm.wasm must exist');

  const started = await startStaticServer();
  server = started.server;
  baseUrl = started.url;

  const executablePath = findBrowserExecutable();
  browser = await chromium.launch({
    headless: true,
    ...(executablePath ? { executablePath } : {}),
    args: ['--no-sandbox'],
  });
});

after(async () => {
  if (browser) await browser.close();
  if (server) await new Promise((r) => server.close(r));
});

test('DIST-11d: headless browser conformance (load, edit, Unicode, keyboard, accessible text, oversized, offline)', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();

  const pageErrors = [];
  const externalRequests = [];
  page.on('pageerror', (err) => pageErrors.push(err.message));
  page.on('request', (req) => {
    const url = req.url();
    if (!url.startsWith('http://127.0.0.1:') && !url.startsWith('data:') && !url.startsWith('blob:')) {
      externalRequests.push(url);
    }
  });

  // 1. Initial load & WASM initialization
  await page.goto(baseUrl, { waitUntil: 'networkidle' });
  const highlightRegion = page.locator('[aria-label="Grammatically highlighted prose"]');
  await highlightRegion.locator('button').first().waitFor({ state: 'visible', timeout: 10_000 });
  const initialTokens = await highlightRegion.locator('button').allTextContents();
  assert.ok(initialTokens.length >= 10, `expected initial example tokens, got ${initialTokens.length}`);

  // 2. Edit & Unicode / emoji / CJK / RTL highlighting
  const editor = page.locator('#prose-editor');
  await editor.fill('Café 🚀 漢字 مرحبا.');
  await page.waitForFunction(
    () => {
      const region = document.querySelector('[aria-label="Grammatically highlighted prose"]');
      return region && region.textContent && region.textContent.includes('Café') && region.textContent.includes('مرحبا');
    },
    null,
    { timeout: 10_000 },
  );
  const unicodeTokens = (await highlightRegion.locator('button').allTextContents()).map((s) => s.trim());
  assert.ok(unicodeTokens.includes('Café'));
  assert.ok(unicodeTokens.includes('🚀'));
  assert.ok(unicodeTokens.includes('漢字'));
  assert.ok(unicodeTokens.includes('مرحبا'));

  // 3. Interactive token inspection & keyboard navigation
  const firstTokenBtn = highlightRegion.locator('button').first();
  await firstTokenBtn.click();
  const inspector = page.locator('[aria-live="polite"]');
  await inspector.waitFor({ state: 'visible' });
  assert.match(await inspector.textContent(), /Word #0/);
  await firstTokenBtn.press('ArrowRight');
  assert.match(await inspector.textContent(), /Word #1/);
  await firstTokenBtn.press('l');
  assert.match(await inspector.textContent(), /Word #2/);

  // 4. Accessible text-equivalent output
  await page.getByRole('tab', { name: /Text Equivalent/i }).click();
  const tableText = await page.locator('table').textContent();
  assert.match(tableText || '', /Café/);
  assert.match(tableText || '', /WORD/);

  // 5. Oversized input typed failure (E_OVERSIZED) with no partial output, then recovery
  await page.getByRole('tab', { name: /Highlighted/i }).click();
  await editor.fill('a'.repeat(200_001));
  const alert = page.getByRole('alert');
  await alert.waitFor({ state: 'visible', timeout: 10_000 });
  assert.match(await alert.textContent(), /E_OVERSIZED/);
  assert.equal(await highlightRegion.locator('button').count(), 0, 'oversized input must leave zero partial token buttons');

  await editor.fill('Dogs love Paris.');
  await alert.waitFor({ state: 'hidden', timeout: 10_000 });
  await page.waitForFunction(
    () => {
      const region = document.querySelector('[aria-label="Grammatically highlighted prose"]');
      return region && region.textContent && region.textContent.includes('Paris');
    },
    null,
    { timeout: 10_000 },
  );

  // 6. Offline operation after initialization
  await context.setOffline(true);
  await editor.fill('Offline prose works locally.');
  await page.waitForFunction(
    () => {
      const region = document.querySelector('[aria-label="Grammatically highlighted prose"]');
      return region && region.textContent && region.textContent.includes('Offline') && region.textContent.includes('locally');
    },
    null,
    { timeout: 10_000 },
  );

  // 7. Theme switching (Dark / Light)
  await page.getByRole('button', { name: 'Dark' }).click();
  assert.equal(await page.evaluate(() => document.documentElement.classList.contains('dark')), true);
  await page.getByRole('button', { name: 'Light' }).click();
  assert.equal(await page.evaluate(() => document.documentElement.classList.contains('dark')), false);

  assert.deepEqual(pageErrors, [], `unexpected page errors: ${pageErrors.join('; ')}`);
  assert.deepEqual(externalRequests, [], `unexpected external network requests: ${externalRequests.join(', ')}`);

  await context.close();
});

test('DIST-11d: stale-result suppression in browser Web Worker never overwrites newer edit', async () => {
  const context = await browser.newContext();
  await context.addInitScript(() => {
    const NativeWorker = window.Worker;
    window.Worker = class DelayedStaleWorker extends NativeWorker {
      constructor(url, options) {
        super(url, options);
        this.staleIds = new Set();
        const originalPostMessage = this.postMessage.bind(this);
        this.postMessage = (data, ...rest) => {
          if (data && typeof data.text === 'string' && data.text.includes('STALE_MARKER_PROSE')) {
            this.staleIds.add(data.id);
          }
          return originalPostMessage(data, ...rest);
        };
      }
      addEventListener(type, listener, options) {
        if (type !== 'message') {
          return super.addEventListener(type, listener, options);
        }
        const wrapped = (event) => {
          if (event.data && this.staleIds.has(event.data.id)) {
            setTimeout(() => listener(event), 250);
            return;
          }
          listener(event);
        };
        return super.addEventListener(type, wrapped, options);
      }
    };
  });

  const page = await context.newPage();
  await page.goto(baseUrl, { waitUntil: 'networkidle' });
  const highlightRegion = page.locator('[aria-label="Grammatically highlighted prose"]');
  await highlightRegion.locator('button').first().waitFor({ state: 'visible', timeout: 10_000 });

  const editor = page.locator('#prose-editor');
  await editor.fill('STALE_MARKER_PROSE sentence.');
  // Wait past the 40ms debounce so the stale request is in-flight, then supersede it.
  await page.waitForTimeout(80);
  await editor.fill('Fresh final text.');

  await page.waitForFunction(
    () => {
      const region = document.querySelector('[aria-label="Grammatically highlighted prose"]');
      return region && region.textContent && region.textContent.includes('Fresh');
    },
    null,
    { timeout: 10_000 },
  );

  // Wait past the 250ms delayed stale response and confirm it did not overwrite the newer text.
  await page.waitForTimeout(320);
  const finalText = await highlightRegion.textContent();
  assert.match(finalText || '', /Fresh/);
  assert.doesNotMatch(finalText || '', /STALE_MARKER_PROSE/);

  await context.close();
});

test('REL-21e: the install dialog targets the loaded engine release', async () => {
  const page = await browser.newPage();
  try {
    const { instantiate } = await import('../../crates/colorful-wasm/js/colorful-wasm.mjs');
    const engine = await instantiate(readFileSync(join(distDir, 'colorful_wasm.wasm')));
    const version = engine.version().trim().split(' ')[1];
    assert.match(version, /^\d+\.\d+\.\d+$/);
    await page.goto(baseUrl, { waitUntil: 'networkidle' });
    await page.locator('[aria-label="Grammatically highlighted prose"] button').first().waitFor({ timeout: 10000 });
    await page.locator('header button[aria-haspopup="dialog"]').click({ timeout: 4000 });
    const dialog = page.getByRole('dialog');
    const [installer, cargo] = await dialog.locator('pre').allTextContents();
    assert.ok(installer.includes(`/v${version}/scripts/install.sh`), installer);
    assert.ok(installer.includes(`--version ${version}`), installer);
    assert.ok(cargo.includes(`colorful-cli@${version} colorful-lsp@${version}`), cargo);
    const release = dialog.locator('a[href*="/releases"]');
    assert.equal(await release.getAttribute('href'), `https://github.com/flyingrobots/colorful-language/releases/tag/v${version}`);
  } finally {
    await page.close();
  }
});

test('POS-11a: hover exposes quoted verbs and numeric roles from the worker', async () => {
  const page = await browser.newPage();
  try {
    const fixture = readFileSync(join(playgroundDir, '../crates/colorful-lexicon/fixtures/quoted-mention-vs-utterance.txt'), 'utf8');
    await page.goto(baseUrl, { waitUntil: 'networkidle' });
    const editor = page.locator('#prose-editor');
    const region = page.locator('[aria-label="Grammatically highlighted prose"]');
    const hover = async (surface, expectedRole) => {
      const token = region.locator('button').filter({ hasText: new RegExp('^' + surface + '$') });
      await token.hover({ timeout: 8000 });
      const details = page.locator('dl').filter({ has: page.getByText('Syntactic Span', { exact: true }) });
      await details.getByText(expectedRole, { exact: true }).waitFor({ timeout: 4000 });
      const content = await details.innerText();
      // The first popover can cover the next token until the pointer leaves.
      await page.mouse.move(0, 0);
      await details.waitFor({ state: 'hidden', timeout: 4000 });
      return content;
    };
    const checkEquivalent = async (examples) => {
      for (const [surface, roles] of examples) {
        const button = region.locator('button').filter({ hasText: new RegExp('^' + surface + '$') });
        assert.ok((await button.getAttribute('aria-label')).includes(roles), surface);
      }
      await page.getByRole('tab', { name: /Text Equivalent/i }).click();
      for (const [surface, roles, kind] of examples) {
        const row = page.getByRole('row').filter({ has: page.getByRole('cell', { name: surface, exact: true }) });
        const text = await row.innerText({ timeout: 4000 });
        assert.ok(text.includes(roles), surface);
        assert.match(text, kind);
      }
      await page.getByRole('tab', { name: /Highlighted/i }).click();
    };
    await editor.fill(fixture);
    assert.match(await hover('Signalled', 'Subject · Mention'), /verb/i);
    assert.match(await hover('Run', 'Utterance'), /verb/i);
    await checkEquivalent([['Signalled', 'Subject · Mention', /verb/i], ['Run', 'Utterance', /verb/i]]);
    for (const [head, unit, roles] of [
      ['', '', 'Utterance'],
      ['word ', '', 'Utterance · Mention'],
      ['', ' letters', 'Utterance · Mention'],
      ['word ', ' letters', 'Utterance · Mention'],
    ]) {
      const text = `She said, “The ${head}‘runs’ has four${unit}.”`;
      await editor.fill(text);
      // The target word survives each edit. Wait for the complete new sentence.
      await region.filter({ hasText: text }).waitFor({ timeout: 8000 });
      await hover('runs', roles);
      if (unit) await hover('letters', 'Utterance');
    }
    await editor.fill('“42” is a numeral.');
    assert.match(await hover('42', 'Subject · Mention'), /number/i);
    await checkEquivalent([['42', 'Subject · Mention', /number/i]]);
  } finally {
    await page.close();
  }
});
