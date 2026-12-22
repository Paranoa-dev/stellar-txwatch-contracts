//! Tests verifying that `register_watcher` is idempotent (#599).

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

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

/// #599 — register_watcher is idempotent: second call with the same address is a no-op.
///
/// Register the same watcher twice. The watcher count must remain 1 and
/// get_watchers() must not contain duplicates.
#[test]
fn register_same_watcher_twice_is_a_noop() {
    let (env, client, admin) = setup();

    let watcher = Address::generate(&env);

    client.register_watcher(&admin, &watcher, &None, &None);
    assert_eq!(client.get_watcher_count(), 1);

    // Second registration of the same address — must be a no-op.
    client.register_watcher(&admin, &watcher, &None, &None);

    assert_eq!(client.get_watcher_count(), 1);

    let watchers = client.get_watchers();
    assert_eq!(watchers.len(), 1);
    assert_eq!(watchers.get(0).unwrap(), watcher);
}
