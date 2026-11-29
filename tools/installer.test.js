'use strict';
// The NSIS installer's safety rules (spec "Installer and release"): the template and hooks are
// checked as text, as running the setup replaces the installed TidyTag.
const fs = require('fs');
const path = require('path');
const test = require('node:test');
const assert = require('node:assert');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', ...p), 'utf8');
const nsi = read('installer', 'tidytag.nsi');
const hooks = read('installer', 'hooks.nsh');
const conf = JSON.parse(read('src-tauri', 'tauri.conf.json'));

test('per user into Programs\\TidyTag, never the settings folder', () => {
  assert.match(nsi, /StrCpy \$INSTDIR "\$LOCALAPPDATA\\Programs\\\$\{PRODUCTNAME\}"/);
  assert.doesNotMatch(nsi, /StrCpy \$INSTDIR "\$LOCALAPPDATA\\\$\{PRODUCTNAME\}"/);
});

test('no "delete app data" in the uninstaller', () => {
  assert.doesNotMatch(nsi, /DeleteAppData/);
  assert.doesNotMatch(nsi + hooks, /RmDir \/r "\$LOCALAPPDATA\\(\$\{PRODUCTNAME\}|TidyTag)"/i);
});

test('hooks: remove 1.2 and wait for it, Explorer menu on/off', () => {
  assert.match(hooks, /\{6F1E9C2A-4B7D-4E59-9D3A-2C8B1F0E7A41\}_is1/);
  assert.match(hooks, /\/VERYSILENT \/SUPPRESSMSGBOXES \/NORESTART/);
  assert.match(hooks, /unins000\.exe/); // waits until it is gone
  assert.match(hooks, /--explorer-menu=on/);
  assert.match(hooks, /--explorer-menu=off/);
});

// Tauri's reinstall page runs the old uninstaller (which turns the menu off) before PREINSTALL,
// so the menu's state is noted when the setup starts
test('the Explorer menu state is noted in .onInit, not after the old version is removed', () => {
  const onInit = nsi.slice(nsi.indexOf('Function .onInit'), nsi.indexOf('FunctionEnd', nsi.indexOf('Function .onInit')));
  assert.match(onInit, /!insertmacro TT_NOTE_MENU/);
  const pre = hooks.slice(hooks.indexOf('!macro NSIS_HOOK_PREINSTALL'), hooks.indexOf('!macroend', hooks.indexOf('!macro NSIS_HOOK_PREINSTALL')));
  assert.doesNotMatch(pre, /TTMenuWasOn/);
});

// Tauri's uninstaller keeps its install location key, so "installed" means the exe is still there,
// checked at start before the reinstall page runs the old uninstaller
test('a first install is decided in .onInit by the installed exe, not the leftover key', () => {
  const note = hooks.slice(hooks.indexOf('!macro TT_NOTE_MENU'), hooks.indexOf('!macroend', hooks.indexOf('!macro TT_NOTE_MENU')));
  assert.match(note, /ReadRegStr \$TTPath HKCU "\$\{MANUPRODUCTKEY\}" ""/);
  assert.match(note, /\$\{FileExists\} "\$TTPath\\\$\{MAINBINARYNAME\}\.exe"/);
  const pre = hooks.slice(hooks.indexOf('!macro NSIS_HOOK_PREINSTALL'), hooks.indexOf('!macroend', hooks.indexOf('!macro NSIS_HOOK_PREINSTALL')));
  assert.doesNotMatch(pre, /MANUPRODUCTKEY/);
});

// a 1.2 key whose uninstaller was deleted by hand must not block the setup for good
test('1.2 is only uninstalled when its uninstaller exists', () => {
  assert.match(hooks, /\$\{If\} \$\{FileExists\} "\$TTUninst"[\s\S]*ExecShellWait/);
});

test('config points at both files', () => {
  const n = conf.bundle.windows.nsis;
  assert.strictEqual(n.installMode, 'currentUser');
  assert.strictEqual(n.template, '../installer/tidytag.nsi');
  assert.strictEqual(n.installerHooks, '../installer/hooks.nsh');
  assert.strictEqual(conf.mainBinaryName, 'TidyTag');
});
