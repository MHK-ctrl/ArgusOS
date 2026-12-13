'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { SUPPORTED, binaryPath, packageRoot } = require('../lib/launcher');

test('resolves the darwin-arm64 binary inside the package', () => {
  const root = path.join('/tmp', 'argus-package');
  assert.equal(
    binaryPath({ platform: 'darwin', arch: 'arm64', root }),
    path.join(root, 'vendor', 'darwin-arm64', 'argus'),
  );
});

test('rejects platforms without a verified binary', () => {
  assert.throws(
    () => binaryPath({ platform: 'linux', arch: 'x64', root: '/tmp/argus' }),
    /no native binary for linux-x64/,
  );
  assert.throws(
    () => binaryPath({ platform: 'darwin', arch: 'x64', root: '/tmp/argus' }),
    /no native binary for darwin-x64/,
  );
});

test('only advertises the tested platform', () => {
  assert.deepEqual(Object.keys(SUPPORTED), ['darwin-arm64']);
});

test('package root is absolute and stable', () => {
  const root = packageRoot();
  assert.equal(path.isAbsolute(root), true);
  assert.equal(path.basename(root), 'argusos');
});
