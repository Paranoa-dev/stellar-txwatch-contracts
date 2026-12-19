# rust-watcher-node

Minimal Rust example showing how a watcher node cross-calls both
`WatcherRegistry::is_watcher_authorized` and
`AlertRegistry::get_alerts_for_contract` in sequence.

Part of [stellar-txwatch-contracts](https://github.com/Tx-wat/stellar-txwatch-contracts).

---

## What this demonstrates

| Step | Contract called | Function |
|---|---|---|
| 1 | `WatcherRegistry` | `is_watcher_authorized(watcher)` |
| 2 | `AlertRegistry` | `get_alerts_for_contract(querier, target_contract)` |

The authorization check always comes first. An unauthorized node must not
enumerate alert configs — the registry enforces this server-side too, but the
early exit in step 1 avoids the cross-contract call overhead.

## Code walkthrough

`src/main.rs` contains `watcher_tick`, a function that:

1. Builds a `WatcherRegistryClient` and calls `is_watcher_authorized`. Returns
   an empty list immediately if the watcher is not registered.
2. Builds an `AlertRegistryClient` and iterates over `watched_contracts`,
   calling `get_alerts_for_contract` for each target.
3. Returns the flat list of `AlertConfig` structs for the caller to evaluate
   against observed transaction data.

In production, replace the inline `AlertConfig` stub with the type from the
generated bindings crate (`@tx-wat/alert-registry-bindings` for TypeScript, or
the Rust equivalent).

## Equivalent off-chain calls

### Stellar CLI

```bash
# Step 1 — check authorization
stellar contract invoke \
  --id <WATCHER_REGISTRY_ID> \
  --network testnet \
  -- is_watcher_authorized \
  --watcher <WATCHER_ADDRESS>

# Step 2 — fetch alerts for a watched contract
stellar contract invoke \
  --id <ALERT_REGISTRY_ID> \
  --source <WATCHER_IDENTITY> \
  --network testnet \
  -- get_alerts_for_contract \
  --querier <WATCHER_ADDRESS> \
  --target_contract <WATCHED_CONTRACT_ADDRESS>
```

### JavaScript SDK

```js
import { Contract, SorobanRpc, TransactionBuilder, Networks, BASE_FEE, Address } from "@stellar/stellar-sdk";

const server = new SorobanRpc.Server("https://soroban-testnet.stellar.org");

// Step 1 — is_watcher_authorized (read-only simulation)
const wrContract = new Contract("<WATCHER_REGISTRY_ID>");
const account = await server.getAccount(watcherKeypair.publicKey());
const authTx = new TransactionBuilder(account, { fee: BASE_FEE, networkPassphrase: Networks.TESTNET })
  .addOperation(wrContract.call("is_watcher_authorized", new Address(watcherKeypair.publicKey()).toScVal()))
  .setTimeout(30)
  .build();
const authResult = await server.simulateTransaction(authTx);
const isAuthorized = scValToNative(authResult.result.retval); // boolean

if (!isAuthorized) {
  console.log("Watcher not authorized — skipping alert query");
  process.exit(0);
}

// Step 2 — get_alerts_for_contract
const arContract = new Contract("<ALERT_REGISTRY_ID>");
const account2 = await server.getAccount(watcherKeypair.publicKey());
const alertsTx = new TransactionBuilder(account2, { fee: BASE_FEE, networkPassphrase: Networks.TESTNET })
  .addOperation(
    arContract.call(
      "get_alerts_for_contract",
      new Address(watcherKeypair.publicKey()).toScVal(), // querier
      new Address("<WATCHED_CONTRACT_ADDRESS>").toScVal(), // target_contract
    )
  )
  .setTimeout(30)
  .build();
const alertsResult = await server.simulateTransaction(alertsTx);
const alerts = scValToNative(alertsResult.result.retval); // AlertConfig[]
console.log("Alerts for contract:", alerts);
```

## Rust SDK (cross-contract, inside Soroban)

```rust
use soroban_sdk::{Address, Env, Vec};

// Generated clients from the registry contracts:
use watcher_registry::WatcherRegistryClient;
use alert_registry::AlertRegistryClient;

pub fn watcher_tick(
    env: &Env,
    watcher_registry_id: &Address,
    alert_registry_id: &Address,
    watcher: &Address,
    target_contract: &Address,
) -> Vec<AlertConfig> {
    // Step 1 — authorization check
    let wr = WatcherRegistryClient::new(env, watcher_registry_id);
    if !wr.is_watcher_authorized(watcher) {
        return Vec::new(env);
    }

    // Step 2 — fetch alerts
    let ar = AlertRegistryClient::new(env, alert_registry_id);
    ar.get_alerts_for_contract(watcher, target_contract)
}
```

## Related

- [`examples/event-listener/`](../event-listener/) — TypeScript event listener for `AlertRegistry` events.
- [`docs/alert-registry.md`](../../docs/alert-registry.md) — full `AlertRegistry` function reference.
- [`docs/watcher-registry.md`](../../docs/watcher-registry.md) — full `WatcherRegistry` function reference.
- [`DEPLOYMENTS.md`](../../DEPLOYMENTS.md) — deployed contract addresses.
