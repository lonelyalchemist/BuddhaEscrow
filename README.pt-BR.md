**Idiomas:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)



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

### Por que fazer escrow do dado, não do dinheiro

Dois bancos centrais não compartilham um ledger confiável, e nenhum deve entregar
o payload a um custodiante neutro só para coordenar uma liberação. O Setuescrow
não faz escrow de dinheiro; faz escrow da **condição de liberação do dado**. A
origem se compromete com o hash do seu payload, as duas partes atestam, e o
destino recebe um grant com prazo para puxar o payload da origem. O dinheiro
continua no Pix/UPI; o payload original permanece no banco de origem e o destino
puxa uma cópia. A Stellar guarda o hash, a condição 2-de-2 e o grant. É o
**Modelo 1: origem-only**.

### Como o Setuescrow funciona

Buddhaescrow é um protótipo de **escrow Open Rail** para liquidação transfronteiriça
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
condição e o grant. É o **Modelo 1: origem-only**. O *pull* entrega uma cópia;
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

- **Nonce do escrow id**: o demo deriva o `escrow_id` de um timestamp; em
  produção, usar um nonce de alta entropia (CSPRNG, 32 bytes) gerado pela
  origem e compartilhado com o destino por canal autenticado. O id é a chave
  primária do escrow e o separador de domínio do ML-DSA; nunca reutilizar.
- Registry permissionado de endereços de destino (vincular o endereço Stellar
  ao banco legal).
- mTLS + OAuth2/OIDC na autenticação das APIs dos bancos; o grant é bearer.
- Gestão de chaves em HSM para as chaves de condição e os signers Stellar.
- Finalidade de liquidação explícita e reconciliação com o trilho de destino.
- Política de custódia/retenção do payload em produção.
