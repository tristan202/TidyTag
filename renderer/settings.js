// The Settings dialog (mainform ActSettingsExecute; the options from progoptions.pas). The pure
// part turns ini values into the dialog's values and back into ini changes; node --test runs it.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.SETTINGS = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // [opt, section, key, kind, default, min, max], in the order changes() lists them
  const KEYS = [
    ['albumArtist', 'Main', 'AlbumArtistRule', 'int', 0, 0, 2],
    ['keepDate', 'Editor', 'KeepTimestamp', 'bool', false],
    ['id3Unicode', 'Tags', 'ID3Unicode', 'bool', false],
    ['autoResize', 'Cover', 'AutoResize', 'bool', false],
    ['maxSide', 'Cover', 'MaxSide', 'int', 600, 50, 5000],
    ['quality', 'Cover', 'Quality', 'int', 90, 1, 100],
    ['toJpeg', 'Cover', 'ToJpeg', 'bool', false],
    ['autoFit', 'View', 'AutoFitColumns', 'bool', false],
    ['markLow', 'FileList', 'MarkLowBitrate', 'bool', false],
    ['lowBitrate', 'FileList', 'LowBitrate', 'int', 128, 8, 1000],
    ['markNoV1', 'FileList', 'MarkNoID3v1', 'bool', false],
    ['hideExt', 'FileList', 'HideExtensions', 'bool', false],
    ['grid', 'FileList', 'GridLines', 'bool', false],
    ['fontSize', 'FileList', 'FontSize', 'int', 0, 0, 24],
    ['fixedStart', 'Main', 'FixedStartFolder', 'bool', false],
    ['startFolder', 'Main', 'StartFolder', 'str', ''],
    ['playInternal', 'Player', 'Internal', 'bool', true],
    ['extInf', 'Playlist', 'ExtInf', 'bool', true],
    ['infoMask', 'Playlist', 'InfoMask', 'str', '%1 - %2'],
    ['fullPaths', 'Playlist', 'FullPaths', 'bool', false],
    ['plFolder', 'Playlist', 'Folder', 'str', ''],
    ['plName', 'Playlist', 'NameMask', 'str', '%f'],
    ['checkUpdates', 'Main', 'CheckUpdates', 'bool', true],
    ['confirmBatch', 'Main', 'ConfirmBatch', 'bool', true],
  ];
  // empty masks fall back to these (1.2: "if PlInfoMask = '' then ...")
  const NONEMPTY = { infoMask: '%1 - %2', plName: '%f' };

  const toBool = (v, d) => (v === null || v === undefined || v === '' ? d : !['0', 'false'].includes(String(v).toLowerCase()));
  const clamp = (v, d, lo, hi) => { const n = parseInt(v, 10); return Math.min(hi, Math.max(lo, Number.isFinite(n) ? n : d)); };

  /** The dialog's values: the ini keys, plus what comes from live state (`extra`). */
  // from: LoadAppOptions
  function read(get, extra = {}) {
    const o = { lang: get('Main', 'Language', ''), players: [], explorerMenu: false, subfolders: false, ...extra };
    for (const [opt, sec, key, kind, def, lo, hi] of KEYS) {
      const v = get(sec, key, null);
      o[opt] = kind === 'bool' ? toBool(v, def) : kind === 'int' ? clamp(v ?? def, def, lo, hi) : v === null ? def : String(v);
    }
    return o;
  }

  const norm = (opt, kind, v, def, lo, hi) => {
    if (kind === 'bool') return v ? '1' : '0';
    if (kind === 'int') return String(clamp(v, def, lo, hi));
    const s = String(v ?? '').trim();
    return s === '' && NONEMPTY[opt] ? NONEMPTY[opt] : s;
  };

  /** The ini keys that differ, in 1.2's spelling (booleans as 1/0). */
  // from: ActSettingsExecute (apply)
  function changes(before, after) {
    const out = [];
    for (const [opt, sec, key, kind, def, lo, hi] of KEYS) {
      const a = norm(opt, kind, before[opt], def, lo, hi), b = norm(opt, kind, after[opt], def, lo, hi);
      if (a !== b) out.push({ sec, key, value: b });
    }
    return out;
  }

  /** The players box: one "ext=program" per line; a line needs a name before '='. */
  const parsePlayers = (text) => String(text).split(/\r?\n/).map((l) => l.trim()).filter((l) => l.indexOf('=') > 0);

  /** The start folder to save: the field shows the open folder when none is set (as 1.2 did),
   *  and that shown value, left as it is, keeps the setting unset. */
  const startFolderValue = (saved, field, shown) => {
    const v = String(field).trim();
    return saved === '' && v === shown ? '' : v;
  };

  return { KEYS, read, changes, parsePlayers, startFolderValue };
});

(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t, label } = I18N;
  const RS = MENUDATA.rs;
  const L = (k) => label(t(RS[k]));
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
  const S = window.SETTINGS;
  const RANGE = Object.fromEntries(S.KEYS.filter((k) => k[3] === 'int').map((k) => [k[0], [k[5], k[6]]]));

  const chk = (name, rs, on, disabled = false) =>
    `<label class="chk-label"><input type="checkbox" name="${name}"${on ? ' checked' : ''}${disabled ? ' disabled' : ''}> ${esc(L(rs))}</label>`;
  const num = (name, rs, v) => `<div class="frow set-row"><span class="lbl">${esc(L(rs))}</span>` +
    `<input class="input set-num" type="number" name="${name}" min="${RANGE[name][0]}" max="${RANGE[name][1]}" value="${v}"></div>`;
  const text = (name, rs, v) => `<div class="frow set-row"><span class="lbl">${esc(L(rs))}</span>` +
    `<input class="input grow" name="${name}" value="${esc(v)}" spellcheck="false"></div>`;
  const radios = (name, legend, items, sel) => `<fieldset class="radio-group"><legend>${esc(legend)}</legend>${items.map(([v, txt]) =>
    `<label class="chk-label"><input type="radio" name="${name}" value="${esc(v)}"${String(v) === String(sel) ? ' checked' : ''}> ${esc(txt)}</label>`).join('')}</fieldset>`;
  const btn = (act, rs) => `<button class="btn set-btn" data-act="${act}">${esc(L(rs))}</button>`;

  /** host: { get, save, writeSection(sec, rows), players(), playerAvailable, folder, subfolders,
   *  toggleSubfolders(), applyViewOptions(), refreshMenu(), setLanguage(code),
   *  open: { genres, words, actions, token } }. Resolves to true for OK. */
  // from: ActSettingsExecute
  async function show(host) {
    const menu = await API.explorerMenuState().catch(() => ({ installed: false, allowed: false }));
    const before = S.read(host.get, { players: host.players(), explorerMenu: menu.installed, subfolders: host.subfolders });
    const o = before;
    const tabs = [['gen', 'rsGenerelt'], ['cov', 'rsCoverFane'], ['list', 'rsFillisteFane'], ['web', 'rsOmdoebningOgWeb'],
      ['play', 'rsAfspillereFane'], ['pl', 'rsPlaylisterFane']];
    const tabBar = tabs.map(([id, rs], i) => `<button class="tab${i ? '' : ' on'}" data-tab="${id}">${esc(L(rs))}</button>`).join('');
    const page = (id, html) => `<div class="tab-page set-page" data-page="${id}"${id === 'gen' ? '' : ' hidden'}>${html}</div>`;
    return new Promise((resolve) => {
      const m = FORMS.modal(`<h2>${esc(L('rsIndstillingerTitel'))}</h2><div class="tabs">${tabBar}</div>
        ${page('gen', `<div class="set-cols">
            ${radios('lang', L('rsSprogLanguage'), [['', L('rsAutomatiskWindowsSprog')], ...Object.entries(I18N.LANGS)], o.lang)}
            ${radios('albumArtist', L('rsAlbumkunstnerVedGem'), [[0, L('rsAlbumkunstnerIngen')], [1, L('rsAlbumkunstnerHvisTom')], [2, L('rsAlbumkunstnerAltid')]], o.albumArtist)}
          </div>
          ${chk('keepDate', 'rsBevarFilernesDatoVedGem', o.keepDate)}${chk('confirmBatch', 'rsBekraeftFlereFiler', o.confirmBatch)}${chk('id3Unicode', 'rsID3Unicode', o.id3Unicode)}
          ${chk('explorerMenu', 'rsStifinderMenu', o.explorerMenu, !menu.allowed)}${chk('checkUpdates', 'rsSoegOpdateringerVedStart', o.checkUpdates)}${btn('genres', 'rsGenreliste')}`)}
        ${page('cov', `${chk('autoResize', 'rsSkalerStoreCoverAutomatisk', o.autoResize)}${num('maxSide', 'rsStoersteSideSetting', o.maxSide)}
          ${num('quality', 'rsJpegKvalitetSetting', o.quality)}${chk('toJpeg', 'rsKonverterPngTilJpegSetting', o.toJpeg)}`)}
        ${page('list', `${chk('autoFit', 'rsTilpasKolonnerEfterMappeskift', o.autoFit)}${chk('subfolders', 'rsSoegIUndermapper', o.subfolders)}
          ${chk('markLow', 'rsMarkerLavBitrate', o.markLow)}${num('lowBitrate', 'rsGraenseKbit', o.lowBitrate)}
          ${chk('markNoV1', 'rsMarkerUdenID3v1', o.markNoV1)}${chk('hideExt', 'rsSkjulFiltypenavne', o.hideExt)}${chk('grid', 'rsGitterlinjer', o.grid)}
          ${num('fontSize', 'rsSkriftstoerrelse', o.fontSize)}
          ${radios('fixedStart', L('rsStartmappe'), [[0, L('rsSidsteMappe')], [1, L('rsFastMappe')]], o.fixedStart ? 1 : 0)}
          <input class="input set-wide" name="startFolder" value="${esc(o.startFolder || host.folder)}" spellcheck="false">`)}
        ${page('web', `${btn('words', 'rsOrdudskiftningerMenu')}${btn('actions', 'rsAdministrerHandlinger')}${btn('token', 'rsDiscogsTokenMenu')}`)}
        ${page('play', `<p class="notes">${esc(L('rsAfspillereHjaelp'))}</p>
          <textarea class="input set-players" name="players" spellcheck="false" wrap="off">${esc(o.players.join('\n'))}</textarea>
          ${chk('playInternal', 'rsAfspilIntern', o.playInternal, !host.playerAvailable)}`)}
        ${page('pl', `${chk('extInf', 'rsSkrivExtinf', o.extInf)}${text('infoMask', 'rsExtinfTekst', o.infoMask)}${chk('fullPaths', 'rsFuldeStier', o.fullPaths)}
          <div class="lbl">${esc(L('rsPlaylisteMappe'))}</div><input class="input set-wide" name="plFolder" value="${esc(o.plFolder)}" spellcheck="false">
          ${text('plName', 'rsHurtigGemNavn', o.plName)}<p class="notes">${esc(L('rsPlaylisteVarHjaelp'))}</p>`)}
        <div class="modal-buttons"><span class="grow"></span><button class="btn primary" data-ok>${esc(label(t('OK')))}</button>
          <button class="btn" data-cancel>${esc(label(t('Annuller')))}</button></div>`,
      { cls: 'form settings', onEscape: () => done(false), onEnter: () => ok() });
      const f = (n) => m.el.querySelector(`[name="${n}"]`);
      const radio = (n) => m.el.querySelector(`[name="${n}"]:checked`)?.value;
      function collect() {
        const a = { ...before };
        for (const [opt, , , kind] of S.KEYS) {
          const el = f(opt);
          if (el && el.type !== 'radio') a[opt] = kind === 'bool' ? el.checked : el.value;
        }
        a.albumArtist = Number(radio('albumArtist'));
        a.fixedStart = radio('fixedStart') === '1';
        a.startFolder = S.startFolderValue(before.startFolder, f('startFolder').value, host.folder);
        a.lang = radio('lang') ?? '';
        a.explorerMenu = f('explorerMenu').checked;
        a.subfolders = f('subfolders').checked;
        a.players = S.parsePlayers(f('players').value);
        return a;
      }
      let closed = false;
      function done(v) { if (closed) return; closed = true; m.close(); resolve(v); }
      // from: ActSettingsExecute (apply), in 1.2's order
      async function ok() {
        const a = collect();
        done(true);
        for (const c of S.changes(before, a)) host.save(c.sec, c.key, c.value);
        if (a.explorerMenu !== before.explorerMenu) {
          try { await API.explorerMenuSet(a.explorerMenu); } catch (e) { await DIALOG.info(t(RS.rsStifinderMenuFejl, String(e)), L('rsIndstillingerTitel')); }
        }
        if (a.players.join('\n') !== before.players.join('\n')) await host.writeSection('Players', a.players.map((v, i) => ['Item' + i, `"${v}"`]));
        host.applyViewOptions();
        host.refreshMenu();
        if (a.subfolders !== before.subfolders) host.toggleSubfolders(); // rescans
        if (a.lang !== before.lang) host.setLanguage(a.lang);
      }
      m.el.addEventListener('click', (e) => {
        const tb = e.target.closest('[data-tab]');
        if (tb) {
          m.el.querySelectorAll('[data-tab]').forEach((x) => x.classList.toggle('on', x === tb));
          m.el.querySelectorAll('[data-page]').forEach((p) => { p.hidden = p.dataset.page !== tb.dataset.tab; });
        } else if (e.target.closest('[data-ok]')) ok();
        else if (e.target.closest('[data-cancel]')) done(false);
        else {
          const b = e.target.closest('[data-act]');
          if (b) host.open[b.dataset.act]();
        }
      });
      m.el.querySelector('.tab.on').focus();
    });
  }

  S.show = show;
})();
