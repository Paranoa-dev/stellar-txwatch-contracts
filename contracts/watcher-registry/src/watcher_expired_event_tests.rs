// SPDX-License-Identifier: Apache-2.0
//! Tests for the lazy `watcher.expired` event emitted by
//! `is_watcher_authorized` when a watcher's TTL has passed (#581).
//!
//! Soroban does not support proactive cron jobs; the event is emitted on
//! the first `is_watcher_authorized` call that observes the watcher has
//! expired, giving downstream indexers a clean on-chain signal.

#![cfg(test)]

use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events as _, Ledger as _},
    Address, Env, IntoVal, Symbol, Val,
};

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

/// `is_watcher_authorized` returns `false` after expiry and emits
/// `("watcher", "expired")` with the watcher address as payload.
#[test]
fn expired_watcher_emits_watcher_expired_event() {
    let (env, client, admin) = setup();
    let watcher = Address::generate(&env);

    // Register with an expiry of timestamp 1000.
    client.register_watcher(&admin, &watcher, &None, &Some(1_000));

    // Advance time past expiry.
    env.ledger().with_mut(|l| l.timestamp = 1_001);

    // Calling is_watcher_authorized must return false …
    assert!(!client.is_watcher_authorized(&watcher));

    // … and emit ("watcher", "expired") with the watcher address as data.
    let topic_watcher: Val = symbol_short!("watcher").into_val(&env);
    let topic_expired: Val = symbol_short!("expired").into_val(&env);
    let found = env.events().all().iter().any(|ev| {
        ev.1 == soroban_sdk::vec![&env, topic_watcher.clone(), topic_expired.clone()]
    });
    assert!(found, "expected watcher.expired event not found in event log");
}

/// A non-expired watcher must NOT trigger the expired event.
#[test]
fn non_expired_watcher_does_not_emit_expired_event() {
    let (env, client, admin) = setup();
    let watcher = Address::generate(&env);

    client.register_watcher(&admin, &watcher, &None, &Some(2_000));
    env.ledger().with_mut(|l| l.timestamp = 1_000);

    assert!(client.is_watcher_authorized(&watcher));

    let topic_expired: Val = symbol_short!("expired").into_val(&env);
    let expired_count = env
        .events()
        .all()
        .iter()
        .filter(|ev| {
            let topics = ev.1.clone();
            if let Ok(ts) = soroban_sdk::Vec::<Val>::try_from_val(&env, &topics) {
                ts.iter().any(|t| t == topic_expired)
            } else {
                false
            }
        })
        .count();

    assert_eq!(expired_count, 0, "unexpected watcher.expired event emitted");
}

/// A watcher with no expiry (`None`) must never trigger the expired event.
#[test]
fn permanent_watcher_never_emits_expired_event() {
    let (env, client, admin) = setup();
    let watcher = Address::generate(&env);

    // Register without expiry (permanent).
    client.register_watcher(&admin, &watcher, &None, &None);

    // Advance time by a large amount.
    env.ledger().with_mut(|l| l.timestamp = 999_999_999);

    assert!(client.is_watcher_authorized(&watcher));

    let topic_expired: Val = symbol_short!("expired").into_val(&env);
    let expired_count = env
        .events()
        .all()
        .iter()
        .filter(|ev| {
            let topics = ev.1.clone();
            if let Ok(ts) = soroban_sdk::Vec::<Val>::try_from_val(&env, &topics) {
                ts.iter().any(|t| t == topic_expired)
            } else {
                false
            }
        })
        .count();

    assert_eq!(expired_count, 0);
}
