//! Tests for `renew_all_watchers` (#598).

#![cfg(test)]

use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events as _},
    Address, Env, IntoVal, Val, Vec,
};

use crate::{ContractError, WatcherRegistry, WatcherRegistryClient};

fn setup() -> (Env, WatcherRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(WatcherRegistry, ());
    let client = WatcherRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

/// Count the number of `("watcher", "renew")` events in the environment.
fn renew_event_count(env: &Env) -> u32 {
    let topic_watcher: Val = symbol_short!("watcher").into_val(env);
    let topic_renew: Val = symbol_short!("renew").into_val(env);
    env.events()
        .all()
        .iter()
        .filter(|(_, topics, _)| {
            topics.len() == 2
                && topics.get(0).unwrap().shallow_eq(&topic_watcher)
                && topics.get(1).unwrap().shallow_eq(&topic_renew)
        })
        .count() as u32
}

/// Register `n` fresh watchers and return them in registration order.
fn register_many(
    env: &Env,
    client: &WatcherRegistryClient<'_>,
    admin: &Address,
    n: u32,
) -> Vec<Address> {
    let mut out = Vec::new(env);
    for _ in 0..n {
        let w = Address::generate(env);
        client.register_watcher(admin, &w, &None, &None);
        out.push_back(w);
    }
    out
}

// ── happy-path ────────────────────────────────────────────────────────────────

#[test]
fn renew_all_watchers_returns_the_number_of_watchers_updated() {
    let (env, client, admin) = setup();
    register_many(&env, &client, &admin, 3);

    let count = client.renew_all_watchers(&admin, &Some(9_999));
    assert_eq!(count, 3);
}

#[test]
fn renew_all_watchers_emits_one_renew_event_per_watcher() {
    let (env, client, admin) = setup();
    register_many(&env, &client, &admin, 4);

    client.renew_all_watchers(&admin, &Some(5_000));

    assert_eq!(renew_event_count(&env), 4);
}

#[test]
fn renew_all_watchers_with_none_clears_all_expiries() {
    let (env, client, admin) = setup();
    let watchers = register_many(&env, &client, &admin, 2);

    // Give both watchers an expiry first.
    client.renew_all_watchers(&admin, &Some(100));

    // Now clear all expiries.
    let count = client.renew_all_watchers(&admin, &None);
    assert_eq!(count, 2);

    // Both watchers are still authorized (no expiry means permanent).
    for w in watchers.iter() {
        assert!(client.is_watcher_authorized(&w));
    }
}

#[test]
fn renew_all_watchers_on_empty_registry_returns_zero() {
    let (_env, client, admin) = setup();

    let count = client.renew_all_watchers(&admin, &Some(1_000));
    assert_eq!(count, 0);
}

// ── auth guards ───────────────────────────────────────────────────────────────

#[test]
fn non_admin_cannot_renew_all_watchers() {
    let (env, client, admin) = setup();
    register_many(&env, &client, &admin, 2);
    let stranger = Address::generate(&env);

    assert_eq!(
        client.try_renew_all_watchers(&stranger, &Some(9_999)),
        Err(Ok(ContractError::Unauthorized))
    );
}

#[test]
fn renew_all_watchers_is_blocked_while_paused() {
    let (env, client, admin) = setup();
    register_many(&env, &client, &admin, 2);

    client.set_paused(&admin, &true);

    assert_eq!(
        client.try_renew_all_watchers(&admin, &Some(9_999)),
        Err(Ok(ContractError::ContractPaused))
    );
}
