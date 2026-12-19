# Ecosystem Submission Guide

This document tracks the submission of `stellar-txwatch-contracts` to the
Stellar Developer Tools ecosystem listing, the Soroban example contracts
repository, the awesome-stellar community list, and the Stellar Developer
Discord showcase channel.

## Status

| Destination | Issue | Status |
|---|---|---|
| Stellar Developer Tools Ecosystem Listing | — | Pending — see [§1](#1-stellar-developer-tools-ecosystem-listing) |
| Soroban Dapps Challenge | [#668](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/668) | Pending — see [§2](#2-soroban-dapps-challenge) |
| Soroban Example Contracts | — | Pending — see [§3](#3-soroban-example-contracts-repository) |
| npm Package — TypeScript Bindings | — | Published via CI — see [§4](#4-npm-package--typescript-bindings) |
| Stellar Developer Discord #showcase | [#666](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/666) | Pending — see [§5](#5-stellar-developer-discord-showcase) |
| awesome-stellar | [#669](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/669) | Pending — see [§6](#6-awesome-stellar) |

---

## 1. Stellar Developer Tools Ecosystem Listing

The [Stellar Developer Tools](https://developers.stellar.org/tools) page lists
community-built tools, libraries, and SDKs. Submissions are made via pull
request to the
[stellar/stellar-docs](https://github.com/stellar/stellar-docs) repository.

### Submission entry

The entry below is ready to be added to the appropriate section of
`docs/tools/developer-tools.mdx` (or the current equivalent file) in the
`stellar/stellar-docs` repository.

```mdx
### stellar-txwatch-contracts

On-chain Soroban smart contracts for alert configuration storage and watcher
node authorization, part of the [Tx-wat](https://github.com/Tx-wat) monitoring
ecosystem.

| Property | Value |
|---|---|
| **Repository** | https://github.com/Tx-wat/stellar-txwatch-contracts |
| **npm (TypeScript bindings)** | `@tx-wat/watcher-registry` |
| **Network** | Testnet · Mainnet |
| **Language** | Rust (Soroban SDK 22) |
| **License** | MIT |

**Contracts**

- **AlertRegistry** — stores alert configurations on-chain keyed by contract
  address. Supports per-owner limits, paginated queries, and admin controls.
- **WatcherRegistry** — stores authorized watcher node addresses with a
  multi-admin model and on-chain audit events.

**Links**

- [Function reference — Alert Registry](https://github.com/Tx-wat/stellar-txwatch-contracts/blob/main/docs/alert-registry.md)
- [Function reference — Watcher Registry](https://github.com/Tx-wat/stellar-txwatch-contracts/blob/main/docs/watcher-registry.md)
- [Deployed addresses](https://github.com/Tx-wat/stellar-txwatch-contracts/blob/main/DEPLOYMENTS.md)
```

### How to submit

1. Fork [stellar/stellar-docs](https://github.com/stellar/stellar-docs).
2. Locate the developer tools listing file (currently
   `docs/tools/developer-tools.mdx` or the community tools section).
3. Add the MDX block above under the **Smart Contracts / Monitoring** category
   (create the category if it does not exist).
4. Open a pull request with the title:
   `feat(tools): add stellar-txwatch-contracts to ecosystem listing`
5. Fill in the PR description referencing this file and the project README.

---

## 3. Soroban Example Contracts Repository

The [stellar/soroban-examples](https://github.com/stellar/soroban-examples)
repository collects reference implementations that demonstrate Soroban
patterns. Submissions are made via pull request.

### What to submit

The `WatcherRegistry` contract is a clean, well-documented example of:

- Multi-admin authorization with `require_auth()`
- Idempotent registration patterns
- On-chain audit events with `env.events().publish()`
- Instance storage with `Vec<Address>`
- Error handling with `#[contracterror]`

The `AlertRegistry` contract additionally demonstrates:

- Persistent storage with TTL extension
- Dual-index lookups (owner index + contract index)
- Paginated query variants
- Per-owner rate limiting enforced on-chain

### Submission checklist

Before opening the PR, verify:

- [ ] Both contracts build cleanly:
  ```bash
  cargo build --release --target wasm32-unknown-unknown
  ```
- [ ] All tests pass:
  ```bash
  cargo test
  ```
- [ ] Clippy is clean:
  ```bash
  cargo clippy -- -D warnings
  ```
- [ ] Each contract has a top-level rustdoc comment explaining its purpose.
- [ ] Each public function has a rustdoc comment with `# Auth`, `# Arguments`,
      and `# Returns` sections.
- [ ] A `README.md` exists at the contract crate root (see template below).
- [ ] `contracts/alert-registry/README.md` covers all 7 required sections:
      overview, key functions table (name, description, auth required),
      storage schema summary, events emitted, quick-start build/test commands,
      deployment information (testnet contract ID), and license.
- [ ] `contracts/watcher-registry/README.md` covers all 7 required sections:
      overview, key functions table (name, description, auth required),
      storage schema summary, events emitted, quick-start build/test commands,
      deployment information (testnet contract ID), and license.
- [ ] Both per-contract READMEs cross-reference the main `docs/` pages
      (`docs/alert-registry.md`, `docs/watcher-registry.md`, `docs/storage.md`,
      `docs/events.md`, `docs/ttl.md`, `docs/testing.md`).

### Per-contract README template

Create `contracts/watcher-registry/README.md` and
`contracts/alert-registry/README.md` using this template:

```markdown
# <ContractName>

> Part of [stellar-txwatch-contracts](https://github.com/Tx-wat/stellar-txwatch-contracts)

One-paragraph description of what the contract does and why it is useful as an
example.

## Key patterns demonstrated

- Pattern 1
- Pattern 2

## Key functions

| Function | Description | Auth required |
|---|---|---|
| `fn_name` | What it does | Yes / No |

## Storage schema

Summary of instance / persistent keys and their value types.

## Events emitted

List of events published via `env.events().publish()`.

## Quick start

```bash
cargo build --release --target wasm32-unknown-unknown
cargo test
```

## Deployment

Testnet contract ID: `<CONTRACT_ID>` (see [DEPLOYMENTS.md](../../DEPLOYMENTS.md)).

## License

MIT — see [LICENSE](../../LICENSE).

## Function reference

See [docs/<contract-name>.md](../../docs/<contract-name>.md).
```

### How to submit

1. Fork [stellar/soroban-examples](https://github.com/stellar/soroban-examples).
2. Copy `contracts/watcher-registry/` into the fork as a top-level example
   crate (e.g. `watcher-registry/`).
3. Add the per-contract `README.md` described above.
4. Add the crate to the workspace `Cargo.toml` in the fork.
5. Open a pull request with the title:
   `feat: add watcher-registry example contract`
6. Reference the upstream repository and this submission guide in the PR body.

---

## 4. npm Package — TypeScript Bindings

TypeScript bindings for `WatcherRegistry` are published to npm as
`@tx-wat/watcher-registry` via the
[publish-bindings workflow](../.github/workflows/publish-bindings.yml).

### Publishing steps (manual)

If you need to publish manually outside of CI:

```bash
# 1. Build the WASM
cargo build --release --target wasm32-unknown-unknown

# 2. Generate bindings
stellar contract bindings typescript \
  --wasm target/wasm32-unknown-unknown/release/watcher_registry.wasm \
  --contract-id <WATCHER_REGISTRY_CONTRACT_ID> \
  --output-dir bindings/watcher-registry \
  --overwrite

# 3. Install deps and build
cd bindings/watcher-registry
npm install
npm run build

# 4. Publish
npm publish --access public
```

### Required secrets

| Secret | Description |
|---|---|
| `NPM_TOKEN` | npm automation token with publish rights to the `@tx-wat` scope |

Set this in **GitHub → Settings → Secrets and variables → Actions**.

---

## 5. Stellar Developer Discord Showcase

> Closes [#666](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/666)

The Stellar Developer Discord has a **#showcase** channel where community
projects are highlighted. The post below is ready to send.

### Post text

> **stellar-txwatch-contracts** — on-chain Soroban smart contracts for alert
> configuration storage and watcher node authorization, part of the Tx-wat
> monitoring ecosystem.
>
> - AlertRegistry stores per-owner, paginated alert configs keyed by contract
>   address with TTL management and admin controls.
> - WatcherRegistry manages authorized watcher node addresses with a
>   multi-admin model and on-chain audit events.
>
> **GitHub:** https://github.com/Tx-wat/stellar-txwatch-contracts  
> **npm (TypeScript bindings):** `@tx-wat/watcher-registry` · `@tx-wat/alert-registry-bindings`  
> **Networks:** Testnet · Mainnet (see DEPLOYMENTS.md)

### How to post

1. Join the [Stellar Developer Discord](https://discord.gg/stellardev).
2. Navigate to the **#showcase** channel.
3. Paste the post text above, replacing placeholder addresses with current
   values from `DEPLOYMENTS.md`.
4. Update the status table at the top of this file once posted.

---

## 6. awesome-stellar

> Closes [#669](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/669)

[awesome-stellar](https://github.com/stellar/awesome-stellar) is a
community-curated list of Stellar resources. The entry below is ready to be
added under the **Smart Contracts / Soroban** section.

### Entry

```markdown
- [stellar-txwatch-contracts](https://github.com/Tx-wat/stellar-txwatch-contracts) —
  On-chain Soroban smart contracts for alert configuration storage
  (`AlertRegistry`) and watcher node authorization (`WatcherRegistry`), part
  of the [Tx-wat](https://github.com/Tx-wat) monitoring ecosystem. TypeScript
  bindings published to npm as `@tx-wat/watcher-registry` and
  `@tx-wat/alert-registry-bindings`.
```

### How to submit

1. Fork [stellar/awesome-stellar](https://github.com/stellar/awesome-stellar).
2. Locate the **Smart Contracts / Soroban** section in `README.md` (create
   the section if it does not exist).
3. Add the entry above, keeping the list alphabetically sorted.
4. Open a pull request with the title:
   `feat: add stellar-txwatch-contracts`
5. Reference this file and the project README in the PR description.
6. Update the status table at the top of this file once the PR is merged.

---

## 2. Soroban Dapps Challenge

> Closes [#668](https://github.com/Tx-wat/stellar-txwatch-contracts/issues/668)

The [Soroban Dapps Challenge](https://stellar.org/developers) provides
structured community feedback on contract design, security, and usability.

### Submission checklist

- [ ] Review current challenge requirements at
      [stellar.org/developers](https://stellar.org/developers).
- [ ] Confirm both contracts build cleanly:
      `cargo build --release --target wasm32-unknown-unknown`
- [ ] Confirm all tests pass: `cargo test`
- [ ] Confirm Clippy is clean: `cargo clippy -- -D warnings`
- [ ] Attach the architecture diagram from `ARCHITECTURE.md`.
- [ ] Attach a test coverage report generated with `cargo-llvm-cov`:
      ```bash
      cargo install cargo-llvm-cov
      cargo llvm-cov --all-features --html --output-dir coverage/
      ```
- [ ] Include links to `docs/alert-registry.md` and
      `docs/watcher-registry.md` as the function reference.
- [ ] Include a link to `docs/threat-model.md` for the security review.

### Key talking points

- **Alert configuration on-chain:** `AlertRegistry` stores per-owner alert
  configs keyed by contract address, with per-owner limits, paginated queries,
  and TTL-managed persistent storage.
- **Watcher authorization:** `WatcherRegistry` uses a multi-admin model with
  on-chain audit events, ensuring only registered nodes can enumerate alert
  configs.
- **Security model:** See `docs/threat-model.md`. All mutations require
  `require_auth()`; there are no unauthenticated write paths.
- **Test coverage:** CI enforces ≥ 80% overall (≥ 90% per registry contract)
  measured with `cargo-llvm-cov`.

### How to submit

1. Verify all checklist items above are complete.
2. Navigate to the submission portal linked from
   [stellar.org/developers](https://stellar.org/developers).
3. Fill in the submission form, attaching the architecture diagram and coverage
   report.
4. Update the status table at the top of this file once submitted.
