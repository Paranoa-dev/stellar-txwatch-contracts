// SPDX-License-Identifier: Apache-2.0
//! Tests for `get_alert_summary_for_contract` (#580).
//!
//! `total` is the global monotonic counter; `active` and `inactive` count
//! only alerts watching the given contract address, split by their `active` flag.

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

use crate::{AlertRegistry, AlertRegistryClient, AlertSummary};

fn setup() -> (Env, AlertRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

fn register_for(
    env: &Env,
    client: &AlertRegistryClient<'_>,
    owner: &Address,
    target: &Address,
) -> u64 {
    client.register_alert(
        owner,
        target,
        &String::from_str(env, "alert"),
        &String::from_str(
            env,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        &vec![env, String::from_str(env, "rule:transfer")],
        &None,
    )
}

/// A contract with no alerts returns all-zero counts.
#[test]
fn summary_for_contract_with_no_alerts_is_zero() {
    let (env, client, _admin) = setup();
    let target = Address::generate(&env);

    assert_eq!(
        client.get_alert_summary_for_contract(&target),
        AlertSummary {
            total: 0,
            active: 0,
            inactive: 0,
        }
    );
}

/// Active and inactive counts reflect only the alerts for `target_contract`.
#[test]
fn summary_for_contract_counts_active_and_inactive() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let target_a = Address::generate(&env);
    let target_b = Address::generate(&env);

    let id1 = register_for(&env, &client, &owner, &target_a);
    let id2 = register_for(&env, &client, &owner, &target_a);
    // Alert for a different contract — must not appear in target_a's summary.
    register_for(&env, &client, &owner, &target_b);

    // Deactivate id2.
    client.pause_alert(&admin, &id2);

    let summary = client.get_alert_summary_for_contract(&target_a);
    assert_eq!(summary.total, client.get_alert_count(), "total is global");
    assert_eq!(summary.total, 3);
    assert_eq!(summary.active, 1);
    assert_eq!(summary.inactive, 1);
}

/// Removing an alert drops it from the counts but not from `total`.
#[test]
fn removed_alert_is_excluded_from_contract_summary_counts() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id1 = register_for(&env, &client, &owner, &target);
    register_for(&env, &client, &owner, &target);

    client.remove_alert(&owner, &id1);

    let summary = client.get_alert_summary_for_contract(&target);
    assert_eq!(summary.total, 2, "total is monotonic");
    assert_eq!(summary.active, 1);
    assert_eq!(summary.inactive, 0);
}
