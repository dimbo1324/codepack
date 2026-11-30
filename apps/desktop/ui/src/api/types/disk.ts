export interface VolumeInfo {
  mount_point: string;
  total_bytes: number;
  available_bytes: number;
  file_system: string | null;
}

export interface DiskEntry {
  path: string;
  bytes: number;
  files: number;
  is_dir: boolean;
}

export interface Reclaimable {
  path: string;
  bytes: number;
  files: number;
  category: string;
}

export interface DiskReport {
  root: string;
  total_bytes: number;
  total_files: number;
  children: DiskEntry[];
  largest_files: DiskEntry[];
  reclaimable: Reclaimable[];
  unreadable: number;
  skipped_links: number;
}

export interface DiskProgressEvent {
  run_id: string;
  files_seen: number;
}

export interface DiskFinishedEvent {
  run_id: string;
  ok: boolean;
  cancelled: boolean;
  error: string | null;
  error_code?: string | null;
  report: DiskReport | null;
}
