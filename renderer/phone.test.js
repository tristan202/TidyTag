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

// from: UpdateCaption (the working copy of a USB phone folder)
test('working copy caption', () => {
  const root = 'C:\\Users\\a\\AppData\\Local\\TidyTag\\Phone\\Pixel_Music_Rock';
  assert.strictEqual(PHONE.mirrorCaption('Pixel\\Music\\Rock', root, root, t), 'TidyTag - Telefon: Pixel\\Music\\Rock');
  assert.strictEqual(PHONE.mirrorCaption('Pixel\\Music\\Rock', root, root + '\\Live', t), 'TidyTag - Telefon: Pixel\\Music\\Rock\\Live');
});

// from: TimerPhoneTimer — not while files are read or a dialog (which may be writing) is open
test('sync plan', () => {
  assert.strictEqual(PHONE.syncPlan({ hasMirror: true, scanning: false, modalOpen: false }), 'sync');
  assert.strictEqual(PHONE.syncPlan({ hasMirror: true, scanning: true, modalOpen: false }), 'wait');
  assert.strictEqual(PHONE.syncPlan({ hasMirror: true, scanning: false, modalOpen: true }), 'wait');
  assert.strictEqual(PHONE.syncPlan({ hasMirror: false, scanning: false, modalOpen: false }), 'wait');
  // a save in progress writes <file>.tidytag-tmp next to the file: not while that happens
  assert.strictEqual(PHONE.syncPlan({ hasMirror: true, scanning: false, modalOpen: false, writing: true }), 'wait');
});

// from: FormCloseQuery
test('leave and close force sync', () => {
  assert.strictEqual(PHONE.closeSync({ sent: 2, errors: [] }, t), null);
  const txt = PHONE.closeSync({ sent: 0, errors: ['a.mp3 findes ikke på telefonen', 'Telefonen svarede: %s|x'] }, t);
  assert.ok(txt.startsWith('Nogle ændringer kunne ikke sendes til telefonen:\na.mp3 findes ikke på telefonen\nTelefonen svarede: x\nDe ligger stadig'), txt);
});

// Fjern telefon: the scan stops before the phone connections are reset, and only a folder on
// that phone (not on 'Pixel 2' when 'Pixel' goes) sends the window to C:\
function removeHost(folder, yes = true) {
  const log = [];
  return { log, folder, confirm: async (name) => { log.push('confirm ' + name); return yes; }, stopScan: () => log.push('stopScan'),
    forget: async (name) => log.push('forget ' + name), navigate: async (p) => log.push('navigate ' + p), reloadTree: async () => log.push('reload') };
}
const pixel = { name: 'Pixel', path: '\\\\TidyTag-Phone\\Pixel' };

test('removing a phone stops the scan first and leaves other phones open', async () => {
  const h = removeHost('\\\\TidyTag-Phone\\Pixel 2\\Music');
  await PHONE.removePhone(h, pixel);
  assert.deepStrictEqual(h.log, ['confirm Pixel', 'stopScan', 'forget Pixel', 'reload']);
});

test('removing the open phone goes to C:\\', async () => {
  for (const folder of ['\\\\TidyTag-Phone\\pixel', '\\\\TidyTag-Phone\\Pixel\\Music']) {
    const h = removeHost(folder);
    await PHONE.removePhone(h, pixel);
    assert.deepStrictEqual(h.log, ['confirm Pixel', 'stopScan', 'forget Pixel', 'navigate C:\\', 'reload'], folder);
  }
});

test('a declined removal does nothing', async () => {
  const h = removeHost('C:\\Musik', false);
  await PHONE.removePhone(h, pixel);
  assert.deepStrictEqual(h.log, ['confirm Pixel']);
});
