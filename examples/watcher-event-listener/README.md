# WatcherRegistry Event Listener

`index.ts` polls Soroban RPC for events emitted by the `WatcherRegistry` contract
and prints each one as a JSON line. It keeps a paging cursor so a restart can
resume where it stopped (see the cursor note below).

This example mirrors `examples/event-listener/` which covers `AlertRegistry` events.
Both follow the same polling pattern; the difference is the contract address and the
set of event topic pairs being subscribed to.

## Prerequisites

- **Node.js** 18 or later (LTS).
- **`@stellar/stellar-sdk`** 12.x. Install with `npm install @stellar/stellar-sdk@^12`.
- **`tsx`** or another TypeScript runner: `npm install tsx`.
- A deployed **WatcherRegistry** contract address. See `DEPLOYMENTS.md` at the
  repo root for the current testnet address.

## Environment variables

| Variable | Required | Default | Purpose |
|---|---|---|---|
| `WATCHER_REGISTRY_ID` | Yes | none | WatcherRegistry contract address (`C...`, 56 characters). The script throws on startup if it is missing. |
| `SOROBAN_RPC_URL` | No | `https://soroban-testnet.stellar.org` | Soroban RPC endpoint to poll. |

## Events subscribed to

The listener subscribes to three `watcher.*` event types in a single RPC call.

| Topics | Emitted by | Data | Notes |
|---|---|---|---|
| `["watcher", "register"]` | `register_watcher`, `register_watcher_with_label`, `batch_register_watchers` | `watcher: Address` | One event per newly authorised address. |
| `["watcher", "remove"]` | `remove_watcher`, `batch_remove_watchers`, `replace_watcher`, `clear_all_watchers` | `watcher: Address` | One event per de-authorised address. Only emitted when the address was actually in the registry. |
| `["watcher", "capacity"]` | `register_watcher_inner`, `batch_register_watchers` | `(count: u32, max: u32)` | Fired when the total watcher count crosses 80% of `MAX_WATCHERS` (default: 80 out of 100). |

After `scValToNative`, addresses become `G...` (account) or `C...` (contract) strings.
Capacity data becomes a two-element number array `[count, max]`.

Each printed line has one of these shapes:

```json
{"ledger":100,"topics":["watcher","register"],"data":{"watcher":"G...WATCHER"}}
{"ledger":101,"topics":["watcher","remove"],"data":{"watcher":"G...WATCHER"}}
{"ledger":102,"topics":["watcher","capacity"],"data":{"count":82,"max":100}}
```

Admin events (`admin.init`, `admin.transfer`, `admin.add`, `admin.remove`) are not
subscribed to in this example. To add them, extend the `topics` array in `poll()` and
add a handler in `dispatch()`. The event reference in `docs/events.md` lists all shapes.

## Handler contract

- Each `handle*` function is called once per event. Replace its body with real logic.
- Handlers must be **idempotent**. A crash between handling an event and saving the
  cursor will replay a few events on restart.
- The cursor is held in memory only (`let cursor`). Persist it to disk or a database
  if you need restarts to resume without replaying from ledger 0.

## Running against testnet

```bash
cd examples/watcher-event-listener
npm install @stellar/stellar-sdk@^12 tsx
WATCHER_REGISTRY_ID=<C...> \
SOROBAN_RPC_URL=https://soroban-testnet.stellar.org \
npx tsx index.ts
```

Testnet addresses reset periodically. If the listener finds no events, check that
`WATCHER_REGISTRY_ID` matches the current deployment in `DEPLOYMENTS.md`.

Network passphrase for reference: `Test SDF Network ; September 2015`.
