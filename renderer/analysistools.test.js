'use strict';
const test = require('node:test');
const assert = require('node:assert');
const A = require('./analysistools.js');

// a stand-in for t(): '%s'/'%d' filled in, so the texts can be compared
const t = (s, ...a) => a.reduce((r, x) => r.replace(/%[sd]/, String(x)), s);
const tr = (path, fields = {}) => ({ path, folder: path.replace(/\\[^\\]*$/, ''), fileName: path.replace(/^.*\\/, ''), fields });

// from: bpmtest.lpr TestNames
test('key notation', () => {
  assert.strictEqual(A.keyName(21, 0), 'Am');
  assert.strictEqual(A.keyName(21, 1), '8A');
  assert.strictEqual(A.keyName(21, 2), '1m');
  assert.strictEqual(A.keyName(0, 1), '8B');
  assert.strictEqual(A.keyName(6, 0), 'F#');
  assert.strictEqual(A.keyName(6, 1), '2B');
  assert.strictEqual(A.keyName(5, 2), '12d');
  assert.strictEqual(A.keyName(13, 1), '12A');
  assert.strictEqual(A.keyName(-1, 0), '');
  assert.strictEqual(A.parseKey('8A'), 21);
  assert.strictEqual(A.parseKey('12B'), 4);
  assert.strictEqual(A.parseKey('1d'), 0);
  assert.strictEqual(A.parseKey('6m'), 12 + 8);
  assert.strictEqual(A.parseKey('Bbm'), 22);
  assert.strictEqual(A.parseKey('F# minor'), 18);
  assert.strictEqual(A.parseKey('Db'), 1);
  assert.strictEqual(A.parseKey('x'), -1);
  assert.strictEqual(A.parseKey('08A'), 21);
  assert.strictEqual(A.parseKey('A minor'), 21);
  assert.strictEqual(A.bpmText(127.996, 0), '128');
  assert.strictEqual(A.bpmText(127.996, 2), '128.00');
  assert.strictEqual(A.bpmText(0, 0), '');
});

test('skip existing keeps album groups whole', () => {
  const full = { rgTrackGain: '1.00 dB', rgAlbumGain: '2.00 dB' };
  const a = [tr('C:\\a\\1.mp3', { album: 'X', ...full }), tr('C:\\a\\2.mp3', { album: 'X', ...full }), tr('C:\\a\\3.mp3', { album: 'X' })];
  const b = [tr('C:\\b\\1.mp3', { album: 'Y', ...full }), tr('C:\\b\\2.mp3', { album: 'y', ...full })];
  let r = A.rgTodo([...a, ...b], true, true);
  assert.deepStrictEqual(r.todo, a);
  assert.deepStrictEqual(r.groups, [0, 0, 0]);
  r = A.rgTodo([...a, ...b], false, true); // track only: just the file without values
  assert.deepStrictEqual(r.todo, [a[2]]);
  r = A.rgTodo([...a, ...b], true, false);
  assert.strictEqual(r.todo.length, 5);
  assert.deepStrictEqual(r.groups, [0, 0, 0, 1, 1]); // 'Y' and 'y' are one album
});

test('rg plan skips album gain when a member failed', () => {
  const todo = [tr('C:\\a\\1.mp3', { album: 'X' }), tr('C:\\a\\2.mp3', { album: 'X' }), tr('C:\\a\\3.mp3', { album: 'X' }), tr('C:\\b\\4.mp3', { album: 'Z' })];
  const result = {
    files: [{ trackGain: '1.00 dB', trackPeak: '0.900000', error: '' }, { trackGain: '', trackPeak: '', error: 'afkodningsfejl %s|8000FFFF' },
      { trackGain: '2.00 dB', trackPeak: '0.800000', error: '' }, { trackGain: '', trackPeak: '', error: '' }],
    albums: [{ gain: '', peak: '', bad: 1 }, { gain: '', peak: '', bad: 1 }],
  };
  const r = A.rgItems(todo, [0, 0, 0, 1], result, true, t);
  assert.deepStrictEqual(r.items, [
    { path: 'C:\\a\\1.mp3', values: { rgTrackGain: '1.00 dB', rgTrackPeak: '0.900000' }, cover: null },
    { path: 'C:\\a\\3.mp3', values: { rgTrackGain: '2.00 dB', rgTrackPeak: '0.800000' }, cover: null },
  ]);
  assert.deepStrictEqual(r.errors, ['2.mp3: afkodningsfejl 8000FFFF', '4.mp3: stille - ingen gain',
    'Album "X": albumgain er ikke skrevet, fordi 1 fil(er) ikke kunne måles.']);
  // a good album: album values on every member
  const ok = A.rgItems(todo.slice(0, 1), [0], { files: [result.files[0]], albums: [{ gain: '3.00 dB', peak: '0.900000', bad: 0 }] }, true, t);
  assert.deepStrictEqual(ok.items[0].values, { rgTrackGain: '1.00 dB', rgTrackPeak: '0.900000', rgAlbumGain: '3.00 dB', rgAlbumPeak: '0.900000' });
});

test('remove ReplayGain only touches files that have it', () => {
  const r = A.rgRemoveItems([tr('C:\\a\\1.mp3', { rgAlbumPeak: '0.5' }), tr('C:\\a\\2.mp3', {})]);
  assert.deepStrictEqual(r, [{ path: 'C:\\a\\1.mp3', values: { rgTrackGain: '', rgTrackPeak: '', rgAlbumGain: '', rgAlbumPeak: '' }, cover: null }]);
});

test('analysis skips only complete files', () => {
  const opt = { bpm: true, key: true, skip: true, decimals: 0, notation: 1 };
  const items = [tr('C:\\a\\1.mp3', { bpm: '120' }), tr('C:\\a\\2.mp3', { bpm: '120', initialKey: '8A' }), tr('C:\\a\\3.mp3')];
  const todo = A.analysisTodo(items, opt);
  assert.deepStrictEqual(todo, [items[0], items[2]]);
  const results = [{ bpm: 128.4, bpmSteady: true, key: 21, error: '' }, { bpm: 99.6, bpmSteady: false, key: -1, error: '' }];
  const r = A.analysisItems(todo, results, opt, t);
  assert.deepStrictEqual(r.items, [
    { path: 'C:\\a\\1.mp3', values: { initialKey: '8A' }, cover: null }, // its BPM is not overwritten
    { path: 'C:\\a\\3.mp3', values: { bpm: '100' }, cover: null },
  ]);
  assert.deepStrictEqual(r.vary, ['3.mp3 (100)']);
  assert.deepStrictEqual(r.noKey, ['3.mp3']);
  const e = A.analysisItems([items[2]], [{ bpm: 0, key: 5, error: 'for kort til tempo' }], opt, t);
  assert.deepStrictEqual([e.items, e.errors], [[], ['3.mp3: for kort til tempo']]);
});

test('convert keys', () => {
  const items = [tr('C:\\a\\1.mp3', { initialKey: 'Am' }), tr('C:\\a\\2.mp3', { initialKey: '8A' }), tr('C:\\a\\3.mp3', { initialKey: 'x' }), tr('C:\\a\\4.mp3')];
  const r = A.convertKeyItems(items, 1);
  assert.deepStrictEqual(r.items, [{ path: 'C:\\a\\1.mp3', values: { initialKey: '8A' }, cover: null }]);
  assert.strictEqual(r.total, 3);
  assert.deepStrictEqual(r.unknown, ['3.mp3: x']);
});
