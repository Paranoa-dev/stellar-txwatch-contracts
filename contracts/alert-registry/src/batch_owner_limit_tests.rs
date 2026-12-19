#![cfg(test)]
//! Test for #603: per-owner alert limit is enforced across `batch_register_alerts`
//! even when the batch alone would not exceed the limit.

use crate::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

fn setup() -> (Env, AlertRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

fn hash64(env: &Env) -> String {
    String::from_str(env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
}

fn make_input(env: &Env, target: &Address, label: &str) -> AlertInput {
    AlertInput {
        target_contract: target.clone(),
        label: String::from_str(env, label),
        webhook_hash: hash64(env),
        rules: vec![env, String::from_str(env, "rule:transfer")],
    }
}

/// Set limit to 3, register 2 alerts individually, then attempt a batch of 2.
/// The combined total (4) exceeds the cap, so `OwnerAlertLimitExceeded` is
/// returned and no batch alert is stored (#603).
#[test]
fn test_batch_register_exceeds_per_owner_limit() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    // Set per-owner limit to 3.
    client.set_per_owner_alert_limit(&admin, &3);

    // Register 2 alerts individually — this succeeds, consuming 2 of 3 slots.
    client.register_alert(
        &owner,
        &target,
        &String::from_str(&env, "Alert 1"),
        &hash64(&env),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    client.register_alert(
        &owner,
        &target,
        &String::from_str(&env, "Alert 2"),
        &hash64(&env),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    assert_eq!(client.get_active_alert_count(&owner), 2);

    // Attempt a batch of 2 — would bring the total to 4, exceeding the cap of 3.
    let batch = vec![
        &env,
        make_input(&env, &target, "Batch A"),
        make_input(&env, &target, "Batch B"),
    ];
    assert_eq!(
        client
            .try_batch_register_alerts(&owner, &batch)
            .unwrap_err()
            .unwrap(),
        ContractError::OwnerAlertLimitExceeded
    );

    // The owner still only has the original 2 alerts — the batch is atomic.
    assert_eq!(client.get_active_alert_count(&owner), 2);
}
