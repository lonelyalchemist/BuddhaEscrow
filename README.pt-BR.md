**Idiomas:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)

# BuddhaEscrow

**Um escrow Open Rail para interoperabilidade entre Pix e UPI — Arquitetura soberana de cibersegurança financeira.**

Roda na testnet Stellar: contrato on-chain, APIs mock dos bancos RBI/BCB e dados fictícios com nomes institucionais reais.

Protótipo desenvolvido para submissão ao LIFT Lab 2027.

- Contrato (testnet): [`CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH`](https://stellar.expert/explorer/testnet/contract/CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH)
- Exemplo de auditoria: [`examples/audit-soy.json`](examples/audit-soy.json)
- Arquitetura: [`docs/architecture.md`](docs/architecture.md)
- Guia de auditoria: [`docs/audit.md`](docs/audit.md)

***Comece aqui:*** [O que é Open Rail](#O-que-é-Open-Rail) → [Por que o escrow do dado](#Por-que-o-escrow-do-dado) → [Como funciona BuddhaEscrow](#Como-o-BuddhaEscrow-funciona) → [Cenários](#Cenários) → [Mapa do repositório](#Mapa-do-repositório) → [Como rodar](#Como-rodar) → [Verificação e limites](#Verificação-e-limites) → [Caminho para produção](#Caminho-para-produção). 

### O que é Open Rail

Open Rail é a **gestão da interoperabilidade de dados entre diferentes trilhos
de pagamento**. Não é um sistema novo: Pix e UPI continuam
sistemas de pagamentos domésticos soberanos, cada um com suas regras, formato de mensagem,
jurisdição e modelo de liquidação. Ele é a camada que permite que dois trilhos
concordem sobre como o dado de uma transação transfronteiriça é compartilhado sem comprometer a soberania nem a segurança das partes envolvidas.

Trata-se de uma adaptação do conceito de Open Finance. O Open Finance compartilha dados financeiros de usuários, sob consentimento, entre instituiçõess financeiras. O Open Rail adapta a mesma arquitetura para o nível do trilho. Enquanto o Open Finance se baseia na relação usuário-instituição, o Open Rail se baseia na relação trilho-trilho. Na prática, só os dados necessários para auditoria cruzam a fronteira; nenhum banco expõe o seu banco de dados nem armazena dados de outro trilho.

### Por que o escrow do dado

No contexto de Open Rail, o escrow não tem como finalidade trancar dinheiro, mas sim ser o mecanismo que mantém na origem a **condição de liberação** do dado, para que a
transação se prove sem que nenhuma instituição abra mão da custódia dos próprios
dados. Esse é o equilíbrio que o BuddhaEscrow busca: **soberania** (o payload
nunca sai do banco de origem), **privacidade** (só o hash, a condição e o grant
vão on-chain; o dado em si fica off-chain e é liberado por tempo limitado para o outro trilho) e **auditabilidade** (a condição, os
dois atestes e o grant são públicos e verificáveis). A origem se compromete com o hash do seu
payload, as duas partes atestam, e o destino recebe um grant com prazo para puxar
uma cópia da origem. O dinheiro continua no Pix/UPI; o payload original permanece
no banco de origem e o destino puxa uma cópia. A Stellar guarda o hash, a
condição 2-de-2 e o grant. É o **Modelo 1: origem-only**; neste protótipo a
Stellar é o custodiante neutro da condição, e em produção não há custodiante
neutro: a condição roda diretamente na blockchain DCMS do BRICS Pay.

As alternativas falham em pelo menos um desses três eixos. Com **criptografia
assimétrica (PKE/KEM)**, o receptor vira custodiante dos dados da origem mesmo
com o payload cifrado; um HSM reduz o risco de comprometimento da chave, mas não
muda a custódia nem elimina o risco de comprometimento dos dados através do vazamentos das chaves. A **esteganografia linguística**
acrescenta auditabilidade por poder ser uma camada de codificação na língua do trilho, mas herda a custódia e o risco
de segredo do receptor e soma overhead de texto de cobertura, embedding e códigos
de correção de erros, o que torna o armazenamento em alto volume inviável. As
**provas de conhecimento zero (ZKPs)** dão privacidade demais e auditabilidade de
menos para KYC: o compliance precisa verificar os dados da transação, não apenas a prova.
O BuddhaEscrow mantém o dado na origem e expõe só o necessário para provar e por tempo limitado.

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

Antes de rodar os cenários, o runner regenera qualquer fixture de payload
ausente. Ele cria e financia as identidades `rbi` e `bcb` se faltarem, faz o
destino registrar as chaves, abre escrows novos, assina os dois atestes, lê o grant,
puxa o payload no banco de origem, confere o hash e grava os bundles em
`examples/`. Cada execução usa um `escrow_id` novo (`RUN_ID`), então é repetível.

### Verificação e limites

Cada execução é auditável trilho a trilho: registro das chaves, escrow on-chain,
as duas transações de ateste, o grant e os bytes puxados. Veja
[`docs/audit.md`](docs/audit.md).
Tudo é **testnet**: sem chaves reais, sem dinheiro real. As chaves de
`scenarios/keys/` são determinísticas e descartáveis — nunca use em produção. As
APIs dos bancos são mocks (`X-Mock: true`). 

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
