// Planning ReplayGain and BPM/key batches (mainform RunReplayGain, ActAnalyzeExecute,
// ActConvertKeysExecute, ActRemoveReplayGainExecute) and the key notations (musicanalysis.pas).
// Pure: node --test runs it. Batch items are writeTagsBatch's { path, values, cover }.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.ANALYSISTOOLS = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  const MAJOR = ['C', 'Db', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B'];
  const MINOR = ['Cm', 'C#m', 'Dm', 'Ebm', 'Em', 'Fm', 'F#m', 'Gm', 'G#m', 'Am', 'Bbm', 'Bm'];
  const RG_FIELDS = ['rgTrackGain', 'rgTrackPeak', 'rgAlbumGain', 'rgAlbumPeak'];

  const field = (tr, k) => (tr.fields && tr.fields[k]) || '';
  const fileName = (tr) => tr.fileName || String(tr.path).replace(/^.*[\\/]/, '');
  const item = (tr, values) => ({ path: tr.path, values, cover: null });
  /** Rust errors are "<text>|<arg>|...". */
  const errText = (e, t) => { const [s, ...a] = String(e).split('|'); return t(s, ...a); };

  /** 0 = musical, 1 = Camelot, 2 = Open Key; '' outside 0..23. */
  // from: KeyName
  function keyName(key, notation) {
    if (!(key >= 0 && key <= 23)) return '';
    const minor = key >= 12, pc = key % 12, major = minor ? (pc + 3) % 12 : pc;
    if (notation === 1) return String((7 * major + 8) % 12 || 12) + (minor ? 'A' : 'B');
    if (notation === 2) return String((7 * major) % 12 + 1) + (minor ? 'm' : 'd');
    return minor ? MINOR[pc] : MAJOR[pc];
  }

  /** A key in any of the three notations (also 'A minor', 'Bbm', '08A'); -1 if unknown. */
  // from: ParseKey
  function parseKey(s) {
    let t = String(s || '').trim().toLowerCase().replace(/♯/g, '#').replace(/♭/g, 'b');
    if (!t) return -1;
    const num = /^(\d+)(.)$/.exec(t);
    if (/^\d/.test(t)) {
      if (!num) return -1;
      const n = parseInt(num[1], 10), c = num[2];
      if (n < 1 || n > 12) return -1;
      let pc;
      if (c === 'a' || c === 'b') pc = ((n - 8 + 12) * 7) % 12;
      else if (c === 'd' || c === 'm') pc = ((n - 1) * 7) % 12;
      else return -1;
      return c === 'b' || c === 'd' ? pc : 12 + (pc + 9) % 12;
    }
    let pc = 'C D EF G A B'.indexOf(t[0].toUpperCase());
    if (pc < 0 || t[0] === ' ') return -1;
    let i = 1;
    if (t[i] === '#') { pc += 1; i += 1; } else if (t[i] === 'b') { pc -= 1; i += 1; }
    pc = (pc + 12) % 12;
    t = t.slice(i).trim();
    if (['', 'maj', 'major', 'dur'].includes(t)) return pc;
    if (['m', 'min', 'minor', 'moll'].includes(t)) return 12 + pc;
    return -1;
  }

  /** Pascal Round: halves to even. */
  function roundEven(x) {
    const r = Math.round(x);
    return Math.abs(x % 1) === 0.5 && r % 2 !== 0 ? r - 1 : r;
  }

  // from: BpmText
  function bpmText(bpm, decimals) {
    if (!(bpm > 0)) return '';
    return decimals > 0 ? bpm.toFixed(decimals) : String(roundEven(bpm));
  }

  /** Album gain covers the files of one folder with the same album name. */
  // from: RGAlbumKey
  const rgAlbumKey = (tr) => String(tr.folder || '').toLowerCase() + '|' + field(tr, 'album').trim().toLowerCase();

  /** The files to measure and each one's album group (0, 1, ... in order of first appearance).
   *  With skipExisting, groups that are complete already are skipped as a whole. */
  // from: RunReplayGain (first part)
  function rgTodo(items, album, skipExisting) {
    const key = (tr) => (album ? rgAlbumKey(tr) : tr.path);
    const has = (tr) => field(tr, 'rgTrackGain') !== '' && (!album || field(tr, 'rgAlbumGain') !== '');
    const open = new Set(items.filter((tr) => !has(tr)).map(key));
    const todo = skipExisting ? items.filter((tr) => open.has(key(tr))) : items.slice();
    const ids = new Map();
    const groups = todo.map((tr) => {
      const k = rgAlbumKey(tr);
      if (!ids.has(k)) ids.set(k, ids.size);
      return ids.get(k);
    });
    return { todo, groups };
  }

  /** The batch items from rgMeasureBatch's result, and the problems to report. */
  // from: RunReplayGain (second part)
  function rgItems(todo, groups, result, album, t) {
    const errors = [];
    const values = todo.map((tr, i) => {
      const f = result.files[i];
      if (f.error) errors.push(fileName(tr) + ': ' + errText(f.error, t));
      else if (!f.trackGain) errors.push(fileName(tr) + ': ' + t('stille - ingen gain'));
      else return { rgTrackGain: f.trackGain, rgTrackPeak: f.trackPeak };
      return null;
    });
    if (album) {
      result.albums.forEach((a, g) => {
        const idx = groups.map((gr, i) => (gr === g ? i : -1)).filter((i) => i >= 0);
        const good = idx.filter((i) => values[i]);
        const bad = idx.length - good.length;
        if (bad > 0 || !good.length) {
          if (good.length) errors.push(t('Album "%s": albumgain er ikke skrevet, fordi %d fil(er) ikke kunne måles.', field(todo[idx[idx.length - 1]], 'album'), bad));
          return;
        }
        if (!a.gain) return;
        for (const i of idx) Object.assign(values[i], { rgAlbumGain: a.gain, rgAlbumPeak: a.peak });
      });
    }
    return { items: todo.map((tr, i) => values[i] && item(tr, values[i])).filter(Boolean), errors };
  }

  /** Clears the four ReplayGain fields on the files that have any. */
  // from: ActRemoveReplayGainExecute
  function rgRemoveItems(items) {
    return items.filter((tr) => RG_FIELDS.some((k) => field(tr, k) !== ''))
      .map((tr) => item(tr, Object.fromEntries(RG_FIELDS.map((k) => [k, '']))));
  }

  /** opt: { bpm, key, skip, decimals, notation }. A file is skipped only when every chosen field has a value. */
  // from: ActAnalyzeExecute (first part)
  function analysisTodo(items, opt) {
    return items.filter((tr) => !(opt.skip && (!opt.bpm || field(tr, 'bpm').trim()) && (!opt.key || field(tr, 'initialKey').trim())));
  }

  // from: ActAnalyzeExecute (second part)
  function analysisItems(todo, results, opt, t) {
    const vary = [], noKey = [], errors = [], items = [];
    todo.forEach((tr, i) => {
      const r = results[i], name = fileName(tr), values = {};
      if (r.error) { errors.push(name + ': ' + errText(r.error, t)); return; }
      if (opt.bpm && r.bpm > 0 && !(opt.skip && field(tr, 'bpm').trim())) {
        values.bpm = bpmText(r.bpm, opt.decimals);
        if (!r.bpmSteady) vary.push(name + ' (' + values.bpm + ')');
      }
      if (opt.key && !(opt.skip && field(tr, 'initialKey').trim())) {
        if (r.key < 0) noKey.push(name);
        else values.initialKey = keyName(r.key, opt.notation);
      }
      if (Object.keys(values).length) items.push(item(tr, values));
    });
    return { items, vary, noKey, errors };
  }

  /** Rewrites the keys in another notation; total = files with a key. */
  // from: ActConvertKeysExecute
  function convertKeyItems(items, notation) {
    const out = [], unknown = [];
    let total = 0;
    for (const tr of items) {
      const old = field(tr, 'initialKey');
      if (!old.trim()) continue;
      total += 1;
      const k = parseKey(old);
      if (k < 0) { unknown.push(fileName(tr) + ': ' + old); continue; }
      const nk = keyName(k, notation);
      if (nk !== old) out.push(item(tr, { initialKey: nk }));
    }
    return { items: out, total, unknown };
  }

  return { keyName, parseKey, bpmText, rgAlbumKey, rgTodo, rgItems, rgRemoveItems, analysisTodo, analysisItems, convertKeyItems, RG_FIELDS };
});
