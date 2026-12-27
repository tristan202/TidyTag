'use strict';
const test = require('node:test');
const assert = require('node:assert');
const SETTINGS = require('./settings.js');

const ini = (o) => (sec, key, def = '') => o[`${sec}/${key}`] ?? def;

// from: LoadAppOptions
test("defaults are 1.2's", () => {
  const o = SETTINGS.read(ini({}));
  assert.deepStrictEqual([o.lowBitrate, o.fontSize, o.infoMask, o.plName, o.playInternal, o.extInf, o.maxSide, o.quality],
    [128, 0, "%1 - %2", "%f", true, true, 600, 90]);
});

test('the question before a batch is on until it is turned off', () => {
  const a = SETTINGS.read(ini({}));
  assert.strictEqual(a.confirmBatch, true);
  assert.deepStrictEqual(SETTINGS.changes(a, { ...a, confirmBatch: false }), [{ sec: 'Main', key: 'ConfirmBatch', value: '0' }]);
});

test('nothing changed writes nothing', () => {
  const o = SETTINGS.read(ini({ 'FileList/LowBitrate': '192', 'Main/FixedStartFolder': '1' }), { players: ['mp3=C:\\P\\a.exe'] });
  assert.deepStrictEqual(SETTINGS.changes(o, structuredClone(o)), []);
});

test("changes use 1.2's keys and values", () => {
  const a = SETTINGS.read(ini({}));
  const b = { ...a, grid: true, lowBitrate: 160, infoMask: '', plName: '  ' };
  assert.deepStrictEqual(SETTINGS.changes(a, b), [
    { sec: 'FileList', key: 'LowBitrate', value: '160' },
    { sec: 'FileList', key: 'GridLines', value: '1' },
  ]); // empty masks fall back to the defaults, which did not change
});

test('numbers are clamped to the dialog ranges', () => {
  const a = SETTINGS.read(ini({}));
  const b = { ...a, lowBitrate: 5, fontSize: 99, quality: 0, maxSide: 9000 };
  assert.deepStrictEqual(SETTINGS.changes(a, b).map((c) => c.key + '=' + c.value), ['MaxSide=5000', 'Quality=1', 'LowBitrate=8', 'FontSize=24']);
});

// from: ActSettingsExecute (Players memo: Pos('=') > 1)
test('players: lines need a name before =', () => {
  assert.deepStrictEqual(SETTINGS.parsePlayers('mp3=C:\\Program Files\\x=y.exe\n=bad\nnoequals\n  *=C:\\p.exe  \n'),
    ['mp3=C:\\Program Files\\x=y.exe', '*=C:\\p.exe']);
});

// the field shows the open folder when no start folder is set (1.2); unchanged, it stays unset
test('the shown start folder is not saved unless it was changed', () => {
  assert.strictEqual(SETTINGS.startFolderValue('', 'C:\\Musik ', 'C:\\Musik'), '');
  assert.strictEqual(SETTINGS.startFolderValue('', 'D:\\Andet', 'C:\\Musik'), 'D:\\Andet');
  assert.strictEqual(SETTINGS.startFolderValue('C:\\Musik', 'C:\\Musik', 'C:\\Musik'), 'C:\\Musik');
});
