'use strict';
const test = require('node:test');
const assert = require('node:assert');
const PHONE = require('./phone.js');

const t = (s, ...a) => a.reduce((r, x) => r.replace(/%[sd]/, String(x)), s);

test('phone paths', () => {
  assert.ok(PHONE.isPhonePath('\\\\TidyTag-Phone\\Pixel\\Music'));
  assert.ok(PHONE.isPhonePath('\\\\tidytag-phone\\Pixel'));
  assert.ok(!PHONE.isPhonePath('C:\\Music'));
  assert.ok(!PHONE.isPhonePath('\\\\server\\share'));
  assert.ok(!PHONE.isPhonePath(''));
});

// from: UpdateCaption
test('window caption', () => {
  assert.strictEqual(PHONE.caption('\\\\TidyTag-Phone\\Pixel 9\\Music\\Rock', t), 'TidyTag - Telefon: Pixel 9\\Music\\Rock');
  assert.strictEqual(PHONE.caption('C:\\Musik', t), 'TidyTag - C:\\Musik');
});

test('errors from Rust are formatted', () => {
  assert.strictEqual(PHONE.errText('Telefonen svarede: %s|Bad pathname', t), 'Telefonen svarede: Bad pathname');
  assert.strictEqual(PHONE.errText('plain', t), 'plain');
});

// from: LoadSettings — a phone folder is not reopened at start (the phone may be away)
test('never start in a phone folder', () => {
  assert.strictEqual(PHONE.startFolder('\\\\TidyTag-Phone\\Pixel\\Music'), '');
  assert.strictEqual(PHONE.startFolder('C:\\Musik'), 'C:\\Musik');
  assert.strictEqual(PHONE.startFolder(''), '');
});
