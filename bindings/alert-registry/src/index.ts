// SPDX-License-Identifier: MIT
// Copyright (c) 2025 Tx-wat Contributors

import { Contract } from '@stellar/stellar-sdk';

// ── Shared types ─────────────────────────────────────────────────────────────

/** Full alert configuration stored on-chain for a single registered alert. */
export type AlertConfig = {
  id: bigint;
  owner: string;
  target_contract: string;
  label: string;
  webhook_hash: string;
  rules: string[];
  active: boolean;
  created_at: bigint;
  updated_at: bigint;
  pending_webhook_hash: string | null;
  tags: string[] | null;
  note: string | null;
};

/** Input structure for a single entry in `batch_register_alerts`. */
export type AlertInput = {
  target_contract: string;
  label: string;
  webhook_hash: string;
  rules: string[];
  tags?: string[] | null;
};

/** Alert counts returned by `get_alert_summary`. */
export type AlertSummary = {
  total: bigint;
  active_alerts: number;
  inactive_alerts: number;
};

// ── Client interface ──────────────────────────────────────────────────────────

export interface Client {
  // Admin lifecycle
  initialize({ admin }: { admin: string }): Promise<void>;
  get_last_admin_action_timestamp(): Promise<bigint | null>;
  transfer_admin({ admin, new_admin }: { admin: string; new_admin: string }): Promise<void>;
  add_admin({ caller, new_admin }: { caller: string; new_admin: string }): Promise<void>;
  remove_admin({ caller, target_admin }: { caller: string; target_admin: string }): Promise<void>;
  get_admin(): Promise<string>;
  get_admins(): Promise<string[] | null>;
  rotate_admin_key({ caller, new_admin }: { caller: string; new_admin: string }): Promise<void>;

  // Registry configuration
  set_per_owner_alert_limit({ admin, limit }: { admin: string; limit: number }): Promise<void>;
  get_per_owner_alert_limit(): Promise<number>;
  set_paused({ admin, paused }: { admin: string; paused: boolean }): Promise<void>;
  is_paused(): Promise<boolean>;
  set_watcher_registry({ admin, registry }: { admin: string; registry: string | null }): Promise<void>;
  get_watcher_registry(): Promise<string | null>;

  // Alert registration
  register_alert(args: {
    caller: string;
    target_contract: string;
    label: string;
    webhook_hash: string;
    rules: string[];
    tags?: string[] | null;
  }): Promise<bigint>;
  validate_alert_input(args: {
    caller: string;
    target_contract: string;
    label: string;
    webhook_hash: string;
    rules: string[];
    tags?: string[] | null;
  }): Promise<void>;
  batch_register_alerts({ caller, inputs }: { caller: string; inputs: AlertInput[] }): Promise<bigint[]>;

  // Alert lifecycle
  pause_alert({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void>;
  unpause_alert({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void>;
  update_alert(args: {
    caller: string;
    config_id: bigint;
    rules: string[];
    active: boolean;
  }): Promise<void>;
  set_alert_active(args: {
    caller: string;
    config_id: bigint;
    active: boolean;
  }): Promise<void>;
  deactivate_all_alerts({ caller }: { caller: string }): Promise<number>;
  activate_all_alerts({ caller }: { caller: string }): Promise<number>;
  remove_alert({ caller, config_id }: { caller: string; config_id: bigint }): Promise<void>;
  remove_alert_by_admin({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void>;

  // Webhook management
  update_webhook(args: {
    caller: string;
    config_id: bigint;
    webhook_hash: string;
  }): Promise<void>;
  propose_webhook(args: {
    caller: string;
    config_id: bigint;
    new_webhook_hash: string;
  }): Promise<void>;
  confirm_webhook(args: { caller: string; config_id: bigint }): Promise<void>;
  cancel_webhook_proposal(args: { caller: string; config_id: bigint }): Promise<void>;

  // Alert metadata
  update_label(args: {
    caller: string;
    config_id: bigint;
    label: string;
  }): Promise<void>;
  update_tags(args: {
    caller: string;
    config_id: bigint;
    tags: string[] | null;
  }): Promise<void>;
  update_target_contract(args: {
    caller: string;
    config_id: bigint;
    new_target: string;
  }): Promise<void>;
  transfer_alert_ownership(args: {
    caller: string;
    config_id: bigint;
    new_owner: string;
  }): Promise<void>;

  // TTL management
  bump_alert(args: { caller: string; config_id: bigint; new_ttl: number }): Promise<void>;
  renew_alert_ttl(args: { caller: string; config_id: bigint }): Promise<void>;
  bulk_renew_ttl({ config_ids }: { config_ids: bigint[] }): Promise<number>;

  // Delegation
  set_delegate(args: { caller: string; config_id: bigint; delegate: string | null }): Promise<void>;
  get_delegate({ config_id }: { config_id: bigint }): Promise<string | null>;

  // Alert queries — by contract
  get_alerts_for_contract({ caller, target_contract }: { caller: string; target_contract: string }): Promise<AlertConfig[]>;
  get_alert_ids_for_contract({ target_contract }: { target_contract: string }): Promise<bigint[]>;
  /** Legacy counter: counts only live (non-expired) alerts. Use `get_contract_alert_count` for a cheap O(1) read. */
  get_alert_count_for_contract({ target_contract }: { target_contract: string }): Promise<number>;
  /** O(1) persistent counter — maintained on register, remove, and retarget (#584). */
  get_contract_alert_count({ target_contract }: { target_contract: string }): Promise<number>;
  get_active_alerts_for_contract(args: { caller: string; target_contract: string }): Promise<AlertConfig[]>;
  get_active_alerts_paginated(args: {
    caller: string;
    target_contract: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]>;
  get_contract_alerts_paginated(args: {
    caller: string;
    target_contract: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]>;

  // Alert queries — by owner
  get_alert_ids_by_owner(args: { caller: string; owner: string }): Promise<bigint[]>;
  get_alerts_by_owner(args: { caller: string; owner: string }): Promise<AlertConfig[]>;
  get_alerts_by_owner_paginated(args: {
    caller: string;
    owner: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]>;
  get_alert_ids_by_owner_paginated(args: {
    caller: string;
    owner: string;
    offset: number;
    limit: number;
  }): Promise<bigint[]>;
  /** Return IDs of live alerts owned by `owner` and carrying `tag` (#582). */
  get_alerts_by_tag(args: { caller: string; owner: string; tag: string }): Promise<bigint[]>;

  // Alert queries — by rule
  /** Linear scan returning full configs, capped at MAX_BATCH_SIZE. Prefer `search_alerts_by_rule` for large registries. */
  get_alerts_by_rule({ rule }: { rule: string }): Promise<AlertConfig[]>;
  /** Index-backed paginated query returning IDs matching a rule descriptor (#585). */
  search_alerts_by_rule(args: { rule: string; offset: number; limit: number }): Promise<bigint[]>;

  // Alert queries — by time
  get_alerts_modified_since({ since }: { since: bigint }): Promise<AlertConfig[]>;
  get_alerts_updated_since(args: { caller: string; since: bigint }): Promise<AlertConfig[]>;

  // Individual alert reads
  get_alert({ config_id }: { config_id: bigint }): Promise<AlertConfig | null>;
  get_alert_active({ config_id }: { config_id: bigint }): Promise<boolean | null>;

  // Counts and summaries
  get_alert_count(): Promise<bigint>;
  get_active_alert_count({ owner }: { owner: string }): Promise<number>;
  get_alert_summary({ owner }: { owner: string }): Promise<AlertSummary>;
  get_per_owner_alert_counts({ owners }: { owners: string[] }): Promise<Array<[string, number]>>;

  // Snapshot
  export_alert_snapshot(args: { caller: string; owner: string }): Promise<AlertConfig[]>;
}

// ── Client implementation ─────────────────────────────────────────────────────

export class AlertRegistryClient implements Client {
  readonly contract: Contract;

  constructor(contract: Contract) {
    this.contract = contract;
  }

  async initialize({ admin }: { admin: string }): Promise<void> {
    await this.contract.call('initialize', { admin });
  }

  async get_last_admin_action_timestamp(): Promise<bigint | null> {
    const result = await this.contract.call('get_last_admin_action_timestamp');
    return (result.result as bigint | null) ?? null;
  }

  async transfer_admin({ admin, new_admin }: { admin: string; new_admin: string }): Promise<void> {
    await this.contract.call('transfer_admin', { admin, new_admin });
  }

  async add_admin({ caller, new_admin }: { caller: string; new_admin: string }): Promise<void> {
    await this.contract.call('add_admin', { caller, new_admin });
  }

  async remove_admin({ caller, target_admin }: { caller: string; target_admin: string }): Promise<void> {
    await this.contract.call('remove_admin', { caller, target_admin });
  }

  async get_admin(): Promise<string> {
    const result = await this.contract.call('get_admin');
    return result.result as string;
  }

  async get_admins(): Promise<string[] | null> {
    const result = await this.contract.call('get_admins');
    return (result.result as string[] | null) ?? null;
  }

  async rotate_admin_key({ caller, new_admin }: { caller: string; new_admin: string }): Promise<void> {
    await this.contract.call('rotate_admin_key', { caller, new_admin });
  }

  async set_per_owner_alert_limit({ admin, limit }: { admin: string; limit: number }): Promise<void> {
    await this.contract.call('set_per_owner_alert_limit', { admin, limit });
  }

  async get_per_owner_alert_limit(): Promise<number> {
    const result = await this.contract.call('get_per_owner_alert_limit');
    return result.result as number;
  }

  async set_paused({ admin, paused }: { admin: string; paused: boolean }): Promise<void> {
    await this.contract.call('set_paused', { admin, paused });
  }

  async is_paused(): Promise<boolean> {
    const result = await this.contract.call('is_paused');
    return Boolean(result.result);
  }

  async set_watcher_registry({ admin, registry }: { admin: string; registry: string | null }): Promise<void> {
    await this.contract.call('set_watcher_registry', { admin, registry });
  }

  async get_watcher_registry(): Promise<string | null> {
    const result = await this.contract.call('get_watcher_registry');
    return (result.result as string | null) ?? null;
  }

  async register_alert(args: {
    caller: string;
    target_contract: string;
    label: string;
    webhook_hash: string;
    rules: string[];
    tags?: string[] | null;
  }): Promise<bigint> {
    const result = await this.contract.call('register_alert', args);
    return result.result as bigint;
  }

  async validate_alert_input(args: {
    caller: string;
    target_contract: string;
    label: string;
    webhook_hash: string;
    rules: string[];
    tags?: string[] | null;
  }): Promise<void> {
    await this.contract.call('validate_alert_input', args);
  }

  async batch_register_alerts({ caller, inputs }: { caller: string; inputs: AlertInput[] }): Promise<bigint[]> {
    const result = await this.contract.call('batch_register_alerts', { caller, inputs });
    return result.result as bigint[];
  }

  async pause_alert({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void> {
    await this.contract.call('pause_alert', { admin, config_id });
  }

  async unpause_alert({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void> {
    await this.contract.call('unpause_alert', { admin, config_id });
  }

  async update_alert(args: {
    caller: string;
    config_id: bigint;
    rules: string[];
    active: boolean;
  }): Promise<void> {
    await this.contract.call('update_alert', args);
  }

  async set_alert_active(args: { caller: string; config_id: bigint; active: boolean }): Promise<void> {
    await this.contract.call('set_alert_active', args);
  }

  async deactivate_all_alerts({ caller }: { caller: string }): Promise<number> {
    const result = await this.contract.call('deactivate_all_alerts', { caller });
    return result.result as number;
  }

  async activate_all_alerts({ caller }: { caller: string }): Promise<number> {
    const result = await this.contract.call('activate_all_alerts', { caller });
    return result.result as number;
  }

  async remove_alert({ caller, config_id }: { caller: string; config_id: bigint }): Promise<void> {
    await this.contract.call('remove_alert', { caller, config_id });
  }

  async remove_alert_by_admin({ admin, config_id }: { admin: string; config_id: bigint }): Promise<void> {
    await this.contract.call('remove_alert_by_admin', { admin, config_id });
  }

  async update_webhook(args: { caller: string; config_id: bigint; webhook_hash: string }): Promise<void> {
    await this.contract.call('update_webhook', args);
  }

  async propose_webhook(args: { caller: string; config_id: bigint; new_webhook_hash: string }): Promise<void> {
    await this.contract.call('propose_webhook', args);
  }

  async confirm_webhook(args: { caller: string; config_id: bigint }): Promise<void> {
    await this.contract.call('confirm_webhook', args);
  }

  async cancel_webhook_proposal(args: { caller: string; config_id: bigint }): Promise<void> {
    await this.contract.call('cancel_webhook_proposal', args);
  }

  async update_label(args: { caller: string; config_id: bigint; label: string }): Promise<void> {
    await this.contract.call('update_label', args);
  }

  async update_tags(args: { caller: string; config_id: bigint; tags: string[] | null }): Promise<void> {
    await this.contract.call('update_tags', args);
  }

  async update_target_contract(args: { caller: string; config_id: bigint; new_target: string }): Promise<void> {
    await this.contract.call('update_target_contract', args);
  }

  async transfer_alert_ownership(args: { caller: string; config_id: bigint; new_owner: string }): Promise<void> {
    await this.contract.call('transfer_alert_ownership', args);
  }

  async bump_alert(args: { caller: string; config_id: bigint; new_ttl: number }): Promise<void> {
    await this.contract.call('bump_alert', args);
  }

  async renew_alert_ttl(args: { caller: string; config_id: bigint }): Promise<void> {
    await this.contract.call('renew_alert_ttl', args);
  }

  async bulk_renew_ttl({ config_ids }: { config_ids: bigint[] }): Promise<number> {
    const result = await this.contract.call('bulk_renew_ttl', { config_ids });
    return result.result as number;
  }

  async set_delegate(args: { caller: string; config_id: bigint; delegate: string | null }): Promise<void> {
    await this.contract.call('set_delegate', args);
  }

  async get_delegate({ config_id }: { config_id: bigint }): Promise<string | null> {
    const result = await this.contract.call('get_delegate', { config_id });
    return (result.result as string | null) ?? null;
  }

  async get_alerts_for_contract({ caller, target_contract }: { caller: string; target_contract: string }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_for_contract', { caller, target_contract });
    return result.result as AlertConfig[];
  }

  async get_alert_ids_for_contract({ target_contract }: { target_contract: string }): Promise<bigint[]> {
    const result = await this.contract.call('get_alert_ids_for_contract', { target_contract });
    return result.result as bigint[];
  }

  async get_alert_count_for_contract({ target_contract }: { target_contract: string }): Promise<number> {
    const result = await this.contract.call('get_alert_count_for_contract', { target_contract });
    return result.result as number;
  }

  async get_contract_alert_count({ target_contract }: { target_contract: string }): Promise<number> {
    const result = await this.contract.call('get_contract_alert_count', { target_contract });
    return result.result as number;
  }

  async get_active_alerts_for_contract(args: { caller: string; target_contract: string }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_active_alerts_for_contract', args);
    return result.result as AlertConfig[];
  }

  async get_active_alerts_paginated(args: {
    caller: string;
    target_contract: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_active_alerts_paginated', args);
    return result.result as AlertConfig[];
  }

  async get_contract_alerts_paginated(args: {
    caller: string;
    target_contract: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_contract_alerts_paginated', args);
    return result.result as AlertConfig[];
  }

  async get_alert_ids_by_owner(args: { caller: string; owner: string }): Promise<bigint[]> {
    const result = await this.contract.call('get_alert_ids_by_owner', args);
    return result.result as bigint[];
  }

  async get_alerts_by_owner(args: { caller: string; owner: string }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_by_owner', args);
    return result.result as AlertConfig[];
  }

  async get_alerts_by_owner_paginated(args: {
    caller: string;
    owner: string;
    offset: number;
    limit: number;
  }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_by_owner_paginated', args);
    return result.result as AlertConfig[];
  }

  async get_alert_ids_by_owner_paginated(args: {
    caller: string;
    owner: string;
    offset: number;
    limit: number;
  }): Promise<bigint[]> {
    const result = await this.contract.call('get_alert_ids_by_owner_paginated', args);
    return result.result as bigint[];
  }

  async get_alerts_by_tag(args: { caller: string; owner: string; tag: string }): Promise<bigint[]> {
    const result = await this.contract.call('get_alerts_by_tag', args);
    return result.result as bigint[];
  }

  async get_alerts_by_rule({ rule }: { rule: string }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_by_rule', { rule });
    return result.result as AlertConfig[];
  }

  async search_alerts_by_rule(args: { rule: string; offset: number; limit: number }): Promise<bigint[]> {
    const result = await this.contract.call('search_alerts_by_rule', args);
    return result.result as bigint[];
  }

  async get_alerts_modified_since({ since }: { since: bigint }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_modified_since', { since });
    return result.result as AlertConfig[];
  }

  async get_alerts_updated_since(args: { caller: string; since: bigint }): Promise<AlertConfig[]> {
    const result = await this.contract.call('get_alerts_updated_since', args);
    return result.result as AlertConfig[];
  }

  async get_alert({ config_id }: { config_id: bigint }): Promise<AlertConfig | null> {
    const result = await this.contract.call('get_alert', { config_id });
    return (result.result as AlertConfig | null) ?? null;
  }

  async get_alert_active({ config_id }: { config_id: bigint }): Promise<boolean | null> {
    const result = await this.contract.call('get_alert_active', { config_id });
    return (result.result as boolean | null) ?? null;
  }

  async get_alert_count(): Promise<bigint> {
    const result = await this.contract.call('get_alert_count');
    return result.result as bigint;
  }

  async get_active_alert_count({ owner }: { owner: string }): Promise<number> {
    const result = await this.contract.call('get_active_alert_count', { owner });
    return result.result as number;
  }

  async get_alert_summary({ owner }: { owner: string }): Promise<AlertSummary> {
    const result = await this.contract.call('get_alert_summary', { owner });
    return result.result as AlertSummary;
  }

  async get_per_owner_alert_counts({ owners }: { owners: string[] }): Promise<Array<[string, number]>> {
    const result = await this.contract.call('get_per_owner_alert_counts', { owners });
    return result.result as Array<[string, number]>;
  }

  async export_alert_snapshot(args: { caller: string; owner: string }): Promise<AlertConfig[]> {
    const result = await this.contract.call('export_alert_snapshot', args);
    return result.result as AlertConfig[];
  }
}
