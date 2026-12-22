#!/usr/bin/env node
'use strict';

const { spawnSync } = require('node:child_process');
const { binary } = require('./install.cjs');
const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit' });
if (result.error) console.error('git-switch binary missing. Run npm rebuild -g @fischelchern/git-switch');
process.exit(result.status ?? (result.signal === 'SIGINT' ? 130 : 1));
