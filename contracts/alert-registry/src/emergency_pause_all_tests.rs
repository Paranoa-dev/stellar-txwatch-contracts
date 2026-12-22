// SPDX-License-Identifier: Apache-2.0
//! Tests for `emergency_pause_all` (#579).
//!
//! A single admin call must atomically set `Paused = true` and set
//! `active = false` on every stored alert, emitting exactly one
//! `("admin", "emergency_pause")` event with the count of deactivated alerts.

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

use crate::{AlertRegistry, AlertRegistryClient, ContractError};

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

/// `emergency_pause_all` pauses the contract.
#[test]
fn emergency_pause_all_sets_paused_flag() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    register(&env, &client, &owner);

    client.emergency_pause_all(&admin);

    assert!(client.is_paused());
}

/// Every active alert is deactivated; already-inactive alerts are unaffected
/// (they remain inactive but are not double-counted).
#[test]
fn emergency_pause_all_deactivates_all_active_alerts() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let id1 = register(&env, &client, &owner);
    let id2 = register(&env, &client, &owner);
    let id3 = register(&env, &client, &owner);

    // Deactivate id3 before the emergency call.
    client.pause_alert(&admin, &id3);

    let count = client.emergency_pause_all(&admin);

    // id1 and id2 were active → deactivated; id3 was already inactive → skipped.
    assert_eq!(count, 2);
    assert!(!client.get_alert_active(&id1).unwrap());
    assert!(!client.get_alert_active(&id2).unwrap());
    assert!(!client.get_alert_active(&id3).unwrap());
}

/// When there are no alerts, the return value is 0.
#[test]
fn emergency_pause_all_with_no_alerts_returns_zero() {
    let (env, client, admin) = setup();
    // No alerts registered.
    let count = client.emergency_pause_all(&admin);
    assert_eq!(count, 0);
    assert!(client.is_paused());
}

/// Only admins may call `emergency_pause_all`.
#[test]
fn emergency_pause_all_non_admin_is_rejected() {
    let (env, client, _admin) = setup();
    let stranger = Address::generate(&env);
    assert_eq!(
        client.try_emergency_pause_all(&stranger),
        Err(Ok(ContractError::Unauthorized))
    );
}
