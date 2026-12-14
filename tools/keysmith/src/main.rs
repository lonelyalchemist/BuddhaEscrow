use ed25519_dalek::{Signer, SigningKey as EdSigningKey};
use ml_dsa::{MlDsa65, SigningKey as MlSigningKey};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;

#[derive(Serialize, Deserialize)]
struct KeyFile {
    bank: String,
    ed25519_seed_hex: String,
    ed25519_pk_hex: String,
    mldsa_seed_hex: String,
    mldsa_pk_hex: String,
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex"))
        .collect()
}

fn seed32(text: &str) -> [u8; 32] {
    let bytes = unhex(text);
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&bytes);
    seed
}

fn gen_keys(bank: &str, seed_byte: u8) -> KeyFile {
    let ed_seed = [seed_byte; 32];
    let ed = EdSigningKey::from_bytes(&ed_seed);

    let ml_seed = [seed_byte; 32];
    let ml_signer = MlSigningKey::<MlDsa65>::from_seed(&ml_seed.into());
    let ml = ml_signer.expanded_key();

    KeyFile {
        bank: bank.to_string(),
        ed25519_seed_hex: hex(&ed_seed),
        ed25519_pk_hex: hex(&ed.verifying_key().to_bytes()),
        mldsa_seed_hex: hex(&ml_seed),
        mldsa_pk_hex: hex(&ml.verifying_key().encode()),
    }
}

fn canonical(escrow_id: &[u8; 32], tx_ref: &str, rail: u8, at: u64) -> Vec<u8> {
    let mut message = Vec::new();
    message.extend_from_slice(escrow_id);

    let tx = tx_ref.as_bytes();
    message.extend_from_slice(&(tx.len() as u16).to_be_bytes());
    message.extend_from_slice(tx);

    message.push(rail);
    message.extend_from_slice(b"settled");
    message.extend_from_slice(&at.to_be_bytes());
    message
}

fn sign(
    key: &KeyFile,
    escrow_id_hex: &str,
    tx_ref: &str,
    rail: &str,
    at: u64,
) -> serde_json::Value {
    let bytes = unhex(escrow_id_hex);
    let mut escrow_id = [0u8; 32];
    escrow_id.copy_from_slice(&bytes);

    let rail_tag = match rail {
        "pix" => 0u8,
        "upi" => 1u8,
        other => panic!("unknown rail: {other}"),
    };

    let message = canonical(&escrow_id, tx_ref, rail_tag, at);

    let ed = EdSigningKey::from_bytes(&seed32(&key.ed25519_seed_hex));
    let ed_sig = ed.sign(&message).to_bytes();

    let ml_signer = MlSigningKey::<MlDsa65>::from_seed(&seed32(&key.mldsa_seed_hex).into());
    let ml = ml_signer.expanded_key();
    let ml_sig = ml
        .sign_deterministic(&message, &escrow_id[..])
        .expect("sign")
        .encode();

    serde_json::json!({
        "bank": key.bank,
        "message_hex": hex(&message),
        "ed25519_sig_hex": hex(&ed_sig),
        "mldsa_sig_hex": hex(&ml_sig),
        "at": at,
    })
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("gen") => {
            let out_dir = args.get(2).expect("out dir");
            fs::create_dir_all(out_dir).expect("mkdir");
            for (bank, seed_byte) in [("rbi", 1u8), ("bcb", 2u8)] {
                let key = gen_keys(bank, seed_byte);
                let path = format!("{out_dir}/{bank}.json");
                fs::write(&path, serde_json::to_string_pretty(&key).expect("json")).expect("write");
                println!("{bank}: ed25519_pk={} mldsa_pk={}", key.ed25519_pk_hex, key.mldsa_pk_hex);
            }
        }
        Some("sign") => {
            let key_path = args.get(2).expect("key file");
            let key: KeyFile =
                serde_json::from_str(&fs::read_to_string(key_path).expect("read")).expect("key json");

            let at: u64 = args.get(6).expect("at").parse().expect("at u64");
            let signed = sign(&key, &args[3], &args[4], &args[5], at);

            if let Some(path) = args.get(7) {
                fs::write(path, serde_json::to_string_pretty(&signed).expect("json")).expect("write");
            }
            println!("{}", serde_json::to_string_pretty(&signed).expect("json"));
        }
        _ => panic!("usage: keysmith gen <out_dir> | sign <key.json> <escrow_id_hex> <tx_ref> <rail> <at> [out.json]"),
    }
}
