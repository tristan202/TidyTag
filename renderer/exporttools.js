// Export columns, cell texts and the import plan (exportimport.pas: AllExportColumns,
// ExportCellText, MapHeader, PlanImport; exportimportform.pas: ChangeText, ShowImportRows,
// LoadOptions). Pure: node --test runs it. The file formats are Rust's (core/src/export.rs).
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory(require('./menudata.js'), require('./list.js'), require('./tools.js'));
  else root.EXPORTTOOLS = factory(root.MENUDATA, root.LIST, root.TOOLS);
})(typeof self !== 'undefined' ? self : this, function (MENUDATA, LIST, TOOLS) {
  'use strict';
  const E = MENUDATA.unitRs.exportimport;
  const F = MENUDATA.unitRs.exportimportform;
  const FIELDS = Object.keys(MENUDATA.fieldCaptions);
  // from: FieldKeys (the XML names, also accepted as import headers), in TTagField order
  const FIELD_KEYS = ['title', 'artist', 'album', 'year', 'track', 'disc', 'genre', 'comment', 'albumartist', 'composer', 'bpm',
    'lyrics', 'conductor', 'lyricist', 'origartist', 'remixer', 'label', 'catalog', 'isrc', 'copyright', 'encodedby', 'url',
    'grouping', 'subtitle', 'mood', 'key', 'sorttitle', 'sortartist', 'sortalbumartist', 'sortalbum', 'sortcomposer', 'compilation',
    'podcast', 'replaygain_track_gain', 'replaygain_track_peak', 'replaygain_album_gain', 'replaygain_album_peak'];
  // from: DefaultCols
  const DEFAULT_COLS = ['filename', 'path', 'title', 'artist', 'album', 'year', 'track', 'disc', 'genre', 'albumartist', 'comment', 'duration'];
  // Pascal's Trim: characters <= ' ' only
  const ptrim = (s) => String(s ?? '').replace(/^[\u0000- ]+|[\u0000- ]+$/g, '');
  const sameName = (a, b) => a.toLowerCase() === b.toLowerCase(); // SameFileName on Windows
  const fileOf = (p) => p.replace(/^.*[\\/]/, '');
  const dirOf = (p) => p.replace(/[\\/][^\\/]*$/, '');

  // from: AllExportColumns
  function columns(t) {
    const c = (caption, key, kind, field = '') => ({ caption, key, kind, field });
    return [
      c(t(E.rsFilnavn), 'filename', 'fileName'), c(t(E.rsSti), 'path', 'path'), c(t(E.rsMappe), 'folder', 'folder'),
      ...FIELDS.map((f, i) => c(t(MENUDATA.fieldCaptions[f]), FIELD_KEYS[i], 'field', f)),
      c(t(E.rsVarighed), 'duration', 'duration'), c(t(E.rsBitrate), 'bitrate', 'bitrate'), c(t(E.rsSamplerate), 'samplerate', 'sampleRate'),
      c(t(E.rsCodec), 'codec', 'codec'), c(t(E.rsStoerrelseByte), 'size', 'size'), c(t(E.rsCover), 'cover', 'cover'),
      c('Tag-typer', 'tagtypes', 'tagTypes'),
    ];
  }

  // from: ExportCellText
  function cellText(tr, col, t) {
    switch (col.kind) {
      case 'fileName': return fileOf(tr.path);
      case 'path': return tr.path;
      case 'folder': return dirOf(tr.path);
      case 'field': return tr.fields[col.field] || '';
      case 'duration': return LIST.formatDuration(tr.duration);
      case 'bitrate': return tr.bitrate > 0 ? String(tr.bitrate) : '';
      case 'sampleRate': return tr.sampleRate > 0 ? String(tr.sampleRate) : '';
      case 'codec': return tr.codec || '';
      case 'size': return String(tr.fileSize ?? 0);
      case 'cover': return t(tr.hasCover ? E.rsJa : E.rsNej);
      case 'tagTypes': return tr.tagTypes || '';
      default: return '';
    }
  }

  /** What export_table gets: the captions, the XML names and each file's cells. */
  const exportTable = (items, cols, t) =>
    ({ headers: cols.map((c) => c.caption), keys: cols.map((c) => c.key), rows: items.map((tr) => cols.map((c) => cellText(tr, c, t))) });

  /** [Export] Columns: keys each followed by ','; empty or nothing known → the defaults. */
  // from: LoadOptions
  function savedColumns(ini) {
    const known = new Set(FIELD_KEYS.concat(DEFAULT_COLS, ['folder', 'bitrate', 'samplerate', 'codec', 'size', 'cover', 'tagtypes']));
    const keys = String(ini || '').split(',').filter((k) => known.has(k));
    return new Set(keys.length ? keys : DEFAULT_COLS);
  }
  const columnsIni = (keys) => keys.map((k) => k + ',').join('');

  // from: NormalizeHeader
  const normalize = (s) => ptrim(s).toLowerCase().replace(/[ ._-]/g, '');
  // from: MapHeader — English names other programs (and Tag&Rename) use
  const ALIASES = [['track#', 'track'], ['tracknumber', 'track'], ['disc#', 'disc'], ['discnumber', 'disc'], ['albumartist', 'albumartist'],
    ['band', 'albumartist'], ['date', 'year'], ['publisher', 'label'], ['catalog#', 'catalog'], ['catalognumber', 'catalog'],
    ['initialkey', 'key'], ['origartist', 'origartist'], ['originalartist', 'origartist'], ['encoded by', 'encodedby'], ['remixedby', 'remixer'],
    ['lyric', 'lyrics'], ['unsyncedlyrics', 'lyrics'], ['website', 'url'], ['tempo', 'bpm'], ['content group', 'grouping']];
  function mapHeader(h, t) {
    let n = normalize(h);
    if (['sti', 'path', 'filepath', 'fuldsti'].includes(n)) return { kind: 'path' };
    if (['filnavn', 'filename', 'file', 'fil'].includes(n)) return { kind: 'fileName' };
    for (const [a, k] of ALIASES) if (normalize(a) === n) n = k;
    const i = FIELDS.findIndex((f, j) => normalize(t(MENUDATA.fieldCaptions[f])) === n || FIELD_KEYS[j] === n);
    return i >= 0 ? { kind: 'field', field: FIELDS[i] } : { kind: 'ignore' };
  }

  /** Matches the rows to `items` by "Sti", else by a unique "Filnavn", and works out which
   *  fields change. emptyClears: an empty cell clears the field (otherwise it is ignored). */
  // from: PlanImport
  function planImport(table, items, emptyClears, t) {
    if (!table || table.length < 2) return { rows: [], info: t(E.rsFilenHarIngenDataraekker) };
    const head = table[0].map((h) => mapHeader(h, t));
    const pathCol = head.findIndex((h) => h.kind === 'path');
    const nameCol = head.findIndex((h) => h.kind === 'fileName');
    if (pathCol < 0 && nameCol < 0) return { rows: [], info: t(E.rsDerManglerEnKolonneSti) };
    const used = FIELDS.filter((f) => head.some((h) => h.kind === 'field' && h.field === f));
    if (!used.length) return { rows: [], info: t(E.rsIngenKolonneoverskrifterSvarerTilTag) };
    const info = t(E.rsFelter) + used.map((f) => t(MENUDATA.fieldCaptions[f])).join(', ') +
      t(pathCol >= 0 ? E.rsFilerFindesViaSti : E.rsFilerFindesViaFilnavn);
    const rows = table.slice(1).map((cells, i) => {
      const row = { rowNo: i + 2, track: null, values: {}, fields: [], status: '', detail: '' };
      let hits = [];
      if (pathCol >= 0 && pathCol < cells.length && ptrim(cells[pathCol])) {
        const p = items.find((tr) => sameName(tr.path, ptrim(cells[pathCol])));
        if (p) hits = [p];
      } else if (nameCol >= 0 && nameCol < cells.length) {
        hits = items.filter((tr) => sameName(fileOf(tr.path), ptrim(cells[nameCol])));
      }
      if (!hits.length) {
        row.status = 'noMatch';
        if (pathCol >= 0 && pathCol < cells.length) row.detail = cells[pathCol];
        else if (nameCol >= 0 && nameCol < cells.length) row.detail = cells[nameCol];
        return row;
      }
      if (hits.length > 1) return Object.assign(row, { status: 'ambiguous', detail: cells[nameCol] });
      const tr = row.track = hits[0];
      head.forEach((h, j) => {
        if (h.kind !== 'field') return;
        const v = j < cells.length ? ptrim(cells[j]) : '';
        if (!v && !emptyClears) return;
        if (v !== (tr.fields[h.field] || '')) row.values[h.field] = v;
      });
      row.fields = FIELDS.filter((f) => f in row.values); // a set in 1.2: field order
      row.status = !row.fields.length ? 'unchanged' : !TOOLS.canWriteTags(tr.path) ? 'notWritable' : 'change';
      return row;
    });
    return { rows, info };
  }

  // from: ImportStatusText
  const STATUS = { change: E.rsAendres, unchanged: E.rsUaendret, noMatch: E.rsIngenFilPasser, ambiguous: E.rsFlereFilerPasser,
    notWritable: E.rsFiltypenKanIkkeGemmes, saved: E.rsGemt, failed: E.rsFejl };
  const statusText = (row, t) => t(STATUS[row.status]) + (row.track && row.detail ? ': ' + row.detail : '');

  // from: ChangeText
  function changeText(row, t) {
    if (!row.track) return '';
    const cut = (s) => {
      const c = [...s.replace(/\r\n/g, ' / ')];
      return c.length > 30 ? c.slice(0, 28).join('') + '…' : c.join('') || t(F.rsTom);
    };
    return row.fields.map((f) => `${t(MENUDATA.fieldCaptions[f])}: ${cut(row.track.fields[f] || '')} → ${cut(row.values[f])}`).join(';  ');
  }

  // from: ShowImportRows (the summary line)
  function summary(rows, t) {
    const n = (s) => rows.filter((r) => r.status === s).length;
    return n('saved') + n('failed') > 0
      ? t(F.rsDFilerGemtDFejl, n('saved'), n('failed'))
      : t(F.rsDAendresDUaendretD, n('change'), n('unchanged'), n('noMatch'), n('ambiguous'), n('notWritable'));
  }

  const writeItems = (rows) => rows.filter((r) => r.status === 'change').map((r) => ({ path: r.track.path, values: { ...r.values }, cover: null }));

  /** After the batch write: a written file is in msg.tracks; the others failed. */
  // from: ButtonImportWriteClick
  function applyWriteResult(rows, msg) {
    const saved = new Set((msg?.tracks || []).map((tr) => tr.path.toLowerCase()));
    const errors = msg?.errors || [];
    let k = 0; // the errors come in write order, so two files with one name keep their own
    for (const r of rows) {
      if (r.status !== 'change') continue;
      if (saved.has(r.track.path.toLowerCase())) Object.assign(r, { status: 'saved', detail: '' });
      else {
        const e = errors[k] && sameName(errors[k].file, fileOf(r.track.path)) ? errors[k++] : null;
        Object.assign(r, { status: 'failed', detail: e ? e.error : '' });
      }
      r.track = freshTracks([r.track], msg)[0];
    }
    return rows;
  }

  /** The files as written: 1.2 updated its TAudioInfo in place, here the batch re-reads them. */
  function freshTracks(list, msg) {
    const by = new Map((msg?.tracks || []).map((tr) => [tr.path.toLowerCase(), tr]));
    return list.map((tr) => by.get(tr.path.toLowerCase()) || tr);
  }

  return { FIELD_KEYS, DEFAULT_COLS, columns, cellText, exportTable, savedColumns, columnsIni, mapHeader, planImport,
    statusText, changeText, summary, writeItems, applyWriteResult, freshTracks };
});
