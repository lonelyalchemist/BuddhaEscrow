**Languages:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)

# BuddhaEscrow

**An Open Rail escrow for cross-border settlement between Pix and UPI — a
neutral condition for coordinating the data that releases the payment, with the
payload kept sovereign at the origin central bank.**

Runs on Stellar testnet: on-chain contract, mock RBI/BCB bank APIs, and
fictional data with real institutional names.

Prototype developed for submission to LIFT Lab 2027 (FENASBAC/BCB).

- Contract (testnet): [`CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH`](https://stellar.expert/explorer/testnet/contract/CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH)
- Audit example: [`examples/audit-soy.json`](examples/audit-soy.json)
- Architecture: [`docs/architecture.md`](docs/architecture.md)
- Audit guide: [`docs/audit.md`](docs/audit.md)

**Start here:** [What Open Rail is](#what-open-rail-is) → [Why escrow the data](#why-escrow-the-data) → [How BuddhaEscrow works](#how-buddhaescrow-works) → [Repository map](#repository-map). 

---


### What Open Rail is

Open Rail is the **management of data interoperability between different
payment rails**. It is not a new payment rail and not a regulator: Pix and UPI
remain sovereign domestic rails, each with its own rules, message format,
jurisdiction and settlement model. It does not move money; it coordinates the
data around the money. Open Rail is the layer that lets two rail operators agree
on how data about a cross-border settlement is committed, exchanged and released
— without either side having to trust the other's database.

The starting point is Open Finance: consent-based data sharing proved that
institutions can expose data under an explicit scope and purpose. Open Rail is
the rail-level management of that same discipline: not sharing everything, but
coordinating the minimum data that proves a settlement and authorizes its
release. In practice, only the scoped payload and its proof cross the boundary;
neither bank exposes its database. The missing piece in cross-border payments is
not moving money — each rail already moves its own side of the payment — but
coordinating the data that proves the counterpart side and authorizes its
release. Cross-border is the typical ground; the principle applies to any two
rails that need to interoperate.

### Why escrow the data

The point is not to lock money or to hand a copy of the payload to a neutral
custodian. It is to hold the **release condition** of data at the origin, so the
settlement can prove itself without any institution surrendering custody of its
own records. That is the balance BuddhaEscrow is after: **sovereignty** (the
payload never leaves the origin bank), **privacy** (only the hash, the condition
and the grant go on-chain; the data itself stays off-chain) and **auditability**
(the condition, both attestations and the grant are public and verifiable). Two
central banks do not share a trusted ledger, so the neutral piece they share is
the condition — not a payload vault. The origin commits to the hash of its
payload, both parties attest, and the destination receives a time-boxed grant to
pull a copy from the origin. The money continues on Pix/UPI; the original payload
stays at the origin bank and the destination pulls a copy. Stellar stores the
hash, the 2-of-2 condition and the grant. This is **Model 1: origin-only**; in
this prototype Stellar is the neutral custodian of the condition, and in
production there is no neutral custodian: the condition runs directly on the
BRICS Pay DCMS blockchain.

The alternatives fail on at least one of those three axes. With **asymmetric
cryptography (PKE/KEM)**, the receiver becomes the custodian of the origin's
data even when the payload is encrypted; an HSM reduces the risk of key
compromise, but it does not change custody or remove residual risk. **Linguistic
steganography** adds auditability through the language of the rail, but it
inherits the receiver's custody and secret risk and adds overhead for cover
text, embedding and error-correcting codes, which makes high-volume storage
impractical. **Zero-knowledge proofs** give too much privacy and not enough
auditability for KYC: a compliance officer has to be able to verify the
settlement, not just its proof. BuddhaEscrow keeps the data at the origin and
exposes only what is needed to prove and release it.

### How BuddhaEscrow works

BuddhaEscrow is a prototype of an **Open Rail escrow** for cross-border settlement
between Pix and UPI. It does not move money or store the payload: it gives the
two central banks a **shared neutral condition** on Stellar.

1. the **destination bank** registers its Ed25519 and ML-DSA-65 keys on-chain
   with its Stellar account auth;
2. the **origin bank** commits the origin-rail payload by publishing only its
   `sha256` on Stellar; `create` reads the registered keys and requires the
   destination to match;
3. both banks attest a **2-of-2 condition** — Ed25519 **and** ML-DSA-65
   (post-quantum) — over a canonical message, each with its account auth;
4. when both attestations exist, Stellar issues a short-lived **grant**;
5. the **destination bank** presents the grant, pulls a copy of the payload from
   the origin bank, and checks `sha256(payload) == on-chain hash`.

The pull delivers a copy; retention after delivery belongs to the requesting
bank. Stellar is the neutral condition custodian in this prototype, never the
payload custodian.

```
 origin bank (RBI/BCB)          Stellar testnet             destination bank (BCB/RBI)
 payload (UPI/Pix)  ──hash──►  create + 2-of-2 + grant  ◄── attest
        │                            ▲
        ◄───── pull payload + grant ─┘   (pull is a copy)
        └── verify sha256(payload) == payload_hash   ◄── register keys
```

### Scenarios

| Scenario | `tx_ref` | Origin (escrowed) | Destination |
| --- | --- | --- | --- |
| Soy | `SOY-BR-IN-2026-001` | UPI — RBI (DGFT payee) | Pix — BCB (SECEX) |
| Medicines | `MED-IN-BR-2026-001` | Pix — BCB (SECEX) | UPI — RBI (DGFT) |

The Pix BR Code is built with the `pix-brcode` crate (MCC `0000`, POI `12`); the
UPI link is a standard `upi://pay` URI. Both are real encodings with fictional
identifiers. The Pix `txid` is the scenario id (hyphens kept for readability); a
production Pix `txid` is alphanumeric.

### Repository map

| Path | What is inside | Why the name / role |
| --- | --- | --- |
| `contracts/escrow/` | Soroban contract, events and 20 unit tests. | `contracts` holds the Soroban contracts; `escrow` is the condition primitive. Registers keys, creates, attests, grants, expires. |
| `tools/keysmith/` | Rust CLI with `gen` and `sign`; Ed25519 + ML-DSA-65. | `tools` are local utilities; `keysmith` forges keys and signatures. Deterministic keys are testnet-only. |
| `generators/pix/` | Rust Pix BR Code generator with vendored `pix-brcode`. | `generators` are payload encoders; `pix` is the rail. Builds the real payload with a real encoder. |
| `generators/upi/` | ESM UPI link generator. | `generators` are payload encoders; `upi` is the rail. Builds the standard URI and its hash. |
| `bank-api/` | Mock RBI/BCB HTTP APIs, configs and runtime audit log. | `bank-api` is the bank-side API. Simulates the bank hosting the payload and checks the chain before serving. |
| `scenarios/` | Scenario metadata, payload fixtures, demo keys and the testnet deployment manifest. | `scenarios` are the settlement stories; the folder holds their inputs and manifest. |
| `demo/` | `lib.mjs` helpers and `run.mjs` orchestration. | `demo` is the end-to-end demonstration; it orchestrates the story and writes evidence. |
| `examples/` | Audit bundles from real testnet runs. | `examples` are worked evidence: a reviewer can verify a run without executing it first. |
| `docs/` | `architecture.md` and `audit.md`. | `docs` is the detailed how-to; it keeps the README short. |
| `README.md` | This file. | `README` is the entry point and reading path for a reviewer. |

**Five-minute review:** read the three concept sections above, follow the diagram,
then open `examples/audit-summary.json` and `docs/architecture.md`. Use
`docs/audit.md` for the exact verification commands.

### Quickstart

Prerequisites: Rust, the Stellar CLI 30.x, Node.js 20+.

```sh
# build the contract and the signing tool
"${STELLAR_BIN:-stellar}" contract build --manifest-path contracts/escrow/Cargo.toml
cargo build --release --manifest-path tools/keysmith/Cargo.toml

# run both scenarios on testnet
node demo/run.mjs
```

If `stellar` is not on `PATH`, pass it explicitly:

```sh
STELLAR_BIN=/path/to/stellar node demo/run.mjs
# Windows (Git Bash), if installed under the user profile:
STELLAR_BIN="$HOME/.local/bin/stellar.exe" node demo/run.mjs
```

Before running the scenarios, the runner regenerates any missing payload
fixture. It creates and funds the `rbi` and `bcb` demo identities if they are
missing, has the destination register its keys, opens fresh escrows, signs both
attestations, reads the grant, pulls the payload from the origin bank, verifies
the hash, and writes new bundles to `examples/`. Each run uses a new `escrow_id`
(`RUN_ID`; default: timestamp).
Reusing a `RUN_ID` returns `EscrowExists`, so use a fresh value when overriding.

Override the deployment if needed:

```sh
CONTRACT_ID=C... RUN_ID=my-run-1 STELLAR_BIN=/path/to/stellar node demo/run.mjs
```

### What is on-chain

`register_destination` · `create` · `attest` · `get_grant` · `expire` ·
`get_escrow`, with events `destination_registered` · `created` · `attested` ·
`released` · `expired`. The destination registers its own Ed25519 and ML-DSA-65
keys; `create` reads them, requires the destination to match, and pins the
payload hash, origin rail, a 72 h window and a 24 h grant. Each attestation
requires the party's Stellar account auth, separate from the condition
signatures. The canonical signed message and the contract interface are
specified in [`docs/architecture.md`](docs/architecture.md).

### Verify

Every run is auditable rail by rail: key registration, on-chain escrow, both
attestation transactions, the grant, and the pulled bytes. See
[`docs/audit.md`](docs/audit.md) for the exact commands. The committed
`examples/` bundles were produced by real testnet transactions.

### Testnet only

No real keys, no real money. The demo keys in `scenarios/keys/` are
**deterministic and disposable** — never use them in production. The bank APIs
are mocks (`X-Mock: true`). Identifiers are fictitious.

### Path to production

- **Neutral custodian**: production runs the condition directly on the BRICS Pay
  DCMS blockchain; the Stellar layer is prototype-only and no neutral custodian
  remains.
- **Escrow id nonce**: the demo derives `escrow_id` from a timestamp; production
  must use a high-entropy nonce (CSPRNG, 32 bytes) generated by the origin and
  shared with the destination over an authenticated channel. The id is the
  escrow's primary key and the ML-DSA domain separator; never reuse it.
- Permissioned destination-address registry (bind the destination account to
  the legal bank).
- **Real bank APIs**: replace the mock RBI/BCB APIs with production bank APIs;
  mTLS + OAuth2/OIDC for authentication; the grant remains a bearer capability.
- HSM-backed key management for the condition keys and chain signers.
- Explicit settlement finality and reconciliation with the destination rail.
- Payload custody/retention policy for production (sovereign origin; no neutral
  payload custodian).
- **Mahayuga Audit System**: a shared auditable index inspired by Hindu
  cosmology, so both banks can locate and reconcile transactions. The system
  starts at the current Kali Yuga of Mahayuga 0; the next Mahayuga opens at
  Satya Yuga, and the Mahayuga only advances after the sum of all cycles. The
  Yuga limits are defined in divine years in the traditional 4:3:2:1 ratio.
  A transaction reference looks like `Transaction 1 — Kali Yuga: 1, Mahayuga: 0`.
- **Crypto-agility — classical + linguistic signatures**: each rail has a
  signature language — `anuṣṭubh` for UPI, medieval Galician-Portuguese for
  Pix. Post-quantum signatures are heavy; linguistic signatures add cultural
  beauty and resilience if the classical one falls. The auditing rail emits the
  condition in the language of the rail it audits — UPI auditing Pix uses
  medieval Galician-Portuguese; Pix auditing UPI uses `anuṣṭubh` — with a
  **new, non-shared key per auditor rail** that moves the mapping offset. The
  condition is the transaction reference, the classical signature, the
  linguistic signature and the key commitment; the linguistic signature is a
  linguistic mapping plus a tamper-evident marker verified against the on-chain
  commitment `H(L || context)`, with the offset key kept private. Verification
  happens on-chain before the data is served (`get_grant`/`get_escrow` in the
  `bank-api`), not locally; adding ML-DSA later is just another signature
  field/algorithm in the same envelope.

  ```text
  Transaction 1 — Kali Yuga: 1, Mahayuga: 0
  classical signature: <classical signature>
  linguistic signature (anuṣṭubh): <linguistic mapping in anuṣṭubh>
  key commitment: <H(offset key || context)>
  ```

### Open questions

Payload custody/retention in production (sovereign origin; the condition runs
directly on the BRICS Pay DCMS blockchain, with no neutral custodian), binding the
destination account to the legal bank, HSM-backed key management, and settlement
finality are recorded as open questions.

---

## Português

**Um escrow Open Rail para liquidação transfronteiriça entre Pix e UPI — uma condição neutra para coordenar o dado que libera o pagamento, com o payload mantido soberano no banco central de origem.**

Roda na testnet Stellar: contrato on-chain, APIs mock dos bancos RBI/BCB e dados fictícios com nomes institucionais reais.

Protótipo preparado para submissão ao LIFT Lab 2027 (FENASBAC/BCB).

### O que é Open Rail

Open Rail é a **gestão da interoperabilidade de dados entre diferentes trilhos
de pagamento**. Não é um trilho novo nem um regulador: Pix e UPI continuam
trilhos domésticos soberanos, cada um com suas regras, formato de mensagem,
jurisdição e modelo de liquidação. Ele não move dinheiro; coordena o dado ao
redor do dinheiro. Open Rail é a camada que permite que dois operadores de trilho
concordem sobre como o dado de uma liquidação transfronteiriça é comprometido,
trocado e liberado — sem que um precise confiar no banco de dados do outro.

O ponto de partida é o Open Finance: o compartilhamento de dados sob
consentimento mostrou que instituições conseguem expor dados com escopo e
finalidade explícitos. O Open Rail é a gestão desse mesmo critério no nível do
trilho: não compartilhar tudo, mas coordenar o mínimo de dado que prova uma
liquidação e autoriza a sua liberação. Na prática, só o payload escopado e a sua
prova cruzam a fronteira; nenhum banco expõe o seu banco de dados. O que falta no
cross-border não é mover dinheiro — cada trilho já move a sua ponta —, mas
coordenar o dado que prova a ponta da contraparte e autoriza a sua liberação.
Cross-border é o terreno típico; o princípio vale para quaisquer dois trilhos que
precisem interoperar.

### Por que o escrow do dado

O ponto não é trancar dinheiro nem entregar uma cópia do payload a um custodiante
neutro. É manter na origem a **condição de liberação** do dado, para que a
liquidação se prove sem que nenhuma instituição abra mão da custódia dos próprios
registros. Esse é o equilíbrio que o BuddhaEscrow busca: **soberania** (o payload
nunca sai do banco de origem), **privacidade** (só o hash, a condição e o grant
vão on-chain; o dado em si fica off-chain) e **auditabilidade** (a condição, os
dois atestes e o grant são públicos e verificáveis). Dois bancos centrais não
compartilham um ledger confiável, então a peça neutra que compartilham é a
condição — não um cofre de payload. A origem se compromete com o hash do seu
payload, as duas partes atestam, e o destino recebe um grant com prazo para puxar
uma cópia da origem. O dinheiro continua no Pix/UPI; o payload original permanece
no banco de origem e o destino puxa uma cópia. A Stellar guarda o hash, a
condição 2-de-2 e o grant. É o **Modelo 1: origem-only**; neste protótipo a
Stellar é o custodiante neutro da condição, e em produção não há custodiante
neutro: a condição roda diretamente na blockchain DCMS do BRICS Pay.

As alternativas falham em pelo menos um desses três eixos. Com **criptografia
assimétrica (PKE/KEM)**, o receptor vira custodiante dos dados da origem mesmo
com o payload cifrado; um HSM reduz o risco de comprometimento da chave, mas não
muda a custódia nem elimina o risco residual. A **esteganografia linguística**
acrescenta auditabilidade pela língua do trilho, mas herda a custódia e o risco
de segredo do receptor e soma overhead de texto de cobertura, embedding e códigos
de correção de erros, o que torna o armazenamento em alto volume inviável. As
**provas de conhecimento zero (ZKPs)** dão privacidade demais e auditabilidade de
menos para KYC: o compliance precisa verificar a liquidação, não apenas a prova.
O BuddhaEscrow mantém o dado na origem e expõe só o necessário para provar e
liberar.

### Como o BuddhaEscrow funciona

BuddhaEscrow é um protótipo de **escrow Open Rail** para liquidação transfronteiriça
entre Pix e UPI. Ele não move dinheiro e não guarda o payload: dá aos dois bancos
centrais uma **condição neutra compartilhada** na Stellar.

1. o **banco de destino** registra suas chaves Ed25519 e ML-DSA-65 on-chain com
   a auth da sua conta Stellar;
2. o **banco central de origem** compromete o payload do trilho de origem e
   publica apenas o `sha256` on-chain; o `create` lê as chaves registradas e
   exige que o destino confira;
3. os dois bancos atestam uma **condição 2-de-2** — Ed25519 **e** ML-DSA-65
   (pós-quântico) — sobre uma mensagem canônica, cada um com auth da conta;
4. com os dois atestes, a Stellar emite um **grant** de curta duração;
5. o **banco de destino** apresenta o grant, puxa uma cópia do payload do banco
   de origem e confere `sha256(payload) == hash on-chain`.

O payload escrowado fica hospedado no banco que o emitiu; a Stellar guarda só a
condição e o grant. É o **Modelo 1: origem-only**. A Stellar é o custodiante
neutro da condição neste protótipo, nunca do payload. O *pull* entrega uma cópia;
retenção e vazamento após a entrega são responsabilidade do banco requerente — o
protótipo não promete "sem cópia".

### Cenários

| Cenário | `tx_ref` | Origem (escrow) | Destino |
| --- | --- | --- | --- |
| Soja | `SOY-BR-IN-2026-001` | UPI — RBI (DGFT) | Pix — BCB (SECEX) |
| Medicamentos | `MED-IN-BR-2026-001` | Pix — BCB (SECEX) | UPI — RBI (DGFT) |

O `txid` Pix é o id do cenário (hífens mantidos por legibilidade); um `txid` Pix
real é alfanumérico.

### Mapa do repositório

| Caminho | O que tem dentro | Por que o nome / papel |
| --- | --- | --- |
| `contracts/escrow/` | Contrato Soroban, eventos e 20 testes unitários. | `contracts` guarda os contratos Soroban; `escrow` é o primitivo de condição. Registra chaves, cria, atesta, concede e expira. |
| `tools/keysmith/` | CLI Rust com `gen` e `sign`; Ed25519 + ML-DSA-65. | `tools` são utilitários locais; `keysmith` forja chaves e assinaturas. As chaves determinísticas são só de testnet. |
| `generators/pix/` | Gerador Rust de BR Code com `pix-brcode` vendorizado. | `generators` são encoders de payload; `pix` é o trilho. Produz o payload real com um encoder real. |
| `generators/upi/` | Gerador ESM de link UPI. | `generators` são encoders de payload; `upi` é o trilho. Produz a URI padrão e o seu hash. |
| `bank-api/` | APIs HTTP mock da RBI/BCB, configs e log de auditoria em runtime. | `bank-api` é a API do lado do banco. Simula o banco que hospeda o payload e confere a chain antes de entregar. |
| `scenarios/` | Metadados dos cenários, fixtures de payload, chaves demo e manifesto de deploy. | `scenarios` são as histórias de liquidação; a pasta guarda as entradas e o manifesto. |
| `demo/` | Helpers em `lib.mjs` e orquestração em `run.mjs`. | `demo` é a demonstração ponta a ponta; orquestra a história e grava a evidência. |
| `examples/` | Bundles de auditoria de execuções reais na testnet. | `examples` são evidência trabalhada: o avaliador verifica uma execução sem precisar rodá-la primeiro. |
| `docs/` | `architecture.md` e `audit.md`. | `docs` é o “como” detalhado; mantém o README curto. |
| `README.md` | Este arquivo. | `README` é a porta de entrada e o caminho de leitura para o avaliador. |

**Revisão em cinco minutos:** leia as três seções de conceito acima, acompanhe o
diagrama, depois abra `examples/audit-summary.json` e `docs/architecture.md`. Use
`docs/audit.md` para os comandos exatos de verificação.

### Como rodar

Pré-requisitos: Rust, Stellar CLI 30.x, Node.js 20+.

```sh
"${STELLAR_BIN:-stellar}" contract build --manifest-path contracts/escrow/Cargo.toml
cargo build --release --manifest-path tools/keysmith/Cargo.toml
node demo/run.mjs
```

Se `stellar` não estiver no `PATH`:

```sh
STELLAR_BIN=/caminho/para/stellar node demo/run.mjs
# Windows (Git Bash), se instalado no perfil do usuário:
STELLAR_BIN="$HOME/.local/bin/stellar.exe" node demo/run.mjs
```

O runner cria e financia as identidades `rbi` e `bcb` se faltarem, faz o destino
registrar as chaves, abre escrows novos, assina os dois atestes, lê o grant,
puxa o payload no banco de origem, confere o hash e grava os bundles em
`examples/`. Cada execução usa um `escrow_id` novo (`RUN_ID`), então é repetível.

### Verificação e limites

Cada execução é auditável trilho a trilho: registro das chaves, escrow on-chain,
as duas transações de ateste, o grant e os bytes puxados. Veja
[`docs/audit.md`](docs/audit.md).
Tudo é **testnet**: sem chaves reais, sem dinheiro real. As chaves de
`scenarios/keys/` são determinísticas e descartáveis — nunca use em produção. As
APIs dos bancos são mocks (`X-Mock: true`). ISO 20022/SWIFT está fora de escopo.

### Caminho para produção

- **Custodiante neutro**: em produção, a condição roda diretamente na blockchain
  DCMS do BRICS Pay; a camada Stellar é só do protótipo e não resta custodiante
  neutro.
- **Nonce do escrow id**: o demo deriva o `escrow_id` de um timestamp; em
  produção, usar um nonce de alta entropia (CSPRNG, 32 bytes) gerado pela
  origem e compartilhado com o destino por canal autenticado. O id é a chave
  primária do escrow e o separador de domínio do ML-DSA; nunca reutilizar.
- Registry permissionado de endereços de destino (vincular a conta de destino
  ao banco legal).
- **APIs reais dos bancos**: substituir as APIs mock da RBI/BCB pelas APIs de
  produção dos bancos; mTLS + OAuth2/OIDC na autenticação; o grant continua
  sendo uma capability bearer.
- Gestão de chaves em HSM para as chaves de condição e os signers da chain.
- Finalidade de liquidação explícita e reconciliação com o trilho de destino.
- Política de custódia/retenção do payload em produção (origem soberana; sem
  custodiante neutro de payload).
- **Mahayuga Audit System**: índice auditável compartilhado inspirado na
  cosmologia hindu, para que os dois bancos localizem e reconciliem transações.
  O sistema começa na Kali Yuga atual do Mahayuga 0; o próximo Mahayuga abre em
  Satya Yuga, e o Mahayuga só avança depois da soma de todos os ciclos. Os
  limites por Yuga estão definidos em anos divinos na proporção tradicional
  4:3:2:1. Uma referência de transação é `Transação 1 — Kali Yuga: 1, Mahayuga: 0`.
- **Crypto-agility — assinaturas clássicas + linguísticas**: cada trilho tem uma
  língua de assinatura — `anuṣṭubh` para UPI, galego-português medieval para
  Pix. Assinaturas pós-quânticas são pesadas; as linguísticas acrescentam beleza
  cultural e resiliência caso a clássica caia. O trilho auditor emite a condição
  na língua do trilho que audita — UPI auditando Pix usa galego-português
  medieval; Pix auditando UPI usa `anuṣṭubh` — com uma **chave nova, não
  compartilhada, por trilho auditor**, que movimenta o offset do mapeamento. A
  condição é a referência da transação, a assinatura clássica, a assinatura
  linguística e o compromisso da chave; a assinatura linguística é um mapeamento
  linguístico mais um marcador tamper-evident verificado contra o compromisso
  on-chain `H(L || contexto)`, com a chave de offset privada. A verificação
  acontece on-chain antes de fornecer o dado (`get_grant`/`get_escrow` no
  `bank-api`), não localmente; adicionar ML-DSA depois é só mais um
  campo/algoritmo de assinatura no mesmo envelope.

  ```text
  Transação 1 — Kali Yuga: 1, Mahayuga: 0
  assinatura clássica: <assinatura clássica>
  assinatura linguística (anuṣṭubh): <mapeamento linguístico em anuṣṭubh>
  compromisso da chave: <H(chave de offset || contexto)>
  ```

---

## Español

**Un escrow Open Rail para liquidación transfronteriza entre Pix y UPI — una condición neutral para coordinar el dato que libera el pago, con el payload mantenido soberano en el banco central de origen.**

Corre en Stellar testnet: contrato on-chain, APIs mock de los bancos RBI/BCB y datos ficticios con nombres institucionales reales.

Prototipo preparado para su presentación al LIFT Lab 2027 (FENASBAC/BCB).

### Qué es Open Rail

Open Rail es la **gestión de la interoperabilidad de datos entre diferentes
rieles de pago**. No es un riel nuevo ni un regulador: Pix y UPI siguen siendo
rieles domésticos soberanos, cada uno con sus reglas, formato de mensaje,
jurisdicción y modelo de liquidación. No mueve dinero; coordina el dato alrededor
del dinero. Open Rail es la capa que permite que dos operadores de riel acuerden
cómo se compromete, intercambia y libera el dato de una liquidación
transfronteriza — sin que uno tenga que confiar en la base de datos del otro.

El punto de partida es Open Finance: el intercambio de datos bajo consentimiento
demostró que las instituciones pueden exponer datos con alcance y finalidad
explícitos. Open Rail es la gestión de esa misma disciplina a nivel del riel: no
compartir todo, sino coordinar el mínimo dato que prueba una liquidación y
autoriza su liberación. En la práctica, solo el payload acotado y su prueba
cruzan la frontera; ningún banco expone su base de datos. Lo que falta en
cross-border no es mover dinero — cada riel ya mueve su propio tramo —, sino
coordinar el dato que prueba el tramo de la contraparte y autoriza su liberación.
Cross-border es el terreno típico; el principio vale para cualesquiera dos rieles
que necesiten interoperar.

### Por qué el escrow del dato

La idea no es bloquear dinero ni entregar una copia del payload a un custodio
neutral. Es mantener en el origen la **condición de liberación** del dato, para
que la liquidación se pruebe sin que ninguna institución entregue la custodia de
sus propios registros. Ese es el equilibrio que busca BuddhaEscrow: **soberanía**
(el payload nunca sale del banco de origen), **privacidad** (solo el hash, la
condición y el grant van on-chain; el dato en sí queda off-chain) y
**auditabilidad** (la condición, ambas atestaciones y el grant son públicos y
verificables). Dos bancos centrales no comparten un ledger confiable, así que la
pieza neutral que comparten es la condición — no una bóveda de payload. El origen
se compromete con el hash de su payload, ambas partes atestan, y el destino
recibe un grant con plazo para tomar una copia del origen. El dinero sigue en
Pix/UPI; el payload original permanece en el banco de origen y el destino toma
una copia. Stellar guarda el hash, la condición 2-de-2 y el grant. Es el
**Modelo 1: solo origen**; en este prototipo Stellar es el custodio neutral de la
condición, y en producción no hay custodio neutral: la condición corre
directamente en la blockchain DCMS de BRICS Pay.

Las alternativas fallan en al menos uno de esos tres ejes. Con **criptografía
asimétrica (PKE/KEM)**, el receptor pasa a custodiar los datos del origen incluso
con el payload cifrado; un HSM reduce el riesgo de compromiso de la clave, pero
no cambia la custodia ni elimina el riesgo residual. La **esteganografía
lingüística** añade auditabilidad por el lenguaje del riel, pero hereda la
custodia y el riesgo de secreto del receptor y suma overhead de texto de
cobertura, embedding y códigos de corrección de errores, lo que hace inviable el
almacenamiento de alto volumen. Las **pruebas de conocimiento cero (ZKPs)** dan
demasiada privacidad y poca auditabilidad para KYC: compliance necesita verificar
la liquidación, no solo la prueba. BuddhaEscrow mantiene el dato en el origen y
expone solo lo necesario para probarlo y liberarlo.

### Cómo funciona BuddhaEscrow

BuddhaEscrow es un prototipo de **escrow Open Rail** para liquidación
transfronteriza entre Pix y UPI. No mueve dinero ni guarda el payload: da a los
dos bancos centrales una **condición neutral compartida** en Stellar.

1. el **banco de destino** registra sus claves Ed25519 y ML-DSA-65 on-chain con
   la auth de su cuenta Stellar;
2. el **banco central de origen** compromete el payload del riel de origen y
   publica solo su `sha256` on-chain; `create` lee las claves registradas y exige
   que el destino coincida;
3. ambos bancos atestan una **condición 2-de-2** — Ed25519 **y** ML-DSA-65
   (poscuántico) — sobre un mensaje canónico, cada uno con auth de su cuenta;
4. con ambas atestaciones, Stellar emite un **grant** de corta duración;
5. el **banco de destino** presenta el grant, toma una copia del payload del
   banco de origen y verifica `sha256(payload) == hash on-chain`.

El payload escrowado permanece en el banco que lo emitió; Stellar guarda solo la
condición y el grant. Es el **Modelo 1: solo origen**. Stellar es el custodio
neutral de la condición en este prototipo, nunca del payload. El *pull* entrega
una copia; la retención y la filtración posteriores son responsabilidad del banco
solicitante: el prototipo no promete "sin copia".

### Escenarios

| Escenario | `tx_ref` | Origen (escrow) | Destino |
| --- | --- | --- | --- |
| Soja | `SOY-BR-IN-2026-001` | UPI — RBI (DGFT) | Pix — BCB (SECEX) |
| Medicamentos | `MED-IN-BR-2026-001` | Pix — BCB (SECEX) | UPI — RBI (DGFT) |

El `txid` Pix es el id del escenario (guiones por legibilidad); un `txid` Pix real
es alfanumérico.

### Mapa del repositorio

| Ruta | Qué contiene | Por qué el nombre / papel |
| --- | --- | --- |
| `contracts/escrow/` | Contrato Soroban, eventos y 20 pruebas unitarias. | `contracts` guarda los contratos Soroban; `escrow` es el primitivo de condición. Registra claves, crea, atesta, concede y expira. |
| `tools/keysmith/` | CLI Rust con `gen` y `sign`; Ed25519 + ML-DSA-65. | `tools` son utilidades locales; `keysmith` forja claves y firmas. Las claves deterministas son solo de testnet. |
| `generators/pix/` | Generador Rust de BR Code con `pix-brcode` vendorizado. | `generators` son encoders de payload; `pix` es el riel. Produce el payload real con un encoder real. |
| `generators/upi/` | Generador ESM de enlace UPI. | `generators` son encoders de payload; `upi` es el riel. Produce la URI estándar y su hash. |
| `bank-api/` | APIs HTTP mock de RBI/BCB, configs y log de auditoría en runtime. | `bank-api` es la API del lado del banco. Simula el banco que hospeda el payload y verifica la chain antes de entregar. |
| `scenarios/` | Metadatos de escenarios, fixtures de payload, claves demo y manifiesto de despliegue. | `scenarios` son las historias de liquidación; la carpeta guarda las entradas y el manifiesto. |
| `demo/` | Helpers en `lib.mjs` y orquestación en `run.mjs`. | `demo` es la demostración de punta a punta; orquesta la historia y escribe la evidencia. |
| `examples/` | Bundles de auditoría de ejecuciones reales en testnet. | `examples` son evidencia trabajada: el evaluador verifica una ejecución sin tener que correrla primero. |
| `docs/` | `architecture.md` y `audit.md`. | `docs` es el “cómo” detallado; mantiene corto el README. |
| `README.md` | Este archivo. | `README` es el punto de entrada y la ruta de lectura para el evaluador. |

**Revisión en cinco minutos:** lee las tres secciones de concepto de arriba, sigue
el diagrama, luego abre `examples/audit-summary.json` y `docs/architecture.md`.
Usa `docs/audit.md` para los comandos exactos de verificación.

### Cómo ejecutar

Requisitos: Rust, Stellar CLI 30.x, Node.js 20+.

```sh
"${STELLAR_BIN:-stellar}" contract build --manifest-path contracts/escrow/Cargo.toml
cargo build --release --manifest-path tools/keysmith/Cargo.toml
node demo/run.mjs
```

Si `stellar` no está en `PATH`:

```sh
STELLAR_BIN=/ruta/a/stellar node demo/run.mjs
# Windows (Git Bash), si está instalado en el perfil del usuario:
STELLAR_BIN="$HOME/.local/bin/stellar.exe" node demo/run.mjs
```

El runner crea y financia las identidades `rbi` y `bcb` si faltan, hace que el
destino registre sus claves, abre escrows nuevos, firma ambas atestaciones, lee
el grant, toma el payload del banco de origen, verifica el hash y escribe los
bundles en `examples/`. Cada ejecución usa un `escrow_id` nuevo (`RUN_ID`), por
lo que es repetible.

### Verificación y límites

Cada ejecución es auditable riel por riel: registro de claves, escrow on-chain,
las dos transacciones de atestación, el grant y los bytes tomados. Ver
[`docs/audit.md`](docs/audit.md). Todo es **testnet**: sin claves reales, sin
dinero real. Las claves de `scenarios/keys/` son deterministas y descartables —
nunca usar en producción. Las APIs de los bancos son mocks (`X-Mock: true`).
ISO 20022/SWIFT queda fuera del alcance.

### Camino a producción

- **Custodio neutral**: en producción, la condición corre directamente en la
  blockchain DCMS de BRICS Pay; la capa Stellar es solo del prototipo y no queda
  custodio neutral.
- **Nonce del escrow id**: el demo deriva el `escrow_id` de un timestamp; en
  producción, usar un nonce de alta entropía (CSPRNG, 32 bytes) generado por el
  origen y compartido con el destino por un canal autenticado. El id es la clave
  primaria del escrow y el separador de dominio de ML-DSA; nunca reutilizarlo.
- Registry permissionado de direcciones de destino (vincular la cuenta de destino
  al banco legal).
- **APIs reales de los bancos**: reemplazar las APIs mock de RBI/BCB por las
  APIs de producción de los bancos; mTLS + OAuth2/OIDC en la autenticación; el
  grant sigue siendo una capability bearer.
- Gestión de claves en HSM para las claves de condición y los firmantes de la
  chain.
- Finalidad de liquidación explícita y reconciliación con el riel de destino.
- Política de custodia/retención del payload en producción (origen soberano; sin
  custodio neutral de payload).
- **Mahayuga Audit System**: índice auditable compartido inspirado en la
  cosmología hindú, para que ambos bancos localicen y reconcilien transacciones.
  El sistema comienza en la Kali Yuga actual del Mahayuga 0; el próximo Mahayuga
  abre en Satya Yuga, y el Mahayuga solo avanza después de la suma de todos los
  ciclos. Los límites por Yuga están definidos en años divinos en la proporción
  tradicional 4:3:2:1. Una referencia de transacción es
  `Transacción 1 — Kali Yuga: 1, Mahayuga: 0`.
- **Crypto-agility — firmas clásicas + lingüísticas**: cada riel tiene un idioma
  de firma — `anuṣṭubh` para UPI, gallego-portugués medieval para Pix. Las
  firmas poscuánticas son pesadas; las lingüísticas añaden belleza cultural y
  resiliencia si la clásica cae. El riel auditor emite la condición en la lengua
  del riel que audita — UPI auditando Pix usa gallego-portugués medieval; Pix
  auditando UPI usa `anuṣṭubh` — con una **clave nueva, no compartida, por riel
  auditor**, que mueve el offset del mapeo. La condición es la referencia de la
  transacción, la firma clásica, la firma lingüística y el compromiso de la
  clave; la firma lingüística es un mapeo lingüístico más un marcador
  tamper-evident verificado contra el compromiso on-chain
  `H(L || contexto)`, con la clave de offset privada. La verificación ocurre
  on-chain antes de entregar el dato (`get_grant`/`get_escrow` en el
  `bank-api`), no localmente; agregar ML-DSA después es solo otro
  campo/algoritmo de firma en el mismo envelope.

  ```text
  Transacción 1 — Kali Yuga: 1, Mahayuga: 0
  firma clásica: <firma clásica>
  firma lingüística (anuṣṭubh): <mapeo lingüístico en anuṣṭubh>
  compromiso de la clave: <H(clave de offset || contexto)>
  ```
