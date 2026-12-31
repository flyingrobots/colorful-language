import assert from 'node:assert/strict';
import test from 'node:test';
import { derivations, brackets, metrics } from './grammar-calibration.mjs';

test('a shared leaf and two packed choices produce four trees', () => {
  const leaf = { children: [] };
  const forest = {root: 3, nodes: [leaf,leaf,{children:[[0],[1]]},{children:[[2,2]]}]};
  assert.equal(derivations(forest), 4n);
  assert.throws(() => derivations({root:0,nodes:[{children:[[0]]}]}), /cycle/);
});

test('score each labeled byte range once, including extra guessed spans', () => {
  const np = {symbol:'NP',start:0,end:4};
  const got = brackets({nodes:[np,np,{...np,symbol:'VP'},{...np,symbol:'Fragment'}]},
    [['NP',0,4],['PP',0,4],['PP',1,4]]);
  assert.deepEqual(got,{tp:1,fp:1,fn:2});
  assert.deepEqual(metrics(got),{precision:0.5,recall:1/3,f1:0.4});
});
