import type { DiskReport, VolumeInfo } from "../../types";

const GB = 1024 ** 3;
const MB = 1024 ** 2;

export const VOLUMES: VolumeInfo[] = [
  { mount_point: "C:\\", total_bytes: 931 * GB, available_bytes: 214 * GB, file_system: "NTFS" },
  { mount_point: "D:\\", total_bytes: 1_863 * GB, available_bytes: 1_402 * GB, file_system: null },
];

/** A believable report for any folder: the same shape wherever the scan points. */
export function diskReport(root: string): DiskReport {
  const base = root.replace(/[\\/]+$/, "");
  const at = (path: string) => `${base}\\${path}`;
  const dir = (path: string, bytes: number, files: number) => ({
    path: at(path),
    bytes,
    files,
    is_dir: true,
  });
  const file = (path: string, bytes: number) => ({
    path: at(path),
    bytes,
    files: 1,
    is_dir: false,
  });
  return {
    root,
    total_bytes: 48 * GB,
    total_files: 214_532,
    children: [
      dir("projects", 27 * GB, 180_204),
      dir("videos", 12 * GB, 240),
      dir("downloads", 6 * GB, 1_932),
      dir(".cache", 2 * GB, 32_155),
      file("backup.zip", 900 * MB),
    ],
    largest_files: [
      file("videos\\demo-recording.mp4", 4 * GB),
      file("videos\\conference.mkv", 3 * GB),
      file("downloads\\disk-image.iso", 2 * GB),
      file("backup.zip", 900 * MB),
      file("projects\\orbit-shop\\db\\dump.sql", 410 * MB),
    ],
    reclaimable: [
      {
        path: at("projects\\orbit-shop\\node_modules"),
        bytes: 3 * GB,
        files: 84_211,
        category: "node_modules",
      },
      {
        path: at("projects\\api-gateway\\target"),
        bytes: 9 * GB,
        files: 41_006,
        category: "rust_target",
      },
      {
        path: at("projects\\admin\\node_modules"),
        bytes: 1 * GB,
        files: 30_114,
        category: "node_modules",
      },
      {
        path: at("projects\\ml\\.venv"),
        bytes: 2 * GB,
        files: 18_442,
        category: "python_venv",
      },
      {
        path: at("projects\\orbit-shop\\dist"),
        bytes: 120 * MB,
        files: 311,
        category: "build_output",
      },
    ],
    unreadable: 12,
    skipped_links: 4,
  };
}
