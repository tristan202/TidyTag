'use strict';
const test = require('node:test');
const assert = require('node:assert');
const F = require('./tagfix.js');
const eq = assert.strictEqual;

// how a text looks when its bytes are read in the wrong character set
const utf8As = (s, enc) => (enc === 'latin1' ? Buffer.from(s, 'utf8').toString('latin1') : new TextDecoder(enc).decode(Buffer.from(s, 'utf8')));

test('UTF-8 shown as Latin-1, Windows-1252 or Mac is repaired', () => {
  for (const s of ['Rødgrød med fløde', 'Æble', 'Ærø Ål', 'Åse på Øen', 'Søren & Ærlig', 'Mötley Crüe', 'Beyoncé – Déjà Vu', 'Don’t']) {
    for (const enc of ['latin1', 'windows-1252', 'macintosh']) eq(F.autoFix(utf8As(s, enc)), s, enc);
  }
  eq(F.autoFix('RÃ¸dgrÃ¸d'), 'Rødgrød');
  eq(F.autoFix(utf8As(utf8As('Blå Øjne', 'latin1'), 'latin1')), 'Blå Øjne'); // broken twice
});

test('DOS text is repaired both ways', () => {
  eq(F.autoFix('R\x9Bdgr\x9Bd'), 'Rødgrød');
  eq(F.autoFix('K\x91rlighed p\x86 landet'), 'Kærlighed på landet');
  eq(F.autoFix('R°dgr°d'), 'Rødgrød');
  eq(F.autoFix('Kµrlighed'), 'Kærlighed');
  eq(F.autoFix('Bl├Ñ'), 'Blå');
  eq(F.autoFix('Don\x92t'), 'Don’t');
});

test('text that is right is never touched', () => {
  for (const s of ['Rødgrød med fløde', 'ÆØÅ æøå', 'Sigur Rós', 'Björk', 'Mötley Crüe', 'µ-Ziq', '25°C', 'N°5', 'Don’t Stop', 'Жуки',
    '久石譲', 'AC⚡DC', '¿Qué?', 'Ænima', 'naïve', 'Señor', '“Heroes”', 'X – Y…', '½', 'Straße', 'ÅRHUS', 'Łódź', '¡Hola! ¡Olé!', '«Été»', '„Grüße“', 'A – B – C', 'Beyoncé®', 'Ágætis Byrjun', 'DJ Ötzi', 'Ça ira', 'Ø', 'Å – Æ', 'Mø', 'BLÅ ØJNE', 'plain', '']) eq(F.autoFix(s), s);
});

test('the picker shows different readings, the right one among them', () => {
  const v = F.variants(['plain', 'BlÃ¥']);
  eq(v[0].name, 'UTF-8');
  eq(v[0].sample[0], 'Blå');
  eq(new Set(v.map((x) => x.sample.join())).size, v.length);
  assert.deepStrictEqual(F.variants(['plain']), []);
  const ru = F.variants(['Æóêè']).find((x) => x.sample[0] === 'Жуки');
  eq(F.fixText('Æóêè - x', ru.key), 'Жуки - x');
  eq(F.fixText('Rødgrød', 'windows-1252>utf-8'), 'Rødgrød'); // not UTF-8 bytes: left alone
  assert.ok(F.isLost('Bl\uFFFD') && !F.isLost('Blå'));
});

test('cleaning', () => {
  const all = { spaces: true, invisible: true, web: true, underscores: true, case: '' };
  const c = (s, key = 'title', opt = all) => F.cleanValue(key, s, opt);
  eq(c('  A   b\u200B\u00A0c '), 'A b c');
  eq(c('Song [www.site.com]'), 'Song');
  eq(c('Song - www.site.com'), 'Song');
  eq(c('Song (downloaded from https://x.y/z?a=1)'), 'Song');
  eq(c('mp3-hits.ru - Song'), 'Song');
  eq(c('My_Song_Name'), 'My Song Name');
  eq(c('www.site.com', 'comment'), '');
  for (const s of ['will.i.am', 'Mr. Net', 'S.O.S', 'A.M. to P.M.', 'Hey, St. Peter', '...Baby One More Time', '- 3 -']) eq(c(s), s);
  eq(c('line 1\n  line 2 ', 'lyrics'), 'line 1\n  line 2');
  eq(c('dON\'T stop (THE music)', 'title', { case: 'title' }), 'Don\'t Stop (The Music)');
  eq(c('ØL OG ÆBLER', 'title', { case: 'sentence' }), 'Øl og æbler');
  eq(c('ABC', 'comment', { case: 'lower' }), 'ABC');
  assert.deepStrictEqual(F.changes({ title: ' a', artist: 'b', url: ' www.x.com' }, (k, v) => c(v, k)), { title: 'a' });
});

test('MP3Gain steps', () => {
  eq(F.gainSteps('-6.00 dB', '1.0', 89, true), -4);
  eq(F.gainSteps('-6.00 dB', '1.0', 92, true), -2);
  eq(F.gainSteps('6.00 dB', '0.5', 89, true), 4);
  eq(F.gainSteps('6.00 dB', '0.9', 89, true), 0);
  eq(F.gainSteps('6.00 dB', '0.9', 89, false), 4);
  eq(F.gainSteps('0.30 dB', '0.9', 89, true), 0);
  eq(F.gainSteps('', '', 89, true), null);
});
