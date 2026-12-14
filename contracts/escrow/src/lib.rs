#![no_std]
#![allow(clippy::too_many_arguments)]

#[cfg(test)]
extern crate std;

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Bytes, BytesN,
    Env, String, Symbol,
};

const DEFAULT_WINDOW_SECS: u64 = 259_200;
const DEFAULT_GRANT_SECS: u64 = 86_400;
const TTL: u32 = 1_000_000;

#[contracttype]
#[derive(Clone)]
pub struct EscrowParams {
    pub origin_ed_pk: BytesN<32>,
    pub origin_ml_pk: BytesN<1952>,
    pub window_secs: u64,
    pub grant_secs: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct DestinationKeys {
    pub destination: Address,
    pub ed_pk: BytesN<32>,
    pub ml_pk: BytesN<1952>,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Escrow(BytesN<32>),
    DestinationKeys(BytesN<32>),
    Attestation(BytesN<32>, u32),
    Grant(BytesN<32>),
    Expired(BytesN<32>),
}

#[contracttype]
#[derive(Clone)]
pub struct Escrow {
    pub origin: Address,
    pub destination: Address,
    pub tx_ref: String,
    pub origin_rail: Symbol,
    pub payload_hash: BytesN<32>,
    pub origin_ed_pk: BytesN<32>,
    pub origin_ml_pk: BytesN<1952>,
    pub dest_ed_pk: BytesN<32>,
    pub dest_ml_pk: BytesN<1952>,
    pub created_at: u64,
    pub window_end: u64,
    pub grant_secs: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct Grant {
    pub issued_at: u64,
    pub expires_at: u64,
}

#[contractevent]
pub struct DestinationRegistered {
    #[topic]
    pub escrow_id: BytesN<32>,
    #[topic]
    pub destination: Address,
}

#[contractevent]
pub struct Created {
    #[topic]
    pub origin: Address,
    #[topic]
    pub destination: Address,
    #[topic]
    pub escrow_id: BytesN<32>,
}

#[contractevent]
pub struct Attested {
    #[topic]
    pub escrow_id: BytesN<32>,
    #[topic]
    pub party: u32,
}

#[contractevent]
pub struct Released {
    #[topic]
    pub escrow_id: BytesN<32>,
    pub issued_at: u64,
}

#[contractevent]
pub struct Expired {
    #[topic]
    pub escrow_id: BytesN<32>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    EscrowExists = 1,
    EscrowNotFound = 2,
    InvalidRail = 3,
    AlreadyAttested = 4,
    WindowClosed = 5,
    WindowNotClosed = 6,
    Unauthorized = 7,
    DestinationNotRegistered = 8,
    DestinationAlreadyRegistered = 9,
    DestinationMismatch = 10,
}

#[contract]
pub struct EscrowContract;

fn bump_persistent(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(key, TTL, TTL);
}

fn bump_temporary(env: &Env, key: &DataKey) {
    env.storage().temporary().extend_ttl(key, TTL, TTL);
}

fn read_escrow(env: &Env, id: &BytesN<32>) -> Result<Escrow, Error> {
    let key = DataKey::Escrow(id.clone());
    env.storage()
        .persistent()
        .get::<DataKey, Escrow>(&key)
        .ok_or(Error::EscrowNotFound)
}

fn is_rail(env: &Env, rail: &Symbol, name: &str) -> bool {
    rail.clone() == Symbol::new(env, name)
}

fn canonical_message(env: &Env, escrow_id: &BytesN<32>, escrow: &Escrow, at: u64) -> Bytes {
    let mut message = Bytes::new(env);
    message.extend_from_array(&escrow_id.to_array());

    let tx = escrow.tx_ref.to_bytes();
    message.extend_from_array(&(tx.len() as u16).to_be_bytes());
    message.append(&tx);

    let rail_tag: u8 = if is_rail(env, &escrow.origin_rail, "pix") {
        0
    } else {
        1
    };
    message.extend_from_array(&[rail_tag]);
    message.extend_from_array(b"settled");
    message.extend_from_array(&at.to_be_bytes());
    message
}

#[contractimpl]
impl EscrowContract {
    pub fn register_destination(
        env: Env,
        destination: Address,
        escrow_id: BytesN<32>,
        ed_pk: BytesN<32>,
        ml_pk: BytesN<1952>,
    ) -> Result<(), Error> {
        destination.require_auth();

        let key = DataKey::DestinationKeys(escrow_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::DestinationAlreadyRegistered);
        }
        if env
            .storage()
            .persistent()
            .has(&DataKey::Escrow(escrow_id.clone()))
        {
            return Err(Error::EscrowExists);
        }

        env.storage().persistent().set(
            &key,
            &DestinationKeys {
                destination: destination.clone(),
                ed_pk,
                ml_pk,
            },
        );
        bump_persistent(&env, &key);
        DestinationRegistered {
            escrow_id,
            destination,
        }
        .publish(&env);
        Ok(())
    }

    pub fn create(
        env: Env,
        origin: Address,
        destination: Address,
        escrow_id: BytesN<32>,
        tx_ref: String,
        origin_rail: Symbol,
        payload_hash: BytesN<32>,
        params: EscrowParams,
    ) -> Result<Escrow, Error> {
        origin.require_auth();

        if !is_rail(&env, &origin_rail, "pix") && !is_rail(&env, &origin_rail, "upi") {
            return Err(Error::InvalidRail);
        }

        let key = DataKey::Escrow(escrow_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::EscrowExists);
        }

        let dest_key = DataKey::DestinationKeys(escrow_id.clone());
        let registered = env
            .storage()
            .persistent()
            .get::<DataKey, DestinationKeys>(&dest_key)
            .ok_or(Error::DestinationNotRegistered)?;
        if registered.destination != destination {
            return Err(Error::DestinationMismatch);
        }
        bump_persistent(&env, &dest_key);

        let now = env.ledger().timestamp();
        let window_secs = if params.window_secs == 0 {
            DEFAULT_WINDOW_SECS
        } else {
            params.window_secs
        };
        let grant_secs = if params.grant_secs == 0 {
            DEFAULT_GRANT_SECS
        } else {
            params.grant_secs
        };

        let escrow = Escrow {
            origin: origin.clone(),
            destination: registered.destination.clone(),
            tx_ref,
            origin_rail,
            payload_hash,
            origin_ed_pk: params.origin_ed_pk,
            origin_ml_pk: params.origin_ml_pk,
            dest_ed_pk: registered.ed_pk,
            dest_ml_pk: registered.ml_pk,
            created_at: now,
            window_end: now + window_secs,
            grant_secs,
        };

        env.storage().persistent().set(&key, &escrow);
        bump_persistent(&env, &key);
        Created {
            origin,
            destination: registered.destination,
            escrow_id,
        }
        .publish(&env);
        Ok(escrow)
    }

    pub fn attest(
        env: Env,
        escrow_id: BytesN<32>,
        party: u32,
        at: u64,
        ed_sig: BytesN<64>,
        ml_sig: BytesN<3309>,
    ) -> Result<Escrow, Error> {
        if party > 1 {
            return Err(Error::Unauthorized);
        }

        let escrow = read_escrow(&env, &escrow_id)?;
        if party == 0 {
            escrow.origin.require_auth();
        } else {
            escrow.destination.require_auth();
        }
        bump_persistent(&env, &DataKey::Escrow(escrow_id.clone()));

        if env.ledger().timestamp() > escrow.window_end {
            return Err(Error::WindowClosed);
        }

        let attest_key = DataKey::Attestation(escrow_id.clone(), party);
        if env.storage().temporary().has(&attest_key) {
            return Err(Error::AlreadyAttested);
        }

        let ed_pk = if party == 0 {
            escrow.origin_ed_pk.clone()
        } else {
            escrow.dest_ed_pk.clone()
        };
        let ml_pk = if party == 0 {
            escrow.origin_ml_pk.clone()
        } else {
            escrow.dest_ml_pk.clone()
        };

        let message = canonical_message(&env, &escrow_id, &escrow, at);
        let context = Bytes::from_array(&env, &escrow_id.to_array());

        env.crypto().ed25519_verify(&ed_pk, &message, &ed_sig);
        env.crypto()
            .ml_dsa_65_verify(&ml_pk, &message, &ml_sig, &context);

        env.storage().temporary().set(&attest_key, &at);
        bump_temporary(&env, &attest_key);

        let origin_key = DataKey::Attestation(escrow_id.clone(), 0);
        let dest_key = DataKey::Attestation(escrow_id.clone(), 1);
        if env.storage().temporary().has(&origin_key) && env.storage().temporary().has(&dest_key) {
            let now = env.ledger().timestamp();
            let grant = Grant {
                issued_at: now,
                expires_at: now + escrow.grant_secs,
            };
            let grant_key = DataKey::Grant(escrow_id.clone());
            env.storage().persistent().set(&grant_key, &grant);
            bump_persistent(&env, &grant_key);
            Released {
                escrow_id: escrow_id.clone(),
                issued_at: now,
            }
            .publish(&env);
        }

        Attested {
            escrow_id: escrow_id.clone(),
            party,
        }
        .publish(&env);
        Ok(escrow)
    }

    pub fn get_grant(env: Env, escrow_id: BytesN<32>, party: u32) -> Result<Option<Grant>, Error> {
        if party != 1 {
            return Err(Error::Unauthorized);
        }
        read_escrow(&env, &escrow_id)?;

        let key = DataKey::Grant(escrow_id);
        let grant = env.storage().persistent().get::<DataKey, Grant>(&key);
        match grant {
            Some(g) if env.ledger().timestamp() <= g.expires_at => Ok(Some(g)),
            _ => Ok(None),
        }
    }

    pub fn expire(env: Env, escrow_id: BytesN<32>) -> Result<Escrow, Error> {
        let escrow = read_escrow(&env, &escrow_id)?;
        if env.ledger().timestamp() <= escrow.window_end {
            return Err(Error::WindowNotClosed);
        }
        // A released escrow has a grant; it must never be reported as expired.
        if env
            .storage()
            .persistent()
            .has(&DataKey::Grant(escrow_id.clone()))
        {
            return Ok(escrow);
        }
        // Emit the expiry signal at most once.
        let expired_key = DataKey::Expired(escrow_id.clone());
        if env.storage().persistent().has(&expired_key) {
            return Ok(escrow);
        }
        env.storage().persistent().set(&expired_key, &true);
        bump_persistent(&env, &expired_key);
        Expired { escrow_id }.publish(&env);
        Ok(escrow)
    }

    pub fn get_escrow(env: Env, escrow_id: BytesN<32>) -> Result<Escrow, Error> {
        read_escrow(&env, &escrow_id)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use ed25519_dalek::{Signer as _, SigningKey as EdSigningKey};
    use ml_dsa::{MlDsa65, SigningKey as MlSigningKey};
    use soroban_sdk::testutils::{Address as _, Events as _, Ledger as _};
    use std::vec::Vec;

    fn canonical_vec(escrow_id: &[u8; 32], tx_ref: &str, rail_tag: u8, at: u64) -> Vec<u8> {
        let mut message = Vec::new();
        message.extend_from_slice(escrow_id);

        let tx = tx_ref.as_bytes();
        message.extend_from_slice(&(tx.len() as u16).to_be_bytes());
        message.extend_from_slice(tx);

        message.push(rail_tag);
        message.extend_from_slice(b"settled");
        message.extend_from_slice(&at.to_be_bytes());
        message
    }

    fn ed_pk(env: &Env, seed: u8) -> BytesN<32> {
        let key = EdSigningKey::from_bytes(&[seed; 32]);
        BytesN::from_array(env, &key.verifying_key().to_bytes())
    }

    fn ml_pk(env: &Env, seed: u8) -> BytesN<1952> {
        let key = MlSigningKey::<MlDsa65>::from_seed(&[seed; 32].into());
        let expanded = key.expanded_key();
        let encoded = expanded.verifying_key().encode();
        let bytes: [u8; 1952] = (&encoded[..]).try_into().unwrap();
        BytesN::from_array(env, &bytes)
    }

    fn ed_sig(env: &Env, seed: u8, message: &[u8]) -> BytesN<64> {
        let key = EdSigningKey::from_bytes(&[seed; 32]);
        BytesN::from_array(env, &key.sign(message).to_bytes())
    }

    fn ml_sig(env: &Env, seed: u8, message: &[u8], context: &[u8]) -> BytesN<3309> {
        let key = MlSigningKey::<MlDsa65>::from_seed(&[seed; 32].into());
        let expanded = key.expanded_key();
        let encoded = expanded
            .sign_deterministic(message, context)
            .unwrap()
            .encode();
        let bytes: [u8; 3309] = (&encoded[..]).try_into().unwrap();
        BytesN::from_array(env, &bytes)
    }

    fn params(env: &Env) -> EscrowParams {
        EscrowParams {
            origin_ed_pk: ed_pk(env, 1),
            origin_ml_pk: ml_pk(env, 1),
            window_secs: 3_600,
            grant_secs: 600,
        }
    }

    fn setup(env: &Env) -> (EscrowContractClient<'_>, BytesN<32>, Address, Address) {
        env.mock_all_auths();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(env, &contract);
        let origin = Address::generate(env);
        let destination = Address::generate(env);
        let escrow_id = BytesN::from_array(env, &[7u8; 32]);
        let payload_hash = BytesN::from_array(env, &[9u8; 32]);

        client.register_destination(&destination, &escrow_id, &ed_pk(env, 2), &ml_pk(env, 2));
        client.create(
            &origin,
            &destination,
            &escrow_id,
            &String::from_str(env, "SOY-BR-IN-2026-001"),
            &Symbol::new(env, "pix"),
            &payload_hash,
            &params(env),
        );

        (client, escrow_id, origin, destination)
    }

    #[test]
    fn two_of_two_releases_and_issues_grant() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];

        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);

        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        assert!(client.get_grant(&escrow_id, &1u32).is_none());

        client.attest(
            &escrow_id,
            &1u32,
            &at,
            &ed_sig(&env, 2, &message),
            &ml_sig(&env, 2, &message, &id),
        );

        let grant = client.get_grant(&escrow_id, &1u32).expect("grant");
        assert_eq!(grant.issued_at, at);
        assert_eq!(grant.expires_at, at + 600);
    }

    #[test]
    fn grant_stops_after_expiry() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];

        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);

        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        client.attest(
            &escrow_id,
            &1u32,
            &at,
            &ed_sig(&env, 2, &message),
            &ml_sig(&env, 2, &message, &id),
        );
        assert!(client.get_grant(&escrow_id, &1u32).is_some());

        env.ledger().set_timestamp(at + 601);
        assert!(client.get_grant(&escrow_id, &1u32).is_none());
    }

    #[test]
    fn duplicate_attestation_is_rejected() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];

        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);

        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );

        let result = client.try_attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        assert!(matches!(result, Err(Ok(Error::AlreadyAttested))));
    }

    #[test]
    fn attestation_after_window_is_rejected() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];

        let at = env.ledger().timestamp() + 3_601;
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);
        env.ledger().set_timestamp(at);

        let result = client.try_attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        assert!(matches!(result, Err(Ok(Error::WindowClosed))));
    }

    #[test]
    fn expire_requires_closed_window() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);

        assert!(matches!(
            client.try_expire(&escrow_id),
            Err(Ok(Error::WindowNotClosed))
        ));

        env.ledger().set_timestamp(3_601);
        client.expire(&escrow_id);
    }

    #[test]
    #[should_panic(expected = "Error(Crypto, InvalidInput)")]
    fn tampered_signature_is_rejected() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];

        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);
        let mut bad = ml_sig(&env, 1, &message, &id).to_array();
        bad[0] ^= 1;

        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &BytesN::from_array(&env, &bad),
        );
    }

    #[test]
    fn upi_rail_tag_is_signed() {
        let env = Env::default();
        env.mock_all_auths();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(&env, &contract);
        let origin = Address::generate(&env);
        let destination = Address::generate(&env);
        let id = [8u8; 32];
        let escrow_id = BytesN::from_array(&env, &id);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);

        client.register_destination(&destination, &escrow_id, &ed_pk(&env, 2), &ml_pk(&env, 2));
        client.create(
            &origin,
            &destination,
            &escrow_id,
            &String::from_str(&env, "MED-IN-BR-2026-001"),
            &Symbol::new(&env, "upi"),
            &payload_hash,
            &params(&env),
        );

        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "MED-IN-BR-2026-001", 1, at);
        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        client.attest(
            &escrow_id,
            &1u32,
            &at,
            &ed_sig(&env, 2, &message),
            &ml_sig(&env, 2, &message, &id),
        );
        assert!(client.get_grant(&escrow_id, &1u32).is_some());
    }

    #[test]
    fn duplicate_escrow_is_rejected() {
        let env = Env::default();
        let (client, escrow_id, origin, destination) = setup(&env);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);
        let result = client.try_create(
            &origin,
            &destination,
            &escrow_id,
            &String::from_str(&env, "SOY-BR-IN-2026-001"),
            &Symbol::new(&env, "pix"),
            &payload_hash,
            &params(&env),
        );
        assert!(matches!(result, Err(Ok(Error::EscrowExists))));
    }

    #[test]
    fn invalid_rail_is_rejected() {
        let env = Env::default();
        env.mock_all_auths();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(&env, &contract);
        let origin = Address::generate(&env);
        let destination = Address::generate(&env);
        let escrow_id = BytesN::from_array(&env, &[6u8; 32]);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);
        let result = client.try_create(
            &origin,
            &destination,
            &escrow_id,
            &String::from_str(&env, "SOY-BR-IN-2026-001"),
            &Symbol::new(&env, "ach"),
            &payload_hash,
            &params(&env),
        );
        assert!(matches!(result, Err(Ok(Error::InvalidRail))));
    }

    #[test]
    fn get_grant_rejects_non_destination_party() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        assert!(matches!(
            client.try_get_grant(&escrow_id, &0u32),
            Err(Ok(Error::Unauthorized))
        ));
    }

    #[test]
    fn expire_is_idempotent() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        env.ledger().set_timestamp(3_601);
        client.expire(&escrow_id);
        assert_eq!(env.events().all().events().len(), 1);
        client.expire(&escrow_id);
        assert_eq!(env.events().all().events().len(), 0);
    }

    #[test]
    fn expire_after_release_is_silent() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];
        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);
        client.attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
        client.attest(
            &escrow_id,
            &1u32,
            &at,
            &ed_sig(&env, 2, &message),
            &ml_sig(&env, 2, &message, &id),
        );
        env.ledger().set_timestamp(3_601);
        client.expire(&escrow_id);
        assert_eq!(env.events().all().events().len(), 0);
    }

    #[test]
    #[should_panic(expected = "Error(Crypto, InvalidInput)")]
    fn cross_escrow_replay_is_rejected() {
        let env = Env::default();
        let (client, _, origin, destination) = setup(&env);
        let other_id = [8u8; 32];
        let other = BytesN::from_array(&env, &other_id);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);

        client.register_destination(&destination, &other, &ed_pk(&env, 2), &ml_pk(&env, 2));
        client.create(
            &origin,
            &destination,
            &other,
            &String::from_str(&env, "SOY-BR-IN-2026-001"),
            &Symbol::new(&env, "pix"),
            &payload_hash,
            &params(&env),
        );

        let at = env.ledger().timestamp();
        let first_message = canonical_vec(&[7u8; 32], "SOY-BR-IN-2026-001", 0, at);
        client.attest(
            &other,
            &0u32,
            &at,
            &ed_sig(&env, 1, &first_message),
            &ml_sig(&env, 1, &first_message, &[7u8; 32]),
        );
    }

    #[test]
    fn create_without_registration_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(&env, &contract);
        let origin = Address::generate(&env);
        let destination = Address::generate(&env);
        let escrow_id = BytesN::from_array(&env, &[5u8; 32]);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);

        let result = client.try_create(
            &origin,
            &destination,
            &escrow_id,
            &String::from_str(&env, "SOY-BR-IN-2026-001"),
            &Symbol::new(&env, "pix"),
            &payload_hash,
            &params(&env),
        );
        assert!(matches!(result, Err(Ok(Error::DestinationNotRegistered))));
    }

    #[test]
    fn create_rejects_mismatched_destination() {
        let env = Env::default();
        env.mock_all_auths();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(&env, &contract);
        let origin = Address::generate(&env);
        let registered = Address::generate(&env);
        let other = Address::generate(&env);
        let escrow_id = BytesN::from_array(&env, &[5u8; 32]);
        let payload_hash = BytesN::from_array(&env, &[9u8; 32]);

        client.register_destination(&registered, &escrow_id, &ed_pk(&env, 2), &ml_pk(&env, 2));
        let result = client.try_create(
            &origin,
            &other,
            &escrow_id,
            &String::from_str(&env, "SOY-BR-IN-2026-001"),
            &Symbol::new(&env, "pix"),
            &payload_hash,
            &params(&env),
        );
        assert!(matches!(result, Err(Ok(Error::DestinationMismatch))));
    }

    #[test]
    fn create_uses_registered_keys() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);

        let escrow = client.get_escrow(&escrow_id);
        assert_eq!(escrow.dest_ed_pk, ed_pk(&env, 2));
        assert_eq!(escrow.dest_ml_pk, ml_pk(&env, 2));
    }

    #[test]
    fn duplicate_registration_is_rejected() {
        let env = Env::default();
        let (client, escrow_id, _, destination) = setup(&env);

        let result = client.try_register_destination(
            &destination,
            &escrow_id,
            &ed_pk(&env, 2),
            &ml_pk(&env, 2),
        );
        assert!(matches!(
            result,
            Err(Ok(Error::DestinationAlreadyRegistered))
        ));
    }

    #[test]
    #[should_panic(expected = "Error(Auth, InvalidAction)")]
    fn registration_requires_destination_auth() {
        let env = Env::default();
        let contract = env.register(EscrowContract, ());
        let client = EscrowContractClient::new(&env, &contract);
        let destination = Address::generate(&env);
        let escrow_id = BytesN::from_array(&env, &[4u8; 32]);

        client.register_destination(&destination, &escrow_id, &ed_pk(&env, 2), &ml_pk(&env, 2));
    }

    #[test]
    #[should_panic(expected = "Error(Auth, InvalidAction)")]
    fn destination_attestation_requires_destination_auth() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];
        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);

        client.set_auths(&[]).attest(
            &escrow_id,
            &1u32,
            &at,
            &ed_sig(&env, 2, &message),
            &ml_sig(&env, 2, &message, &id),
        );
    }

    #[test]
    #[should_panic(expected = "Error(Auth, InvalidAction)")]
    fn origin_attestation_requires_origin_auth() {
        let env = Env::default();
        let (client, escrow_id, _, _) = setup(&env);
        let id = [7u8; 32];
        let at = env.ledger().timestamp();
        let message = canonical_vec(&id, "SOY-BR-IN-2026-001", 0, at);

        client.set_auths(&[]).attest(
            &escrow_id,
            &0u32,
            &at,
            &ed_sig(&env, 1, &message),
            &ml_sig(&env, 1, &message, &id),
        );
    }
}
