// TidyTag on Android: folders and files, and the tools as full pages. The commands are the PC's
// (api.js) plus MP3Gain and the app's own update (android/src-tauri/src).
(function () {
  'use strict';
  const { invoke } = window.__TAURI__.core;
  const { t, errText, LANGS } = I18N;
  const R = RENAMETOOLS;
  const F = TAGFIX;
  // Kotlin's side (MainActivity.kt); stand-ins for a window on the PC
  const OS = window.TidyTagAndroid || {
    hasAccess: () => true, askAccess() {}, volumes: () => '[{"name":"PC","path":"C:\\\\"}]', changed() {}, busy() {}, theme() {}, install: () => false,
  };

  // ---------- small helpers ----------

  /** An element; text is always set as text, never as HTML. */
  function h(tag, props, ...kids) {
    const [name, ...cls] = tag.split('.');
    const e = document.createElement(name || 'div');
    if (cls.length) e.className = cls.join(' ');
    for (const [k, v] of Object.entries(props || {})) {
      if (k in e && k !== 'list') e[k] = v;
      else if (v !== null && v !== undefined && v !== false) e.setAttribute(k, v);
    }
    e.append(...kids.flat(Infinity).filter((x) => x !== null && x !== undefined && x !== false));
    return e;
  }
  const ICONS = {
    back: 'M15 5l-7 7 7 7', gear: 'M4 7h10M18 7h2M4 17h2M10 17h10M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M6 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
    folder: 'M3 6.5A1.5 1.5 0 0 1 4.500 5H9l2 2.500h8.500A1.500 1.500 0 0 1 21 9v8.500a1.500 1.500 0 0 1-1.500 1.500h-15A1.500 1.500 0 0 1 3 17.500z',
    check: 'M5 12.500l4.500 4.500L19 7.500', edit: 'M4 20h4L19 9l-4-4L4 16zM13 7l4 4', refresh: 'M20 12a8 8 0 1 1-2.500-5.800M20 4v4.500h-4.500',
    toTag: 'M4 5h9M4 9h6M12 14l3 3 5-6M4 19h8', toName: 'M4 6h16M4 12h10M4 18h7M17 14v6M14 17h6',
    cover: 'M4 4h16v16H4zM4 16l5-5 4 4 3-3 4 4M15.500 8.500h.01', gain: 'M4 10v4h4l5 4V6L8 10zM16.500 9a4 4 0 0 1 0 6M19 6.500a8 8 0 0 1 0 11',
    clean: 'M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.500 2.500M15.500 15.500L18 18M18 6l-2.500 2.500M8.500 15.500L6 18', chars: 'M4 18L9 6l5 12M5.800 14h6.400M20 9v9M20 13.500a3 3 0 1 0 0 1.500',
  };
  function icon(name) {
    const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('aria-hidden', 'true');
    const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', ICONS[name]);
    s.append(p);
    return s;
  }
  const iconBtn = (name, label, onclick) => h('button.icon', { 'aria-label': label, onclick }, icon(name));
  const btn = (text, onclick, cls = '') => h('button.btn' + cls, { onclick }, text);
  function check(on, label, onchange) {
    const b = h('button.check', { role: 'checkbox', 'aria-checked': String(on), 'aria-label': label }, h('span.box', null, icon('check')));
    b.set = (v) => b.setAttribute('aria-checked', String(v));
    b.onclick = () => { const v = b.getAttribute('aria-checked') !== 'true'; b.set(v); onchange(v); };
    return b;
  }
  function option(on, label, onchange) {
    const b = h('button.opt', { role: 'checkbox', 'aria-checked': String(on) }, h('span.box', null, icon('check')), h('span', null, label));
    b.onclick = () => { const v = b.getAttribute('aria-checked') !== 'true'; b.setAttribute('aria-checked', String(v)); onchange(v); };
    return b;
  }
  const field = (label, input) => h('label.f', null, h('span', null, label), input);
  const select = (options, value, onchange) => {
    const s = h('select', { onchange: () => onchange(s.value) }, options.map(([v, text]) => h('option', { value: v }, text)));
    s.value = value;
    return s;
  };
  const text = (value, oninput, props) => h('input', { value, spellcheck: false, autocomplete: 'off', oninput: (e) => oninput(e.target.value), ...props });
  const base = (p) => p.replace(/^.*[\\/]/, '');
  const dirOf = (p) => p.replace(/[\\/][^\\/]*$/, '');
  const byName = (a, b) => a.localeCompare(b, I18N.lang, { numeric: true, sensitivity: 'base' });
  const later = (fn, ms = 250) => { let id; return () => { clearTimeout(id); id = setTimeout(fn, ms); }; };

  // the page's own settings; the ones the Rust side reads go to its ini too
  const store = {
    get(k, d) { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch { return d; } },
    set(k, v) { localStorage.setItem(k, JSON.stringify(v)); },
  };

  // ---------- pages, sheets and Android's back ----------

  const layers = []; // what "back" undoes, the newest last
  let waiting = [];
  let stopWork = null; // set while files are measured or written: "back" stops the work instead
  function layer(undo) { layers.push(undo); history.pushState({ n: layers.length }, ''); }
  addEventListener('popstate', () => {
    const n = history.state?.n || 0;
    if (stopWork && layers.length > n) { history.pushState({ n: layers.length }, ''); stopWork(); return; }
    while (layers.length > n) layers.pop()();
    waiting.splice(0).forEach((f) => f());
  });
  /** Closes the top layer; done when it is closed. */
  const back = () => new Promise((r) => { waiting.push(r); history.back(); });

  function page(title, body, foot) {
    const p = h('div.page', { role: 'dialog', 'aria-label': title },
      h('div.top', null, iconBtn('back', t('Tilbage'), back), h('h1', null, title)), h('div.body', null, h('div.pad', null, body)), foot && h('div.foot', null, foot));
    document.getElementById('over').append(p);
    layer(() => p.remove());
    return p;
  }

  /** A sheet from the bottom. `onclose` runs however it is closed. */
  function sheet(kids, onclose = () => {}) {
    const s = h('div.shade', { onclick: (e) => { if (e.target === s) back(); } }, h('div.sheet', { role: 'dialog' }, kids));
    document.getElementById('over').append(s);
    layer(() => { s.remove(); onclose(); });
    return s;
  }

  function ask(title, note, yes, cls = '.main') {
    return new Promise((done) => {
      let answer = false;
      sheet([h('h2', null, title), note && h('p.note', null, note), h('div.btns', null,
        yes && btn(t('Annuller'), back), btn(yes || t('OK'), () => { answer = true; back(); }, cls))], () => done(answer));
    });
  }
  const tell = (title, note) => ask(title, note, null);
  const failed = (e) => tell(t('Fejl'), errText(e));

  let toastId;
  function toast(msg, action, fn) {
    const el = document.getElementById('toast');
    el.replaceChildren(h('span', null, msg), action ? h('button', { onclick: () => { el.hidden = true; fn(); } }, action) : '');
    el.hidden = false;
    clearTimeout(toastId);
    toastId = setTimeout(() => { el.hidden = true; }, action ? 10000 : 4000);
  }

  // ---------- long jobs ----------

  let batchId = 0;
  /** Shows progress while `start(id)` runs. `event` carries { batchId, done, total }. */
  async function working(label, event, cancel, start) {
    const id = ++batchId;
    const bar = h('progress', { max: 1, value: 0 });
    const line = h('p.muted', { role: 'status' }, label);
    const s = h('div.shade', null, h('div.sheet', null, h('h2', null, label), line, bar, h('div.btns', null, btn(t('Afbryd'), () => stopWork?.()))));
    document.getElementById('over').append(s);
    stopWork = cancel;
    OS.busy(true);
    const off = await API.on(event, (p) => {
      if (p.batchId !== id) return;
      bar.max = p.total;
      bar.value = p.done;
      line.textContent = t('%d af %d', p.done, p.total);
    });
    try {
      return await start(id);
    } finally {
      off();
      stopWork = null;
      OS.busy(false);
      s.remove();
    }
  }

  /** Runs one of the write commands and takes the written files into the list. */
  async function write(label, start) {
    const done = await working(label, 'write-progress', API.writeCancel, async (id) => {
      let off;
      const result = new Promise((r) => { API.on('write-done', (d) => { if (d.batchId === id) r(d); }).then((f) => { off = f; }); });
      try {
        await start(id);
        return await result;
      } finally { off?.(); }
    });
    for (const tr of done.tracks) if (S.tracks.has(tr.path)) S.tracks.set(tr.path, tr);
    OS.changed(JSON.stringify(done.tracks.map((x) => x.path)));
    drawFiles();
    return done;
  }

  async function report(done) {
    const msg = done.cancelled ? t('Afbrudt: %d filer gemt', done.saved) : t('%d filer gemt', done.saved);
    if (done.failed) await tell(t('Nogle filer blev ikke gemt'), msg + '\n\n' + done.errors.map((e) => `${e.file}: ${errText(e.error)}`).join('\n'));
    else toast(done.skipped ? `${msg}  ·  ${t('%d uændret', done.skipped)}` : msg);
  }
  const writeTags = (items) => write(t('Gemmer'), (id) => API.writeTagsBatch(items, id));
  const item = (path, values, more) => ({ path, values, cover: null, ...more });

  // ---------- the folder ----------

  const S = { dir: '', dirs: [], tracks: new Map(), sel: new Set(), sub: false, scan: 0, reading: false, error: '', undo: null };
  let volumes = [];
  const el = {};

  function buildMain() {
    el.title = h('h1', null, 'TidyTag');
    el.up = iconBtn('back', t('Tilbage'), back);
    el.dirs = h('div');
    el.files = h('div');
    el.note = h('div.empty');
    el.all = h('button.chip', { onclick: () => {
      const on = S.sel.size < S.tracks.size;
      S.sel = new Set(on ? S.tracks.keys() : []);
      drawFiles();
    } });
    el.sub = h('button.chip', { onclick: () => { S.sub = !S.sub; load(S.dir); } }, t('Med undermapper'));
    el.count = h('span.grow', { role: 'status' });
    el.strip = h('div.strip', null, el.count, el.sub, el.all);
    el.which = h('span.grow');
    el.foot = h('div.foot', null, el.which, btn(I18N.label(t('Vær&ktøjer')), tools, '.main'));
    document.getElementById('app').replaceChildren(
      h('div.top', null, el.up, el.title, iconBtn('refresh', t('Opdater fillisten'), () => load(S.dir)), iconBtn('gear', t('Indstillinger'), settings)),
      el.strip, h('div.body', null, el.dirs, el.files, el.note), el.foot);
  }

  function enter(path) {
    const from = S.dir;
    layer(() => load(from));
    load(path);
  }

  async function load(path) {
    const scan = ++S.scan;
    await API.scanCancel();
    if (path !== S.dir) S.sub = false;
    Object.assign(S, { dir: path, dirs: [], tracks: new Map(), sel: new Set(), reading: !!path, error: '' });
    if (!path) S.dirs = volumes;
    draw();
    if (!path) return;
    store.set('dir', path);
    const dirs = await API.listDirs(path);
    if (scan !== S.scan) return;
    S.dirs = dirs.sort((a, b) => byName(a.name, b.name));
    draw();
    API.scanStart(path, S.sub, scan);
  }

  function draw() {
    const vol = volumes.find((v) => v.path === S.dir);
    el.title.textContent = S.dir ? (vol ? vol.name : base(S.dir)) : 'TidyTag';
    el.up.hidden = !layers.length;
    el.sub.classList.toggle('on', S.sub);
    el.sub.setAttribute('aria-pressed', String(S.sub));
    el.dirs.replaceChildren(...(S.sub ? [] : S.dirs).map((d) => h('div.row.dir', null,
      h('button.open', { onclick: () => enter(d.path) }, icon('folder'), h('span.txt', null, h('b', null, d.name))))));
    drawFiles();
  }

  const sorted = () => [...S.tracks.values()].sort((a, b) => (S.sub ? byName(a.path, b.path) : byName(a.fileName, b.fileName)));

  function fileRow(tr) {
    const f = tr.fields;
    const tags = [f.artist, f.title].filter(Boolean).join(' – ');
    const sub = tr.error ? errText(tr.error) : tags || t('Ingen tags');
    const row = h('div.row' + (S.sel.has(tr.path) ? '.sel' : ''), null,
      check(S.sel.has(tr.path), tr.fileName, (on) => { S.sel[on ? 'add' : 'delete'](tr.path); row.classList.toggle('sel', on); counts(); }),
      h('button.open', { onclick: () => editOne(tr) }, h('span.txt', null, h('b', null, tr.fileName), h('small' + (tr.error ? '.bad' : ''), null, sub)),
        tr.hasCover ? icon('cover') : ''));
    return row;
  }

  function drawFiles() {
    el.files.replaceChildren(...sorted().map(fileRow));
    counts();
  }

  function counts() {
    const n = S.tracks.size;
    el.strip.hidden = !S.dir;
    el.foot.hidden = !n;
    el.all.hidden = !n;
    el.all.textContent = S.sel.size < n ? t('Vælg alle') : t('Fravælg');
    el.count.textContent = S.reading ? t('Læser tags') + ' …' : t('%d filer', n);
    el.which.textContent = S.sel.size ? t('%d valgt', S.sel.size) : t('Alle %d filer', n);
    el.note.textContent = S.error ? errText(S.error) : S.reading || n || S.dirs.length ? '' : t('Ingen musikfiler her.');
    el.note.hidden = !el.note.textContent;
  }

  /** The files the tools work on: the ticked ones, or all when none is ticked. */
  const targets = () => sorted().filter((tr) => (!S.sel.size || S.sel.has(tr.path)) && !tr.error && TOOLS.canWriteTags(tr.path));

  const TOOL_LIST = () => [
    ['edit', t('Rediger tags'), t('Titel, kunstner, album og de andre felter'), (l) => (l.length === 1 ? editOne(l[0]) : editMany(l))],
    ['toTag', t('Tags fra filnavn'), t('Filnavnet deles op i felter'), fileToTag],
    ['toName', t('Filnavn fra tags'), t('Filerne omdøbes ud fra tags'), tagToFile],
    ['cover', t('Cover'), t('Hent, vælg, skalér eller fjern'), covers],
    ['gain', t('MP3Gain'), t('Samme lydstyrke uden tab af kvalitet'), gain],
    ['clean', t('Rens tags'), t('Mellemrum, usynlige tegn og webadresser'), clean],
    ['chars', t('Ret tegnsæt'), t('Når æ, ø og å vises som mærkelige tegn'), chars],
  ];

  function tools() {
    if (S.reading) { toast(t('Vent venligst, til alle tags er læst.')); return; }
    const list = targets();
    if (!list.length) { toast(t('Der er ingen filer at gemme.')); return; }
    sheet([h('h2', null, S.sel.size ? t('%d valgt', S.sel.size) : t('Alle %d filer', S.tracks.size)),
      TOOL_LIST().map(([ic, name, about, open]) => h('button.tool', { onclick: async () => { await back(); open(list); } },
        icon(ic), h('span.txt.wrap', null, h('b', null, name), h('small', null, about))))]);
  }

  // ---------- edit ----------

  const FIELDS = () => [
    ['title', t('Titel')], ['artist', t('Kunstner')], ['album', t('Album')], ['albumArtist', t('Albumkunstner')],
    ['year', t('År')], ['genre', t('Genre')], ['track', t('Spor')], ['disc', t('Disc')], ['comment', t('Kommentar')],
    ['composer', t('Komponist')], ['bpm', t('BPM')], ['initialKey', t('Toneart')], ['publisher', t('Pladeselskab')], ['catalogNo', t('Katalognr.')],
    ['remixer', t('Remixet af')], ['conductor', t('Dirigent')], ['copyright', t('Copyright')], ['url', 'URL'], ['lyrics', t('Sangtekst')],
  ];
  const NARROW = ['year', 'genre', 'track', 'disc'];
  const FIRST = 9; // the rest is under "Flere felter"

  /** Inputs for the fields. `values[k]` null = the files differ. Changed fields end up in `out`. */
  function fieldInputs(values, out) {
    const make = ([k, label]) => {
      const v = values[k];
      const long = k === 'lyrics' || k === 'comment';
      const i = h(long ? 'textarea' : 'input', { value: v ?? '', placeholder: v === null ? t('(forskellige værdier)') : '', autocomplete: 'off', spellcheck: false,
        list: k === 'genre' ? 'genres' : null, inputMode: k === 'bpm' ? 'decimal' : 'text' });
      i.oninput = () => {
        if (v !== null && i.value === (v || '')) delete out[k]; else out[k] = i.value;
        i.classList.toggle('changed', k in out);
      };
      return field(label, i);
    };
    const all = FIELDS();
    const head = all.slice(0, FIRST);
    return [head.filter(([k]) => !NARROW.includes(k) && k !== 'comment').map(make), h('div.two', null, head.filter(([k]) => NARROW.includes(k)).map(make)),
      make(head.find(([k]) => k === 'comment')), h('details', null, h('summary', null, t('Flere felter')), all.slice(FIRST).map(make)),
      h('datalist', { id: 'genres' }, genres.map((g) => h('option', { value: g })))];
  }
  let genres = [];

  const dataUrl = (c) => `data:${c.mime};base64,${c.data}`;
  const picture = (c) => (c ? h('img.cover', { src: dataUrl(c), alt: t('Cover') }) : h('div.cover', null, t('Intet cover')));

  async function editOne(tr) {
    let tag;
    try { tag = await API.readTag(tr.path); } catch (e) { return failed(e); }
    if (tag.track.error || !TOOLS.canWriteTags(tr.path)) return tell(tr.fileName, tag.track.error ? errText(tag.track.error) : t('Filtypen kan ikke gemmes'));
    const out = {};
    let pics = tag.pictures;
    const front = () => pics.find((p) => p.picType === 3) || pics[0];
    const cover = h('div');
    const drawCover = () => cover.replaceChildren(picture(front()), h('div.btns', null, btn(t('Vælg billede'), async () => {
      const c = await pickImage();
      if (!c) return;
      pics = [{ picType: 3, mime: c.mime, description: '', data: c.data }, ...pics.filter((p) => p !== front())];
      drawCover();
    }), front() && btn(t('Fjern'), () => { pics = pics.filter((p) => p !== front()); drawCover(); }, '.danger')));
    drawCover();
    const save = async () => {
      try {
        const n = await API.saveTag(tr.path, out, pics);
        S.tracks.set(tr.path, n);
        OS.changed(JSON.stringify([tr.path]));
        drawFiles();
        await back();
        toast(t('Gemt'));
      } catch (e) { failed(e); }
    };
    const info = [tr.codec, tr.bitrate && tr.bitrate + ' kbit/s', tr.tagTypes].filter(Boolean).join('  ·  ');
    page(tr.fileName, [cover, h('p.muted', null, info), fieldInputs(tag.track.fields, out)], [h('span.grow'), btn(t('Gem'), save, '.main')]);
  }

  function editMany(list) {
    const same = {};
    for (const [k] of FIELDS()) {
      const v = list[0].fields[k] || '';
      same[k] = list.every((tr) => (tr.fields[k] || '') === v) ? v : null;
    }
    const out = {};
    const save = async () => {
      if (!Object.keys(out).length) { toast(t('Intet er ændret.')); return; }
      const done = await writeTags(list.map((tr) => item(tr.path, out)));
      await back();
      report(done);
    };
    page(t('Rediger %d filer', list.length), [h('p.muted', null, t('Kun de felter, du ændrer, gemmes i alle filerne.')), fieldInputs(same, out)],
      [h('span.grow'), btn(t('Gem'), save, '.main')]);
  }

  // ---------- previews ----------

  const SHOWN = 300;
  /** A list of before/after rows, each with a tick. `rows`: [{ id, head, lines: [[label, old, new]], error }] */
  function preview(box, rows, off, changed) {
    box.replaceChildren(...rows.slice(0, SHOWN).map((r) => h('div.diff', null,
      r.error ? h('span.check') : check(!off.has(r.id), r.head, (on) => { off[on ? 'delete' : 'add'](r.id); changed(); }),
      h('span.txt.wrap', null, h('b', null, r.head), r.error && h('small.bad', null, r.error),
        (r.lines || []).map(([label, a, b]) => h('small', null, label ? label + ': ' : '', a !== null && h('del', null, a || t('(tom)')), a !== null && ' → ', h('ins', null, b || t('(tom)'))))))),
    rows.length > SHOWN ? h('p.muted.pad', null, t('… og %d mere', rows.length - SHOWN)) : '');
    changed();
  }

  const labels = () => Object.fromEntries(FIELDS());
  const fieldLines = (tr, values) => Object.entries(values).map(([k, v]) => [labels()[k] || k, tr.fields[k] || '', v]);

  /** The parts of a mask, tapped to insert them. */
  const VARS = ['%1|Kunstner', '%2|Titel', '%3|Album', '%aa|Albumkunstner', '%6|Spor', '%4|År', '%5|Genre', '%#|Disc', '%9|Kommentar', '%cp|Komponist', '%b|BPM', '%cat|Katalognr.'];
  const shown = (mask) => mask.replace(/\\/g, '/'); // folder levels, as Android writes them
  function maskInput(kind, changed) {
    const masks = store.get(kind, R.DEFAULT_MASKS[kind]);
    const i = text(shown(masks[0]), changed, { 'aria-label': t('Maske') });
    const put = (s) => {
      const at = document.activeElement === i || i.selectionStart ? i.selectionStart : i.value.length;
      i.setRangeText(s, at, i.selectionEnd > at ? i.selectionEnd : at, 'end');
      changed();
    };
    const vars = kind === 'FileToTagMasks' ? [...VARS, '%d|Spring over'] : VARS;
    const pick = select([['', t('Gemte masker')], ...masks.map((m) => [m, shown(m)])], '', (v) => { if (v) { i.value = shown(v); pick.value = ''; changed(); } });
    return {
      el: h('div', null, h('span.lab', null, t('Maske')), i, h('div.chips', null, vars.map((v) => {
        const [code, name] = v.split('|');
        // no focus change: the cursor stays where the part goes in
        return h('button.chip', { onpointerdown: (e) => e.preventDefault(), onclick: () => put(code) }, `${t(v).split('|')[1] || name}  ${code}`);
      })), pick),
      get value() { return i.value.replace(/\//g, '\\'); },
      keep() { store.set(kind, R.addMaskToHistory(masks, i.value.replace(/\//g, '\\'))); },
    };
  }
  const CASES = () => [['0', t('Uændret')], ['1', t('Hvert Ord Med Stort')], ['2', t('Første bogstav stort')], ['3', t('små bogstaver')], ['4', t('STORE BOGSTAVER')]];

  // ---------- tags from file names ----------

  function fileToTag(list) {
    const opt = store.get('f2t', { underscores: true, case: '0' });
    const box = h('div');
    const off = new Set();
    let items = [];
    const save = btn(t('Skriv tags'), async () => {
      mask.keep();
      const done = await writeTags(items.filter((x) => !off.has(x.path)));
      await back();
      report(done);
    }, '.main');
    const line = h('span.grow');
    let turn = 0;
    const refresh = async () => {
      const mine = ++turn;
      store.set('f2t', opt);
      const m = await API.matchFileNames(list.map((x) => x.path), mask.value, opt.underscores, Number(opt.case));
      if (mine !== turn) return;
      const r = R.f2tItems(list, m);
      items = r.items;
      const changed = new Map(items.map((x) => [x.path, x.values]));
      const rows = list.flatMap((tr, i) => {
        if (!m[i].ok) return [{ id: tr.path, head: tr.fileName, error: t('(filnavnet passer ikke til masken)') }];
        const v = changed.get(tr.path);
        return v ? [{ id: tr.path, head: tr.fileName, lines: fieldLines(tr, Object.fromEntries(Object.entries(v).filter(([k, x]) => x !== (tr.fields[k] || '')))) }] : [];
      });
      preview(box, rows, off, () => {
        const n = items.filter((x) => !off.has(x.path)).length;
        line.textContent = t('%d filer ændres', n);
        save.disabled = !n;
      });
    };
    const soon = later(refresh);
    const mask = maskInput('FileToTagMasks', soon);
    page(t('Tags fra filnavn'), [mask.el, option(opt.underscores, t('Erstat _ med mellemrum'), (v) => { opt.underscores = v; refresh(); }),
      field(t('Store/små bogstaver'), select(CASES(), opt.case, (v) => { opt.case = v; refresh(); })), h('h2', null, t('Forhåndsvisning')), box], [line, save]);
    refresh();
  }

  // ---------- file names from tags ----------

  async function moved(log) {
    OS.changed(JSON.stringify(log.flatMap((l) => [l.oldName, l.newName])));
    await load(S.dir);
  }

  async function undoRename() {
    const log = S.undo;
    S.undo = null;
    try {
      const r = await API.undoRename(log);
      await moved(r.restoredLog);
      if (r.errors.length) await tell(t('Fortryd omdøbning'), r.errors.map(errText).join('\n'));
      else toast(t('%d filer fik deres gamle navn igen', r.restored));
    } catch (e) { S.undo = log; failed(e); }
  }

  /** Renames the Ok rows of a plan and offers to undo it. */
  async function rename(rows) {
    const r = await API.executeRename(rows);
    if (r.log.length) S.undo = r.log;
    await moved(r.log);
    const bad = r.rows.filter((x) => x.status === 'Failed' || x.status === 'Exists');
    if (bad.length) await tell(t('Nogle filer blev ikke omdøbt'), bad.map((x) => `${base(x.oldName)}: ${t(R.STATUS_TEXT[x.status])}${x.detail ? ` (${errText(x.detail)})` : ''}`).join('\n'));
    if (r.log.length) toast(t('%d filer omdøbt', r.log.length), t('Fortryd'), undoRename);
  }

  /** The new name, with folders when it moves below the old folder. */
  const newShown = (o, n) => (n.startsWith(dirOf(o) + '/') ? n.slice(dirOf(o).length + 1) : n);

  function tagToFile(list) {
    const opt = store.get('t2f', { underscores: false, padTrack: true, case: '0' });
    const box = h('div');
    const off = new Set();
    let rows = [];
    const line = h('span.grow');
    const go = btn(t('Omdøb'), async () => {
      mask.keep();
      const chosen = rows.filter((r) => r.status === 'Ok' && !off.has(r.oldName));
      await back();
      try { await rename(chosen); } catch (e) { failed(e); }
    }, '.main');
    let turn = 0;
    const refresh = async () => {
      const mine = ++turn;
      store.set('t2f', opt);
      const r = await API.planRename(list, mask.value, { caseMode: Number(opt.case), underscores: opt.underscores, padTrack: opt.padTrack });
      if (mine !== turn) return;
      rows = r;
      preview(box, rows.filter((x) => x.status !== 'Unchanged').map((x) => ({ id: x.oldName, head: base(x.oldName),
        error: x.status === 'Ok' ? '' : t(R.STATUS_TEXT[x.status]) + (x.detail ? ': ' + t(x.detail) : ''), lines: x.status === 'Ok' ? [['', null, newShown(x.oldName, x.newName)]] : [] })), off, () => {
        const n = rows.filter((x) => x.status === 'Ok' && !off.has(x.oldName)).length;
        line.textContent = t('%d filer omdøbes', n);
        go.disabled = !n;
      });
    };
    const mask = maskInput('RenameMasks', later(refresh));
    page(t('Filnavn fra tags'), [S.undo && btn(t('Fortryd omdøbning'), async () => { await back(); undoRename(); }), mask.el,
      option(opt.padTrack, t('Spornummer med 2 cifre (%6)'), (v) => { opt.padTrack = v; refresh(); }),
      option(opt.underscores, t('Erstat mellemrum med _'), (v) => { opt.underscores = v; refresh(); }),
      field(t('Store/små bogstaver'), select(CASES(), opt.case, (v) => { opt.case = v; refresh(); })), h('h2', null, t('Forhåndsvisning')), box], [line, go]);
    refresh();
  }

  // ---------- covers ----------

  /** A picture from the phone as JPEG or PNG { mime, data }; null when none was chosen. */
  function pickImage() {
    return new Promise((done) => {
      const i = h('input', { type: 'file', accept: 'image/*' });
      i.oncancel = () => done(null);
      i.onchange = async () => {
        const f = i.files[0];
        if (!f) return done(null);
        try {
          const url = await new Promise((ok, no) => { const r = new FileReader(); r.onload = () => ok(r.result); r.onerror = () => no(r.error); r.readAsDataURL(f); });
          const m = /^data:(image\/(?:jpeg|png));base64,(.+)$/.exec(url);
          if (m && f.size < 16 * 1024 * 1024) return done({ mime: m[1], data: m[2] });
          // other formats (WebP, HEIC) become JPEG
          const img = h('img', { src: url });
          await img.decode();
          const c = h('canvas', { width: img.naturalWidth, height: img.naturalHeight });
          c.getContext('2d').drawImage(img, 0, 0);
          done({ mime: 'image/jpeg', data: c.toDataURL('image/jpeg', 0.92).split(',')[1] });
        } catch { await tell(t('Cover'), t('Billedet kunne ikke læses.')); done(null); }
      };
      i.click();
    });
  }

  const common = (list, k) => { const v = list[0].fields[k] || ''; return list.every((x) => (x.fields[k] || '') === v) ? v : ''; };
  const albums = (list) => new Set(list.map((x) => (x.fields.album || '').toLowerCase() + '|' + x.folder));

  function covers(list) {
    const now = h('div', null, picture(null));
    const first = list.find((x) => x.hasCover);
    if (first) API.readCover(first.path).then((c) => now.replaceChildren(picture(c)));
    const finish = async (work) => {
      try {
        const done = await work;
        await back();
        report(done);
      } catch (e) { failed(e); }
    };
    const use = async (c, info) => {
      if (!c) return;
      const ok = await new Promise((done) => {
        let answer = false;
        sheet([picture(c), info && h('p.muted', null, info), h('p', null, t('Sæt billedet som forside-cover i %d filer?', list.length)),
          h('div.btns', null, btn(t('Annuller'), back), btn(t('Gem'), () => { answer = true; back(); }, '.main'))], () => done(answer));
      });
      if (ok) await finish(writeTags(list.map((x) => item(x.path, {}, { cover: c.data }))));
    };
    const have = list.filter((x) => x.hasCover).length;
    const size = text(String(store.get('coverSide', 1000)), () => {}, { type: 'number', min: 100, max: 5000 });
    page(t('Cover'), [now, h('p.muted', { style: 'text-align:center' }, t('%d af %d filer har cover', have, list.length)),
      albums(list).size > 1 && h('p.warn', null, t('Filerne er fra flere album. Et nyt cover lægges i dem alle.')),
      h('div.btns', null, btn(t('Hent fra nettet'), () => webCover(list, use), '.main'), btn(t('Vælg billede'), async () => use(await pickImage())),
        btn(t('Brug mappens cover'), async () => {
          const dirs = [...new Set(list.map((x) => x.folder))];
          if (!(await API.folderCovers(dirs)).some(Boolean)) { toast(t('Intet cover fundet')); return; }
          finish(write(t('Gemmer'), (id) => API.coverToTagsBatch(list.map((x) => x.path), id)));
        }),
        btn(t('Gem som folder.jpg'), async () => {
          if (!first) { toast(t('Intet cover')); return; }
          try {
            let r = await API.coverAsFolder(first.path, false);
            if (!r.written) {
              if (!(await ask(t('Cover'), t('%s findes allerede. Overskriv?', base(r.target)), t('Overskriv')))) return;
              r = await API.coverAsFolder(first.path, true);
            }
            OS.changed(JSON.stringify([r.target]));
            toast(t('Gemt') + ': ' + base(r.target));
          } catch (e) { failed(e); }
        })),
      h('h2', null, t('Skalér cover')), field(t('Største side (pixel):'), size),
      btn(t('Skalér cover i filerne'), () => {
        const side = Math.min(5000, Math.max(100, Number(size.value) || 1000));
        store.set('coverSide', side);
        finish(write(t('Gemmer'), (id) => API.resizeFileCoversBatch(list.map((x) => x.path), { maxSide: side, quality: 90, toJpeg: true }, id)));
      }),
      h('h2', null, t('Fjern')), btn(t('Fjern alle cover-billeder'), async () => {
        if (await ask(t('Fjern alle cover-billeder'), t('Ændre %d filer?', list.length), t('Fjern'), '.danger')) finish(writeTags(list.map((x) => item(x.path, {}, { removeCovers: true }))));
      }, '.danger')]);
  }

  function webCover(list, use) {
    const artist = text(common(list, 'albumArtist') || common(list, 'artist'), () => {});
    const album = text(common(list, 'album'), () => {});
    const box = h('div', { role: 'status' });
    let turn = 0;
    const search = async () => {
      const mine = ++turn;
      if (!artist.value.trim() && !album.value.trim()) { box.replaceChildren(t('Skriv kunstner og/eller album')); return; }
      document.activeElement?.blur();
      box.replaceChildren(h('p.muted', null, t('Søger') + ' …'));
      try {
        const r = await API.webSearch(0, artist.value, album.value, '');
        if (mine !== turn) return;
        box.replaceChildren(...(r.length ? r.map((x) => h('button.pick', { onclick: async () => {
          const at = ++turn;
          toast(t('Henter cover...').trim());
          try {
            const c = await API.webCover(0, x.id, x.releaseGroupId, '');
            if (at !== turn) return;
            document.getElementById('toast').hidden = true;
            if (!c) { toast(t('Intet cover fundet')); return; }
            await back();
            use(c, `${x.title}  ·  ${c.width}×${c.height}`);
          } catch (e) { failed(e); }
        } }, h('b', null, x.title), h('small', null, [x.artist, x.date, x.country, x.formats].filter(Boolean).join('  ·  ')))) : [t('Intet fundet')]));
      } catch (e) { if (mine === turn) box.replaceChildren(h('p.bad', null, errText(e))); }
    };
    page(t('Hent fra nettet'), [field(t('Kunstner'), artist), field(t('Album'), album), btn(t('Søg'), search, '.main'), h('p.muted', { style: 'margin-top:12px' }, t('Der søges hos MusicBrainz.')), box]);
    if (album.value) search();
  }

  // ---------- MP3Gain ----------

  const isMp3 = (tr) => /\.mp3$/i.test(tr.path);

  async function gain(list) {
    const opt = store.get('gain', { target: 89, album: false, noClip: true });
    const paths = list.map((x) => x.path);
    const applied = await invoke('mp3gain_applied', { paths });
    const before = paths.filter((_, i) => applied[i]);
    const box = h('div');
    const line = h('span.grow');
    const off = new Set();
    let measured = null;
    let plan = [];
    const groupIds = [...albums(list)];
    const groups = list.map((x) => groupIds.indexOf((x.fields.album || '').toLowerCase() + '|' + x.folder));
    const db = (n) => (n > 0 ? '+' : '') + n.toFixed(1) + ' dB';

    const refresh = () => {
      store.set('gain', opt);
      if (!measured) return;
      plan = list.map((tr, i) => {
        const m = measured.files[i];
        const al = measured.albums[groups[i]];
        const [g, p] = opt.album ? [al.gain, al.peak] : [m.trackGain, m.trackPeak];
        const steps = F.gainSteps(g, p, opt.target, opt.noClip);
        const row = { tr, steps, id: tr.path, head: tr.fileName };
        if (steps === null) row.error = errText(m.error) || (opt.album && m.trackGain ? t('Albummet kunne ikke måles') : t('ingen lyd'));
        else {
          const now = F.REFERENCE - parseFloat(m.trackGain);
          if (isMp3(tr)) row.lines = [[t('Lydstyrke'), now.toFixed(1) + ' dB', `${(now + steps * 1.5).toFixed(1)} dB  (${db(steps * 1.5)})`]];
          else {
            row.values = { rgTrackGain: m.trackGain, rgTrackPeak: m.trackPeak, ...(al.gain ? { rgAlbumGain: al.gain, rgAlbumPeak: al.peak } : {}) };
            row.lines = [['ReplayGain', null, m.trackGain]];
            if (Object.entries(row.values).every(([k, v]) => tr.fields[k] === v)) return {};
          }
        }
        return row;
      }).filter((r) => r.error || r.values || r.steps);
      preview(box, plan, off, () => {
        const n = plan.filter((r) => !r.error && !off.has(r.id)).length;
        line.textContent = n || plan.length ? t('%d filer ændres', n) : t('Alle filerne har allerede den lydstyrke.');
        go.textContent = t('Ændr lydstyrke');
        go.disabled = !n;
      });
    };
    const measure = async () => {
      try {
        const r = await working(t('Måler lydstyrke'), 'analysis-progress', API.analysisCancel, (id) => API.rgMeasureBatch(paths, groups, id));
        if (r) { measured = r; refresh(); }
      } catch (e) { failed(e); }
    };
    const apply = async () => {
      const chosen = plan.filter((r) => !r.error && !off.has(r.id));
      const mp3 = chosen.filter((r) => isMp3(r.tr)).map((r) => ({ path: r.id, steps: r.steps }));
      const rest = chosen.filter((r) => !isMp3(r.tr)).map((r) => item(r.id, r.values));
      try {
        const parts = [];
        if (mp3.length) parts.push(await write(t('Ændrer lydstyrke'), (batchId) => invoke('mp3gain_batch', { items: mp3, batchId })));
        if (rest.length && !parts[0]?.cancelled) parts.push(await writeTags(rest));
        await back();
        report(parts.reduce((a, b) => ({ saved: a.saved + b.saved, failed: a.failed + b.failed, skipped: a.skipped + b.skipped, errors: [...a.errors, ...b.errors], cancelled: a.cancelled || b.cancelled })));
      } catch (e) { failed(e); }
    };
    const go = btn(t('Mål lydstyrke'), () => (measured ? apply() : measure()), '.main');
    line.textContent = t('%d filer', list.length);
    const target = text(String(opt.target), (v) => { const n = parseFloat(v); if (n >= 75 && n <= 105) { opt.target = n; refresh(); } }, { type: 'number', min: 75, max: 105, step: 0.5 });
    page(t('MP3Gain'), [
      h('p.muted', null, t('Lydstyrken ændres i selve MP3-filen i trin på 1,5 dB, uden at lyden kodes om. Det kan fortrydes. Andre filtyper får ReplayGain-tags i stedet.')),
      before.length > 0 && h('div.pick', null, t('%d af filerne er allerede ændret.', before.length), h('div.btns', null, btn(t('Tilbage til den oprindelige lydstyrke'), async () => {
        try {
          const done = await write(t('Ændrer lydstyrke'), (batchId) => invoke('mp3gain_undo_batch', { paths: before, batchId }));
          await back();
          report(done);
        } catch (e) { failed(e); }
      }))),
      field(t('Ønsket lydstyrke (dB, normalt 89)'), target),
      field(t('Tilpas'), select([['', t('Hver sang for sig')], ['1', t('Hele album (forskellene mellem sangene bevares)')]], opt.album ? '1' : '', (v) => { opt.album = !!v; refresh(); })),
      option(opt.noClip, t('Undgå forvrængning (hæv ikke for meget)'), (v) => { opt.noClip = v; refresh(); }), box], [line, go]);
  }

  // ---------- clean and character sets ----------

  /** A page whose preview comes from `fix(key, value)`; `names` also repairs the file names. */
  function fixPage(title, list, head, fix, names = () => false, always = () => false) {
    const box = h('div');
    const line = h('span.grow');
    const off = new Set();
    let plan = [];
    const refresh = () => {
      plan = list.flatMap((tr) => {
        const values = F.changes(tr.fields, fix);
        const stem = tr.fileName.replace(/\.[^.]*$/, '');
        const name = names() ? fix('fileName', stem) + tr.fileName.slice(stem.length) : tr.fileName;
        const lines = [...fieldLines(tr, values)];
        if (name !== tr.fileName) lines.push([t('Filnavn'), tr.fileName, name]);
        return lines.length || always() ? [{ tr, values, name, id: tr.path, head: tr.fileName, lines }] : [];
      });
      preview(box, plan, off, () => {
        const n = plan.filter((r) => !off.has(r.id)).length;
        line.textContent = plan.length ? t('%d filer ændres', n) : t('Intet at rette.');
        save.disabled = !n;
      });
    };
    const save = btn(t('Gem'), async () => {
      const chosen = plan.filter((r) => !off.has(r.id));
      try {
        const items = chosen.filter((r) => always() || Object.keys(r.values).length).map((r) => item(r.id, r.values));
        const done = items.length ? await writeTags(items) : null;
        const rows = done?.cancelled ? [] : chosen.filter((r) => r.name !== r.tr.fileName)
          .map((r) => ({ oldName: r.id, newName: dirOf(r.id) + '/' + r.name, status: 'Ok', detail: '' }));
        await back();
        if (done) await report(done);
        if (rows.length) await rename(rows);
      } catch (e) { failed(e); }
    }, '.main');
    page(title, [head(refresh), h('h2', null, t('Forhåndsvisning')), box], [line, save]);
    refresh();
  }

  function clean(list) {
    const opt = store.get('clean', { spaces: true, invisible: true, web: true, underscores: false, case: '' });
    fixPage(t('Rens tags'), list, (refresh) => {
      const set = (k) => (v) => { opt[k] = v; store.set('clean', opt); refresh(); };
      return [option(opt.spaces, t('Fjern overflødige mellemrum'), set('spaces')), option(opt.invisible, t('Fjern usynlige tegn'), set('invisible')),
        option(opt.web, t('Fjern webadresser og reklame'), set('web')), option(opt.underscores, t('Erstat _ med mellemrum'), set('underscores')),
        field(t('Store/små bogstaver'), select([['', t('Uændret')], ['title', t('Hvert Ord Med Stort')], ['sentence', t('Første bogstav stort')], ['lower', t('små bogstaver')], ['upper', t('STORE BOGSTAVER')]], opt.case, set('case')))];
    }, (k, v) => F.cleanValue(k, v, opt));
  }

  const ENCODINGS = () => [['', t('Som filen har nu')], ['1', 'UTF-16 (ID3v2.3)'], ['3', 'UTF-8 (ID3v2.4)']];
  const setEncoding = (v) => { store.set('encoding', v); API.settingsSet('Tags', 'ID3Encoding', v); };

  function chars(list) {
    const texts = list.flatMap((tr) => [...Object.values(tr.fields), tr.fileName]).filter(Boolean);
    let how = 'auto';
    let names = true;
    let again = false;
    fixPage(t('Ret tegnsæt'), list, (refresh) => {
      const variants = F.variants(texts).slice(0, 12);
      const box = h('div');
      const pick = (key, name, sample) => h('button.pick' + (how === key ? '.on' : ''), { 'aria-pressed': String(how === key), onclick: () => { how = key; drawPicks(); refresh(); } },
        h('b', null, name), sample.map((s) => h('span', { style: 'display:block' }, s)));
      const drawPicks = () => box.replaceChildren(pick('auto', t('Automatisk (anbefales)'), [t('Kun tekst, der ser forkert ud, rettes.')]),
        variants.length ? h('details', { open: how !== 'auto' }, h('summary', null, t('Vælg selv tegnsæt')), h('p.muted', null, t('Tryk på den linje, hvor teksten ser rigtig ud.')),
          variants.map((v) => pick(v.key, v.from === v.name ? v.name : `${v.name}  (${t('læst som %s', v.from)})`, v.sample.length ? v.sample : [t('Ændrer ikke noget i disse filer.')]))) : '');
      drawPicks();
      return [texts.some(F.isLost) && h('p.warn', null, t('Nogle bogstaver er gået tabt og vises som \uFFFD. De kan ikke genskabes; ret dem i hånden eller med Tags fra filnavn.')),
        box, option(names, t('Ret også filnavne'), (v) => { names = v; refresh(); }),
        list.some(isMp3) && field(t('Gem tekst i MP3-filer som'), select(ENCODINGS(), store.get('encoding', ''), (v) => { setEncoding(v); refresh(); })),
        list.some(isMp3) && option(again, t('Skriv teksten igen i alle filerne (når en anden afspiller viser den forkert)'), (v) => { again = v; refresh(); })];
    }, (k, v) => F.fixText(v, how), () => names, () => again);
  }

  // ---------- settings and update ----------

  const media = matchMedia('(prefers-color-scheme: light)');
  function theme() {
    const v = store.get('theme', 'auto');
    const light = v === 'light' || (v === 'auto' && media.matches);
    document.documentElement.dataset.theme = light ? 'light' : 'dark';
    OS.theme(light, getComputedStyle(document.documentElement).getPropertyValue('--panel').trim().replace(/^#(.)(.)(.)$/, '#$1$1$2$2$3$3'));
  }
  media.addEventListener('change', theme);

  function language() {
    I18N.setLang(I18N.effectiveLanguage(store.get('lang', ''), navigator.language));
    document.documentElement.lang = I18N.lang;
  }

  async function settings() {
    const version = await invoke('app_version');
    page(t('Indstillinger'), [
      field(t('Sprog'), select([['', t('Automatisk')], ...Object.entries(LANGS)], store.get('lang', ''), async (v) => {
        store.set('lang', v);
        language();
        await back();
        buildMain();
        draw();
        settings();
      })),
      field(t('Udseende'), select([['auto', t('Følg telefonen')], ['light', t('Lyst')], ['dark', t('Mørkt')]], store.get('theme', 'auto'), (v) => { store.set('theme', v); theme(); })),
      field(t('Gem tekst i MP3-filer som'), select(ENCODINGS(), store.get('encoding', ''), setEncoding)),
      option(store.get('keepTime', false), t('Bevar filernes dato ved gem'), (v) => { store.set('keepTime', v); API.settingsSet('Editor', 'KeepTimestamp', v ? 1 : 0); }),
      option(store.get('autoUpdate', true), t('Søg efter opdateringer, når TidyTag starter'), (v) => store.set('autoUpdate', v)),
      btn(t('Søg efter opdateringer'), () => update(false)), h('p.muted', { style: 'margin-top:16px' }, t('Version %s - fri software under GPL-3.0', version))]);
  }

  async function update(auto) {
    let u;
    try {
      u = await invoke('update_check');
      store.set('updateDay', new Date().toISOString().slice(0, 10));
    } catch (e) {
      if (!auto) failed(e);
      return;
    }
    if (!u) { if (!auto) toast(t('Du har den nyeste version (%s).', await invoke('app_version'))); return; }
    if (!(await ask(t('Opdatering'), t('TidyTag %s er klar.', u.version), t('Hent og installér')))) return;
    const off = await API.on('update-progress', ([done, total]) => { if (total) toast(t('Henter opdatering... %d%%', Math.floor((done * 100) / total))); });
    try {
      await invoke('update_download', { url: u.url });
      document.getElementById('toast').hidden = true;
      OS.install();
    } catch (e) { failed(e); } finally { off(); }
  }

  // ---------- start ----------

  /** The folder from last time, with its parents behind "back". */
  function begin() {
    volumes = JSON.parse(OS.volumes());
    buildMain();
    const last = store.get('dir', '');
    const root = volumes.find((v) => last === v.path || last.startsWith(v.path + '/')) || (volumes.length === 1 ? volumes[0] : null);
    const chain = root ? [root.path] : [];
    if (root) for (const part of last.slice(root.path.length).split('/').filter(Boolean)) chain.push(chain[chain.length - 1] + '/' + part);
    if (volumes.length > 1) chain.unshift('');
    chain.forEach((p, i) => { if (i) layer(() => load(chain[i - 1])); });
    load(chain[chain.length - 1] || '');
    if (store.get('autoUpdate', true) && store.get('updateDay', '') !== new Date().toISOString().slice(0, 10)) update(true);
  }

  function access() {
    if (OS.hasAccess()) { begin(); return; }
    document.getElementById('app').replaceChildren(h('div.top', null, h('h1', { style: 'margin-left:14px' }, 'TidyTag')), h('div.body', null, h('div.pad', null,
      h('h2', null, t('Giv TidyTag adgang til dine filer')),
      h('p', null, t('TidyTag skal kunne læse og ændre musikfilerne på telefonen. Slå adgangen til på den næste side, og gå så tilbage hertil.')),
      btn(t('Giv adgang'), () => OS.askAccess(), '.main'))));
    const again = () => { if (!document.hidden && OS.hasAccess()) { document.removeEventListener('visibilitychange', again); begin(); } };
    document.addEventListener('visibilitychange', again);
  }

  addEventListener('unhandledrejection', (e) => failed(e.reason));
  history.replaceState({ n: 0 }, '');
  language();
  theme();
  // covers from the web and from the camera are large: they are scaled down when saved
  API.settingsSet('Cover', 'AutoResize', 1);
  API.settingsSet('Cover', 'MaxSide', 1200);
  API.genreList().then((g) => { genres = g; });
  API.on('scan-batch', (b) => { if (b.scanId === S.scan) { for (const x of b.tracks) S.tracks.set(x.path, x); drawFiles(); } });
  API.on('scan-done', (d) => { if (d.scanId === S.scan) { S.reading = false; S.error = d.error; counts(); } });
  access();
})();
