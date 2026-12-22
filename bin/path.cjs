'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

function commandDir(root, platform) {
  const file = platform === 'win32' ? path.win32 : path.posix;
  const suffix = file.join('node_modules', '@fischelchern', 'git-switch');
  if (!root.endsWith(file.sep + suffix)) return;
  const prefix = file.resolve(root, '../../..');
  if (platform === 'win32') return prefix;
  if (file.basename(prefix) === 'lib') return file.resolve(prefix, '../bin');
}

function unixPath(dir, env, home) {
  if ((env.PATH || '').split(':').some(p => p && path.resolve(p) === dir)) return;
  if (!path.isAbsolute(dir) || /[:\n\r]/.test(dir)) throw Error('Invalid npm prefix');
  const shell = path.basename(env.SHELL || 'sh');
  const quoted = "'" + dir.replaceAll("'", "'\\''") + "'";
  let file = path.join(home, '.profile');
  let line = 'export PATH="$PATH":' + quoted;
  if (shell === 'zsh') file = path.join(env.ZDOTDIR || home, '.zshrc');
  if (shell === 'bash') {
    const login = ['.bash_profile', '.bash_login', '.profile'].find(f => fs.existsSync(path.join(home, f)));
    file = path.join(home, process.platform === 'darwin' && login ? login : '.bashrc');
  }
  if (shell === 'fish') {
    file = path.join(env.XDG_CONFIG_HOME || path.join(home, '.config'), 'fish/conf.d/git-switch.fish');
    line = 'fish_add_path --append --path ' + quoted;
  }
  const text = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
  if (text.split(/\r?\n/).includes(line)) return;
  fs.mkdirSync(path.dirname(file), { recursive: true, mode: 0o700 });
  fs.appendFileSync(file, '\n# git-switch (npm)\n' + line + '\n', {mode: 0o600});
  return file;
}

function configurePath() {
  if (process.env.npm_config_global !== 'true' && process.env.npm_config_location !== 'global') return;
  const dir = commandDir(path.resolve(__dirname, '..'), process.platform);
  if (!dir) return;
  if (process.platform === 'win32') {
    const script = [
      '$ErrorActionPreference = "Stop"',
      '$dir = $env:GITS_BIN',
      '$old = [Environment]::GetEnvironmentVariable("Path","User")',
      '$all = $old + ";" + [Environment]::GetEnvironmentVariable("Path","Machine")',
      'if (($all -split ";" | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd([char]92) }) -notcontains $dir) {',
      '  $next = if ($old) { $old.TrimEnd(";") + ";" + $dir } else { $dir }',
      '  [Environment]::SetEnvironmentVariable("Path",$next,"User")',
      '}'
    ].join('\n');
    execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script],
      { env: { ...process.env, GITS_BIN: dir } });
  } else {
    const file = unixPath(dir, process.env, os.homedir());
    if (file) console.log('PATH updated in ' + file + '. Open a new terminal.');
  }
}
module.exports = { configurePath, commandDir, unixPath };
