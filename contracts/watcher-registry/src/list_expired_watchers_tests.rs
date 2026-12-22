// SPDX-License-Identifier: Apache-2.0
//! Tests for `list_expired_watchers` — proactive expired-watcher enumeration (#587).

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, testutils::Ledger as _, Address, Env};

use crate::{WatcherRegistry, WatcherRegistryClient};

fn setup() -> (Env, WatcherRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(WatcherRegistry, ());
    let client = WatcherRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

// ── happy path ────────────────────────────────────────────────────────────────

#[test]
fn returns_empty_when_no_watchers() {
    let (_env, client, _admin) = setup();
    assert!(client.list_expired_watchers().is_empty());
}

#[test]
fn returns_empty_when_all_watchers_are_permanent() {
    let (env, client, admin) = setup();
    let w1 = Address::generate(&env);
    let w2 = Address::generate(&env);
    client.register_watcher(&admin, &w1, &None, &None);
    client.register_watcher(&admin, &w2, &None, &None);

    assert!(client.list_expired_watchers().is_empty());
}

#[test]
fn returns_empty_when_watchers_have_not_yet_expired() {
    let (env, client, admin) = setup();
    let w = Address::generate(&env);
    // Current ledger timestamp is 0; set an expiry far in the future.
    client.register_watcher(&admin, &w, &None, &Some(9_999_999));

    assert!(client.list_expired_watchers().is_empty());
}

#[test]
fn returns_expired_watchers() {
    let (env, client, admin) = setup();
    let w1 = Address::generate(&env);
    let w2 = Address::generate(&env);

    // Register w1 with a past expiry and w2 with a future expiry.
    client.register_watcher(&admin, &w1, &None, &Some(10));
    client.register_watcher(&admin, &w2, &None, &Some(9_999_999));

    // Advance ledger time past w1's expiry.
    env.ledger().set_timestamp(100);

    let expired = client.list_expired_watchers();
    assert_eq!(expired.len(), 1);
    assert!(expired.contains(&w1));
    assert!(!expired.contains(&w2));
}

#[test]
fn returns_all_watchers_when_all_expired() {
    let (env, client, admin) = setup();
    let w1 = Address::generate(&env);
    let w2 = Address::generate(&env);
    let w3 = Address::generate(&env);

    client.register_watcher(&admin, &w1, &None, &Some(5));
    client.register_watcher(&admin, &w2, &None, &Some(10));
    client.register_watcher(&admin, &w3, &None, &Some(15));

    env.ledger().set_timestamp(1000);

    let expired = client.list_expired_watchers();
    assert_eq!(expired.len(), 3);
    assert!(expired.contains(&w1));
    assert!(expired.contains(&w2));
    assert!(expired.contains(&w3));
}

#[test]
fn permanent_watcher_mixed_with_expired_is_excluded() {
    let (env, client, admin) = setup();
    let expired_w = Address::generate(&env);
    let permanent_w = Address::generate(&env);

    client.register_watcher(&admin, &expired_w, &None, &Some(50));
    client.register_watcher(&admin, &permanent_w, &None, &None);

    env.ledger().set_timestamp(100);

    let expired = client.list_expired_watchers();
    assert_eq!(expired.len(), 1);
    assert!(expired.contains(&expired_w));
    assert!(!expired.contains(&permanent_w));
}

#[test]
fn list_expired_watchers_works_while_paused() {
    let (env, client, admin) = setup();
    let w = Address::generate(&env);
    client.register_watcher(&admin, &w, &None, &Some(5));

    env.ledger().set_timestamp(100);

    // Pause the registry.
    client.set_paused(&admin, &true);

    // list_expired_watchers is read-only and must succeed even while paused.
    let expired = client.list_expired_watchers();
    assert_eq!(expired.len(), 1);
    assert!(expired.contains(&w));
}

#[test]
fn boundary_expiry_at_exactly_now_is_not_expired() {
    let (env, client, admin) = setup();
    let w = Address::generate(&env);

    env.ledger().set_timestamp(100);
    // expires_at == now: the condition is `exp < now`, so this is NOT expired.
    client.register_watcher(&admin, &w, &None, &Some(100));

    let expired = client.list_expired_watchers();
    assert!(expired.is_empty());
}

#[test]
fn boundary_expiry_one_second_past_is_expired() {
    let (env, client, admin) = setup();
    let w = Address::generate(&env);

    env.ledger().set_timestamp(100);
    client.register_watcher(&admin, &w, &None, &Some(99));

    let expired = client.list_expired_watchers();
    assert_eq!(expired.len(), 1);
    assert!(expired.contains(&w));
}
