import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const playgroundDir = join(root, 'playground');

test('DIST-11a: Vite config sets GitHub Pages base /colorful-language/ and dist contains wasm', () => {
  const viteConfigPath = join(playgroundDir, 'vite.config.ts');
  assert.ok(existsSync(viteConfigPath), 'playground/vite.config.ts must exist');
  const viteConfig = readFileSync(viteConfigPath, 'utf8');
  assert.match(viteConfig, /base:\s*['"]\/colorful-language\/['"]/);

  const distIndex = join(playgroundDir, 'dist', 'index.html');
  const distWasm = join(playgroundDir, 'dist', 'colorful_wasm.wasm');
  assert.ok(existsSync(distIndex), 'playground/dist/index.html must exist after build');
  assert.ok(existsSync(distWasm), 'playground/dist/colorful_wasm.wasm must exist after build');

  const html = readFileSync(distIndex, 'utf8');
  assert.match(html, /\/colorful-language\/assets\//);
  assert.doesNotMatch(html, /https:\/\/fonts\.googleapis\.com/);
});

test('DIST-11b: AnalysisController suppresses stale results and rejects oversized input without partial output', async () => {
  const { AnalysisController, MAX_INPUT_BYTES } = await import('../src/lib/analysis-controller.mjs');

  let resolveFirst;
  let resolveSecond;
  let calls = 0;

  const client = {
    analyze(text) {
      calls += 1;
      if (calls === 1) {
        return new Promise((r) => { resolveFirst = r; });
      }
      return new Promise((r) => { resolveSecond = r; });
    },
    dispose() {},
  };

  const controller = new AnalysisController(client);
  const p1 = controller.analyze('First stale sentence.');
  const p2 = controller.analyze('Second fresh sentence.');

  resolveSecond({
    contractVersion: 'colorful.syntax/v1',
    source: { unitId: 'stdin', utf8ByteLength: 22, contentHash: 'sha256:fresh' },
    structure: [],
    tokens: [],
    derivation: [],
    diagnostics: [],
  });
  await p2;
  assert.equal(controller.state.analysis?.source?.contentHash, 'sha256:fresh');
  assert.equal(controller.state.analyzedText, 'Second fresh sentence.');

  resolveFirst({
    contractVersion: 'colorful.syntax/v1',
    source: { unitId: 'stdin', utf8ByteLength: 21, contentHash: 'sha256:stale' },
    structure: [],
    tokens: [],
    derivation: [],
    diagnostics: [],
  });
  await p1;
  assert.equal(controller.state.analysis?.source?.contentHash, 'sha256:fresh', 'stale response must not overwrite newer state');
  assert.equal(controller.state.analyzedText, 'Second fresh sentence.');

  const oversized = 'a'.repeat(MAX_INPUT_BYTES + 1);
  await controller.analyze(oversized);
  assert.equal(controller.state.analysis, null, 'oversized input must clear previous output');
  assert.equal(controller.state.analyzedText, null);
  assert.equal(controller.state.error?.code, 'E_OVERSIZED');
});

test('DIST-11b: AnalysisController surfaces typed ColorfulWasmError without partial output and recovers', async () => {
  const { AnalysisController } = await import('../src/lib/analysis-controller.mjs');
  let failNext = true;
  const client = {
    async analyze() {
      if (failNext) {
        const err = new Error('colorful: invalid UTF-8 (E_INVALID_UTF8)');
        err.code = 'E_INVALID_UTF8';
        throw err;
      }
      return {
        contractVersion: 'colorful.syntax/v1',
        source: { unitId: 'stdin', utf8ByteLength: 3, contentHash: 'sha256:ok' },
        structure: [],
        tokens: [],
        derivation: [],
        diagnostics: [],
      };
    },
    dispose() {},
  };

  const controller = new AnalysisController(client);
  await controller.analyze('bad');
  assert.equal(controller.state.analysis, null);
  assert.equal(controller.state.error?.code, 'E_INVALID_UTF8');

  failNext = false;
  await controller.analyze('cat');
  assert.equal(controller.state.error, null);
  assert.equal(controller.state.analysis?.source?.contentHash, 'sha256:ok');
});

test('DIST-11c: UTF-8 byte ranges map accurately to UTF-16 slices for multi-byte Unicode, emoji, CJK, and RTL', async () => {
  const { buildUtf8ToUtf16Map, projectTokens, CURATED_EXAMPLES } = await import('../src/lib/ir-projection.mjs');

  const text = 'Café 🚀 漢字 مرحبا.';
  const encoder = new TextEncoder();
  const utf8 = encoder.encode(text);

  // Locate UTF-8 byte ranges for each word manually
  const sliceBytes = (sub) => {
    const start16 = text.indexOf(sub);
    const prefixBytes = encoder.encode(text.slice(0, start16)).length;
    const subBytes = encoder.encode(sub).length;
    return { startUtf8: prefixBytes, endUtf8: prefixBytes + subBytes };
  };

  const tokens = [
    { occurrenceId: 0, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'NOUN', functionKind: null, byteRange: sliceBytes('Café') },
    { occurrenceId: 1, tokenKind: 'SYMBOL', lexicalClass: null, openClassKind: null, functionKind: null, byteRange: sliceBytes('🚀') },
    { occurrenceId: 2, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'NOUN', functionKind: null, byteRange: sliceBytes('漢字') },
    { occurrenceId: 3, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'NOUN', functionKind: null, byteRange: sliceBytes('مرحبا') },
  ];

  const map = buildUtf8ToUtf16Map(text);
  assert.equal(map.length, utf8.length + 1);

  const projected = projectTokens(text, { tokens });
  assert.deepEqual(
    projected.map((t) => t.surface),
    ['Café', '🚀', '漢字', 'مرحبا'],
  );
  assert.equal(projected[0].category, 'noun');
  assert.equal(projected[0].roleLabel, 'Noun');
  assert.ok(Array.isArray(CURATED_EXAMPLES) && CURATED_EXAMPLES.length >= 3);

  const proper = projectTokens('Dogs love Paris.', {
    tokens: [
      { occurrenceId: 0, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'NOUN', functionKind: null, byteRange: { startUtf8: 0, endUtf8: 4 } },
      { occurrenceId: 1, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'VERB', functionKind: null, byteRange: { startUtf8: 5, endUtf8: 9 } },
      { occurrenceId: 2, tokenKind: 'WORD', lexicalClass: 'PROPER_NOUN_CANDIDATE', openClassKind: null, functionKind: null, byteRange: { startUtf8: 10, endUtf8: 15 } },
    ],
  });
  assert.equal(proper[2].surface, 'Paris');
  assert.equal(proper[2].category, 'noun');
  assert.equal(proper[2].roleLabel, 'Proper Noun');
  assert.equal(proper[2].detailLabel, 'Proper Noun Candidate');
  assert.deepEqual(
    proper.map((row) => ({
      occurrenceId: row.occurrenceId,
      surface: row.surface,
      detailLabel: row.detailLabel,
      tokenKind: row.tokenKind,
      byteRange: row.byteRange,
    })),
    [
      { occurrenceId: 0, surface: 'Dogs', detailLabel: 'Content · Noun', tokenKind: 'WORD', byteRange: { startUtf8: 0, endUtf8: 4 } },
      { occurrenceId: 1, surface: 'love', detailLabel: 'Content · Verb', tokenKind: 'WORD', byteRange: { startUtf8: 5, endUtf8: 9 } },
      { occurrenceId: 2, surface: 'Paris', detailLabel: 'Proper Noun Candidate', tokenKind: 'WORD', byteRange: { startUtf8: 10, endUtf8: 15 } },
    ],
  );
});

test('DIST-11b: AnalysisController preserves raw canonicalJson from worker', async () => {
  const { AnalysisController } = await import('../src/lib/analysis-controller.mjs');
  const controller = new AnalysisController({
    async analyze(text) {
      return {
        analysis: {
          contractVersion: 'colorful.syntax/v1',
          source: { unitId: 'stdin', utf8ByteLength: text.length, contentHash: 'sha256:canon' },
          structure: [],
          tokens: [],
          derivation: [],
          diagnostics: [],
        },
        rawJson: '{"contractVersion":"colorful.syntax/v1"}\n',
      };
    },
    dispose() {},
  });
  await controller.analyze('canon');
  assert.equal(controller.state.canonicalJson, '{"contractVersion":"colorful.syntax/v1"}\n');
});

test('POS-11a: projectTokens surfaces span-level syntacticRoles without overwriting openClassKind', async () => {
  const { projectTokens } = await import('../src/lib/ir-projection.mjs');
  const text = '“Signalled” is orange.';
  const ir = {
    tokens: [
      { occurrenceId: 0, tokenKind: 'QUOTE', lexicalClass: null, openClassKind: null, functionKind: null, byteRange: { startUtf8: 0, endUtf8: 3 } },
      { occurrenceId: 1, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'VERB', functionKind: null, byteRange: { startUtf8: 3, endUtf8: 12 } },
      { occurrenceId: 2, tokenKind: 'QUOTE', lexicalClass: null, openClassKind: null, functionKind: null, byteRange: { startUtf8: 12, endUtf8: 15 } },
      { occurrenceId: 3, tokenKind: 'WORD', lexicalClass: 'FUNCTION', openClassKind: null, functionKind: 'AUXILIARY', byteRange: { startUtf8: 16, endUtf8: 18 } },
      { occurrenceId: 4, tokenKind: 'WORD', lexicalClass: 'CONTENT', openClassKind: 'ADJECTIVE', functionKind: null, byteRange: { startUtf8: 19, endUtf8: 25 } },
      { occurrenceId: 5, tokenKind: 'PUNCTUATION', lexicalClass: null, openClassKind: null, functionKind: null, byteRange: { startUtf8: 25, endUtf8: 26 } },
    ],
  };
  const syntacticSpans = [
    { byteRange: { startUtf8: 0, endUtf8: 15 }, roles: ['SUBJECT', 'MENTION'] },
  ];

  const projected = projectTokens(text, ir, syntacticSpans);
  assert.equal(projected[1].surface, 'Signalled');
  assert.equal(projected[1].openClassKind, 'VERB');
  assert.deepEqual(projected[1].syntacticRoles, ['Subject', 'Mention']);
  assert.deepEqual(projected[3].syntacticRoles, []);
});
