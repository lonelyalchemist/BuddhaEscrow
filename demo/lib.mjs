import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const STELLAR = process.env.STELLAR_BIN || 'stellar';

export const KEYSMITH = join(
  ROOT,
  'tools',
  'keysmith',
  'target',
  'release',
  process.platform === 'win32' ? 'keysmith.exe' : 'keysmith',
);

export function sha256hex(value) {
  return createHash('sha256').update(value).digest('hex');
}

export function readJson(path) {
  return JSON.parse(readFileSync(path, 'utf8'));
}

export function writeJson(path, value) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
}

export function run(bin, args, { allowFail = false } = {}) {
  const res = spawnSync(bin, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (res.error) throw res.error;
  const output = `${res.stdout || ''}\n${res.stderr || ''}`;
  if (res.status !== 0 && !allowFail) {
    throw new Error(`${bin} ${args.join(' ')} failed (${res.status})\n${output}`);
  }
  return { status: res.status, stdout: res.stdout || '', stderr: res.stderr || '', output };
}

export function txHash(output) {
  const match = output.match(/explorer\/testnet\/tx\/([0-9a-f]{64})/);
  return match ? match[1] : null;
}

export function invoke(contractId, source, fn, args = {}, { send = true } = {}) {
  const cliArgs = [
    'contract',
    'invoke',
    '--id',
    contractId,
    '--network',
    'testnet',
    '--source',
    source,
  ];
  if (!send) cliArgs.push('--send=no');
  cliArgs.push('--', fn);
  for (const [key, value] of Object.entries(args)) {
    cliArgs.push(`--${key}`, typeof value === 'string' ? value : JSON.stringify(value));
  }
  const res = run(STELLAR, cliArgs);
  return { ...res, tx: txHash(res.output) };
}

export function identityExists(name) {
  const res = spawnSync(STELLAR, ['keys', 'address', name], { encoding: 'utf8' });
  return res.status === 0;
}

export function addressOf(name) {
  return run(STELLAR, ['keys', 'address', name]).stdout.trim();
}

export function ensureIdentity(name) {
  if (!identityExists(name)) {
    run(STELLAR, ['keys', 'generate', name, '--fund', '--network', 'testnet']);
  } else {
    run(STELLAR, ['keys', 'fund', name, '--network', 'testnet'], { allowFail: true });
  }
  return addressOf(name);
}

export function ensureKeysmith() {
  if (!existsSync(KEYSMITH)) {
    run('cargo', ['build', '--release', '--manifest-path', join(ROOT, 'tools/keysmith/Cargo.toml')]);
  }
  return KEYSMITH;
}

export function signAttestation(keysmith, keyPath, escrowId, txRef, rail, at) {
  const out = join(ROOT, 'demo', `.tmp-sign-${process.pid}-${Date.now()}.json`);
  try {
    run(keysmith, ['sign', keyPath, escrowId, txRef, rail, String(at), out]);
    return readJson(out);
  } finally {
    if (existsSync(out)) unlinkSync(out);
  }
}
