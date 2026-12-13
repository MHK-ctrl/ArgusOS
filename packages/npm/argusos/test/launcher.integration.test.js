'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn, spawnSync } = require('node:child_process');

const LAUNCHER = path.join(__dirname, '..', 'lib', 'launcher.js');
const BIN = path.join(__dirname, '..', 'bin', 'argus.js');
const SUPPORTED_PLATFORM = process.platform === 'darwin' && process.arch === 'arm64';
const integrationSkip = SUPPORTED_PLATFORM
  ? false
  : `requires darwin-arm64 (current ${process.platform}-${process.arch})`;

// A stand-in native executable lets us test the launcher contract without the
// real binary: exact argv forwarding, stdio, exit codes and signal handling.
const FAKE_BINARY = `#!/usr/bin/env node
'use strict';
const mode = process.env.FAKE_ARGUS_MODE || 'echo';
if (mode === 'fail') {
  console.error('native failure');
  process.exit(7);
}
if (mode === 'stdin') {
  let data = '';
  process.stdin.setEncoding('utf8');
  process.stdin.on('data', (chunk) => { data += chunk; });
  process.stdin.on('end', () => {
    process.stdout.write(JSON.stringify({ argv: process.argv.slice(2), stdin: data }));
  });
  return;
}
if (mode === 'signal') {
  process.on('SIGTERM', () => {
    process.stdout.write('got SIGTERM');
    process.exit(0);
  });
  process.stdout.write('ready\\n');
  setInterval(() => {}, 1000);
  return;
}
process.stdout.write(JSON.stringify(process.argv.slice(2)));
`;

function fixture({ withBinary = true } = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'argus-launcher-'));
  fs.mkdirSync(path.join(root, 'lib'));
  fs.mkdirSync(path.join(root, 'bin'));
  fs.copyFileSync(LAUNCHER, path.join(root, 'lib', 'launcher.js'));
  fs.copyFileSync(BIN, path.join(root, 'bin', 'argus.js'));
  if (withBinary) {
    const vendor = path.join(root, 'vendor', 'darwin-arm64');
    fs.mkdirSync(vendor, { recursive: true });
    const binary = path.join(vendor, 'argus');
    fs.writeFileSync(binary, FAKE_BINARY);
    fs.chmodSync(binary, 0o755);
  }
  return root;
}

function cleanup(root) {
  fs.rmSync(root, { recursive: true, force: true });
}

function run(root, args, options = {}) {
  return spawnSync(process.execPath, [path.join(root, 'bin', 'argus.js'), ...args], {
    encoding: 'utf8',
    env: { ...process.env, ...options.env },
    input: options.input,
    timeout: 15000,
  });
}

test('forwards arguments literally without a shell', { skip: integrationSkip }, () => {
  const root = fixture();
  try {
    const args = ['search', 'two words', 'quote"inside', "'single'", '$HOME', 'semi;colon', 'héllo'];
    const result = run(root, args);
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(JSON.parse(result.stdout), args);
  } finally {
    cleanup(root);
  }
});

test('forwards stdin to the native process', { skip: integrationSkip }, () => {
  const root = fixture();
  try {
    const result = run(root, ['status'], { env: { FAKE_ARGUS_MODE: 'stdin' }, input: 'piped input\n' });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(JSON.parse(result.stdout), { argv: ['status'], stdin: 'piped input\n' });
  } finally {
    cleanup(root);
  }
});

test('returns the native exit code', { skip: integrationSkip }, () => {
  const root = fixture();
  try {
    const result = run(root, ['doctor'], { env: { FAKE_ARGUS_MODE: 'fail' } });
    assert.equal(result.status, 7);
    assert.match(result.stderr, /native failure/);
  } finally {
    cleanup(root);
  }
});

test('fails clearly when the packaged binary is missing', { skip: integrationSkip }, () => {
  const root = fixture({ withBinary: false });
  try {
    const result = run(root, ['--help']);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /packaged native binary is missing or not executable/);
    assert.doesNotMatch(result.stderr, /node_modules/);
  } finally {
    cleanup(root);
  }
});

test('forwards SIGTERM to the native process and exits with its code', { skip: integrationSkip }, async () => {
  const root = fixture();
  const child = spawn(process.execPath, [path.join(root, 'bin', 'argus.js'), 'chat'], {
    env: { ...process.env, FAKE_ARGUS_MODE: 'signal' },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '';
  child.stdout.setEncoding('utf8');
  child.stdout.on('data', (chunk) => {
    stdout += chunk;
    if (stdout.includes('ready')) {
      child.kill('SIGTERM');
    }
  });
  const code = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      child.kill('SIGKILL');
      reject(new Error(`launcher did not exit after SIGTERM; stdout=${stdout}`));
    }, 5000);
    child.once('exit', (exitCode) => {
      clearTimeout(timer);
      resolve(exitCode);
    });
    child.once('error', reject);
  });
  try {
    assert.equal(code, 0);
    assert.match(stdout, /ready/);
    assert.match(stdout, /got SIGTERM/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
