// SPDX-License-Identifier: Apache-2.0
//! Tests for `get_alert_history_count` and the `update_count` field on
//! `AlertConfig` (#589).
//!
//! `update_count` starts at 0 on registration and is incremented by every
//! entrypoint that modifies the alert.

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

use crate::{AlertRegistry, AlertRegistryClient};

fn setup() -> (Env, Address, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, admin, client)
}

fn register(env: &Env, client: &AlertRegistryClient<'static>, owner: &Address) -> u64 {
    let target = Address::generate(env);
    client.register_alert(
        owner,
        &target,
        &String::from_str(env, "my alert"),
        &String::from_str(
            env,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        &vec![env, String::from_str(env, "rule:transfer")],
        &None,
    )
}

#[test]
fn update_count_is_zero_on_registration() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    assert_eq!(client.get_alert_history_count(&id), 0);
    assert_eq!(client.get_alert(&id).unwrap().update_count, 0);
}

#[test]
fn update_count_increments_on_set_alert_active() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.set_alert_active(&owner, &id, &false);
    assert_eq!(client.get_alert_history_count(&id), 1);

    client.set_alert_active(&owner, &id, &true);
    assert_eq!(client.get_alert_history_count(&id), 2);
}

#[test]
fn update_count_increments_on_update_alert() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.update_alert(
        &owner,
        &id,
        &vec![&env, String::from_str(&env, "rule:mint")],
        &true,
    );
    assert_eq!(client.get_alert_history_count(&id), 1);
}

#[test]
fn update_count_increments_on_update_label() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.update_label(&owner, &id, &String::from_str(&env, "new label"));
    assert_eq!(client.get_alert_history_count(&id), 1);
}

#[test]
fn update_count_increments_on_update_webhook() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.update_webhook(
        &owner,
        &id,
        &String::from_str(
            &env,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        ),
    );
    assert_eq!(client.get_alert_history_count(&id), 1);
}

#[test]
fn update_count_increments_on_admin_pause_unpause() {
    let (env, admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.pause_alert(&admin, &id);
    assert_eq!(client.get_alert_history_count(&id), 1);

    client.unpause_alert(&admin, &id);
    assert_eq!(client.get_alert_history_count(&id), 2);
}

#[test]
fn update_count_accumulates_across_multiple_mutations() {
    let (env, admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.update_label(&owner, &id, &String::from_str(&env, "v2"));
    client.set_alert_active(&owner, &id, &false);
    client.set_alert_active(&owner, &id, &true);
    client.pause_alert(&admin, &id);
    assert_eq!(client.get_alert_history_count(&id), 4);
}

#[test]
fn returns_zero_for_nonexistent_alert() {
    let (_env, _admin, client) = setup();
    // Alert ID 9999 never existed.
    assert_eq!(client.get_alert_history_count(&9999), 0);
}
