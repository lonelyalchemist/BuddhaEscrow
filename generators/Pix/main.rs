use pix_brcode::{encode_brcode, BrCode};
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
struct Payload {
    scenario: &'static str,
    rail: &'static str,
    tx_ref: &'static str,
    merchant: &'static str,
    payload: String,
    sha256: String,
}

fn pix(
    scenario: &'static str,
    tx_ref: &'static str,
    amount: &'static str,
    description: &'static str,
) -> Payload {
    let brcode = BrCode::builder("11222333000181", "SECEX", "BRASILIA")
        .point_of_initiation("12")
        .merchant_category_code("0000")
        .transaction_amount(amount)
        .description(description)
        .txid(tx_ref)
        .build()
        .expect("valid brcode");

    let payload = encode_brcode(&brcode);
    let sha256 = hex::encode(Sha256::digest(payload.as_bytes()));

    Payload {
        scenario,
        rail: "pix",
        tx_ref,
        merchant: "SECEX",
        payload,
        sha256,
    }
}

fn main() {
    let out = vec![
        pix(
            "soy",
            "SOY-BR-IN-2026-001",
            "2268000.00",
            "IMPORT SETTLEMENT SOY",
        ),
        pix(
            "meds",
            "MED-IN-BR-2026-001",
            "1350000.00",
            "IMPORT SETTLEMENT MEDS",
        ),
    ];
    println!("{}", serde_json::to_string_pretty(&out).expect("json"));
}
