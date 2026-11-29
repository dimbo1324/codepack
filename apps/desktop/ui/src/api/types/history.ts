export interface HistoryEntry {
  id: number;
  project_name: string;
  project_root: string;
  started_at: number;
  started_at_utc: string;
  successful: boolean;
  cancelled: boolean;
  /** Only a run that recorded a snapshot of its files can be compared with another. */
  produced_snapshot: boolean;
  profile: string | null;
  safe_mode: string | null;
  diff_mode: string | null;
  files_copied: number | null;
  bytes_total: number | null;
  tokens_est: number | null;
  redacted_count: number | null;
  result_path: string | null;
}

export interface HistoryReport {
  project: string | null;
  runs: HistoryEntry[];
}

export interface ComparedFile {
  path: string;
  size_bytes: number;
}

export interface ModifiedFile {
  path: string;
  old_size_bytes: number;
  new_size_bytes: number;
}

export interface ComparisonReport {
  added: ComparedFile[];
  removed: ComparedFile[];
  modified: ModifiedFile[];
  unchanged_count: number;
}
