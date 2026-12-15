// Node 22+. No third-party dependencies. All fixture coordinates are half-open UTF-8 bytes.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';

const { values: args } = parseArgs({ options: {
  cli: { type: 'string', default: 'colorful' },
  repo: { type: 'string' },
  wasm: { type: 'boolean' },
  stress: { type: 'boolean' },
  'require-probes': { type: 'boolean' },
  only: { type: 'string' },
  json: { type: 'boolean' },
  help: { type: 'boolean' },
}});
if (args.help) {
  console.log('node run.mjs [--cli PATH] [--repo CHECKOUT [--wasm]] [--only ID] [--stress] [--require-probes] [--json]');
  process.exit(0);
}
if (args.wasm && !args.repo) throw Error('--wasm needs --repo CHECKOUT');
const repoFile = name => pathToFileURL(resolve(args.repo, name));
const view = args.repo ? await import(repoFile('playground/src/lib/ir-projection.mjs')) : null;
let wasm;
if (args.wasm) {
  const { instantiate } = await import(repoFile('crates/colorful-wasm/js/colorful-wasm.mjs'));
  wasm = await instantiate(readFileSync(repoFile('target/wasm32-unknown-unknown/release/colorful_wasm.wasm')));
}
const hash = bytes => 'sha256:' + createHash('sha256').update(bytes).digest('hex');
const utf8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
const span = node => [node.byteRange.startUtf8, node.byteRange.endUtf8];

function runNative(input) {
  const p = spawnSync(args.cli, ['ir', '-'], {
    input, timeout: 30000, maxBuffer: 64 * 1024 * 1024,
  });
  if (p.error) throw p.error;
  if (p.status !== 0) throw Error('CLI exit ' + (p.signal ?? p.status) + ' ' + p.stderr.toString().slice(0, 250));
  return p.stdout;
}

function checkRange(bytes, pair) {
  const [a,b] = pair;
  assert(Number.isSafeInteger(a) && Number.isSafeInteger(b) && 0 <= a && a < b && b <= bytes.length,
    'invalid range ' + pair);
  return utf8.decode(bytes.subarray(a, b));
}

function role(token) {
  const { tokenKind: kind, lexicalClass: lexical, openClassKind: open, functionKind: fn } = token;
  if (kind !== 'WORD') {
    assert(['PUNCTUATION', 'QUOTE', 'NUMBER'].includes(kind));
    assert(lexical == null && fn == null && open == null);
    return kind;
  }
  if (lexical === 'FUNCTION') {
    assert(open == null && ['ARTICLE','DETERMINER','PRONOUN','PREPOSITION','CONJUNCTION','AUXILIARY','NEGATOR'].includes(fn));
    return fn;
  }
  assert(fn == null);
  if (lexical === 'PROPER_NOUN_CANDIDATE') {
    assert(open == null);
    return lexical;
  }
  assert.equal(lexical, 'CONTENT');
  assert(open == null || ['NOUN','VERB','ADJECTIVE','ADVERB'].includes(open));
  return open ?? 'CONTENT';
}

function checkProjection(text, ir, surfaces) {
  const projected = view.projectTokens(text, ir);
  assert.equal(projected.length, surfaces.length);
  let previous = 0;
  for (let i = 0; i < projected.length; i++) {
    const t = projected[i];
    const { startUtf16: lo, endUtf16: hi } = t.utf16Range;
    assert(Number.isSafeInteger(lo) && Number.isSafeInteger(hi) && lo >= previous && lo < hi && hi <= text.length);
    assert.equal(t.occurrenceId, i);
    assert.equal(t.surface, surfaces[i], 'wrong playground surface #' + i);
    assert.equal(text.slice(lo,hi), surfaces[i]);
    assert.equal(text.slice(previous,lo).trim(), '', 'playground gap contains text');
    const kind = ir.tokens[i];
    const expected = kind.openClassKind?.toLowerCase() ?? (
      kind.lexicalClass === 'PROPER_NOUN_CANDIDATE' ? 'noun' :
      kind.lexicalClass?.toLowerCase() ?? (kind.tokenKind === 'NUMBER' ? 'number' : 'punctuation'));
    assert.equal(t.category, expected, 'wrong legend bucket #' + i);
    previous = hi;
  }
  const rebuilt = view.buildHighlightedSegments(text, projected).map(s => s.text).join('');
  assert(rebuilt === text, 'highlighted segments changed the source');
}

function validate(c, input, ir) {
  assert.equal(ir.contractVersion, 'colorful.syntax/v1');
  assert.equal(ir.source.utf8ByteLength, input.length);
  assert.equal(ir.source.contentHash, hash(input));
  assert(Array.isArray(ir.tokens) && Array.isArray(ir.structure));
  let end = 0;
  const byRange = new Map();
  const surfaces = ir.tokens.map((t, i) => {
    const range = span(t);
    const surface = checkRange(input, range);
    assert.equal(t.occurrenceId, i);
    assert(range[0] >= end, 'overlapping or out-of-order tokens');
    assert.equal(utf8.decode(input.subarray(end,range[0])).trim(), '', 'uncovered source at byte ' + end);
    assert(!/\s/u.test(surface), 'token contains whitespace at byte ' + range[0]);
    end = range[1];
    byRange.set(range.join(), { kind: t.tokenKind, role: role(t) });
    return surface;
  });
  assert.equal(utf8.decode(input.subarray(end)).trim(), '', 'dropped tail');
  const sentences = ir.structure.filter(n => n.kind === 'SENTENCE');
  const paragraphs = ir.structure.filter(n => n.kind === 'PARAGRAPH');
  assert.equal(sentences.length + paragraphs.length, ir.structure.length);
  assert.deepEqual(paragraphs.flatMap(p => p.childNodeIds), sentences.map(s => s.nodeId));
  for (const [i,n] of ir.structure.entries()) {
    assert.equal(n.nodeId, i);
    checkRange(input, span(n));
    if (n.kind === 'PARAGRAPH') {
      assert.equal(n.depth, 0);
      const kids = n.childNodeIds.map(id => ir.structure[id]);
      assert(kids.length && kids.every(k => k.kind === 'SENTENCE'));
      assert.deepEqual(span(n), [span(kids[0])[0], span(kids.at(-1))[1]]);
    } else {
      assert.equal(n.depth, 1);
      assert.deepEqual(n.childNodeIds, []);
    }
  }
  let i = 0;
  for (const sentence of sentences) {
    const [a,b] = span(sentence);
    assert(i < ir.tokens.length && span(ir.tokens[i])[0] === a, 'sentence starts off token boundary');
    while (i < ir.tokens.length && span(ir.tokens[i])[1] <= b) i++;
    assert(i > 0 && span(ir.tokens[i-1])[1] === b, 'sentence ends off token boundary');
  }
  assert.equal(i, ir.tokens.length, 'tokens missing from outline');
  if (c.sentences) assert.deepEqual(sentences.map(span), c.sentences.map(s => s.bytes));
  if (c.paragraphCount !== undefined) assert.equal(paragraphs.length, c.paragraphCount);
  if (view) checkProjection(c.text, ir, surfaces);
  if (c.repeatRoles) {
    assert.equal(ir.tokens.length, c.repetitions * c.repeatRoles.length);
    ir.tokens.forEach((t,i) => {
      const expected = c.repeatRoles[i % c.repeatRoles.length];
      assert.equal(expected === 'WORD' ? t.tokenKind : role(t), expected, 'role drift #' + i);
    });
  }
  const checks = c.checks ?? [];
  const probes = c.probes ?? [];
  for (const point of [...checks, ...probes, ...(c.readings ?? []), ...(c.sentences ?? []), ...(c.sentenceTargets ?? [])]) {
    assert.equal(checkRange(input, point.bytes), point.surface, 'fixture coordinates disagree with text');
  }
  function evaluate(point) {
    const t = byRange.get(point.bytes.join());
    const actual = point.expect === 'WORD' ? t?.kind : t?.role;
    return { ...point, actual: actual ?? 'NO_EXACT_TOKEN', matches: actual === point.expect };
  }
  const observations = probes.map(evaluate);
  if (c.sentenceTargets) {
    const expected = c.sentenceTargets.map(t => t.bytes);
    const actual = sentences.map(span);
    observations.push({surface:'sentence boundaries', bytes:[0,input.length],
      expect:JSON.stringify(expected), actual:JSON.stringify(actual),
      matches:JSON.stringify(expected) === JSON.stringify(actual)});
  }
  return { tokens: ir.tokens.length, sentences: sentences.map(span), paragraphs: paragraphs.length,
    checks: checks.map(evaluate), probes: observations };
}

// Same clause, several wrappers. Preserve every internal role and every relative range.
function wrappers() {
  const body = 'They record the record';
  const rows = [];
  for (const [style, left, right] of [['ascii','"','"'],['curly','“','”'],['single','‘','’'],['angle','«','»']]) {
    for (const [context, before, after] of [['subject','',' has four words.'],['speech','She said, ','.'],['emoji','👩🏽‍💻 ', '']]) {
      const prefix = before + left;
      const offset = Buffer.byteLength(prefix);
      const checks = [['They',0,4,'PRONOUN'],['record',5,11,'VERB'],['the',12,15,'ARTICLE'],['record',16,22,'NOUN']]
        .map(([surface,a,b,expect]) => ({surface, bytes:[offset+a,offset+b], expect}));
      checks.unshift({surface:left, bytes:[Buffer.byteLength(before),offset], expect:'QUOTE'});
      checks.push({surface:right, bytes:[offset+22,offset+22+Buffer.byteLength(right)], expect:'QUOTE'});
      rows.push({id:'wrap-'+style+'-'+context, family:'05-wrappers', text:prefix+body+right+after, checks});
    }
  }
  return rows;
}

function large(bytes) {
  const unit = 'They record the record. “Jumps” has five letters.\r\n\r\n';
  const repetitions = Math.floor(bytes / Buffer.byteLength(unit));
  const body = unit.repeat(repetitions);
  return { id:'size-'+bytes, family:'06-stress', text:body+' '.repeat(bytes-Buffer.byteLength(body)),
    paragraphCount:repetitions, repetitions,
    repeatRoles:['PRONOUN','VERB','ARTICLE','NOUN','PUNCTUATION','QUOTE','VERB','QUOTE','AUXILIARY','WORD','NOUN','PUNCTUATION'] };
}

const caseDir = new URL('./cases/', import.meta.url);
const files = readdirSync(caseDir).filter(f => f.endsWith('.json')).sort();
for (const file of ['01-mention.json','02-quotation.json','03-context.json','04-text.json']) {
  assert(files.includes(file), 'missing case file ' + file);
}
const cases = files.flatMap(file => {
  const rows = JSON.parse(readFileSync(new URL(file, caseDir),'utf8'));
  return rows.map(c => ({...c, family:file.slice(0,-5)}));
});
assert(cases.length > 0, 'no fixture files');
cases.push(...wrappers());
cases.push({ id:'playground', family:'demo', text:readFileSync(new URL('./playground.txt', import.meta.url),'utf8') });
if (args.stress) cases.push(...[199999,200000,200001].map(large));
assert.equal(new Set(cases.map(c => c.id)).size, cases.length, 'duplicate case id');
const selected = cases.filter(c => !args.only || c.id === args.only);
assert(selected.length > 0, 'no fixture matches --only');
const results = [];
for (const c of selected) {
  const input = Buffer.from(c.text);
  const row = { id:c.id, family:c.family, bytes:input.length };
  try {
    const output = runNative(input);
    assert(output.equals(runNative(input)), 'two identical CLI calls differed');
    const ir = JSON.parse(utf8.decode(output));
    if (wasm) assert.deepEqual(JSON.parse(wasm.ir(c.text)), ir, 'CLI and WASM document differ');
    Object.assign(row, validate(c, input, ir));
    row.ok = row.checks.every(t => t.matches);
  } catch (error) {
    row.ok = false;
    row.error = error.message.slice(0,500);
    if (error.code === 'ENOENT') throw error;
  }
  results.push(row);
}
const failed = results.filter(r => !r.ok);
const probes = results.flatMap(r => r.probes ?? []);
const summary = { documents:results.length, failed:failed.length,
  checks:results.reduce((n,r) => n + (r.checks?.length ?? 0), 0),
  probeMatches:probes.filter(p => p.matches).length, probeMisses:probes.filter(p => !p.matches).length, probes:probes.length,
  projection:!!view, wasm:!!wasm };
if (args.json) console.log(JSON.stringify({summary,results}, null, 2));
else {
  for (const r of results) {
    if (r.error) console.error('FAIL', r.id, r.error);
    for (const [name,list] of [['FAIL',r.checks],['probe',r.probes]]) {
      for (const p of list ?? []) if (!p.matches || args.only) {
        console.log(p.matches ? 'match' : name, r.id, p.surface, p.bytes.join('..'), p.actual, 'expected', p.expect);
      }
    }
  }
  if (args.only) {
    const c = selected[0];
    if (c.text.length < 2000) console.log(c.text);
    console.log(c.why ?? '', c.readings ?? []);
  }
  console.log(summary);
}
if (failed.length) process.exitCode = 1;
else if (args['require-probes'] && summary.probeMisses) process.exitCode = 2;
