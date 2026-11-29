// Phones over Wi-Fi (phase 9a): phone paths, the window caption, and *Tilføj telefon...*
// (mainform ActAddPhoneExecute, UpdateCaption; tooldialogs AskPhonePairing). The pure part is
// what node --test runs.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.PHONE = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';
  const PREFIX = '\\\\TidyTag-Phone\\';

  // from: IsPhonePath
  const isPhonePath = (p) => String(p || '').slice(0, PREFIX.length).toLowerCase() === PREFIX.toLowerCase();

  // from: UpdateCaption
  const caption = (folder, t) => 'TidyTag - ' + (isPhonePath(folder) ? t('Telefon') + ': ' + folder.slice(PREFIX.length) : folder);

  /** Rust errors are "<text>|<arg>|...". */
  const errText = (e, t) => { const [s, ...a] = String(e).split('|'); return t(s, ...a); };

  /** The folder to open at start: never a phone folder (1.2: the phone may be away). */
  // from: LoadSettings
  const startFolder = (p) => (isPhonePath(p) ? '' : p || '');

  // ---------- the USB copy method (phonesync.pas) ----------

  /** The caption while a working copy is open: the phone's folder, not the local path. */
  // from: UpdateCaption
  const mirrorCaption = (title, root, folder, t) => 'TidyTag - ' + t('Telefon') + ': ' + title + folder.slice(root.length);

  /** 'sync' when the timer may send: a working copy is open, no files are being read and no
   *  dialog (which may be writing) is open. */
  // from: TimerPhoneTimer
  // not while TidyTag writes either: a save in progress has a <file>.tidytag-tmp next to the file
  const syncPlan = ({ hasMirror, scanning, modalOpen, writing }) => (hasMirror && !scanning && !modalOpen && !writing ? 'sync' : 'wait');

  /** null, or the question to ask before closing when changes could not be sent. */
  // from: FormCloseQuery
  function closeSync(result, t) {
    if (!result || !result.errors.length) return null;
    return t('Nogle ændringer kunne ikke sendes til telefonen:\n%s\nDe ligger stadig i arbejdskopien og sendes, næste gang mappen åbnes fra telefonen. Luk alligevel?',
      result.errors.map((e) => errText(e, t)).join('\n'));
  }

  /** Fjern telefon for the tree node `phone` ({ name, path }).
   *  host: { folder, confirm(name) -> Promise<bool>, stopScan(), forget(name), navigate(path), reloadTree() }. */
  async function removePhone(host, phone) {
    if (!(await host.confirm(phone.name))) return;
    host.stopScan(); // forgetting resets every phone connection, and the scan may be using one
    await host.forget(phone.name);
    const f = String(host.folder || '').toLowerCase(), p = phone.path.toLowerCase();
    if (f === p || f.startsWith(p + '\\')) await host.navigate('C:\\');
    await host.reloadTree();
  }

  return { PREFIX, isPhonePath, caption, errText, startFolder, mirrorCaption, syncPlan, closeSync, removePhone };
});

(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t, label } = I18N;
  const RS = MENUDATA.rs;
  const U = MENUDATA.unitRs.tooldialogs;
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

  /** { index, code } or null. */
  // from: AskPhonePairing
  function askPairing(names) {
    return new Promise((resolve) => {
      const m = FORMS.modal(`<h2>${esc(t(U.rsParTelefon))}</h2>
        <div class="lbl">${esc(t(U.rsFundneTelefoner))}</div>
        <select class="input phone-list" size="5">${names.map((n, i) => `<option value="${i}"${i === 0 ? ' selected' : ''}>${esc(n)}</option>`).join('')}</select>
        <div class="lbl">${esc(t(U.rsParringskode))}</div>
        <input class="input phone-code" maxlength="6" inputmode="numeric" autocomplete="off" spellcheck="false">
        <div class="modal-buttons"><span class="grow"></span><button class="btn primary" data-ok>${esc(label(t('OK')))}</button>
          <button class="btn" data-cancel>${esc(label(t('Annuller')))}</button></div>`,
      { cls: 'form', onEscape: () => done(null), onEnter: () => ok() });
      const done = (v) => { m.close(); resolve(v); };
      const ok = () => {
        const i = Number(m.el.querySelector('.phone-list').value), code = m.el.querySelector('.phone-code').value.trim();
        if (i >= 0 && code) done({ index: i, code });
      };
      m.el.addEventListener('click', (e) => {
        if (e.target.closest('[data-ok]')) ok();
        else if (e.target.closest('[data-cancel]')) done(null);
      });
      m.el.querySelector('.phone-code').focus();
    });
  }

  /** host: { stopScan(), reloadTree() -> Promise, navigate(path) }. */
  // from: ActAddPhoneExecute
  async function addPhone(host) {
    const title = t(RS.rsTilfoejTelefon);
    let found;
    document.body.style.cursor = 'wait';
    try { found = await API.phoneDiscover(); } finally { document.body.style.cursor = ''; }
    if (!found.length) return DIALOG.info(t(RS.rsIngenTelefonFundet), title);
    for (;;) {
      const a = await askPairing(found.map((f) => f.name));
      if (!a) return;
      host.stopScan(); // the scan may be using a phone connection that pairing resets
      let paired;
      try { paired = await API.phonePair(a.index, a.code); } catch (e) { return DIALOG.info(window.PHONE.errText(e, t), title); }
      if (paired) {
        await host.reloadTree();
        return host.navigate(window.PHONE.PREFIX + found[a.index].name);
      }
      await DIALOG.info(t(RS.rsForkertKode), title);
    }
  }

  /** host: { navigate(path), message(text) }. */
  // from: ActPhoneOpenExecute
  async function openUsb(host) {
    const picked = await API.phoneOpenFolder(t(RS.rsVaelgTelefonmappe));
    if (!picked) return;
    if (picked.picked) return host.navigate(picked.picked); // an ordinary folder needs no working copy
    host.message(t(RS.rsHenterFraTelefon));
    document.body.style.cursor = 'wait';
    let local;
    try {
      local = await API.phoneDownload(picked.key, picked.title);
    } catch (e) {
      host.message('');
      return DIALOG.info(window.PHONE.errText(e, t), t(RS.rsTelefon));
    } finally {
      document.body.style.cursor = '';
    }
    host.message('');
    return host.navigate(local);
  }

  window.PHONE.addPhone = addPhone;
  window.PHONE.openUsb = openUsb;
})();
