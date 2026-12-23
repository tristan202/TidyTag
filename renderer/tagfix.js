// Cleaning tags and repairing text shown in the wrong character set. Pure functions, so
// node --test can run them.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.TAGFIX = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // ---------- character sets ----------

  // DOS (CP850) 0x80..0xFF: browsers have no decoder for it
  const CP850 = 'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u00AD±‗¾¶§÷¸°¨·¹³²■\u00A0';
  const NAMES = {
    'utf-8': 'UTF-8', 'windows-1252': 'Windows-1252 (Latin-1)', cp850: 'DOS (CP850)', macintosh: 'Mac Roman',
    'windows-1250': 'Windows-1250', 'windows-1251': 'Windows-1251', 'windows-1253': 'Windows-1253',
    'koi8-r': 'KOI8-R', shift_jis: 'Shift-JIS', gbk: 'GBK', big5: 'Big5', 'euc-kr': 'EUC-KR',
  };

  /** Bytes -> text; null when they are not valid in that character set. */
  function decode(bytes, enc) {
    if (enc === 'cp850') return Array.from(bytes, (b) => (b < 128 ? String.fromCharCode(b) : CP850[b - 128])).join('');
    try {
      return new TextDecoder(enc, { fatal: true, ignoreBOM: true }).decode(Uint8Array.from(bytes));
    } catch { return null; }
  }

  const maps = {};
  /** character -> byte for a one-byte character set */
  function byteMap(enc) {
    if (maps[enc]) return maps[enc];
    const m = new Map();
    for (let b = 128; b < 256; b++) {
      const c = decode([b], enc);
      if (c) m.set(c, b);
    }
    // Latin-1 text keeps 0x80..0x9F as control characters
    if (enc === 'windows-1252') for (let b = 128; b < 160; b++) m.set(String.fromCharCode(b), b);
    return (maps[enc] = m);
  }

  /** `text` was read as `from` but is really `to`. Each run of special characters is converted on
      its own; one that does not fit is left as it is. */
  function convert(text, from, to) {
    const map = byteMap(from);
    // the bytes of a two-byte character set can also be plain ASCII letters
    const wide = ['shift_jis', 'gbk', 'big5', 'euc-kr'].includes(to);
    return text.replace(wide ? /[^]+/ : /[^\x00-\x7F]+/g, (run) => {
      const bytes = [];
      for (const c of run) {
        const b = c < '\x80' ? c.charCodeAt(0) : map.get(c);
        if (b === undefined) return run;
        bytes.push(b);
      }
      const r = decode(bytes, to);
      return r === null ? run : r;
    });
  }

  /** The repairs offered, the most likely first. */
  const REPAIRS = [
    ['windows-1252', 'utf-8'], ['cp850', 'utf-8'], ['macintosh', 'utf-8'],
    ['windows-1252', 'windows-1252'], // control characters that were quotes and dashes
    ['windows-1252', 'cp850'], ['cp850', 'windows-1252'],
    ['windows-1252', 'macintosh'], ['macintosh', 'windows-1252'], ['windows-1251', 'windows-1252'],
    ['windows-1252', 'windows-1250'], ['windows-1252', 'windows-1251'], ['windows-1252', 'windows-1253'], ['windows-1252', 'koi8-r'],
    ['windows-1252', 'shift_jis'], ['windows-1252', 'gbk'], ['windows-1252', 'big5'], ['windows-1252', 'euc-kr'],
  ];

  const isLetter = (c) => /\p{L}/u.test(c);
  /** How plausible the special characters look: right letters count up, symbols inside words down. */
  function score(text) {
    const s = Array.from(text);
    let n = 0;
    s.forEach((c, i) => {
      if (c < '\x80') return;
      const p = s[i - 1] || ' ', q = s[i + 1] || ' ';
      const [lp, lq] = [isLetter(p), isLetter(q)];
      if (/[\x80-\x9F\uFFFD\u2500-\u259F]/.test(c)) n -= 5;
      else if (/[A-Za-zÀ-ÖØ-öø-ſ]/.test(c)) {
        if (/\d/.test(p) || /\d/.test(q)) n -= 2;
        else if (/\p{Lu}/u.test(c) && (/\p{Ll}/u.test(p) || (lp && /\p{Ll}/u.test(q)))) n -= 3;
        else n += 2;
      } else if (/\p{L}/u.test(c)) n += /[A-Za-z]/.test(p + q) ? -3 : 2;
      else if (c === '’') n += lp ? 2 : -2;
      else if (lp && lq) n -= 3;
      else if (/[‘“„«¡¿]/.test(c) ? !/[\p{L}\d]/u.test(p) && q !== ' ' : /[”»…]/.test(c) ? !lq && p !== ' ' : /[–—]/.test(c) && p === ' ' && q === ' ') n += 2;
      else if (/[‘’“”«»„…–—•\u00A0¡¿©®™]/.test(c)) n += 0;
      else if (lp || lq) n -= 1;
    });
    return n;
  }

  /** The text repaired as well as can be guessed; the same text when nothing looks wrong. */
  function autoFix(text) {
    let cur = String(text);
    for (let round = 0; round < 3; round++) { // text can be broken more than once
      if (!/[^\x00-\x7F]/.test(cur)) break;
      const now = score(cur);
      const pick = (repairs, margin) => {
        let best = cur, top = now + margin;
        for (const [from, to] of repairs) {
          const r = convert(cur, from, to);
          if (r !== cur && score(r) > top) [best, top] = [r, score(r)];
        }
        return best;
      };
      // bytes that happen to be valid UTF-8 are a strong sign in themselves
      let best = pick(REPAIRS.slice(0, 3), 0);
      if (best === cur) best = pick(REPAIRS.slice(3, 9), 2);
      if (best === cur) break;
      cur = best;
    }
    return cur;
  }

  /** What the picker shows for some texts: [{ key, name, from, sample }], without doubles. */
  function variants(texts) {
    const odd = texts.filter((s) => /[^\x00-\x7F]/.test(s));
    // the texts that look worst first
    const sample = [...new Set(odd)].sort((a, b) => score(a) - score(b)).slice(0, 3);
    if (!sample.length) return [];
    const seen = new Set([sample.join('\n')]);
    const out = [];
    for (const [from, to] of REPAIRS) {
      const r = sample.map((s) => convert(s, from, to));
      const key = r.join('\n');
      if (seen.has(key) || /[\x80-\x9F]/.test(key)) continue;
      seen.add(key);
      out.push({ key: from + '>' + to, name: NAMES[to], from: NAMES[from], sample: r });
    }
    return out;
  }

  /** `how`: 'auto' or a variant's key */
  function fixText(text, how) {
    if (how === 'auto') return autoFix(text);
    const [from, to] = how.split('>');
    return convert(text, from, to);
  }

  /** Characters that were already replaced by U+FFFD when the file was written are gone. */
  const isLost = (s) => s.includes('\uFFFD');

  // ---------- cleaning ----------

  const TLD = 'com|net|org|info|biz|ru|ua|cc|ws|to|me|io|eu|dk|se|no|de|fr|it|es|nl|pl|uk|us|fm|tv|pro|site|online|club|top|xyz';
  const URL_ = `(?:https?:\\/\\/[^\\s\\])}>]+|www\\.[^\\s\\])}>]+|[a-z0-9][a-z0-9-]*(?:\\.[a-z0-9-]+)*\\.(?:${TLD})(?![\\w.]*\\w)(?:\\/[^\\s\\])}>]*)?)`;
  const LEAD = '(?:(?:downloaded|ripped|uploaded|encoded|tagged|free download|visit|hentet|from|by|at|fra|af)[\\s:]+)*';
  const AD_BRACKET = new RegExp(`\\s*[\\[({<]\\s*${LEAD}${URL_}\\s*[\\])}>]\\s*`, 'gi');
  const AD = new RegExp(`(^|[\\s_|~-])${LEAD}${URL_}`, 'gi');

  function removeWeb(s) {
    const r = s.replace(AD_BRACKET, ' ').replace(AD, '$1');
    return r === s ? s : r.replace(/ {2,}/g, ' ').replace(/^[\s_|~-]+|[\s_|~-]+$/g, '');
  }

  const removeInvisible = (s) => s.replace(/[\u00A0\u2000-\u200A\u202F\u205F\u3000]/g, ' ')
    // joiners stay between letters of scripts that need them
    .replace(/[\u200B\u2060\uFEFF\u00AD\u200E\u200F\u202A-\u202E\u2066-\u2069]/g, '')
    .replace(/[\x00-\x08\x0B\x0C\x0E-\x1F\x7F-\x9F]/g, '');

  const cap = (w) => w.replace(/\p{L}/u, (c) => c.toUpperCase());
  function setCase(s, mode) {
    const low = s.toLowerCase();
    if (mode === 'title') return low.replace(/[^\s(\[{"/&+-]+/g, cap);
    if (mode === 'sentence') return cap(low);
    if (mode === 'lower') return low;
    if (mode === 'upper') return s.toUpperCase();
    return s;
  }

  const CASE_FIELDS = ['title', 'artist', 'album', 'albumArtist', 'composer', 'genre'];
  const LONG = ['lyrics', 'comment']; // line breaks and layout stay
  // values that are technical, or a web address on purpose
  const SKIP = ['url', 'compilation', 'podcast', 'rgTrackGain', 'rgTrackPeak', 'rgAlbumGain', 'rgAlbumPeak'];

  /** opt: { spaces, invisible, web, underscores, case } */
  function cleanValue(key, value, opt) {
    let s = value;
    if (opt.invisible) s = removeInvisible(s);
    if (opt.underscores && !LONG.includes(key)) s = s.replace(/_/g, ' ');
    if (opt.web) s = LONG.includes(key) ? s.split('\n').map(removeWeb).join('\n') : removeWeb(s);
    if (opt.case && CASE_FIELDS.includes(key)) s = setCase(s, opt.case);
    if (opt.spaces) s = LONG.includes(key) ? s.trim() : s.replace(/\s+/g, ' ').trim();
    return s;
  }

  /** The fields of a file that change: { key: new value }; `fix(key, value)` gives the new value. */
  function changes(fields, fix) {
    const out = {};
    for (const [k, v] of Object.entries(fields)) {
      if (!v || SKIP.includes(k)) continue;
      const n = fix(k, v);
      if (n !== v) out[k] = n;
    }
    return out;
  }

  // ---------- MP3Gain ----------

  /** ReplayGain's reference (-18 LUFS) is mp3gain's 89 dB. */
  const REFERENCE = 89;
  /** Whole 1.5 dB steps from a measured gain ("-4.20 dB") and peak to `target` dB. With
      `noClip` a louder file stops where its peaks would be cut. null = not measured. */
  function gainSteps(gain, peak, target, noClip) {
    const g = parseFloat(gain);
    if (!Number.isFinite(g)) return null;
    let steps = Math.round((g + target - REFERENCE) / 1.5);
    const p = parseFloat(peak);
    if (noClip && steps > 0 && p > 0) steps = Math.max(0, Math.min(steps, Math.floor(4 * Math.log2(1 / p))));
    return steps || 0;
  }

  return { NAMES, convert, score, autoFix, variants, fixText, isLost, removeWeb, setCase, cleanValue, changes, gainSteps, REFERENCE };
});
