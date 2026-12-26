// "Søg online..." in Rediger tag: finds releases on MusicBrainz or Discogs and shows their front
// covers; a click picks one. The web calls are the web lookup's (web.rs). COVERSEARCH.pickReleases
// is the part node --test can run.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.COVERSEARCH = m;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';
  // shortcut: only the first 12 albums' covers are fetched, add "show more" if the right one is often missing
  const MAX = 12;
  /** One release per album (release group / Discogs master), in the order found. */
  function pickReleases(releases, max = MAX) {
    const seen = new Set(), out = [];
    for (const r of releases) {
      const group = r.releaseGroupId && r.releaseGroupId !== '0' ? r.releaseGroupId : r.id; // Discogs: 0 = no master
      if (seen.has(group)) continue;
      seen.add(group);
      out.push(r);
      if (out.length === max) break;
    }
    return out;
  }
  return { pickReleases };
});

(function () {
  'use strict';
  if (typeof document === 'undefined') return;
  const { t, label } = I18N;
  const RS = { ...MENUDATA.rs, ...MENUDATA.unitRs.weblookupform };
  const esc = FORMS.esc;
  const tErr = (e) => { const [text, ...args] = String(e).split('|'); return t(text, ...args); };
  const SOURCES = ['MusicBrainz', 'Discogs'];

  /** start: { artist, title, album }; host: { web(), saveWeb(key, value), editToken() }.
   *  Resolves to the chosen { data, mime } or null. */
  COVERSEARCH.open = (start, host) => new Promise((resolve) => {
    let run = 0; // a new search or closing makes the answers still on their way stale
    const covers = [];
    const field = (name, caption) => `<span class="lbl">${esc(t(caption))}</span><input class="input" name="${name}" spellcheck="false" value="${esc(start[name] || '')}">`;
    const m = FORMS.modal(`<h2>${esc(t('Søg efter cover'))}</h2>
      <div class="frow web-search">
        <select name="source">${SOURCES.map((s, i) => `<option value="${i}"${i === (Number(host.web().source) === 1 ? 1 : 0) ? ' selected' : ''}>${s}</option>`).join('')}</select>
        <button class="btn" data-token>${esc(label(t('Discogs-token...')))}</button>
        ${field('artist', 'Kunstner:')}${field('title', 'Sang:')}${field('album', 'Album:')}
        <button class="btn primary" data-search>${esc(label(t('Søg')))}</button></div>
      <div class="cover-grid" data-grid></div>
      <div class="track-bottom"><span class="lbl web-status" data-status></span>
        <button class="btn" data-close>${esc(label(t('Annuller')))}</button></div>`,
    { cls: 'cover-search', onEscape: () => done(null), onEnter: () => search() });
    const q = (s) => m.el.querySelector(s);
    const source = () => Number(q('[name="source"]').value);
    const status = (s) => { q('[data-status]').textContent = s; };
    const showToken = () => { q('[data-token]').hidden = source() !== 1; };

    function done(cover) {
      run += 1;
      host.saveWeb('Source', source());
      m.close();
      resolve(cover);
    }

    // in the search's order (the original album first), whichever picture arrives first
    function addCover(pos, rel, cover) {
      const b = document.createElement('button');
      b.className = 'cover-hit';
      b.dataset.cover = covers.push(cover) - 1;
      const name = [rel.artist, rel.title].filter(Boolean).join(' - ');
      b.dataset.pos = pos;
      b.title = name;
      b.innerHTML = `<img alt="" src="data:${esc(cover.mime)};base64,${esc(cover.data)}"><span>${esc(name)}</span>
        <span class="lbl">${esc([rel.date.slice(0, 4), `${cover.width}x${cover.height}`].filter(Boolean).join(' · '))}</span>`;
      const grid = q('[data-grid]');
      grid.insertBefore(b, [...grid.children].find((x) => Number(x.dataset.pos) > pos) || null);
    }

    async function search() {
      const id = ++run, src = source();
      covers.length = 0;
      q('[data-grid]').innerHTML = '';
      status(t(RS.rsSoegerPaa) + SOURCES[src] + '...');
      const val = (n) => q(`[name="${n}"]`).value.trim();
      let releases;
      try {
        releases = COVERSEARCH.pickReleases(await API.webSearch(src, val('artist'), val('album'), val('title')));
      } catch (e) {
        if (id === run) status(t(RS.rsFejl) + tErr(e));
        return;
      }
      if (id !== run) return;
      if (!releases.length) return status(t(RS.rsIngenUdgivelserFundetProevMed));
      status(t(RS.rsHenterCover).trim());
      let error = null, next = 0;
      const worker = async () => {
        while (id === run && next < releases.length) {
          const pos = next++, rel = releases[pos];
          try {
            // Discogs gives the picture's address with the release; MusicBrainz's covers go by id
            const url = src === 1 ? (await API.webRelease(src, rel.id)).coverUrl : '';
            if (id !== run) return;
            const cover = await API.webCover(src, rel.id, rel.releaseGroupId, url);
            if (id === run && cover) addCover(pos, rel, cover);
          } catch (e) { error = e; }
        }
      };
      await Promise.all([worker(), worker(), worker(), worker()]);
      if (id !== run) return;
      status(covers.length ? t('Klik på et cover for at bruge det. Det skrives først i filen, når du gemmer.')
        : error ? t(RS.rsFejl) + tErr(error) : t(RS.rsIntetCoverFundet));
    }

    q('[name="source"]').addEventListener('change', () => { showToken(); search(); });
    m.el.addEventListener('click', async (e) => {
      const hit = e.target.closest('[data-cover]');
      if (hit) return done(covers[Number(hit.dataset.cover)]);
      if (e.target.closest('[data-search]')) search();
      else if (e.target.closest('[data-close]')) done(null);
      else if (e.target.closest('[data-token]') && await host.editToken()) search();
    });
    showToken();
    q('[name="artist"]').focus();
    if (start.title || start.album) search();
    else status(t(RS.rsSkrivKunstnerOgAlbumOg));
  });
})();
