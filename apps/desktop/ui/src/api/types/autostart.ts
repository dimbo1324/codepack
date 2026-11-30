export type AutostartScope = "user" | "machine";

/** Why an entry cannot be switched; see `ToggleBlock` in `homedeck-system`. */
export type ToggleBlock = "machine_wide" | "unsupported" | "unreadable" | "elevated";

export interface AutostartEntry {
  name: string;
  /** Already secret-redacted by the backend. */
  command: string;
  source: string;
  scope: AutostartScope;
  /** `null` when the platform does not say. */
  enabled: boolean | null;
  location: string;
  can_toggle: boolean;
  toggle_blocked: ToggleBlock | null;
  /** Names the entry as read, so a change made since the listing is noticed. */
  fingerprint: string;
}

/** What `set_autostart_enabled` takes: the entry as it was listed. */
export interface AutostartRef {
  source: string;
  scope: AutostartScope;
  fingerprint: string;
}

export interface AutostartToggleResult {
  name: string;
  enabled: boolean;
  /** `false` when the entry was in that state already. */
  changed: boolean;
}
