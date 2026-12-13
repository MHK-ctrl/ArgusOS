'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');

// Only platforms with a real, tested binary belong here. Linux and Windows are
// intentionally absent until their binaries are built and verified.
const SUPPORTED = Object.freeze({
  'darwin-arm64': 'vendor/darwin-arm64/argus',
});

function packageRoot() {
  // npm installs the `argus` bin as a symlink; resolve the real package directory
  // so the launcher never depends on the current working directory.
  return path.resolve(fs.realpathSync(__dirname), '..');
}

function binaryPath({
  platform = process.platform,
  arch = process.arch,
  root = packageRoot(),
} = {}) {
  const key = `${platform}-${arch}`;
  const relative = SUPPORTED[key];
  if (!relative) {
    const supported = Object.keys(SUPPORTED).join(', ');
    const error = new Error(
      `no native binary for ${key}; this package supports ${supported} only`,
    );
    error.code = 'ARGUS_UNSUPPORTED_PLATFORM';
    throw error;
  }
  return path.join(root, relative);
}

function main(argv = process.argv.slice(2)) {
  let binary;
  try {
    binary = binaryPath();
  } catch (error) {
    console.error(`argus: ${error.message}`);
    console.error('Install the package on a supported platform or build ArgusOS from source.');
    process.exitCode = 1;
    return;
  }

  try {
    const stat = fs.statSync(binary);
    if (!stat.isFile()) {
      throw new Error('not a regular file');
    }
    fs.accessSync(binary, fs.constants.X_OK);
  } catch {
    console.error(`argus: packaged native binary is missing or not executable: ${binary}`);
    console.error('Reinstall @hamzakhan2006/argusos for darwin-arm64, or build the package from source.');
    process.exitCode = 1;
    return;
  }

  // Arguments are forwarded as an array to the native executable. No shell is
  // involved, so spaces, globs and shell metacharacters remain literal.
  const child = spawn(binary, argv, {
    stdio: 'inherit',
    env: process.env,
    shell: false,
  });

  const signals = ['SIGINT', 'SIGTERM', 'SIGHUP'];
  const handlers = new Map();
  for (const signal of signals) {
    const handler = () => {
      if (!child.killed) {
        child.kill(signal);
      }
    };
    handlers.set(signal, handler);
    process.on(signal, handler);
  }

  const cleanup = () => {
    for (const [signal, handler] of handlers) {
      process.removeListener(signal, handler);
    }
    handlers.clear();
  };

  child.once('error', (error) => {
    cleanup();
    console.error(`argus: could not start the native CLI: ${error.message}`);
    process.exitCode = 1;
  });

  child.once('exit', (code, signal) => {
    cleanup();
    if (signal) {
      const number = os.constants.signals[signal] || 0;
      process.exitCode = number ? 128 + number : 1;
      return;
    }
    process.exitCode = code === null ? 1 : code;
  });
}

module.exports = {
  SUPPORTED,
  binaryPath,
  packageRoot,
  main,
};
