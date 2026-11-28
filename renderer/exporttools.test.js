'use strict';
const test = require('node:test');
const assert = require('node:assert');
global.MENUDATA = require('./menudata.js');
global.LIST = require('./list.js');
global.TOOLS = require('./tools.js');
const X = require('./exporttools.js');

const t = (s, ...a) => a.reduce((r, x) => r.replace(/%[sd]/, String(x)), s);
const tr = (path, fields, more = {}) => ({
  path, folder: path.replace(/\\[^\\]*$/, ''), fileName: path.replace(/^.*\\/, ''), fileSize: 1000,
  fields: { album: 'Album', ...fields }, tagTypes: 'ID3v2.3', codec: 'MP3', hasCover: false, duration: 61, bitrate: 320, sampleRate: 44100, ...more,
});
// from: exporttest.lpr MakeInfo
const items = () => [
  tr('C:\\Musik\\a.mp3', { title: 'Semi;kolon "citat"', artist: 'Ærø Ålborg', lyrics: 'Vers\r\n"Omkvæd"' }),
  tr('C:\\Musik\\b.flac', { title: 'Linje 1\r\nLinje 2', artist: '漢字' }),
  tr('C:\\Andet\\a.mp3', { title: ' mellemrum foran', artist: 'Komma, her' }),
];
// what the exported CSV reads back as (Filnavn, Sti, Mappe, Titel, Kunstner)
const roundTrip = (its) => {
  const cols = X.columns(t).filter((c) => ['filename', 'path', 'folder', 'title', 'artist'].includes(c.key));
  const e = X.exportTable(its, cols, t);
  return [e.headers, ...e.rows];
};

test('import plan as exporttest', () => {
  const its = items();
  const T = roundTrip(its);
  let p = X.planImport(T, its, false, t);
  assert.strictEqual(p.rows.length, 3);
  // as exporttest: rows 1-2 are unchanged; row 3's ' mellemrum foran' is trimmed, so it changes
  assert.deepStrictEqual(p.rows.map((r) => r.status), ['unchanged', 'unchanged', 'change']);
  assert.match(p.info, /Titel, Kunstner/);
  assert.match(p.info, /Filer findes via "Sti"/);
  T[1][3] = 'Ny titel';
  T[3][4] = '';
  p = X.planImport(T, its, false, t);
  assert.strictEqual(p.rows[0].track, its[0]);
  assert.deepStrictEqual(p.rows[0].fields, ['title']);
  assert.strictEqual(p.rows[0].values.title, 'Ny titel');
  assert.strictEqual(p.rows[0].status, 'change');
  assert.strictEqual(p.rows[0].rowNo, 2);
  assert.ok(!p.rows[2].fields.includes('artist'));
  p = X.planImport(T, its, true, t);
  assert.ok(p.rows[2].fields.includes('artist'));
  assert.strictEqual(p.rows[2].values.artist, '');
});

test('only file name: english headers and ambiguity', () => {
  const its = items();
  const p = X.planImport([['Filnavn', 'Track #', 'Album Artist'], ['b.flac', '7/9', 'Diverse'], ['a.mp3', '1', 'X'], ['c.mp3', '1', 'X']], its, false, t);
  assert.strictEqual(p.rows[0].track, its[1]);
  assert.deepStrictEqual(p.rows[0].fields, ['track', 'albumArtist']);
  assert.strictEqual(p.rows[1].status, 'ambiguous');
  assert.strictEqual(p.rows[1].detail, 'a.mp3');
  assert.strictEqual(p.rows[2].status, 'noMatch');
  assert.strictEqual(p.rows[2].detail, 'c.mp3');
  const q = X.planImport([['Sti', 'Titel'], ['C:\\Ingen\\x.mp3', 'y'], ['c:\\musik\\B.FLAC', 'y']], its, false, t);
  assert.deepStrictEqual([q.rows[0].status, q.rows[0].detail], ['noMatch', 'C:\\Ingen\\x.mp3']);
  assert.strictEqual(q.rows[1].track, its[1]); // Windows names: case does not matter
});

test('missing Sti or Filnavn explains', () => {
  let p = X.planImport([['Titel', 'Kunstner'], ['a', 'b']], items(), false, t);
  assert.deepStrictEqual(p.rows, []);
  assert.match(p.info, /Sti/);
  p = X.planImport([['Sti', 'Noget'], ['a', 'b']], items(), false, t);
  assert.deepStrictEqual(p.rows, []);
  assert.match(p.info, /Ingen kolonneoverskrifter/);
  p = X.planImport([['Sti', 'Titel']], items(), false, t);
  assert.match(p.info, /ingen datarækker/);
});

test('read-only types are not written', () => {
  const its = [tr('C:\\x\\a.dsf', { title: 'old' })];
  const p = X.planImport([['Sti', 'Titel'], ['C:\\x\\a.dsf', 'new']], its, false, t);
  assert.strictEqual(p.rows[0].status, 'notWritable');
  assert.deepStrictEqual(X.writeItems(p.rows), []);
  assert.match(X.summary(p.rows, t), /0 ændres .* 1 kan ikke gemmes/);
});

test('write results map by path', () => {
  const its = [tr('C:\\x\\a.mp3', { title: 'a' }), tr('C:\\y\\a.mp3', { title: 'b' })];
  const p = X.planImport([['Sti', 'Titel'], ['C:\\x\\a.mp3', 'A'], ['C:\\y\\a.mp3', 'B']], its, false, t);
  assert.deepStrictEqual(X.writeItems(p.rows), [
    { path: 'C:\\x\\a.mp3', values: { title: 'A' }, cover: null }, { path: 'C:\\y\\a.mp3', values: { title: 'B' }, cover: null }]);
  X.applyWriteResult(p.rows, { tracks: [{ path: 'C:\\x\\a.mp3' }], errors: [{ file: 'a.mp3', error: 'låst' }] });
  assert.deepStrictEqual(p.rows.map((r) => [r.status, r.detail]), [['saved', ''], ['failed', 'låst']]);
  assert.strictEqual(X.summary(p.rows, t), '1 filer gemt   ·   1 fejl');
  assert.strictEqual(X.statusText(p.rows[1], t), 'Fejl: låst');
});

test('change text as 1.2', () => {
  const its = [tr('C:\\x\\a.mp3', { title: '', comment: 'a\r\nb' })];
  const long = 'x'.repeat(31);
  const p = X.planImport([['Sti', 'Kommentar', 'Titel'], ['C:\\x\\a.mp3', long, 'Ny']], its, false, t);
  assert.strictEqual(X.changeText(p.rows[0], t), `Titel: (tom) → Ny;  Kommentar: a / b → ${'x'.repeat(28)}…`);
});

test('cells and columns', () => {
  const cols = X.columns(t);
  assert.strictEqual(cols.length, 47);
  const c = (key) => cols.find((x) => x.key === key);
  const a = tr('C:\\Musik\\a.mp3', { title: 'T' }, { bitrate: 0, hasCover: true });
  assert.strictEqual(X.cellText(a, c('duration'), t), '1:01');
  assert.strictEqual(X.cellText(a, c('bitrate'), t), '');
  assert.strictEqual(X.cellText(a, c('cover'), t), 'Ja');
  assert.strictEqual(X.cellText(a, c('folder'), t), 'C:\\Musik');
  assert.strictEqual(X.cellText(a, c('size'), t), '1000');
  assert.strictEqual(X.cellText(a, c('replaygain_album_peak'), t), '');
  assert.strictEqual(c('key').field, 'initialKey');
  assert.strictEqual(c('catalog').caption, 'Katalognr.');
  assert.deepStrictEqual([...X.savedColumns('')], X.DEFAULT_COLS);
  assert.deepStrictEqual([...X.savedColumns('nothing,')], X.DEFAULT_COLS);
  assert.deepStrictEqual([...X.savedColumns('title,artist,')], ['title', 'artist']);
  assert.strictEqual(X.columnsIni(['title', 'artist']), 'title,artist,');
});

test('after writing, the plan compares against the written values', () => {
  // the write-done message carries the files read again; the dialog must use those
  const its = [tr('C:\\x\\a.mp3', { title: 'old' })];
  const T = [['Sti', 'Titel'], ['C:\\x\\a.mp3', 'new']];
  const p = X.planImport(T, its, false, t);
  const msg = { tracks: [tr('C:\\x\\a.mp3', { title: 'new' })], errors: [] };
  X.applyWriteResult(p.rows, msg);
  const fresh = X.freshTracks(its, msg);
  assert.strictEqual(fresh[0].fields.title, 'new');
  assert.strictEqual(p.rows[0].track.fields.title, 'new');
  assert.strictEqual(X.planImport(T, fresh, false, t).rows[0].status, 'unchanged');
});

test('two failed files with the same name keep their own reasons', () => {
  const its = [tr('C:\\x\\a.mp3', { title: 'a' }), tr('C:\\y\\a.mp3', { title: 'b' })];
  const p = X.planImport([['Sti', 'Titel'], ['C:\\x\\a.mp3', 'A'], ['C:\\y\\a.mp3', 'B']], its, false, t);
  X.applyWriteResult(p.rows, { tracks: [], errors: [{ file: 'a.mp3', error: 'låst' }, { file: 'a.mp3', error: 'skrivebeskyttet' }] });
  assert.deepStrictEqual(p.rows.map((r) => r.detail), ['låst', 'skrivebeskyttet']);
});
