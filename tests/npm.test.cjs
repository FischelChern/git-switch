'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const path = require('node:path');
const os = require('node:os');
const fs = require('node:fs');
const { spawnSync } = require('node:child_process');
const { assetName, install } = require('../bin/install.cjs');
const { commandDir, unixPath } = require('../bin/path.cjs');
const pkg = require('../package.json');

function sandbox(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gits-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}
test('release platforms and npm prefixes', () => {
  assert.equal(assetName('darwin', 'arm64'), 'git-switch-macos-aarch64');
  assert.equal(assetName('win32', 'x64'), 'git-switch-windows-x86_64.exe');
  assert.equal(assetName('linux', 'x64'), 'git-switch-linux-x86_64');
  assert.throws(() => assetName('linux', 'ia32'));
  assert.equal(commandDir('/usr/lib/node_modules/@fischelchern/git-switch', 'linux'), '/usr/bin');
  assert.equal(commandDir('C:\\tools\\node_modules\\@fischelchern\\git-switch', 'win32'), 'C:\\tools');
  assert.equal(commandDir('/project/node_modules/@fischelchern/git-switch', 'linux'), undefined);
});
test('PATH is appended once, with quoted paths and existing contents intact', {skip: process.platform === 'win32'}, t => {
  const home = sandbox(t);
  const dir = path.join(home, "user's tools/bin");
  const env = { SHELL: '/bin/zsh', PATH: '/bin' };
  const profile = path.join(home, '.zshrc');
  fs.writeFileSync(profile, '# original\n');
  assert.equal(unixPath('/bin', env, home), undefined);
  unixPath(dir, env, home);
  unixPath(dir, env, home);
  const text = fs.readFileSync(profile, 'utf8');
  assert.ok(text.startsWith('# original'));
  assert.equal(text.split('git-switch').length, 2);
  const result = spawnSync('/bin/sh', ['-c', '. "$1"; printf %s "$PATH"', 'sh', profile], { env, encoding:'utf8' });
  assert.equal(result.stdout, '/bin:' + dir);
});
test('verify release metadata, digest, binary version and replacement', async t => {
  const dir = sandbox(t);
  const suffix = process.platform === 'win32' ? '.exe' : '';
  const bytes = fs.readFileSync(path.resolve('target/release/git-switch' + suffix));
  const name = assetName();
  const tag = 'v' + pkg.version;
  const digest = 'sha256:' + crypto.createHash('sha256').update(bytes).digest('hex');
  const url = 'https://github.com/FischelChern/git-switch/releases/download/' + tag + '/' + name;
  const info = { tag_name: tag, assets: [{ name, digest, browser_download_url: url }] };
  const dest = path.join(dir, 'git-switch' + suffix);
  fs.writeFileSync(dest, 'previous');
  await assert.rejects(install(info, async () => Buffer.from('modified'), dest), /mismatch/);
  await assert.rejects(install({ ...info, draft: true }, async () => bytes, dest), /Invalid/);
  await assert.rejects(install({ ...info, assets: [] }, async () => bytes, dest), /Missing/);
  assert.equal(fs.readFileSync(dest, 'utf8'), 'previous');
  await install(info, async value => { assert.equal(value, url); return bytes; }, dest);
  assert.equal(spawnSync(dest, ['-v'], {encoding:'utf8'}).stdout.trim(), 'git-switch ' + pkg.version + ' (Rust)');
});
