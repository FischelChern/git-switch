'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const path = require('node:path');
const os = require('node:os');
const fs = require('node:fs');
const { spawnSync } = require('node:child_process');
const { assetName, install, request, needsProxy } = require('../bin/install.cjs');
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
test('every README links to the supported languages, commands and release assets', () => {
  const repo = pkg.repository.url.replace(/^git\+|\.git$/g, '');
  const languages = fs.readdirSync('locales').filter(f => f.endsWith('.json'));
  const pages = languages.map(f => f === 'en.json' ? 'README.md' : 'docs/README.' + f.replace(/\.json$/, '.md'));
  // npm can choose any README.* at the package root as the default page.
  assert.deepEqual(fs.readdirSync('.').filter(f => /^readme(?:\.|$)/i.test(f)), ['README.md']);
  const assets = ['SHA256SUMS'];
  for (const [os, platform] of Object.entries({linux: 'linux', darwin: 'macos', win32: 'windows'})) {
    for (const [arch, cpu] of Object.entries({x64: 'x86_64', arm64: 'aarch64'})) {
      const name = `git-switch-${platform}-${cpu}${os === 'win32' ? '.exe' : ''}`;
      assert.equal(assetName(os, arch), name);
      assets.push(name);
    }
  }
  for (const [i, page] of pages.entries()) {
    const doc = fs.readFileSync(page, 'utf8');
    const locale = JSON.parse(fs.readFileSync(path.join('locales', languages[i]), 'utf8'));
    const expected = [
      ...pages.map(name => '](' + repo + '/blob/main/' + name + ')'),
      ...assets.map(name => '](' + repo + '/releases/latest/download/' + name + ')'),
      'npm install -g ' + pkg.name, 'npm install -g ' + pkg.name + '@latest',
      'npm uninstall -g ' + pkg.name, '](https://www.npmjs.com/package/' + pkg.name + ')',
      'gits -s language ' + languages[i].slice(0, -5), 'git-switch --version', 'gits -v',
      'gits -g 1', 'gits -g reset', 'gits 1 -r -c 2', 'gits 1 -r --ask-token', locale.account_keys,
      'gits add --provider gitee --mode browser', '](' + repo + '/blob/main/services/gitee-oauth/README.md)',
      '`user_info`', '`projects`', '`HTTPS_PROXY`', '`NO_PROXY`', '`NODE_USE_ENV_PROXY=0`'
    ];
    for (const item of expected) assert.ok(doc.includes(item), page + ' missing ' + item);
    const choices = [['password', 'password'], ['ssh', 'ssh_key'], ['token', 'token'], ['browser', 'browser']];
    for (const [index, [mode, label]] of choices.entries()) {
      const line = doc.split('\n').find(v => v.startsWith((index + 1) + '. **' + locale[label] + '**'));
      assert.ok(line?.includes('`--mode ' + mode + '`'), page + ' missing mode ' + mode);
    }
    for (const feature of ['--mode existing', 'gits 1 -r --use-git-token', 'read:user', 'read:repository']) {
      assert.ok(doc.includes(feature), page + ' missing ' + feature);
    }
    assert.ok(doc.includes('gits -u 1 --mode token --login'), page);
    for (const [, anchor] of doc.matchAll(/\]\(#([\w-]+)\)/g)) {
      assert.ok(doc.includes('<a name="' + anchor + '"></a>'), page + ' missing #' + anchor);
    }
  }
});
test('npm ships one default README and all translations', { skip: !process.env.npm_execpath }, () => {
  const result = spawnSync(process.execPath, [
    process.env.npm_execpath, 'pack', '--dry-run', '--ignore-scripts', '--json'
  ], { encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
  const [tarball] = JSON.parse(result.stdout);
  const files = tarball.files.map(file => file.path);
  assert.ok(!files.some(file => file.startsWith('services/') || file.endsWith('.env')));
  assert.deepEqual(files.filter(name => /^readme(?:\.|$)/i.test(name)), ['README.md']);
  assert.ok(fs.readFileSync('README.md', 'utf8').includes('gits -s language en'));
  for (const file of fs.readdirSync('docs').filter(name => name.startsWith('README.'))) {
    assert.ok(files.includes('docs/' + file), file);
  }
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
test('login and interactive Bash find npm commands without duplicate PATH entries', {skip: process.platform === 'win32'}, t => {
  for (const loginFiles of [[], ['.profile'], ['.bash_login', '.profile'], ['.bash_profile', '.bash_login', '.profile']]) {
    const home = sandbox(t);
    const dir = path.join(home, "user's [tools]/bin");
    const env = { HOME: home, SHELL: '/bin/bash', PATH: '/usr/bin:/bin' };
    fs.mkdirSync(dir, { recursive: true });
    for (const exe of ['gits', 'git-switch']) {
      fs.writeFileSync(path.join(dir, exe), '#!/bin/sh\nexit 0\n', {mode: 0o755});
    }
    for (const name of loginFiles) fs.writeFileSync(path.join(home, name), '# original\n');
    assert.equal(unixPath(dir, {...env, PATH: env.PATH + ':' + dir}, home), undefined);
    assert.ok(!fs.existsSync(path.join(home, '.bashrc')));
    unixPath(dir, env, home);
    assert.equal(unixPath(dir, env, home), undefined);
    const active = loginFiles[0] || '.bash_profile';
    const startup = ['.bash_profile', '.bash_login', '.profile'].find(name => fs.existsSync(path.join(home, name)));
    assert.equal(startup, active);
    for (const name of loginFiles.slice(1)) {
      assert.equal(fs.readFileSync(path.join(home, name), 'utf8'), '# original\n');
    }
    for (const files of [[active], ['.bashrc'], [active, '.bashrc', active]]) {
      const result = spawnSync('/bin/bash', ['--noprofile', '--norc', '-c',
        'for file do . "$HOME/$file" || exit 1; done; command -v gits && command -v git-switch && printf "%s" "$PATH"',
        'bash', ...files], {env, encoding: 'utf8'});
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stdout, dir + '/gits\n' + dir + '/git-switch\n' + env.PATH + ':' + dir);
    }
    if (loginFiles.length) assert.ok(fs.readFileSync(path.join(home, active), 'utf8').startsWith('# original\n'));
  }
});
test('only enable native proxy support for HTTPS downloads when the user did not override it', () => {
  const env = { HTTPS_PROXY: 'http://127.0.0.1:8000', NO_PROXY: 'localhost,github.com' };
  for (const version of ['22.21.0', '22.22.1', '24.0.0', '26.1.0']) {
    assert.equal(needsProxy(env, [], version), true);
    assert.equal(needsProxy({ https_proxy: env.HTTPS_PROXY }, [], version), true);
    for (const value of ['0', '1']) {
      assert.equal(needsProxy({ ...env, NODE_USE_ENV_PROXY: value }, [], version), false);
    }
    for (const flag of ['--use-env-proxy', '--no-use-env-proxy']) {
      assert.equal(needsProxy(env, [flag], version), false);
      assert.equal(needsProxy({ ...env, NODE_OPTIONS: '--trace-warnings ' + flag }, [], version), false);
    }
    assert.equal(needsProxy({}, [], version), false);
    assert.equal(needsProxy({ HTTP_PROXY: env.HTTPS_PROXY }, [], version), false);
  }
  for (const version of ['18.20.8', '20.19.0', '22.20.0', '23.11.0']) {
    assert.equal(needsProxy(env, [], version), false);
  }
});

test('temporary download errors restart at the original URL and discard incomplete bytes', async () => {
  const url = 'https://github.com/FischelChern/git-switch/releases/download/v1.1.1/test';
  const redirect = 'https://release-assets.githubusercontent.com/test?temporary=example';
  const visited = [], waits = [], warnings = [];
  const fetcher = async (target, options) => {
    assert.equal(options.redirect, 'manual');
    assert.ok(options.signal instanceof AbortSignal);
    visited.push(target.href);
    if (visited.length === 1) return new Response(null, {status: 503});
    if (target.href === url) return new Response(null, {status: 302, headers: {location: redirect}});
    if (visited.length === 3) {
      return {ok: true, body: (async function* () {
        yield Buffer.from('discard');
        throw new TypeError('terminated', {cause: {code: 'UND_ERR_SOCKET'}});
      })()};
    }
    return new Response('complete');
  };
  const result = await request(url, 16, {fetcher, wait: ms => waits.push(ms), warn: text => warnings.push(text)});
  assert.equal(result.toString(), 'complete');
  assert.deepEqual(visited, [url, url, redirect, url, redirect]);
  assert.deepEqual(waits, [1000, 2000]);
  assert.equal(warnings.length, 2);
  assert.ok(warnings.every(v => v.includes('release binary') && !v.includes('temporary=')));
});

test('download retries are bounded and report the failing stage', async () => {
  for (const error of [new DOMException('timeout', 'TimeoutError'),
    new TypeError('fetch failed', {cause: {code: 'UND_ERR_CONNECT_TIMEOUT'}})]) {
    let attempts = 0;
    const fetcher = async () => { attempts++; throw error; };
    await assert.rejects(request('https://api.github.com/repos/demo/app/releases/latest', 16,
      {fetcher, wait() {}, warn() {}}), /release metadata after 3 attempts.*npm install/);
    assert.equal(attempts, 3);
  }
});

test('permanent failures, invalid redirects and oversized downloads never retry', async () => {
  for (const [response, pattern] of [
    [new Response(null, {status: 403}), /HTTP 403/],
    [new Response(null, {status: 404}), /HTTP 404/],
    [new Response(null, {status: 429}), /HTTP 429/],
    [new Response(null, {status: 302, headers: {location: 'https://example.org/file'}}), /Invalid release URL/],
    [new Response(null, {status: 301}), /Missing release redirect/],
    [new Response('too large'), /too large/],
    [new TypeError('certificate', {cause: {code: 'CERT_HAS_EXPIRED'}}), /certificate/],
  ]) {
    let calls = 0;
    const fetcher = async () => { calls++; if (response instanceof Error) throw response; return response; };
    await assert.rejects(request('https://github.com/download', 1, {fetcher, wait: assert.fail, warn: assert.fail}), pattern);
    assert.equal(calls, 1);
  }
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
  const failed = (target, limit) => request(target, limit, {
    fetcher: async () => new Response(null, {status: 502}), wait() {}, warn() {}
  });
  await assert.rejects(install(info, failed, dest), /release binary after 3 attempts.*HTTP 502/);
  await assert.rejects(install(info, async () => Buffer.from('modified'), dest), /mismatch/);
  const wrong = 'v0.0.0';
  await assert.rejects(install({tag_name: wrong, assets: [
    {name, digest, browser_download_url: url.replace('/' + tag + '/', '/' + wrong + '/')}
  ]}, async () => bytes, dest), /binary version mismatch/);
  await assert.rejects(install({ ...info, draft: true }, async () => bytes, dest), /Invalid/);
  await assert.rejects(install({ ...info, assets: [] }, async () => bytes, dest), /Missing/);
  assert.equal(fs.readFileSync(dest, 'utf8'), 'previous');
  await install(info, async value => { assert.equal(value, url); return bytes; }, dest);
  assert.equal(spawnSync(dest, ['-v'], {encoding:'utf8'}).stdout.trim(), 'git-switch ' + pkg.version + ' (Rust)');
});
