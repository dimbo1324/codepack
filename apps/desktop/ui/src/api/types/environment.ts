export type ToolStatus = "found" | "missing" | "error" | "timeout";

export interface ToolInfo {
  id: string;
  name: string;
  version: string | null;
  path: string | null;
  status: ToolStatus;
}

/** `masked` means the backend replaced the secret before the value left it. */
export interface EnvVar {
  name: string;
  value: string;
  masked: boolean;
}

export interface PathEntry {
  path: string;
  exists: boolean;
  duplicate: boolean;
}

export interface EnvironmentReport {
  os: string;
  arch: string;
  tools: ToolInfo[];
  variables: EnvVar[];
  path_entries: PathEntry[];
}
