// Cleaning tags and repairing text shown in the wrong character set. Pure functions, so
// node --test can run them.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.TAGFIX = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // ---------- character sets ----------

  // DOS 0x80..0xFF: browsers have no decoders for these
  const DOS = {
    cp850: 'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u00AD±‗¾¶§÷¸°¨·¹³²■\u00A0',
    cp437: 'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u00A0',
  };
  const NAMES = {
    'utf-8': 'UTF-8', 'windows-1252': 'Windows-1252 (Latin-1)', cp850: 'DOS (CP850)', cp437: 'DOS (CP437)', macintosh: 'Mac Roman',
    'windows-1250': 'Windows-1250', 'windows-1251': 'Windows-1251', 'windows-1253': 'Windows-1253', 'windows-1257': 'Windows-1257', 'iso-8859-2': 'ISO-8859-2', 'iso-8859-15': 'ISO-8859-15',
    'koi8-r': 'KOI8-R', shift_jis: 'Shift-JIS', gbk: 'GBK', big5: 'Big5', 'euc-kr': 'EUC-KR',
  };

  /** Bytes -> text; null when they are not valid in that character set. */
  function decode(bytes, enc) {
    if (DOS[enc]) return Array.from(bytes, (b) => (b < 128 ? String.fromCharCode(b) : DOS[enc][b - 128])).join('');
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
    if (!DOS[enc] && enc !== 'macintosh') for (let b = 128; b < 160; b++) if (!m.has(String.fromCharCode(b))) m.set(String.fromCharCode(b), b);
    return (maps[enc] = m);
  }

  /** The UTF-8 letters among the characters of `run`; what is not part of one stays as it is. */
  function utf8Run(run, map) {
    const cs = Array.from(run);
    let out = '';
    for (let i = 0; i < cs.length;) {
      const lead = map.get(cs[i]);
      // the first half may have been made lower case since: Ã¥ -> ã¥
      const tries = [[lead, lead >= 0xF0 ? 4 : lead >= 0xE0 ? 3 : 2], [map.get(cs[i].toUpperCase()), 2]];
      let hit = null;
      for (const [b, n] of tries) {
        const bytes = [b, ...cs.slice(i + 1, i + n).map((c) => map.get(c))];
        const r = b >= 0xC2 && bytes.length === n && !bytes.includes(undefined) ? decode(bytes, 'utf-8') : null;
        if (r !== null) { hit = [r, n]; break; }
      }
      out += hit ? hit[0] : cs[i];
      i += hit ? hit[1] : 1;
    }
    return out;
  }

  /** `text` was read as `from` but is really `to`. Each run of special characters is converted on
      its own; one that does not fit is left as it is. */
  function convert(text, from, to) {
    const map = byteMap(from);
    if (to === 'utf-8') return text.replace(/[^\x00-\x7F]+/g, (run) => utf8Run(run, map));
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

  const ONE_BYTE = ['windows-1252', 'cp850', 'cp437', 'macintosh', 'windows-1250', 'iso-8859-2', 'windows-1251', 'windows-1253', 'windows-1257', 'iso-8859-15'];
  const pairs = (froms, tos) => froms.flatMap((f) => tos.map((t) => [f, t]));
  /** Repairs made without asking, the most likely first. Bytes that form UTF-8 are a strong sign. */
  const AUTO_UTF8 = pairs(ONE_BYTE, ['utf-8']);
  const AUTO = [
    ['windows-1252', 'windows-1252'], // control characters that were quotes and dashes
    ['windows-1252', 'cp850'], ['cp850', 'windows-1252'], ['cp437', 'windows-1252'],
    ['windows-1252', 'macintosh'], ['macintosh', 'windows-1252'], ['windows-1251', 'windows-1252'], ['windows-1253', 'windows-1252'],
  ];
  /** Everything the picker tries. */
  const REPAIRS = [...AUTO_UTF8, ...AUTO, ...pairs(ONE_BYTE, ['windows-1252', 'cp850', 'cp437', 'macintosh']),
    ...pairs(['windows-1252'], ['windows-1250', 'windows-1251', 'windows-1253', 'windows-1257', 'koi8-r', 'shift_jis', 'gbk', 'big5', 'euc-kr'])];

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
      let best = pick(AUTO_UTF8, 0);
      if (best === cur) best = pick(AUTO, 2);
      if (best === cur) break;
      cur = best;
    }
    return cur;
  }

  /** What the picker shows for some texts: [{ key, name, from, sample }], the most plausible first
      and without doubles. UTF-8 is always there, with no samples when it changes nothing. */
  function variants(texts) {
    // the texts that look worst first; what holds lost letters last
    const odd = [...new Set(texts.filter((s) => /[^\x00-\x7F]/.test(s)))].map((s) => [s, score(s) + (isLost(s) ? 1000 : 0)])
      .sort((a, b) => a[1] - b[1]).slice(0, 100).map((x) => x[0]);
    if (!odd.length) return [];
    // equally plausible: the letters most used in the languages of the app
    const rank = (s) => (score(s) + (s.match(/[æøåäöüéèàñçß]/gi) || []).length) / (s.match(/[^\x00-\x7F]/g) || [0]).length;
    const seen = new Set();
    const out = [];
    for (const [from, to] of REPAIRS) {
      const all = odd.map((s) => convert(s, from, to));
      const sample = all.filter((r, i) => r !== odd[i]);
      const key = all.join('\n');
      if (!sample.length || seen.has(key)) continue;
      seen.add(key);
      out.push({ key: from + '>' + to, name: NAMES[to], from: NAMES[from], sample: sample.slice(0, 3), rank: Math.max(...sample.map(rank)), sum: all.reduce((n, r) => n + rank(r), 0) });
    }
    out.sort((a, b) => (b.name === 'UTF-8') - (a.name === 'UTF-8') || b.rank - a.rank || b.sum - a.sum);
    if (out[0]?.name !== 'UTF-8') out.unshift({ key: 'windows-1252>utf-8', name: 'UTF-8', from: NAMES['windows-1252'], sample: [] });
    // one or two UTF-8 readings are enough at the top
    return out.filter((v, i) => v.name !== 'UTF-8' || i < 2);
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

  const removeInvisible = (s) => s.replace(/(?<!Ã)\u00A0|[\u2000-\u200A\u202F\u205F\u3000]/g, ' ')
    // joiners stay between letters of scripts that need them
    .replace(/[\u200B\u2060\uFEFF\u200E\u200F\u202A-\u202E\u2066-\u2069]/g, '')
    // U+0080..009F, and these two after Ã, are halves of letters that Ret tegnsæt can still repair
    .replace(/(?<!Ã)\u00AD|[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]/g, '');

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
    if (opt.spaces) s = LONG.includes(key) ? s.trim() : s.replace(/(?:(?<!Ã)\u00A0|[^\S\u00A0])+/g, ' ').trim();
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
