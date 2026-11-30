'use strict';
const test = require('node:test');
const assert = require('node:assert');
const UPDATE = require('./update.js');

const ini = (o) => (sec, key, def = '') => o[`${sec}/${key}`] ?? def;

test('the check at start: on by default, once a day, and can be switched off', () => {
  assert.strictEqual(UPDATE.autoDue(ini({}), '2026-11-30'), true);
  assert.strictEqual(UPDATE.autoDue(ini({ 'Main/LastUpdateCheck': '2026-11-30' }), '2026-11-30'), false);
  assert.strictEqual(UPDATE.autoDue(ini({ 'Main/LastUpdateCheck': '2026-11-29' }), '2026-11-30'), true);
  assert.strictEqual(UPDATE.autoDue(ini({ 'Main/CheckUpdates': '0' }), '2026-11-30'), false);
});

test('every text the update dialogs use exists in MENUDATA.rs, and is translated', () => {
  const MENUDATA = require('./menudata.js');
  const I18N = require('./strings.js');
  const src = require('node:fs').readFileSync(require('node:path').join(__dirname, 'update.js'), 'utf8');
  const keys = [...new Set([...src.matchAll(/RS\.(\w+)/g)].map((m) => m[1]))].concat('rsSoegOpdateringerVedStart');
  for (const k of keys) {
    assert.ok(MENUDATA.rs[k], k);
    I18N.setLang('en');
    assert.notStrictEqual(I18N.t(MENUDATA.rs[k]), MENUDATA.rs[k], k + ' has no English');
  }
});

test('release notes lose their headings and are kept short', () => {
  assert.strictEqual(UPDATE.shortNotes('## Nyt\n- a\n'), 'Nyt\n- a');
  assert.strictEqual(UPDATE.shortNotes('x'.repeat(10), 4), 'xxxx …');
  assert.strictEqual(UPDATE.shortNotes(null), '');
});
