import { createHash } from 'node:crypto';
import { pathToFileURL } from 'node:url';

const scenarios = {
  soy: {
    pa: 'dgft@sbi',
    pn: 'DGFT',
    am: '36960000.00',
    cu: 'INR',
    tn: 'IMPORT SETTLEMENT SOY',
    tr: 'SOY-BR-IN-2026-001',
  },
  meds: {
    pa: 'dgft@sbi',
    pn: 'DGFT',
    am: '22000000.00',
    cu: 'INR',
    tn: 'IMPORT SETTLEMENT MEDS',
    tr: 'MED-IN-BR-2026-001',
  },
};

const ORDER = ['pa', 'pn', 'am', 'cu', 'tn', 'tr'];

const enc = (value) => String(value).replace(/ /g, '%20');

export function buildUpi(fields) {
  for (const key of ['mc', 'sign', 'mode', 'orgid']) {
    if (key in fields) throw new Error(`UPI basic link must omit ${key}`);
  }
  const query = ORDER.map((key) => `${key}=${enc(fields[key])}`).join('&');
  return `upi://pay?${query}`;
}

export function buildScenario(name) {
  const fields = scenarios[name];
  if (!fields) throw new Error(`unknown scenario: ${name}`);
  const payload = buildUpi(fields);
  return {
    scenario: name,
    rail: 'upi',
    tx_ref: fields.tr,
    merchant: fields.pn,
    payload,
    sha256: createHash('sha256').update(payload).digest('hex'),
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const all = Object.keys(scenarios).map(buildScenario);
  console.log(JSON.stringify(all, null, 2));
}
