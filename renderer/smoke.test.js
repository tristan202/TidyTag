'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

test('the tool tabs never give two elements the same id', () => {
  // the preview line was ${prefix}-preview and the button 'ft-preview': the click went to the line
  const src = fs.readFileSync(path.join(__dirname, 'panel.js'), 'utf8');
  const templated = [...src.matchAll(/id="\$\{prefix\}-([\w-]+)"/g)].flatMap((m) => ['rn-' + m[1], 'ft-' + m[1]]);
  const literal = [...src.matchAll(/id="((?:rn|ft)-[\w-]+)"/g)].map((m) => m[1]);
  const all = [...templated, ...literal];
  assert.deepStrictEqual(all.filter((id, i) => all.indexOf(id) !== i), []);
});

test('index.html has the app root', () => {
  const html = fs.readFileSync(path.join(__dirname, 'index.html'), 'utf8');
  assert.match(html, /<div id="app">/);
});

test('dialogs never use the menu bar\'s data-act attribute', () => {
  // menu.js refreshes every [data-act] in the page as a menu action; a dialog button with it broke saving
  const fs = require('node:fs');
  for (const f of ['tageditor.js', 'coversearch.js', 'multieditor.js', 'tracktools.js', 'forms.js', 'covers.js', 'dialog.js', 'genres.js', 'player.js', 'weblookup.js', 'analysis.js', 'exportimport.js', 'phone.js']) {
    assert.ok(!/data-act\b/.test(fs.readFileSync(require('node:path').join(__dirname, f), 'utf8')), f);
  }
});

test('the web lookup cannot switch source while a call runs, and loads releases from their own source', () => {
  // switching mid-search sent MusicBrainz ids to Discogs
  const src = require('node:fs').readFileSync(require('node:path').join(__dirname, 'weblookup.js'), 'utf8');
  const setBusy = src.slice(src.indexOf('function setBusy'), src.indexOf('async function job'));
  assert.match(setBusy, /\[name="source"\]/);
  assert.match(src, /API\.webRelease\(relSource,/);
});

test('the analysis progress window stops with Afbryd, as 1.2', () => {
  // 1.2's RunWorkBatch button is rsRGAfbryd; Annuller was a plan slip
  const src = require('node:fs').readFileSync(require('node:path').join(__dirname, 'analysis.js'), 'utf8');
  const prog = src.slice(src.indexOf('function progress'), src.indexOf('function actions'));
  assert.match(prog, /RS\.rsRGAfbryd/);
});

test('the analysis help texts show "&&" as one "&"', () => {
  // 1.2's label captions double '&' ("drum && bass"); the dialog showed both
  const src = require('node:fs').readFileSync(require('node:path').join(__dirname, 'analysis.js'), 'utf8');
  for (const k of ['rsRGHjaelp', 'rsAnalyseHjaelp']) assert.ok(src.includes(`label(t(RS.${k}))`), k);
});

test('the export/import dialog uses the written files after Skriv tags', () => {
  // the batch replaces the track objects; old ones made a second import compare against stale values
  const src = require('node:fs').readFileSync(require('node:path').join(__dirname, 'exportimport.js'), 'utf8');
  assert.ok(src.includes('all = X.freshTracks(all, msg)') && src.includes('subset = X.freshTracks(subset, msg)'));
});

test('the Alle/Ingen buttons only answer clicks inside a dialog', () => {
  // the file list's header mark is also [data-all]; a click on it threw, as it has no .modal around it
  const src = fs.readFileSync(path.join(__dirname, 'forms.js'), 'utf8');
  assert.ok(src.includes("closest('.modal [data-all], .modal [data-none]')"));
});
