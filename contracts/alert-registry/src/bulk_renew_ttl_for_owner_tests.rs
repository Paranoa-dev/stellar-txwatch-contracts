// SPDX-License-Identifier: Apache-2.0
//! Tests for `bulk_renew_ttl_for_owner` (#578).
//!
//! Owners with many alerts can extend all their TTLs in one transaction.
//! IDs not owned by the caller are silently skipped; the returned count
//! only covers successfully renewed alerts.

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, vec, Address, Env, String, Vec};

use crate::{AlertRegistry, AlertRegistryClient, ContractError, DEFAULT_TTL, MAX_BATCH_SIZE};

fn setup() -> (Env, AlertRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

fn register(env: &Env, client: &AlertRegistryClient<'_>, owner: &Address) -> u64 {
    let target = Address::generate(env);
    client.register_alert(
        owner,
        &target,
        &String::from_str(env, "alert"),
        &String::from_str(
            env,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        &vec![env, String::from_str(env, "rule:transfer")],
        &None,
    )
}

/// Renewing IDs owned by `caller` returns the correct count.
#[test]
fn bulk_renew_renews_owned_alerts() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let id1 = register(&env, &client, &owner);
    let id2 = register(&env, &client, &owner);

    let ids = vec![&env, id1, id2];
    let count = client.bulk_renew_ttl_for_owner(&owner, &ids, &DEFAULT_TTL);
    assert_eq!(count, 2);
}

/// IDs not owned by `caller` are skipped.
#[test]
fn bulk_renew_skips_ids_not_owned_by_caller() {
    let (env, client, _admin) = setup();
    let owner_a = Address::generate(&env);
    let owner_b = Address::generate(&env);

    let id_a = register(&env, &client, &owner_a);
    let id_b = register(&env, &client, &owner_b);

    // owner_a tries to renew both — id_b should be skipped.
    let ids = vec![&env, id_a, id_b];
    let count = client.bulk_renew_ttl_for_owner(&owner_a, &ids, &DEFAULT_TTL);
    assert_eq!(count, 1, "only id_a belongs to owner_a");
}

/// Non-existent IDs are silently skipped.
#[test]
fn bulk_renew_skips_nonexistent_ids() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);
    let fake_id: u64 = 9999;

    let ids = vec![&env, id, fake_id];
    let count = client.bulk_renew_ttl_for_owner(&owner, &ids, &DEFAULT_TTL);
    assert_eq!(count, 1);
}

/// A batch exceeding MAX_BATCH_SIZE is rejected.
#[test]
fn bulk_renew_rejects_oversized_batch() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);

    let mut ids: Vec<u64> = Vec::new(&env);
    for i in 0..=MAX_BATCH_SIZE {
        ids.push_back(u64::from(i));
    }

    assert_eq!(
        client.try_bulk_renew_ttl_for_owner(&owner, &ids, &DEFAULT_TTL),
        Err(Ok(ContractError::BatchTooLarge))
    );
}

/// The TTL is clamped to MAX_TTL.
#[test]
fn bulk_renew_clamps_ttl_to_max() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    let ids = vec![&env, id];
    // Pass u32::MAX — should not error; it is clamped internally.
    let count = client.bulk_renew_ttl_for_owner(&owner, &ids, &u32::MAX);
    assert_eq!(count, 1);
}

/// Returns 0 when the caller owns none of the provided IDs.
#[test]
fn bulk_renew_returns_zero_when_caller_owns_nothing() {
    let (env, client, _admin) = setup();
    let owner_a = Address::generate(&env);
    let owner_b = Address::generate(&env);

    let id = register(&env, &client, &owner_a);
    let ids = vec![&env, id];

    let count = client.bulk_renew_ttl_for_owner(&owner_b, &ids, &DEFAULT_TTL);
    assert_eq!(count, 0);
}
