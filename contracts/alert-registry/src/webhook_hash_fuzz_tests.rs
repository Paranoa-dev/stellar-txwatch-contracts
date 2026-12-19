#![cfg(test)]
//! Property-based fuzz test for #602: `register_alert` rejects every webhook
//! hash whose length is not exactly 64 characters.

use crate::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

fn setup() -> (Env, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    (env, client)
}

/// Build a Soroban `String` of exactly `n` ASCII `'a'` characters.
fn hash_of_len(env: &Env, n: usize) -> String {
    // The buffer holds up to 66 bytes, more than enough for lengths 0–65.
    let buf = [b'a'; 66];
    let slice = core::str::from_utf8(&buf[..n]).unwrap();
    String::from_str(env, slice)
}

/// For every hash length from 0 through 65 (inclusive), lengths other than 64
/// must return `InvalidWebhookHash` and length 64 must succeed (#602).
#[test]
fn test_register_alert_rejects_all_non_64_hash_lengths() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);
    let rules = vec![&env, String::from_str(&env, "rule:transfer")];

    for len in 0u32..=65 {
        let hash = hash_of_len(&env, len as usize);
        let result = client.try_register_alert(
            &owner,
            &target,
            &String::from_str(&env, "A"),
            &hash,
            &rules,
            &None,
        );

        if len == 64 {
            assert!(
                result.is_ok(),
                "length 64 must be accepted, got {result:?}"
            );
        } else {
            assert_eq!(
                result.unwrap_err().unwrap(),
                ContractError::InvalidWebhookHash,
                "length {len} must return InvalidWebhookHash"
            );
        }
    }
}
