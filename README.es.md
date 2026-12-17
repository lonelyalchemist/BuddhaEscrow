**Idiomas:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)

# BuddhaEscrow

**Un escrow Open Rail para la interoperabilidad entre Pix y UPI: arquitectura soberana de ciberseguridad financiera.**

Corre en Stellar testnet: contrato on-chain, APIs mock de los bancos RBI/BCB y datos ficticios con nombres institucionales reales.

Prototipo desarollado para su presentación al LIFT Lab 2027.

- Contrato (testnet): [`CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH`](https://stellar.expert/explorer/testnet/contract/CDT4IQBSRDL3NYCOTL7HONT5JEVOG72UNFT25GW6KHNKHVMIV6BHSKQH)
- Ejemplo de auditoría: [`examples/audit-soy.json`](examples/audit-soy.json)
- Arquitectura: [`docs/architecture.md`](docs/architecture.md)
- Guía de auditoría: [`docs/audit.md`](docs/audit.md)

***Empiece aquí:*** [Qué es Open Rail](#Que-es-Open-Rail) → [Por qué el escrow del dato](#Por-que-el-escrow-del-dato) → [Cómo funciona BuddhaEscrow](#Como-funciona-BuddhaEscrow) → [Mapa del repositorio](#Mapa-del-repositorio). 

---

### Qué es Open Rail

Open Rail es la **gestión de la interoperabilidad de datos entre diferentes rieles
de pago**. No es un riel nuevo: Pix y UPI siguen siendo
rieles nacionales soberanos, cada uno con sus propias reglas, formato de mensaje,
jurisdicción y modelo de liquidación. No mueve dinero; coordina los datos en torno al
dinero. Open Rail es la capa que permite que dos operadores de rieles
acuerden cómo se auditan los datos de una transacción transfronteriza sin comprometer la soberanía ni la seguridad de las partes involucradas.

Se trata de una adaptación del concepto de Open Finance. Open Finance comparte datos financieros de los usuarios, con su consentimiento, entre instituciones financieras. Open Rail adapta la misma arquitectura al nivel del riel. Mientras que Open Finance se basa en la relación usuario-institución, Open Rail se basa en la relación riel-riel. En la práctica, solo los datos necesarios para la auditoría cruzan la frontera; ningún banco expone su base de datos ni almacena datos de otro riel.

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

Antes de ejecutar los escenarios, el runner regenera cualquier fixture de
payload ausente. Crea y financia las identidades `rbi` y `bcb` si faltan, hace
que el destino registre sus claves, abre escrows nuevos, firma ambas atestaciones, lee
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
