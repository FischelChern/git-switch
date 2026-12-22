'use strict';

const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { configurePath } = require('./path.cjs');

const repository = 'FischelChern/git-switch';
const latest = 'repos/' + repository + '/releases/latest';
const github = 'https://github.com/' + repository;
const binary = path.join(__dirname, 'native', process.platform === 'win32' ? 'git-switch.exe' : 'git-switch');
const hosts = new Set(['github.com', 'api.github.com', 'release-assets.githubusercontent.com',
  'objects.githubusercontent.com', 'github-releases.githubusercontent.com']);

function assetName(platform = process.platform, arch = process.arch) {
  const os = { linux: 'linux', darwin: 'macos', win32: 'windows' }[platform];
  const cpu = { x64: 'x86_64', arm64: 'aarch64' }[arch];
  if (!os || !cpu) throw Error('Unsupported platform: ' + platform + '/' + arch);
  return 'git-switch-' + os + '-' + cpu + (platform === 'win32' ? '.exe' : '');
}

async function request(url, limit, redirects = 0) {
  const target = new URL(url);
  if (target.protocol !== 'https:' || !hosts.has(target.host) || redirects > 5) throw Error('Invalid release URL');
  const response = await fetch(target, { redirect: 'manual', signal: AbortSignal.timeout(60000),
    headers: { 'User-Agent': 'git-switch-npm' } });
  if ([301, 302, 303, 307, 308].includes(response.status)) {
    await response.body?.cancel();
    return request(new URL(response.headers.get('location'), target), limit, redirects + 1);
  }
  if (!response.ok) throw Object.assign(Error('GitHub HTTP ' + response.status), { status: response.status });
  const chunks = [];
  let size = 0;
  for await (const chunk of response.body) {
    size += chunk.length;
    if (size > limit) throw Error('Release file too large');
    chunks.push(chunk);
  }
  return Buffer.concat(chunks);
}

async function metadata() {
  try {
    return JSON.parse(await request('https://api.github.com/' + latest, 4 * 1024 * 1024));
  } catch (err) {
    if ([403, 429].includes(err.status)) {
      const gh = spawnSync('gh', ['api', '--hostname', 'github.com', latest],
        { encoding: 'utf8', timeout: 30000, maxBuffer: 4 * 1024 * 1024 });
      if (gh.status === 0) return JSON.parse(gh.stdout);
      if (gh.stderr?.includes('HTTP 404')) err.status = 404;
    }
    if (err.status === 404) throw Error('No stable git-switch release yet. See ' + github + '/releases');
    throw err;
  }
}

async function install(info, download = request, dest = binary) {
  const tag = info.tag_name;
  if (info.draft || info.prerelease || !/^v?\d+\.\d+\.\d+$/.test(tag)) throw Error('Invalid release');
  const name = assetName();
  const url = github + '/releases/download/' + tag + '/' + name;
  const asset = info.assets?.find(a => a.name === name && a.browser_download_url === url);
  if (!/^sha256:[a-f0-9]{64}$/i.test(asset?.digest)) throw Error('Missing release asset or SHA-256: ' + name);
  const bytes = await download(url, 64 * 1024 * 1024);
  const digest = 'sha256:' + crypto.createHash('sha256').update(bytes).digest('hex');
  if (digest !== asset.digest.toLowerCase()) throw Error('Release SHA-256 mismatch');
  const dir = path.dirname(dest);
  fs.mkdirSync(dir, { recursive: true });
  const temp = fs.mkdtempSync(path.join(dir, '.install-'));
  try {
    const staged = path.join(temp, name);
    fs.writeFileSync(staged, bytes, { mode: 0o755 });
    const version = spawnSync(staged, ['--version'], { encoding: 'utf8', timeout: 15000 });
    if (version.status !== 0 || version.stdout.trim() !== 'git-switch ' + tag.replace(/^v/, '') + ' (Rust)') {
      throw Error('Release binary version mismatch');
    }
    fs.renameSync(staged, dest);
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

if (require.main === module) {
  metadata().then(info => install(info)).then(configurePath).catch(err => {
    console.error('git-switch: ' + err.message);
    process.exitCode = 1;
  });
}
module.exports = { install, binary, assetName };
