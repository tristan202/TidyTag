'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const read = (f) => fs.readFileSync(path.join(__dirname, f), 'utf8');

test('every text on the phone screen is translated', () => {
  const table = JSON.parse(read('../languages/src/translations.json'));
  const src = read('mobile.js');
  const keys = [...src.matchAll(/\bt\('((?:[^'\\]|\\.)*)'/g)].map((m) => m[1].replace('\\uFFFD', '\uFFFD').replace(/\\'/g, "'"));
  const vars = [...src.matchAll(/'(%[\w#]+\|[^']+)'/g)].map((m) => m[1]);
  assert.ok(keys.length > 100 && vars.length > 10);
  const marks = (s) => (s.match(/%[ds]/g) || []).sort().join();
  for (const k of [...keys, ...vars]) {
    for (const lang of ['en', 'de', 'fr', 'it', 'sv', 'es']) {
      assert.ok(table[k]?.[lang], `${lang}: ${k}`);
      if (keys.includes(k)) assert.strictEqual(marks(table[k][lang]), marks(k), `${lang}: ${k}`);
    }
  }
});

test('the phone page loads only files that exist', () => {
  for (const [, f] of read('mobile.html').matchAll(/(?:src|href)="([^"]+)"/g)) assert.ok(fs.existsSync(path.join(__dirname, f)), f);
});
