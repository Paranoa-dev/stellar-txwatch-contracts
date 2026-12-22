// SPDX-License-Identifier: Apache-2.0
//! Tests for `clone_alert` — duplicate an existing alert under a new ID (#586).

#![cfg(test)]

use soroban_sdk::{
    symbol_short, testutils::Address as _, testutils::Events as _, vec, Address, Env, FromVal,
    IntoVal, String, Val,
};

use crate::{AlertRegistry, AlertRegistryClient, ContractError};

fn setup() -> (Env, Address, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, admin, client)
}

fn hash64(env: &Env) -> String {
    String::from_str(env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
}

fn register(env: &Env, client: &AlertRegistryClient<'static>, owner: &Address) -> (u64, Address) {
    let target = Address::generate(env);
    let id = client.register_alert(
        owner,
        &target,
        &String::from_str(env, "original label"),
        &hash64(env),
        &vec![env, String::from_str(env, "rule:transfer")],
        &Some(vec![env, String::from_str(env, "tag1")]),
    );
    (id, target)
}

// ── happy path ────────────────────────────────────────────────────────────────

#[test]
fn clone_returns_a_new_id() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    let new_id = client.clone_alert(&owner, &source_id, &None);
    assert_ne!(new_id, source_id);
}

#[test]
fn clone_copies_webhook_hash_rules_and_tags() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);
    let source = client.get_alert(&source_id).unwrap();

    let new_id = client.clone_alert(&owner, &source_id, &None);
    let cloned = client.get_alert(&new_id).unwrap();

    assert_eq!(cloned.webhook_hash, source.webhook_hash);
    assert_eq!(cloned.rules, source.rules);
    assert_eq!(cloned.tags, source.tags);
    assert_eq!(cloned.target_contract, source.target_contract);
}

#[test]
fn clone_uses_source_label_when_no_override() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);
    let source = client.get_alert(&source_id).unwrap();

    let new_id = client.clone_alert(&owner, &source_id, &None);
    let cloned = client.get_alert(&new_id).unwrap();

    assert_eq!(cloned.label, source.label);
}

#[test]
fn clone_uses_label_override_when_provided() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    let override_label = String::from_str(&env, "cloned label");
    let new_id = client.clone_alert(&owner, &source_id, &Some(override_label.clone()));
    let cloned = client.get_alert(&new_id).unwrap();

    assert_eq!(cloned.label, override_label);
}

#[test]
fn clone_starts_active_with_update_count_zero() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    // Mutate the source so its update_count > 0.
    client.set_alert_active(&owner, &source_id, &false);

    let new_id = client.clone_alert(&owner, &source_id, &None);
    let cloned = client.get_alert(&new_id).unwrap();

    assert!(cloned.active);
    assert_eq!(cloned.update_count, 0);
}

#[test]
fn clone_caller_owns_the_new_alert() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let stranger = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    // A different address clones the alert and becomes its owner.
    let new_id = client.clone_alert(&stranger, &source_id, &None);
    let cloned = client.get_alert(&new_id).unwrap();

    assert_eq!(cloned.owner, stranger);
}

#[test]
fn clone_does_not_copy_pending_webhook_hash() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    // Stage a pending rotation on the source.
    let other_hash =
        String::from_str(&env, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    client.propose_webhook(&owner, &source_id, &other_hash, &None);

    let new_id = client.clone_alert(&owner, &source_id, &None);
    let cloned = client.get_alert(&new_id).unwrap();

    assert!(cloned.pending_webhook_hash.is_none());
}

// ── events ────────────────────────────────────────────────────────────────────

#[test]
fn clone_emits_register_and_clone_events() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    let new_id = client.clone_alert(&owner, &source_id, &None);

    // Verify the alert.clone event.
    let clone_topic: Vec<Val> = (symbol_short!("alert"), symbol_short!("clone")).into_val(&env);
    let clone_ev = env
        .events()
        .all()
        .iter()
        .find(|(_, topics, _)| *topics == clone_topic)
        .expect("alert.clone event not found");

    let (ev_source, ev_new, ev_owner) = <(u64, u64, Address)>::from_val(&env, &clone_ev.2);
    assert_eq!(ev_source, source_id);
    assert_eq!(ev_new, new_id);
    assert_eq!(ev_owner, owner);
}

// ── error cases ───────────────────────────────────────────────────────────────

#[test]
fn clone_returns_not_found_for_missing_source() {
    let (env, _admin, client) = setup();
    let caller = Address::generate(&env);

    let result = client.try_clone_alert(&caller, &9999, &None);
    assert_eq!(result, Err(Ok(ContractError::AlertNotFound.into())));
}

#[test]
fn clone_rejects_label_override_that_is_too_long() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    // 129-byte label — one byte over the 128-byte limit.
    let long_label = String::from_str(
        &env,
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    );
    let result = client.try_clone_alert(&owner, &source_id, &Some(long_label));
    assert_eq!(result, Err(Ok(ContractError::LabelTooLong.into())));
}

#[test]
fn clone_is_blocked_while_paused() {
    let (env, admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    client.set_paused(&admin, &true);
    let result = client.try_clone_alert(&owner, &source_id, &None);
    assert_eq!(result, Err(Ok(ContractError::ContractPaused.into())));
}

#[test]
fn clone_respects_per_owner_alert_limit() {
    let (env, admin, client) = setup();
    let owner = Address::generate(&env);
    let (source_id, _) = register(&env, &client, &owner);

    // Set the per-owner limit to 1 (the source alert already occupies the slot).
    client.set_per_owner_alert_limit(&admin, &1);

    let result = client.try_clone_alert(&owner, &source_id, &None);
    assert_eq!(result, Err(Ok(ContractError::OwnerAlertLimitExceeded.into())));
}
