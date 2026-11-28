// ReplayGain and BPM/key (phase 7): the dialogs (tooldialogs AskReplayGain, AskAnalysis), the
// progress window (RunWorkBatch) and the actions (mainform ActReplayGainExecute, RunReplayGain,
// ActRemoveReplayGainExecute, ActAnalyzeExecute, ActConvertKeysExecute). Planning is ANALYSISTOOLS.
(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t, label } = I18N;
  const RS = MENUDATA.rs;
  const AT = ANALYSISTOOLS;
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
  const errText = (e) => { const [s, ...a] = String(e).split('|'); return t(s, ...a); };
  const RANGES = [60, 70, 75, 85, 100];
  const buttons = `<div class="modal-buttons"><span class="grow"></span><button class="btn primary" data-ok>${esc(label(t('OK')))}</button>
    <button class="btn" data-cancel>${esc(label(t('Annuller')))}</button></div>`;
  const options = (list, sel) => list.map((s, i) => `<option value="${i}"${i === sel ? ' selected' : ''}>${esc(s)}</option>`).join('');

  /** Resolves with ok(el) when OK and ok returns a value (undefined keeps the dialog open), else null. */
  function ask(html, ok) {
    return new Promise((resolve) => {
      const tryOk = () => { const v = ok(m.el); if (v !== undefined) { m.close(); resolve(v); } };
      const m = FORMS.modal(html + buttons, { cls: 'form wide analysis-dlg', onEscape: () => { m.close(); resolve(null); }, onEnter: tryOk });
      m.el.addEventListener('click', (e) => {
        if (e.target.closest('[data-ok]')) tryOk();
        else if (e.target.closest('[data-cancel]')) { m.close(); resolve(null); }
      });
    });
  }

  // from: AskReplayGain
  function askReplayGain({ album, skip }) {
    return ask(`<h2>${esc(t(RS.rsReplayGain))}</h2>
      <fieldset class="radio-group"><legend>${esc(t(RS.rsReplayGain))}</legend>
        <label class="chk-label"><input type="radio" name="rg" value="1"${album ? ' checked' : ''}> ${esc(t(RS.rsRGSporOgAlbum))}</label>
        <label class="chk-label"><input type="radio" name="rg" value="0"${album ? '' : ' checked'}> ${esc(t(RS.rsRGKunSpor))}</label></fieldset>
      <label class="chk-label"><input type="checkbox" name="skip"${skip ? ' checked' : ''}> ${esc(t(RS.rsRGSpringOver))}</label>
      <p class="notes">${esc(label(t(RS.rsRGHjaelp)))}</p>`,
    (el) => ({ album: el.querySelector('[name="rg"]:checked').value === '1', skip: el.querySelector('[name="skip"]').checked }));
  }

  // from: AskAnalysis — OK does nothing until BPM or key is chosen
  function askAnalysis(o) {
    const range = RANGES.includes(o.minBpm) ? RANGES.indexOf(o.minBpm) : 3;
    const clamp = (n) => Math.min(2, Math.max(0, n | 0));
    return ask(`<h2>${esc(t(RS.rsBpmOgToneart))}</h2>
      <label class="chk-label"><input type="checkbox" name="bpm"${o.bpm ? ' checked' : ''}> ${esc(t(RS.rsFindBpm))}</label>
      <div class="form-grid indent">
        <label>${esc(t(RS.rsTempointerval))}</label><select name="range">${options(RANGES.map((r) => `${r}-${2 * r} BPM`), range)}</select>
        <label>${esc(t(RS.rsDecimaler))}</label><select name="dec">${options([t(RS.rsHeleTal), t(RS.rsEnDecimal), t(RS.rsToDecimaler)], clamp(o.decimals))}</select>
      </div>
      <label class="chk-label"><input type="checkbox" name="key"${o.key ? ' checked' : ''}> ${esc(t(RS.rsFindToneart))}</label>
      <div class="form-grid indent">
        <label>${esc(t(RS.rsNotation))}</label><select name="not">${options([t(RS.rsNotationMusikalsk), t(RS.rsNotationCamelot), t(RS.rsNotationOpenKey)], clamp(o.notation))}</select>
      </div>
      <label class="chk-label"><input type="checkbox" name="skip"${o.skip ? ' checked' : ''}> ${esc(t(RS.rsAnalyseSpringOver))}</label>
      <p class="notes">${esc(label(t(RS.rsAnalyseHjaelp)))}</p>`,
    (el) => {
      const v = (n) => el.querySelector(`[name="${n}"]`);
      if (!v('bpm').checked && !v('key').checked) return undefined;
      return { bpm: v('bpm').checked, key: v('key').checked, minBpm: RANGES[Number(v('range').value)],
        decimals: Number(v('dec').value), notation: Number(v('not').value), skip: v('skip').checked };
    });
  }

  // ---------- the progress window (RunWorkBatch) ----------
  let current = 0, lastId = 0, onProgress = null;
  function progress(title, fmt, total) {
    const m = FORMS.modal(`<h2>${esc(title)}</h2><div class="lbl" data-text></div><progress max="${total}" value="0"></progress>
      <div class="modal-buttons"><span class="grow"></span><button class="btn" data-cancel>${esc(label(t(RS.rsRGAfbryd)))}</button></div>`,
    { cls: 'form wide analysis-progress', onEscape: () => API.analysisCancel() });
    const text = m.el.querySelector('[data-text]'), bar = m.el.querySelector('progress');
    const show = (done, n) => { text.textContent = t(fmt, done, n); bar.max = n; bar.value = done; };
    show(0, total);
    m.el.querySelector('[data-cancel]').addEventListener('click', (e) => { e.currentTarget.disabled = true; API.analysisCancel(); });
    return { close: () => m.close(), show };
  }

  function actions(h) {
    const { state } = h;
    API.on('analysis-progress', (msg) => { if (msg.batchId === current) onProgress?.(msg.done, msg.total); });

    /** Runs one measuring command under the progress window. The result, null when cancelled,
     *  undefined when it failed (the error is shown). Closing and other batches wait meanwhile. */
    async function run(title, fmt, total, call) {
      const p = progress(title, fmt, total);
      current = ++lastId;
      onProgress = p.show;
      state.writing = true;
      state.busyWrites += 1;
      MENU.refresh();
      let r, err = null;
      try { r = await call(current); } catch (e) { err = e; }
      p.close();
      current = 0;
      onProgress = null;
      state.writing = false;
      state.busyWrites -= 1;
      MENU.refresh();
      if (err !== null) { await DIALOG.info(errText(err), title); return undefined; }
      return r;
    }
    const paths = (todo) => todo.map((tr) => tr.path);

    // FRGAlbum / FRGSkip: remembered while the program runs
    const rg = { album: true, skip: false };
    // from: ActReplayGainExecute + RunReplayGain
    async function replayGain() {
      const title = t(RS.rsReplayGainTitel);
      const a = await askReplayGain(rg);
      if (!a) return;
      Object.assign(rg, a);
      const items = await h.requireTargets();
      if (!items) return;
      const { todo, groups } = AT.rgTodo(items, rg.album, rg.skip);
      if (!todo.length) return DIALOG.info(t(RS.rsRGIntetAtGoere), title);
      const res = await run(title, RS.rsRGMaaler, todo.length, (id) => API.rgMeasureBatch(paths(todo), groups, id));
      if (res === undefined) return;
      if (res === null) return h.message(t(RS.rsRGAfbrudt));
      const r = AT.rgItems(todo, groups, res, rg.album, t);
      if (r.items.length) await h.startWrite(title, (id) => API.writeTagsBatch(r.items, id));
      if (r.errors.length) DIALOG.info(r.errors.join('\n'), t(RS.rsRGNogleFiler));
    }

    // from: ActRemoveReplayGainExecute
    async function removeRG() {
      const title = t(RS.rsReplayGainTitel);
      const items = await h.requireTargets();
      if (!items) return;
      const todo = AT.rgRemoveItems(items);
      if (!todo.length) return DIALOG.info(t(RS.rsRGIngenHarRG), title);
      if (!(await DIALOG.confirm(title, t(RS.rsRGFjernSpm, todo.length)))) return;
      await h.startWrite(title, (id) => API.writeTagsBatch(todo, id));
    }

    const anOpts = () => ({
      bpm: h.bool('Analysis', 'Bpm', true), key: h.bool('Analysis', 'Key', true), minBpm: Number(h.get('Analysis', 'MinBpm', 85)),
      decimals: Number(h.get('Analysis', 'BpmDecimals', 0)), notation: Number(h.get('Analysis', 'KeyNotation', 0)), skip: h.bool('Analysis', 'SkipExisting', true),
    });
    // from: ActAnalyzeExecute
    async function analyze() {
      const title = t(RS.rsBpmOgToneartMenu);
      const items = await h.requireTargets();
      if (!items) return;
      const o = await askAnalysis(anOpts());
      if (!o) return;
      for (const [k, v] of [['Bpm', o.bpm], ['Key', o.key], ['MinBpm', o.minBpm], ['BpmDecimals', o.decimals], ['KeyNotation', o.notation], ['SkipExisting', o.skip]]) {
        h.save('Analysis', k, typeof v === 'boolean' ? (v ? 1 : 0) : v);
      }
      const todo = AT.analysisTodo(items, o);
      if (!todo.length) return DIALOG.info(t(RS.rsAnalyseIntetAtGoere), title);
      const res = await run(title, RS.rsAnalyserer, todo.length,
        (id) => API.analyzeBatch(paths(todo), { doBpm: o.bpm, doKey: o.key, minBpm: o.minBpm }, id));
      if (res === undefined) return;
      if (res === null) return h.message(t(RS.rsRGAfbrudt));
      const r = AT.analysisItems(todo, res, o, t);
      if (r.items.length) await h.startWrite(title, (id) => API.writeTagsBatch(r.items, id));
      const report = [[RS.rsTempoVarierer, r.vary], [RS.rsIngenToneart, r.noKey], [RS.rsAnalyseFejl, r.errors]]
        .filter(([, l]) => l.length).map(([head, l]) => t(head) + '\n' + l.join('\n'));
      if (report.length) DIALOG.info(report.join('\n\n'), title);
    }

    // from: ActConvertKeysExecute
    async function convertKeys() {
      const title = t(RS.rsBpmOgToneartMenu);
      const items = await h.requireTargets();
      if (!items) return;
      const notation = Math.min(2, Math.max(0, Number(h.get('Analysis', 'KeyNotation', 0)) | 0));
      const r = AT.convertKeyItems(items, notation);
      if (r.items.length) await h.startWrite(title, (id) => API.writeTagsBatch(r.items, id));
      h.message(t(RS.rsToneartOmskrevet, r.items.length, r.total, AT.keyName(21, notation)));
      if (r.unknown.length) DIALOG.info(t(RS.rsUkendteToneart) + '\n' + r.unknown.join('\n'), title);
    }

    return { replayGain, removeRG, analyze, convertKeys };
  }

  window.ANALYSIS = { askReplayGain, askAnalysis, progress, actions };
})();
