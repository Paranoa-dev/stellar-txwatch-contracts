//! Minimal watcher node loop — cross-contract alert query example.
//!
//! This example shows how a watcher node calls **both**
//! [`WatcherRegistry::is_watcher_authorized`] and
//! [`AlertRegistry::get_alerts_for_contract`] in sequence, the two operations
//! every watcher must perform before acting on a matched transaction.
//!
//! # What this demonstrates
//!
//! 1. Import the generated Soroban client types for each registry.
//! 2. Guard every alert query behind an authorization check so unauthorized
//!    nodes cannot enumerate alert configurations.
//! 3. Fan out over multiple watched contracts in a single watcher tick.
//!
//! # Running
//!
//! This crate is intentionally a stub — the cross-contract client calls only
//! compile inside a Soroban contract environment. See the inline comments for
//! the equivalent off-chain logic using the Stellar CLI or the JavaScript SDK.
//!
//! For off-chain usage, see `examples/event-listener/` which demonstrates the
//! TypeScript side of the same pattern.
//!
//! ```bash
//! # Build (does not link against wasm target — just checks types)
//! cargo build -p rust-watcher-node
//! ```

use soroban_sdk::{Address, Env, Vec};

// ---------------------------------------------------------------------------
// Minimal inline clients — in production these come from the generated
// bindings in `bindings/watcher-registry/` and `bindings/alert-registry/`.
// ---------------------------------------------------------------------------

/// Minimal client interface for `WatcherRegistry`.
mod watcher_registry {
    use soroban_sdk::{contractclient, Address, Env};

    /// Cross-contract client generated from the `WatcherRegistry` contract.
    #[contractclient(name = "WatcherRegistryClient")]
    pub trait WatcherRegistry {
        /// Returns `true` if `watcher` is currently registered and not expired.
        fn is_watcher_authorized(env: Env, watcher: Address) -> bool;
    }
}

/// Minimal client interface for `AlertRegistry`.
mod alert_registry {
    use soroban_sdk::{contractclient, Address, Env, Vec};

    use crate::AlertConfig;

    /// Cross-contract client generated from the `AlertRegistry` contract.
    #[contractclient(name = "AlertRegistryClient")]
    pub trait AlertRegistry {
        /// Returns all alert configurations watching `target_contract`.
        ///
        /// `querier` must be a registered watcher when a `WatcherRegistry` is
        /// configured; otherwise the call returns `ContractError::NotAWatcher`.
        fn get_alerts_for_contract(
            env: Env,
            querier: Address,
            target_contract: Address,
        ) -> Vec<AlertConfig>;
    }
}

// ---------------------------------------------------------------------------
// Shared type — mirrors `AlertConfig` from the alert-registry crate.
// In a real project, import this from the generated bindings crate instead.
// ---------------------------------------------------------------------------

/// A minimal stand-in for the `AlertConfig` type from `alert-registry`.
///
/// Replace this with the real type from `@tx-wat/alert-registry-bindings` or
/// from the generated Rust bindings when integrating into a production node.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug)]
pub struct AlertConfig {
    pub id: u64,
    pub owner: Address,
    pub target_contract: Address,
    pub label: soroban_sdk::String,
    pub webhook_hash: soroban_sdk::String,
    pub rules: Vec<soroban_sdk::String>,
}

// ---------------------------------------------------------------------------
// Watcher loop
// ---------------------------------------------------------------------------

/// Runs one tick of the watcher loop for `watched_contracts`.
///
/// Steps
/// -----
/// 1. Call `WatcherRegistry::is_watcher_authorized(watcher)` to confirm this
///    node is currently registered. Exit early if not — an unauthorized node
///    must not query alert configs.
/// 2. For each contract in `watched_contracts`, call
///    `AlertRegistry::get_alerts_for_contract(watcher, target)` to retrieve
///    the alert configurations that apply to that contract.
/// 3. Evaluate each `AlertConfig` against whatever transaction data the node
///    has observed (not shown here — that logic lives off-chain).
///
/// # Arguments
///
/// * `env` - The Soroban environment.
/// * `watcher_registry_id` - Deployed address of the `WatcherRegistry` contract.
/// * `alert_registry_id` - Deployed address of the `AlertRegistry` contract.
/// * `watcher` - The address of this watcher node (must be registered).
/// * `watched_contracts` - The set of contract addresses to query alerts for.
///
/// # Returns
///
/// A flat list of every `AlertConfig` across all watched contracts, or an
/// empty list if the watcher is not authorized.
pub fn watcher_tick(
    env: &Env,
    watcher_registry_id: &Address,
    alert_registry_id: &Address,
    watcher: &Address,
    watched_contracts: &Vec<Address>,
) -> Vec<AlertConfig> {
    // ── Step 1: authorization check ─────────────────────────────────────────
    //
    // Cross-call WatcherRegistry to confirm this node is still registered.
    // This is the canonical gating pattern: do not proceed to alert enumeration
    // if the node is not authorized.
    let wr_client =
        watcher_registry::WatcherRegistryClient::new(env, watcher_registry_id);

    if !wr_client.is_watcher_authorized(watcher) {
        // Not authorized — return empty without touching AlertRegistry.
        return Vec::new(env);
    }

    // ── Step 2: fetch alerts for each watched contract ──────────────────────
    //
    // Cross-call AlertRegistry once per target contract. The registry gates
    // this call behind the same watcher check server-side, so the
    // `is_watcher_authorized` call above is an early exit, not a double-check.
    let ar_client = alert_registry::AlertRegistryClient::new(env, alert_registry_id);

    let mut all_alerts: Vec<AlertConfig> = Vec::new(env);

    for target in watched_contracts.iter() {
        let alerts = ar_client.get_alerts_for_contract(watcher, &target);
        for alert in alerts.iter() {
            all_alerts.push_back(alert);
        }
    }

    // ── Step 3: hand alerts back to the caller for rule evaluation ──────────
    //
    // The caller compares each AlertConfig.rules against the observed
    // transaction and fires the webhook (via the hashed URL in
    // AlertConfig.webhook_hash) when a rule matches.
    all_alerts
}

// ---------------------------------------------------------------------------
// Equivalent off-chain logic (Stellar CLI)
// ---------------------------------------------------------------------------
//
// The two calls above translate to these CLI invocations:
//
//   # 1. Authorization check
//   stellar contract invoke \
//     --id <WATCHER_REGISTRY_ID> \
//     --network testnet \
//     -- is_watcher_authorized \
//     --watcher <WATCHER_ADDRESS>
//
//   # 2. Fetch alerts for a target contract
//   stellar contract invoke \
//     --id <ALERT_REGISTRY_ID> \
//     --source <WATCHER_IDENTITY> \
//     --network testnet \
//     -- get_alerts_for_contract \
//     --querier <WATCHER_ADDRESS> \
//     --target_contract <WATCHED_CONTRACT_ADDRESS>
//
// See README.md for the equivalent JavaScript SDK calls.

fn main() {
    // This binary is a documentation stub. The watcher_tick function above is
    // intended to be called from inside a Soroban contract or adapted for use
    // with the off-chain Stellar SDK. See examples/event-listener/ for a
    // runnable TypeScript implementation of the off-chain equivalent.
    println!("See src/main.rs and README.md for usage.");
}
