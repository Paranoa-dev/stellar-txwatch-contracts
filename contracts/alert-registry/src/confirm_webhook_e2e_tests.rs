#![cfg(test)]
//! End-to-end test for #604: `propose_webhook` → `confirm_webhook` completes
//! the two-step hash rotation and stores the new hash correctly.

use crate::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

fn setup() -> (Env, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    (env, client)
}

fn hash64(env: &Env) -> String {
    String::from_str(env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
}

/// Full rotation flow: register → propose_webhook(new_hash) → confirm_webhook
/// → assert webhook_hash == new_hash and pending_webhook_hash == None (#604).
#[test]
fn test_propose_then_confirm_webhook_rotation_completes() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    // Step 1: register the alert with an initial webhook hash.
    let id = client.register_alert(
        &owner,
        &target,
        &String::from_str(&env, "My Alert"),
        &hash64(&env),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    // The pending hash must start as None.
    assert!(client.get_alert(&id).unwrap().pending_webhook_hash.is_none());

    // Step 2: propose a new webhook hash.
    let new_hash = String::from_str(&env, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    client.propose_webhook(&owner, &id, &new_hash, &None);

    // After propose: live hash unchanged, pending hash set.
    let after_propose = client.get_alert(&id).unwrap();
    assert_eq!(after_propose.webhook_hash, hash64(&env));
    assert_eq!(after_propose.pending_webhook_hash, Some(new_hash.clone()));

    // Step 3: confirm the rotation.
    client.confirm_webhook(&owner, &id);

    // After confirm: live hash == new_hash, pending hash == None.
    let after_confirm = client.get_alert(&id).unwrap();
    assert_eq!(after_confirm.webhook_hash, new_hash);
    assert!(after_confirm.pending_webhook_hash.is_none());
}
