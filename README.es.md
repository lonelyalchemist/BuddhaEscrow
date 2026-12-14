**Idiomas:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)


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

### Por qué hacer escrow del dato, no del dinero

Dos bancos centrales no comparten un ledger confiable, y ninguno debería entregar
su payload a un custodio neutral solo para coordinar una liberación. Setuescrow
no hace escrow de dinero; hace escrow de la **condición de liberación del dato**.
El origen se compromete con el hash de su payload, ambas partes atestan, y el
destino recibe un grant con plazo para tomar el payload del origen. El dinero
sigue en Pix/UPI; el payload original permanece en el banco de origen y el
destino toma una copia. Stellar guarda el hash, la condición 2-de-2 y el grant.
Es el **Modelo 1: solo origen**.

### Cómo funciona Setuescrow

Setuescrow es un prototipo de **escrow Open Rail** para liquidación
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
condición y el grant. Es el **Modelo 1: solo origen**. El *pull* entrega una
copia; la retención y la filtración posteriores son responsabilidad del banco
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

- **Nonce del escrow id**: el demo deriva el `escrow_id` de un timestamp; en
  producción, usar un nonce de alta entropía (CSPRNG, 32 bytes) generado por el
  origen y compartido con el destino por un canal autenticado. El id es la clave
  primaria del escrow y el separador de dominio de ML-DSA; nunca reutilizarlo.
- Registry permissionado de direcciones de destino (vincular la dirección
  Stellar al banco legal).
- mTLS + OAuth2/OIDC en la autenticación de las APIs de los bancos; el grant es
  bearer.
- Gestión de claves en HSM para las claves de condición y los firmantes Stellar.
- Finalidad de liquidación explícita y reconciliación con el riel de destino.
- Política de custodia/retención del payload en producción.
