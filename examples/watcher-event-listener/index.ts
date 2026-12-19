/**
 * Listens for WatcherRegistry events from Soroban RPC and prints each one (#665).
 *
 * Mirrors the AlertRegistry example in examples/event-listener/index.ts but
 * covers the three event families emitted by WatcherRegistry:
 *
 *   watcher.register  - a new watcher address was authorised
 *   watcher.remove    - a watcher address was de-authorised
 *   watcher.capacity  - the registry crossed the 80% capacity threshold
 *
 * Run with:
 *   WATCHER_REGISTRY_ID=<C...> npx tsx index.ts
 *
 * The loop keeps a paging cursor in memory, so a restart replays from ledger 0.
 * Persist `cursor` to disk or a database when you need crash-safe resumption.
 * Handlers must be idempotent: a crash between handling an event and saving the
 * cursor will replay a few events on the next run.
 */

import { SorobanRpc, nativeToScVal, scValToNative } from "@stellar/stellar-sdk";

// ── Configuration ─────────────────────────────────────────────────────────────

const RPC_URL =
  process.env.SOROBAN_RPC_URL ?? "https://soroban-testnet.stellar.org";

/** WatcherRegistry contract address (C..., 56 characters). */
const CONTRACT_ID = process.env.WATCHER_REGISTRY_ID;

/** How often to poll the RPC for new events (milliseconds). */
const POLL_MS = 5_000;

if (!CONTRACT_ID) {
  throw new Error(
    "Set WATCHER_REGISTRY_ID to the WatcherRegistry contract address"
  );
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/**
 * Convert a symbol name to the base64 XDR form that the RPC topic filter
 * expects. Topics are ScVal objects, so the filter must be encoded the same way.
 */
const sym = (name: string): string =>
  nativeToScVal(name, { type: "symbol" }).toXDR("base64");

// ── RPC client and cursor ─────────────────────────────────────────────────────

const server = new SorobanRpc.Server(RPC_URL);

/**
 * Paging cursor returned by the last successful `getEvents` call.
 * Undefined on the first poll; the RPC uses startLedger: 0 instead.
 */
let cursor: string | undefined;

// ── Event handlers ────────────────────────────────────────────────────────────

/**
 * Handle a `watcher.register` event.
 *
 * Emitted by `register_watcher`, `register_watcher_with_label`, and
 * `batch_register_watchers` once per newly authorised address.
 *
 * Data shape (after scValToNative):
 *   watcher: string  - the newly registered Address (G... or C... form)
 *
 * Example output:
 *   {"ledger":100,"topics":["watcher","register"],"data":{"watcher":"G...WATCHER"}}
 */
function handleRegister(ev: SorobanRpc.Api.EventResponse): void {
  const watcher = scValToNative(ev.value);
  console.log(
    JSON.stringify({ ledger: ev.ledger, topics: ["watcher", "register"], data: { watcher } })
  );
}

/**
 * Handle a `watcher.remove` event.
 *
 * Emitted by `remove_watcher`, `batch_remove_watchers`, `replace_watcher`
 * (for the old address), and `clear_all_watchers` once per de-authorised address.
 *
 * Dependent systems such as off-chain trust stores or the AlertRegistry
 * watcher-gating must react to this event to revoke trust immediately.
 *
 * Data shape:
 *   watcher: string  - the de-authorised Address
 *
 * Example output:
 *   {"ledger":101,"topics":["watcher","remove"],"data":{"watcher":"G...WATCHER"}}
 */
function handleRemove(ev: SorobanRpc.Api.EventResponse): void {
  const watcher = scValToNative(ev.value);
  console.log(
    JSON.stringify({ ledger: ev.ledger, topics: ["watcher", "remove"], data: { watcher } })
  );
}

/**
 * Handle a `watcher.capacity` event.
 *
 * Emitted whenever a registration pushes the registry past the 80% capacity
 * warning threshold (80 out of a maximum of 100 watchers by default).
 * Operators should monitor this event and plan capacity expansion before the
 * hard limit is reached and new registrations start failing.
 *
 * Data shape:
 *   count: number  - current number of registered watchers after the write
 *   max:   number  - the hard maximum (MAX_WATCHERS, currently 100)
 *
 * Example output:
 *   {"ledger":102,"topics":["watcher","capacity"],"data":{"count":82,"max":100}}
 */
function handleCapacity(ev: SorobanRpc.Api.EventResponse): void {
  // The contract encodes the payload as a tuple (count: u32, max: u32).
  const [count, max] = scValToNative(ev.value) as [number, number];
  console.log(
    JSON.stringify({ ledger: ev.ledger, topics: ["watcher", "capacity"], data: { count, max } })
  );
}

// ── Dispatch ──────────────────────────────────────────────────────────────────

/**
 * Route a single event to the correct handler based on its second topic (the
 * action symbol). Unknown actions are logged as a warning so the listener does
 * not silently drop event types that may be added to the contract in future.
 */
function dispatch(ev: SorobanRpc.Api.EventResponse): void {
  // topics[1] is the action symbol: register | remove | capacity
  const action = String(scValToNative(ev.topic[1]));

  switch (action) {
    case "register":
      handleRegister(ev);
      break;
    case "remove":
      handleRemove(ev);
      break;
    case "capacity":
      handleCapacity(ev);
      break;
    default:
      console.warn(`[watcher-event-listener] unknown action: ${action}`, ev);
  }
}

// ── Polling loop ──────────────────────────────────────────────────────────────

/**
 * Fetch the next page of WatcherRegistry events from the RPC and dispatch each
 * one. Three separate topic filters are submitted in a single RPC call so the
 * host-side filtering is as tight as possible:
 *
 *   ["watcher", "register"]  - new authorisations
 *   ["watcher", "remove"]    - revocations
 *   ["watcher", "capacity"]  - 80% threshold warnings
 *
 * The cursor is updated after every event so a mid-page crash only loses
 * progress since the last saved cursor.
 */
async function poll(): Promise<void> {
  const page = await server.getEvents({
    // On the first call use startLedger so the RPC accepts the request.
    // Subsequent calls use the paging cursor instead.
    startLedger: cursor ? undefined : 0,
    cursor,
    filters: [
      {
        type: "contract",
        contractIds: [CONTRACT_ID!],
        // Each entry in the outer array is an independent OR branch.
        // The inner array matches AND across topic positions.
        topics: [
          [sym("watcher"), sym("register")],
          [sym("watcher"), sym("remove")],
          [sym("watcher"), sym("capacity")],
        ],
      },
    ],
    limit: 100,
  });

  for (const ev of page.events) {
    dispatch(ev);
    // Advance cursor after each event so a crash mid-page loses at most one event.
    cursor = ev.pagingToken;
  }
}

// ── Entry point ───────────────────────────────────────────────────────────────

async function main(): Promise<void> {
  console.log(`[watcher-event-listener] watching ${CONTRACT_ID} on ${RPC_URL}`);

  for (;;) {
    try {
      await poll();
    } catch (err) {
      // Log and retry; transient RPC failures are common on testnet.
      console.error("[watcher-event-listener] poll failed, retrying", err);
    }
    await new Promise<void>((resolve) => setTimeout(resolve, POLL_MS));
  }
}

void main();
