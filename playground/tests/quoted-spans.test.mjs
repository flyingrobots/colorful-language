import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { instantiate } from '../../crates/colorful-wasm/js/colorful-wasm.mjs';
import { projectTokens } from '../src/lib/ir-projection.mjs';
import { AnalysisController } from '../src/lib/analysis-controller.mjs';

const wasm = await instantiate(readFileSync(new URL('../dist/colorful_wasm.wasm', import.meta.url)));
const range = (startUtf8, endUtf8) => ({ startUtf8, endUtf8 });
const span = (start, end, ...roles) => ({ byteRange: range(start, end), roles });
const ir = text => JSON.parse(wasm.ir(text));

test('POS-11b: compiled roles leave the canonical bytes and both lexical verbs intact', () => {
  const text = readFileSync(new URL('../../crates/colorful-lexicon/fixtures/quoted-mention-vs-utterance.txt', import.meta.url), 'utf8');
  const before = wasm.irBytes(text);
  const spans = wasm.syntacticRoles(text);
  assert.deepEqual(spans, [span(0, 15, 'SUBJECT', 'MENTION'), span(27, 37, 'UTTERANCE')]);
  assert.deepEqual(wasm.irBytes(text), before);
  const projected = projectTokens(text, ir(text), spans);
  assert.deepEqual(projected.filter(t => t.syntacticRoles.length).map(t => [t.surface, t.openClassKind, t.syntacticRoles]), [
    ['Signalled', 'VERB', ['Subject', 'Mention']], ['Run', 'VERB', ['Utterance']],
  ]);
  assert.throws(() => wasm.syntacticRoles(Uint8Array.of(255)), { code: 'E_INVALID_UTF8' });
});

test('POS-11j: projection agrees with exhaustive containment on small trees', () => {
  for (const prefix of ['', '🤖 ', 'é ', 'e\u0301 ']) {
    for (let depth = 1; depth <= 8; depth++) {
      const text = prefix + '“'.repeat(depth) + '42 words.' + '”'.repeat(depth) + ' “end”';
      const analysis = ir(text);
      const quotes = analysis.tokens.filter(t => t.tokenKind === 'QUOTE');
      const pair = (i, j, role) => span(quotes[i].byteRange.startUtf8, quotes[j].byteRange.endUtf8, role);
      const spans = Array.from({ length: depth }, (_, i) => pair(i, depth * 2 - i - 1, i % 2 ? 'MENTION' : 'UTTERANCE'));
      spans.push(pair(depth * 2, depth * 2 + 1, 'SUBJECT'));
      const work = {};
      const projected = projectTokens(text, analysis, spans, work);
      assert.equal(work.depth, depth);
      assert.equal(work.enters, spans.length);
      assert.equal(work.exits, spans.length);
      for (const token of projected) {
        const { startUtf8, endUtf8 } = token.byteRange;
        assert.equal(token.surface, Buffer.from(text).subarray(startUtf8, endUtf8).toString());
        const labels = ['WORD', 'NUMBER'].includes(token.tokenKind)
          ? spans.filter(s => s.byteRange.startUtf8 <= startUtf8 && s.byteRange.endUtf8 >= endUtf8)
            .flatMap(s => s.roles.map(r => r[0] + r.slice(1).toLowerCase()))
          : [];
        assert.deepEqual(token.syntacticRoles, [...new Set(labels)], text);
      }
    }
  }
});

test('POS-11q: one malformed span invalidates every role but preserves lexical output', () => {
  const text = '“a” “b” “c”';
  const analysis = ir(text);
  const first = span(0, 7, 'SUBJECT');
  const second = span(8, 15, 'MENTION');
  const bare = projectTokens(text, analysis);
  for (const bad of [
    null, {}, first, span(8, 14, 'MENTION'), span(9, 15, 'MENTION'), span(8, 23.1, 'MENTION'),
    span(8, Number.MAX_SAFE_INTEGER + 1, 'MENTION'), span('8', 15, 'MENTION'),
    span(8, 15), span(8, 15, 'OTHER'), span(8, 15, 'MENTION', 'SUBJECT'), span(8, 15, 'MENTION', 'UTTERANCE'),
    span(8, 15, 'SUBJECT', 'MENTION', 'UTTERANCE'), span(8, 15, 'SUBJECT', 'SUBJECT'),
  ]) assert.deepEqual(projectTokens(text, analysis, [first, bad]), bare);
  for (const list of [[second, first], [span(0, 15, 'SUBJECT'), span(8, 23, 'MENTION')], [span(0, 15, 'SUBJECT'), second]]) {
    assert.deepEqual(projectTokens(text, analysis, list), bare);
  }
  const deep = '“'.repeat(9) + 'a' + '”'.repeat(9);
  const nested = Array.from({ length: 9 }, (_, i) => span(3*i, 55-3*i, 'MENTION'));
  assert.deepEqual(projectTokens(deep, ir(deep), nested), projectTokens(deep, ir(deep)));
  const mixed = "“a’";
  assert.deepEqual(projectTokens(mixed, ir(mixed), [first]), projectTokens(mixed, ir(mixed)));
});

test('POS-11l: each span is read a bounded number of times in a dense paragraph', () => {
  for (const n of [16, 32, 64, 128, 8192]) {
    const source = '“Run” is a word. ';
    const text = source.repeat(n);
    const bytes = Buffer.byteLength(source);
    const unit = ir(source).tokens;
    const tokens = [];
    const items = [];
    for (let i = 0; i < n; i++) {
      const base = i * bytes;
      items.push(span(base, base + 9, 'SUBJECT', 'MENTION'));
      for (const token of unit) {
        const {startUtf8, endUtf8} = token.byteRange;
        tokens.push({ ...token, byteRange: range(startUtf8 + base, endUtf8 + base) });
      }
    }
    let reads = 0;
    const spans = new Proxy(items, { get(target, key, receiver) {
      if (typeof key === 'string' && /^\d+$/.test(key)) reads++;
      return Reflect.get(target, key, receiver);
    } });
    const projected = projectTokens(text, { tokens }, spans);
    assert.ok(reads <= 2*n, n + ' spans required ' + reads + ' indexed reads');
    assert.equal(projected.filter(t => t.syntacticRoles.join() === 'Subject,Mention').length, n);
  }
});

test('POS-11l: compiled scaling families bound token visits and frame operations', () => {
  for (const n of [16, 32, 64, 128, 8192]) {
    for (const [text, count, quoted] of [
      ['“'.repeat(n), 0, []],
      ['““””'.repeat(n), 0, []],
      ['"a" and '.repeat(n) + '"b" are words.', n + 1, ['a', 'b']],
      ['“Run” is a word. '.repeat(n), n, ['Run']],
      ['“' + 'a'.repeat(n) + '” is a word.', 1, ['a'.repeat(n)]],
    ]) {
      const analysis = ir(text);
      const spans = wasm.syntacticRoles(text);
      assert.equal(spans.length, count);
      const work = {};
      const tokens = projectTokens(text, analysis, spans, work);
      assert.deepEqual(work, {
        mapped: analysis.tokens.length,
        visited: count ? analysis.tokens.length : 0,
        enters: count, exits: count, depth: count ? 1 : 0, labels: count ? 2 : 0,
      });
      let matches = 0;
      for (const token of tokens) {
        const member = quoted.includes(token.surface);
        assert.deepEqual(token.syntacticRoles, member ? ['Subject', 'Mention'] : []);
        if (member) matches++;
      }
      assert.equal(matches, count);
    }
  }
});

test('POS-11j: late role replies cannot replace a newer document', async () => {
  const pending = new Map();
  const controller = new AnalysisController({ analyze: text => new Promise(done => pending.set(text, done)) });
  const first = controller.analyze('old');
  const second = controller.analyze('new');
  pending.get('new')({ analysis: ir('new'), syntacticSpans: [] });
  await second;
  pending.get('old')({ analysis: ir('old'), syntacticSpans: [span(0, 3, 'MENTION')] });
  await first;
  assert.equal(controller.state.analyzedText, 'new');
  assert.deepEqual(controller.state.syntacticSpans, []);
});

test('POS-11o: hover deduplicates nested speech without extending a member over a connector', () => {
  const examples = [
    ['He said, “She asked, ‘Can you record the record?’”', [
      span(9, 58, 'UTTERANCE'), span(23, 55, 'UTTERANCE'),
    ], 'record', ['Utterance']],
    ['“And” and “or” are conjunctions.', [
      span(0, 9, 'SUBJECT', 'MENTION'), span(14, 22, 'SUBJECT', 'MENTION'),
    ], 'and', []],
    ['“42” is a numeral.', [span(0, 8, 'SUBJECT', 'MENTION')], '42', ['Subject', 'Mention']],
  ];
  for (const [text, expected, word, labels] of examples) {
    const spans = wasm.syntacticRoles(text);
    assert.deepEqual(spans, expected);
    const tokens = projectTokens(text, ir(text), spans);
    assert.deepEqual(tokens.find(t => t.surface === word).syntacticRoles, labels);
    if (word === '42') assert.equal(tokens[1].tokenKind, 'NUMBER');
  }
});

test('POS-11q: reject impossible lengths before reading entries', () => {
  const text = '“a”';
  const analysis = ir(text);
  const tooMany = new Array(2);
  Object.defineProperty(tooMany, 0, { get() { assert.fail('indexed oversized list'); } });
  const longRoles = new Array(3);
  Object.defineProperty(longRoles, 0, { get() { assert.fail('indexed oversized roles'); } });
  for (const spans of [tooMany, [{ byteRange: range(0, 7), roles: longRoles }]]) {
    assert.deepEqual(projectTokens(text, analysis, spans), projectTokens(text, analysis));
  }
});
