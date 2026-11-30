// Updates (src-tauri/src/update.rs): a quiet check at start, at most once a day, and Hjælp >
// Søg efter opdateringer. A new version is only installed when the user says yes.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.UPDATE = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';
  /** The check at start: switched on (the default) and not done today. `today` is YYYY-MM-DD. */
  const autoDue = (get, today) => !['0', 'false'].includes(String(get('Main', 'CheckUpdates', '1')).toLowerCase())
    && get('Main', 'LastUpdateCheck', '') !== today;
  /** Release notes for the question: no Markdown headings, and not a wall of text. */
  const shortNotes = (notes, max = 1200) => {
    const s = String(notes || '').replace(/^#+\s*/gm, '').trim();
    return s.length > max ? s.slice(0, max).trimEnd() + ' …' : s;
  };
  return { autoDue, shortNotes };
});

(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t } = I18N;
  const RS = MENUDATA.rs;
  const U = window.UPDATE;
  const PAGE = 'https://github.com/tristan202/TidyTag/releases/latest';

  /** host: { get, save, mayClose(), message(text) } */
  async function check(host, auto) {
    let u;
    try {
      u = await API.updateCheck(auto);
    } catch (e) {
      if (!auto) await DIALOG.info(t(RS.rsOpdateringFejl, String(e)), t(RS.rsOpdatering));
      return;
    }
    if (auto) host.save('Main', 'LastUpdateCheck', new Date().toISOString().slice(0, 10));
    if (!u) {
      if (!auto) await DIALOG.info(t(RS.rsNyesteVersion, (await API.appInfo()).version), t(RS.rsOpdatering));
      return;
    }
    const notes = U.shortNotes(u.notes);
    if (!u.installable) { // the portable zip: the user replaces the files
      if (await DIALOG.confirm(t(RS.rsOpdatering), t(RS.rsNyVersionHent, u.version, u.current, notes))) API.openDefault(PAGE);
      return;
    }
    if (!(await DIALOG.confirm(t(RS.rsOpdatering), t(RS.rsNyVersionInstaller, u.version, u.current, notes)))) return;
    if (!(await host.mayClose())) return;
    const off = await API.on('update-progress', ([done, total]) => {
      if (total) host.message(t(RS.rsHenterOpdatering, Math.floor((done * 100) / total)));
    });
    try {
      await API.updateInstall(); // returns only on an error: the installer closes TidyTag
    } catch (e) {
      host.message('');
      await DIALOG.info(t(RS.rsOpdateringFejl, String(e)), t(RS.rsOpdatering));
    } finally {
      off();
    }
  }

  U.atStart = (host) => { if (U.autoDue(host.get, new Date().toISOString().slice(0, 10))) check(host, true); };
  U.check = (host) => check(host, false);
})();
