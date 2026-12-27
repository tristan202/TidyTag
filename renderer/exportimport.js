// *Eksportér/importér tags* (exportimportform.pas + .lfm): export the list to CSV/TXT/HTML/XML
// with chosen columns, or import tag values from CSV/XLSX with a preview before writing.
// Columns, cells and the import plan are EXPORTTOOLS; the file formats are Rust's.
(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t, label } = I18N;
  const X = EXPORTTOOLS;
  const E = MENUDATA.unitRs.exportimport;
  const F = MENUDATA.unitRs.exportimportform;
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
  const errText = (e) => { const [s, ...a] = String(e).split('|'); return t(s, ...a); };
  const dirOf = (p) => p.replace(/[\\/][^\\/]*$/, '');
  const fileOf = (p) => p.replace(/^.*[\\/]/, '');
  // from: ExportFormatNames, ExportFormatExt
  const FORMATS = () => [t(E.rsCsvTilExcelSemikolon), t(E.rsCsvKomma), t(E.rsTekstTabulator), 'HTML-tabel', 'XML'];
  const EXT = ['csv', 'csv', 'txt', 'html', 'xml'];
  // the open dialog's filter (OpenTableDialog.Filter)
  const TABLE_FILTER = 'Regneark og CSV (*.xlsx;*.csv;*.txt)|*.xlsx;*.csv;*.txt|Alle filer (*.*)|*.*';
  const filters = (laz) => {
    const p = t(laz).split('|'), out = [];
    for (let i = 0; i + 1 < p.length; i += 2) out.push({ name: p[i], extensions: p[i + 1].split(';').map((x) => x.replace(/^\*\./, '')) });
    return out;
  };

  /** { all, subset, subsetCaption, prefer, host: { get, save, bool, write(items) -> Promise<write-done msg|null> } }.
   *  Resolves when the dialog is closed. */
  // from: TFormExportImport.Execute
  function open({ all, subset, subsetCaption, prefer, host }) {
    return new Promise((resolve) => {
      const cols = X.columns(t);
      const chosen = X.savedColumns(host.get('Export', 'Columns', ''));
      const fmt0 = Math.min(4, Math.max(0, Number(host.get('Export', 'Format', 0)) | 0));
      const scope0 = prefer && subset.length ? 0 : 1;
      let table = null, rows = [], writing = false;
      const tab = (id, text, on) => `<button class="tab${on ? ' on' : ''}" data-tab="${id}">${esc(t(text))}</button>`;
      const radio = (name, i, text, on) => `<label class="chk-label"><input type="radio" name="${name}" value="${i}"${on ? ' checked' : ''}> ${esc(text)}</label>`;
      const m = FORMS.modal(`<h2>${esc(t('Eksportér / importér tags'))}</h2>
        <div class="tabs">${tab('exp', 'Eksport', true)}${tab('imp', 'Import (CSV / XLSX)')}</div>
        <div class="tab-page ei-export" data-page="exp">
          <div class="ei-left">
            <fieldset class="radio-group"><legend>${esc(t('Format'))}</legend>${FORMATS().map((n, i) => radio('fmt', i, n, i === fmt0)).join('')}</fieldset>
            <fieldset class="radio-group"><legend>${esc(t('Filer'))}</legend>${radio('scope', 0, subsetCaption, scope0 === 0)}${radio('scope', 1, t(F.rsAlleFilerIListenD, all.length), scope0 === 1)}</fieldset>
            <label class="chk-label"><input type="checkbox" data-openafter${host.bool('Export', 'OpenAfter', true) ? ' checked' : ''}> ${esc(t('Åbn filen bagefter'))}</label>
            <span class="grow"></span>
            <button class="btn primary" data-ei="export">${esc(label(t('Eksportér...')))}</button>
          </div>
          <div class="ei-right">
            <div class="lbl">${esc(t('Kolonner:'))}</div>
            <div class="check-list ei-cols">${cols.map((c) => `<label class="chk-label"><input type="checkbox" data-col="${c.key}"${chosen.has(c.key) ? ' checked' : ''}> ${esc(c.caption)}</label>`).join('')}</div>
            <div class="frow"><button class="btn" data-ei="all">${esc(label(t('Alle')))}</button><button class="btn" data-ei="none">${esc(label(t('Ingen')))}</button>
              <button class="btn" data-ei="default">${esc(label(t('Standard')))}</button></div>
          </div>
        </div>
        <div class="tab-page ei-import" data-page="imp" hidden>
          <div class="frow"><span class="lbl">${esc(t('Fil:'))}</span><input class="input grow" data-file readonly>
            <button class="btn" data-ei="browse">${esc(label(t('Vælg fil...')))}</button></div>
          <label class="chk-label"><input type="checkbox" data-empty${host.bool('Import', 'EmptyClears', false) ? ' checked' : ''}> ${esc(t('Tomme celler rydder felterne'))}</label>
          <p class="notes" data-info>${esc(t('Vælg en CSV- eller XLSX-fil med en kolonne "Sti" eller "Filnavn" og kolonner med feltnavne (fx en eksport, du har rettet i Excel).'))}</p>
          <div class="track-list ei-rows"><table><thead><tr><th>${esc(t('Række'))}</th><th>${esc(t('Fil'))}</th><th>${esc(t('Ændringer'))}</th><th>${esc(t('Status'))}</th></tr></thead><tbody></tbody></table></div>
          <div class="frow"><span class="lbl grow" data-summary></span><button class="btn primary" data-ei="write" disabled>${esc(label(t('Skriv tags')))}</button></div>
        </div>
        <div class="modal-buttons"><span class="grow"></span><button class="btn" data-ei="close">${esc(label(t('Luk')))}</button></div>`,
      { cls: 'export-import', onEscape: () => close() });
      const q = (s) => m.el.querySelector(s);
      const checks = () => [...m.el.querySelectorAll('[data-col]')];

      // from: SaveOptions
      function saveOptions() {
        host.save('Export', 'Format', q('[name="fmt"]:checked').value);
        host.save('Export', 'OpenAfter', q('[data-openafter]').checked ? 1 : 0);
        host.save('Export', 'Columns', X.columnsIni(checks().filter((c) => c.checked).map((c) => c.dataset.col)));
        host.save('Import', 'EmptyClears', q('[data-empty]').checked ? 1 : 0);
      }
      function close() {
        if (writing) return;
        saveOptions();
        m.close();
        resolve();
      }

      // from: ButtonExportClick
      async function doExport() {
        const keys = new Set(checks().filter((c) => c.checked).map((c) => c.dataset.col));
        const use = cols.filter((c) => keys.has(c.key));
        if (!use.length) return DIALOG.info(t(F.rsVaelgMindstEnKolonne));
        const items = q('[name="scope"]:checked').value === '0' && subset.length ? subset : all;
        if (!items.length) return;
        const fmt = Number(q('[name="fmt"]:checked').value);
        const dir = dirOf(items[0].path);
        const path = await window.__TAURI__.dialog.save({ title: t('Eksportér'), defaultPath: dir + '\\' + fileOf(dir) + '.' + EXT[fmt],
          filters: [{ name: FORMATS()[fmt], extensions: [EXT[fmt]] }] });
        if (!path) return;
        saveOptions();
        const tb = X.exportTable(items, use, t);
        try {
          await API.exportTable(path, fmt, tb.headers, tb.keys, tb.rows);
        } catch (e) {
          return DIALOG.info(t(F.rsEksportenMislykkedes) + '\n' + errText(e));
        }
        if (q('[data-openafter]').checked) API.openDefault(path).catch((e) => DIALOG.info(errText(e)));
        else DIALOG.info(t(F.rsDFilerEksporteretTilS, items.length, path));
      }

      // from: ShowImportRows
      function showRows() {
        q('.ei-rows tbody').innerHTML = rows.map((r) => `<tr><td>${r.rowNo}</td><td>${esc(r.track ? fileOf(r.track.path) : r.detail)}</td>
          <td>${esc(X.changeText(r, t))}</td><td${r.status === 'failed' ? ' class="bad"' : ''}>${esc(X.statusText(r, t))}</td></tr>`).join('');
        q('[data-summary]').textContent = table ? X.summary(rows, t) : '';
        q('[data-ei="write"]').disabled = writing || !rows.some((r) => r.status === 'change');
      }
      // from: UpdateImportPreview
      function replan() {
        const p = X.planImport(table, all, q('[data-empty]').checked, t);
        rows = p.rows;
        q('[data-info]').textContent = p.info;
        showRows();
      }
      // from: ButtonBrowseClick
      async function browse() {
        const path = await window.__TAURI__.dialog.open({ filters: filters(TABLE_FILTER) });
        if (!path) return;
        q('[data-file]').value = path;
        try {
          table = await API.readTable(path);
        } catch (e) {
          table = null;
          rows = [];
          showRows();
          q('[data-info]').textContent = t(F.rsFilenKunneIkkeLaeses) + errText(e);
          return;
        }
        replan();
      }
      // from: ButtonImportWriteClick
      async function write() {
        const items = X.writeItems(rows);
        if (!items.length || !(await DIALOG.confirmBatch(t(F.rsImporterTags), t(F.rsSkrivDeImporteredeVaerdierI, items.length)))) return;
        saveOptions();
        writing = true;
        showRows();
        q('[data-summary]').textContent = t(F.rsSkriverS, '');
        let msg = null;
        try { msg = await host.write(items); } finally { writing = false; }
        if (msg) {
          X.applyWriteResult(rows, msg);
          all = X.freshTracks(all, msg);
          subset = X.freshTracks(subset, msg);
        }
        showRows();
      }

      m.el.addEventListener('click', (e) => {
        const tb = e.target.closest('[data-tab]');
        if (tb) {
          m.el.querySelectorAll('[data-tab]').forEach((x) => x.classList.toggle('on', x === tb));
          m.el.querySelectorAll('[data-page]').forEach((p) => { p.hidden = p.dataset.page !== tb.dataset.tab; });
          return;
        }
        const b = e.target.closest('[data-ei]');
        if (!b || b.disabled) return;
        const a = b.dataset.ei;
        if (a === 'all' || a === 'none') checks().forEach((c) => { c.checked = a === 'all'; });
        else if (a === 'default') checks().forEach((c) => { c.checked = X.DEFAULT_COLS.includes(c.dataset.col); });
        else if (a === 'export') doExport();
        else if (a === 'browse') browse();
        else if (a === 'write') write();
        else if (a === 'close') close();
      });
      q('[data-empty]').addEventListener('change', () => { if (table) replan(); });
    });
  }

  window.EXPORTIMPORT = { open };
})();
