export type AutostartScope = "user" | "machine";

export interface AutostartEntry {
  name: string;
  /** Already secret-redacted by the backend. */
  command: string;
  source: string;
  scope: AutostartScope;
  /** `null` when the platform does not say. */
  enabled: boolean | null;
  location: string;
}
