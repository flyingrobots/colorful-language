// Score a local replay. Only byte labels and aggregate baselines are tracked.
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const fixture = new URL('../fixtures/grammar/taskalisk-v1/', import.meta.url);
const digest = '86fed8c1dd6933772ef462b04c0423710a952d418b03c69af0ae0b17baaab22c';
const fields = new Set(['NP','VP','PP','Clause']);
const ratio = (a,b) => b ? a/b : 0;
const key = (a,b) => a+':'+b;
const lines = text => text.trim().split('\n').map(line => JSON.parse(line));

export function derivations(forest) {
  const seen = new Map();
  function visit(i) {
    if (seen.has(i)) {
      const n = seen.get(i);
      assert.notEqual(n,null,'forest cycle');
      return n;
    }
    seen.set(i,null);
    const paths = forest.nodes[i].children;
    const count = paths.length ? paths.reduce((sum,path) =>
      sum + path.reduce((product,id) => product * visit(id),1n),0n) : 1n;
    seen.set(i,count);
    return count;
  }
  return visit(forest.root);
}

export function brackets(forest,spans) {
  const gold = new Set(spans.map(s => JSON.stringify(s)));
  const actual = new Set(forest.nodes.filter(n => fields.has(n.symbol))
    .map(n => JSON.stringify([n.symbol,n.start,n.end])));
  const tp = [...actual].filter(s => gold.has(s)).length;
  return {tp,fp:actual.size-tp,fn:gold.size-tp};
}

export function metrics({tp,fp,fn}) {
  return {precision:ratio(tp,tp+fp), recall:ratio(tp,tp+fn), f1:ratio(2*tp,2*tp+fp+fn)};
}

export function score(forests, gold) {
  const index = new Map();
  const statuses = {};
  const evidence = {};
  let trees = 0n;
  let covers = 0;
  for (const f of forests) {
    index.set(key(f.start,f.end),f);
    statuses[f.status]=(statuses[f.status]??0)+1;
    if (f.status==='Parsed') {
      trees += derivations(f);
      evidence[f.lexical_evidence]=(evidence[f.lexical_evidence]??0)+1;
    } else if (f.status==='Partial') {
      const fragment = f.nodes[f.root];
      assert.equal(fragment.symbol,'Fragment');
      covers += fragment.children.length;
    }
  }
  const counts={tp:0,fp:0,fn:0};
  const cases = gold.map(g => {
    const f = index.get(key(g.start,g.end));
    assert.ok(f,'segmentation changed at '+g.start+'; review frozen boundaries');
    const result=brackets(f,g.spans);
    for(const k of Object.keys(counts)) counts[k]+=result[k];
    return {...result,...metrics(result),start:g.start,bucket:g.bucket};
  });
  const summary = {
    segments: forests.length, statuses, evidence, goldSegments: cases.length, counts,
    ...metrics(counts), meanTrees:ratio(Number(trees),statuses.Parsed),
    meanCovers:ratio(covers,statuses.Partial),
    dictionaryRate:ratio(evidence.Dictionary??0,forests.length), limits:statuses.Limit??0
  };
  return {summary,cases};
}

if (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url)) {
  const input=readFileSync(process.argv[2]);
  assert.equal(createHash('sha256').update(input).digest('hex'),digest,'wrong frozen corpus');
  const gold=lines(readFileSync(new URL('gold.jsonl',fixture),'utf8'));
  assert.equal(gold.length,100);
  const exe=process.argv[3]??'target/debug/examples/grammar';
  const output=execFileSync(exe,['--forest'],{input,encoding:'utf8',maxBuffer:128*1024*1024});
  const {summary}=score(lines(output),gold);
  const baseline=JSON.parse(readFileSync(new URL('baseline.json',fixture),'utf8'));
  const delta=Object.fromEntries(['f1','meanTrees','meanCovers','dictionaryRate','limits']
    .map(k=>[k,summary[k]-baseline[k]]));
  console.log(JSON.stringify({summary,delta},null,2));
}
