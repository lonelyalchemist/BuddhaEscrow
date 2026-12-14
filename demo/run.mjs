import { spawn } from 'node:child_process';
import { join } from 'node:path';
import {
  ROOT,
  STELLAR,
  addressOf,
  ensureIdentity,
  ensureKeysmith,
  invoke,
  readJson,
  sha256hex,
  signAttestation,
  writeJson,
} from './lib.mjs';

const deployment = readJson(join(ROOT, 'scenarios/deployment.testnet.json'));
const scenarios = readJson(join(ROOT, 'scenarios/scenarios.json'));
const payloads = [
  ...readJson(join(ROOT, 'scenarios/payloads.upi.json')),
  ...readJson(join(ROOT, 'scenarios/payloads.pix.json')),
];
const keys = {
  rbi: readJson(join(ROOT, 'scenarios/keys/rbi.json')),
  bcb: readJson(join(ROOT, 'scenarios/keys/bcb.json')),
};

const contractId = process.env.CONTRACT_ID || deployment.contractId;
const runId = process.env.RUN_ID || String(Date.now());

function findPayload(rail, txRef) {
  const found = payloads.find((p) => p.rail === rail && p.tx_ref === txRef);
  if (!found) throw new Error(`no ${rail} payload for ${txRef}`);
  return found;
}

function startBank(configFile, sourceName) {
  const child = spawn(
    process.execPath,
    [join(ROOT, 'bank-api/server.mjs'), join(ROOT, 'bank-api/config', configFile)],
    {
      env: { ...process.env, STELLAR_BIN: STELLAR, STELLAR_SOURCE: sourceName },
      stdio: ['ignore', 'pipe', 'pipe'],
    },
  );
  child.stdout.on('data', (d) => process.stdout.write(`[bank ${configFile}] ${d}`));
  child.stderr.on('data', (d) => process.stderr.write(`[bank ${configFile}] ${d}`));
  return child;
}

async function waitFor(url, tries = 50) {
  for (let i = 0; i < tries; i += 1) {
    try {
      const res = await fetch(url);
      if (res.ok) return;
    } catch {
      // not ready yet
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`timeout waiting for ${url}`);
}

async function fetchWithRetry(url, options = {}, tries = 5) {
  let lastError;
  for (let i = 0; i < tries; i += 1) {
    try {
      const res = await fetch(url, options);
      if (res.status === 200 || ![403, 502, 503].includes(res.status)) return res;
      lastError = new Error(`pull returned ${res.status}`);
    } catch (err) {
      lastError = err;
    }
    await new Promise((r) => setTimeout(r, 500));
  }
  throw lastError;
}

async function main() {
  const keysmith = ensureKeysmith();
  for (const name of ['rbi', 'bcb']) ensureIdentity(name);
  const addresses = { rbi: addressOf('rbi'), bcb: addressOf('bcb') };

  const audits = [];
  let banks = [];
  try {
    banks = [startBank('rbi.json', 'rbi'), startBank('bcb.json', 'bcb')];
    await waitFor('http://127.0.0.1:4010/health');
    await waitFor('http://127.0.0.1:4020/health');
    for (const scenario of scenarios) {
      const { origin, destination } = scenario;
      const originKeys = keys[origin.bank.toLowerCase()];
      const destKeys = keys[destination.bank.toLowerCase()];
      const originPayload = findPayload(origin.rail, scenario.tx_ref);
      const destPayload = findPayload(destination.rail, scenario.tx_ref);
      const payloadHash = sha256hex(originPayload.payload);
      if (payloadHash !== originPayload.sha256) throw new Error('fixture hash mismatch');

      const escrowId = sha256hex(`${scenario.name}|${scenario.tx_ref}|${runId}`);
      const originAddress = addresses[origin.stellarIdentity];
      const destAddress = addresses[destination.stellarIdentity];

      console.log(`\n=== ${scenario.title} ===`);
      console.log(`escrow ${escrowId} hash ${payloadHash}`);

      const registration = invoke(
        contractId,
        destination.stellarIdentity,
        'register_destination',
        {
          destination: destAddress,
          escrow_id: escrowId,
          ed_pk: destKeys.ed25519_pk_hex,
          ml_pk: destKeys.mldsa_pk_hex,
        },
      );
      if (!registration.tx) throw new Error('registration tx missing');

      const params = {
        origin_ed_pk: originKeys.ed25519_pk_hex,
        origin_ml_pk: originKeys.mldsa_pk_hex,
        window_secs: 259200,
        grant_secs: 86400,
      };

      const created = invoke(contractId, origin.stellarIdentity, 'create', {
        origin: originAddress,
        destination: destAddress,
        escrow_id: escrowId,
        tx_ref: scenario.tx_ref,
        origin_rail: origin.rail,
        payload_hash: payloadHash,
        params,
      });

      const at = Math.floor(Date.now() / 1000);
      const originSig = signAttestation(
        keysmith,
        join(ROOT, 'scenarios/keys', `${origin.bank.toLowerCase()}.json`),
        escrowId,
        scenario.tx_ref,
        origin.rail,
        at,
      );
      const originAttest = invoke(contractId, origin.stellarIdentity, 'attest', {
        escrow_id: escrowId,
        party: 0,
        at,
        ed_sig: originSig.ed25519_sig_hex,
        ml_sig: originSig.mldsa_sig_hex,
      });

      const destSig = signAttestation(
        keysmith,
        join(ROOT, 'scenarios/keys', `${destination.bank.toLowerCase()}.json`),
        escrowId,
        scenario.tx_ref,
        origin.rail,
        at,
      );
      const destAttest = invoke(contractId, destination.stellarIdentity, 'attest', {
        escrow_id: escrowId,
        party: 1,
        at,
        ed_sig: destSig.ed25519_sig_hex,
        ml_sig: destSig.mldsa_sig_hex,
      });

      const grantRes = invoke(
        contractId,
        origin.stellarIdentity,
        'get_grant',
        { escrow_id: escrowId, party: 1 },
        { send: false },
      );
      const grant = JSON.parse(grantRes.stdout.trim());
      if (!grant) throw new Error('grant not issued');

      const port = origin.rail === 'upi' ? 4010 : 4020;
      const pullRes = await fetchWithRetry(
        `http://127.0.0.1:${port}/payload/${encodeURIComponent(scenario.tx_ref)}?escrow_id=${escrowId}`,
        { headers: { 'x-requester': `${destination.bank} (${destination.rail})` } },
      );
      const pulled = await pullRes.json();
      if (pullRes.status !== 200) {
        throw new Error(`pull failed with status ${pullRes.status}: ${JSON.stringify(pulled)}`);
      }
      const deliveredHash = pulled.payload ? sha256hex(pulled.payload) : null;
      const hashMatches = deliveredHash === payloadHash;
      if (!hashMatches) throw new Error('delivered payload hash mismatch');
      const grantLifetime = grant.expires_at - grant.issued_at;
      if (grantLifetime !== params.grant_secs) {
        throw new Error(`unexpected grant lifetime ${grantLifetime}`);
      }

      const audit = {
        scenario: scenario.name,
        title: scenario.title,
        network: 'testnet',
        contract_id: contractId,
        escrow_id: escrowId,
        run_id: runId,
        tx_ref: scenario.tx_ref,
        origin: {
          bank: origin.bank,
          rail: origin.rail,
          address: originAddress,
          organ: scenario.organs.origin,
        },
        destination: {
          bank: destination.bank,
          rail: destination.rail,
          address: destAddress,
          organ: scenario.organs.destination,
        },
        amounts: scenario.amounts,
        payload: {
          rail: origin.rail,
          tx_ref: originPayload.tx_ref,
          bytes: originPayload.payload.length,
          sha256: payloadHash,
          delivered_sha256: deliveredHash,
          matches: hashMatches,
        },
        destination_leg: {
          rail: destination.rail,
          bytes: destPayload.payload.length,
          sha256: destPayload.sha256,
        },
        on_chain: {
          register_destination_tx: registration.tx,
          created_tx: created.tx,
          attest_origin_tx: originAttest.tx,
          attest_destination_tx: destAttest.tx,
          grant,
          released: true,
        },
        attestations: {
          origin: {
            at,
            message_hex: originSig.message_hex,
            ed25519_sig_hex: originSig.ed25519_sig_hex,
            mldsa_sig_hex: originSig.mldsa_sig_hex,
          },
          destination: {
            at,
            message_hex: destSig.message_hex,
            ed25519_sig_hex: destSig.ed25519_sig_hex,
            mldsa_sig_hex: destSig.mldsa_sig_hex,
          },
        },
        pull: {
          requester: `${destination.bank} (${destination.rail})`,
          status: pullRes.status,
          delivered_at: pulled.delivered_at,
          hash_matches: hashMatches,
        },
        generated_at: new Date().toISOString(),
      };

      audits.push(audit);
      writeJson(join(ROOT, 'examples', `audit-${scenario.name}.json`), audit);
      console.log(`register tx ${registration.tx}`);
      console.log(`create tx ${created.tx}`);
      console.log(`origin attest tx ${originAttest.tx}`);
      console.log(`destination attest tx ${destAttest.tx}`);
      console.log(`grant ${grant.issued_at} -> ${grant.expires_at}`);
      console.log(`pull ${pullRes.status} hash_matches=${hashMatches}`);
    }
  } finally {
    for (const b of banks) b.kill();
  }

  writeJson(join(ROOT, 'examples', 'audit-summary.json'), {
    network: 'testnet',
    contract_id: contractId,
    run_id: runId,
    runs: audits.map((a) => ({
      scenario: a.scenario,
      escrow_id: a.escrow_id,
      tx_ref: a.tx_ref,
      released: a.on_chain.released,
      hash_matches: a.payload.matches,
      register_destination_tx: a.on_chain.register_destination_tx,
      created_tx: a.on_chain.created_tx,
      attest_origin_tx: a.on_chain.attest_origin_tx,
      attest_destination_tx: a.on_chain.attest_destination_tx,
    })),
    generated_at: new Date().toISOString(),
  });
  console.log(`\nwrote ${audits.length} audit bundle(s) to examples/`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
