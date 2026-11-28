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

test('config points at both files', () => {
  const n = conf.bundle.windows.nsis;
  assert.strictEqual(n.installMode, 'currentUser');
  assert.strictEqual(n.template, '../installer/tidytag.nsi');
  assert.strictEqual(n.installerHooks, '../installer/hooks.nsh');
  assert.strictEqual(conf.mainBinaryName, 'TidyTag');
});
