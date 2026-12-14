import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, mkdirSync, readFileSync } from 'node:fs';
import http from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const configPath = process.argv[2];
if (!configPath) {
  console.error('usage: node bank-api/server.mjs bank-api/config/<bank>.json');
  process.exit(1);
}

const config = JSON.parse(readFileSync(configPath, 'utf8'));
process.on('uncaughtException', (err) => {
  console.error('uncaught exception', err);
  process.exit(1);
});
process.on('unhandledRejection', (err) => {
  console.error('unhandled rejection', err);
  process.exit(1);
});
const deployment = JSON.parse(
  readFileSync(join(ROOT, 'scenarios/deployment.testnet.json'), 'utf8'),
);
const contractId = process.env.CONTRACT_ID || deployment.contractId;
const stellar = process.env.STELLAR_BIN || 'stellar';

const payloads = ['payloads.upi.json', 'payloads.pix.json']
  .flatMap((file) => JSON.parse(readFileSync(join(ROOT, 'scenarios', file), 'utf8')))
  .filter((payload) => payload.rail === config.rail);

function invokeRead(fn, args) {
  const source = process.env.STELLAR_SOURCE || config.stellarSource || 'deployer';
  const cliArgs = [
    'contract',
    'invoke',
    '--id',
    contractId,
    '--network',
    'testnet',
    '--source',
    source,
    '--send=no',
    '--',
    fn,
  ];
  for (const [key, value] of Object.entries(args)) {
    cliArgs.push(`--${key}`, typeof value === 'string' ? value : JSON.stringify(value));
  }
  const res = spawnSync(stellar, cliArgs, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (res.error) return { ok: false, error: String(res.error) };
  if (res.status !== 0) {
    return { ok: false, error: `${res.stdout || ''}\n${res.stderr || ''}`.trim() };
  }
  try {
    return { ok: true, value: JSON.parse(res.stdout.trim()) };
  } catch (err) {
    return { ok: false, error: `invalid invoke output: ${err.message}` };
  }
}

function send(res, code, body, headers = {}) {
  res.writeHead(code, {
    'content-type': 'application/json; charset=utf-8',
    'x-mock': 'true',
    ...headers,
  });
  res.end(`${JSON.stringify(body)}\n`);
}

const server = http.createServer((req, res) => {
  console.error(`request ${req.method} ${req.url}`);
  const url = new URL(req.url, `http://localhost:${config.port}`);

  if (url.pathname === '/health') {
    return send(res, 200, { bank: config.bank, rail: config.rail, mocked: true });
  }

  const match = url.pathname.match(/^\/payload\/(.+)$/);
  if (!match) return send(res, 404, { error: 'not_found' });

  const txRef = decodeURIComponent(match[1]);
  const escrowId = (url.searchParams.get('escrow_id') || '').toLowerCase();
  const requester = req.headers['x-requester'] || 'unknown';
  const payload = payloads.find((p) => p.tx_ref === txRef);

  if (!payload) {
    return send(res, 404, { error: 'payload_not_hosted', bank: config.bank, tx_ref: txRef });
  }
  if (!/^[0-9a-f]{64}$/.test(escrowId)) {
    return send(res, 400, { error: 'escrow_id_required', tx_ref: txRef });
  }

  const grant = invokeRead('get_grant', { escrow_id: escrowId, party: 1 });
  if (!grant.ok || grant.value === null) {
    return send(res, 403, {
      error: 'grant_required',
      tx_ref: txRef,
      detail: grant.ok ? 'no grant on chain' : grant.error,
    });
  }

  const escrow = invokeRead('get_escrow', { escrow_id: escrowId });
  if (!escrow.ok) {
    const notFound = /EscrowNotFound|Contract, #2|MissingValue/.test(escrow.error || '');
    return send(res, notFound ? 404 : 502, {
      error: notFound ? 'escrow_not_found' : 'chain_unavailable',
      detail: escrow.error,
    });
  }
  if (escrow.value?.tx_ref !== txRef) {
    return send(res, 403, { error: 'escrow_tx_ref_mismatch', tx_ref: txRef });
  }
  if (escrow.value?.origin_rail !== config.rail) {
    return send(res, 403, { error: 'escrow_rail_mismatch', tx_ref: txRef });
  }

  const payloadSha256 = createHash('sha256').update(payload.payload).digest('hex');
  const onChainHash = escrow.value.payload_hash;
  const hashMatches = payloadSha256 === onChainHash;

  const record = {
    bank: config.bank,
    rail: config.rail,
    tx_ref: txRef,
    escrow_id: escrowId,
    requester,
    requested_at: new Date().toISOString(),
    grant: grant.value,
    payload_sha256: payloadSha256,
    on_chain_payload_hash: onChainHash,
    hash_matches: hashMatches,
  };
  mkdirSync(join(ROOT, 'bank-api/data'), { recursive: true });
  appendFileSync(join(ROOT, 'bank-api/data/audit.log'), `${JSON.stringify(record)}\n`);

  if (!hashMatches) {
    return send(res, 409, { error: 'payload_hash_mismatch', ...record });
  }

  return send(res, 200, {
    bank: config.bank,
    rail: config.rail,
    tx_ref: txRef,
    escrow_id: escrowId,
    payload: payload.payload,
    payload_sha256: payloadSha256,
    grant: grant.value,
    delivered_at: new Date().toISOString(),
    mock: true,
  });
});

server.keepAliveTimeout = 120_000;
server.headersTimeout = 125_000;

server.listen(config.port, '127.0.0.1', () => {
  console.log(`${config.bank} (${config.rail}) mock bank API listening on :${config.port}`);
});
