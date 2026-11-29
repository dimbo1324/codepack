import type { FileStatus, Finding, ProjectProfileSummary, TreeNode } from "../../types";

export interface FileSpec {
  path: string;
  size: number;
  status: FileStatus;
  reason?: string;
  severity?: string;
}

export const FILES: FileSpec[] = [
  { path: "README.md", size: 4_812, status: "included" },
  { path: "package.json", size: 1_640, status: "included" },
  {
    path: ".env",
    size: 220,
    status: "warning",
    reason: "Sensitive file name",
    severity: "critical",
  },
  { path: ".env.example", size: 180, status: "included" },
  { path: "src\\main.ts", size: 2_204, status: "included" },
  { path: "src\\app\\App.tsx", size: 6_930, status: "included" },
  { path: "src\\app\\routes.ts", size: 1_101, status: "included" },
  { path: "src\\api\\client.ts", size: 9_420, status: "included" },
  {
    path: "src\\api\\keys.ts",
    size: 512,
    status: "warning",
    reason: "Possible secret",
    severity: "high",
  },
  { path: "src\\cart\\Cart.tsx", size: 7_311, status: "included" },
  { path: "src\\cart\\cartMath.ts", size: 2_980, status: "included" },
  { path: "src\\cart\\cartMath.test.ts", size: 3_402, status: "included" },
  { path: "src\\styles\\theme.css", size: 5_004, status: "included" },
  { path: "public\\logo.png", size: 48_221, status: "excluded", reason: "Binary file" },
  { path: "public\\favicon.ico", size: 4_286, status: "excluded", reason: "Binary file" },
  { path: "server\\main.go", size: 8_870, status: "included" },
  { path: "server\\db\\migrations.sql", size: 3_301, status: "included" },
  {
    path: "server\\certs\\dev.pem",
    size: 1_704,
    status: "warning",
    reason: "Private key",
    severity: "critical",
  },
  { path: "dist\\bundle.js", size: 402_118, status: "excluded", reason: "Build output" },
  { path: "docs\\architecture.md", size: 12_400, status: "included" },
];

export function buildTree(overrides: Record<string, boolean>): TreeNode {
  const root: TreeNode = {
    name: "orbit-shop",
    path: "",
    is_dir: true,
    status: "included",
    reason: null,
    severity: null,
    size: null,
    children: [],
  };
  for (const spec of FILES) {
    const parts = spec.path.split("\\");
    let node = root;
    parts.forEach((part, index) => {
      const path = parts.slice(0, index + 1).join("\\");
      const isFile = index === parts.length - 1;
      let child = node.children?.find((candidate) => candidate.name === part);
      if (!child) {
        const forced = overrides[path];
        const status: FileStatus = isFile
          ? forced === undefined
            ? spec.status
            : forced
              ? "included"
              : "excluded"
          : "included";
        child = {
          name: part,
          path,
          is_dir: !isFile,
          status,
          reason: isFile ? (spec.reason ?? null) : null,
          severity: isFile ? (spec.severity ?? null) : null,
          size: isFile ? spec.size : null,
          children: isFile ? null : [],
        };
        node.children?.push(child);
      }
      node = child;
    });
  }
  aggregate(root);
  return root;
}

function aggregate(node: TreeNode): FileStatus {
  if (!node.is_dir) return node.status;
  const statuses = (node.children ?? []).map(aggregate);
  node.status = statuses.includes("warning")
    ? "warning"
    : statuses.includes("excluded") && !statuses.includes("included")
      ? "excluded"
      : "included";
  return node.status;
}

export function countTree(node: TreeNode): { included: number; excluded: number; bytes: number } {
  if (!node.is_dir) {
    const included = node.status === "included";
    return {
      included: included ? 1 : 0,
      excluded: included ? 0 : 1,
      bytes: included ? (node.size ?? 0) : 0,
    };
  }
  return (node.children ?? []).map(countTree).reduce(
    (sum, part) => ({
      included: sum.included + part.included,
      excluded: sum.excluded + part.excluded,
      bytes: sum.bytes + part.bytes,
    }),
    { included: 0, excluded: 0, bytes: 0 },
  );
}

export const FINDINGS: Finding[] = [
  {
    kind: "sensitive_file",
    severity: "critical",
    confidence: "high",
    file: ".env",
    line: null,
    rule: "sensitive-name",
    message: "Environment file with credentials",
  },
  {
    kind: "potential_secret",
    severity: "high",
    confidence: "medium",
    file: "src\\api\\keys.ts",
    line: 4,
    rule: "generic-api-key",
    message: "Looks like an API key: <REDACTED>",
  },
  {
    kind: "sensitive_file",
    severity: "critical",
    confidence: "high",
    file: "server\\certs\\dev.pem",
    line: null,
    rule: "private-key",
    message: "PEM private key",
  },
  {
    kind: "risky_code",
    severity: "medium",
    confidence: "low",
    file: "server\\main.go",
    line: 88,
    rule: "insecure-tls",
    message: "TLS verification disabled",
  },
];

export const PROFILE_SUMMARY: ProjectProfileSummary = {
  project_type: "Web application",
  detected_stack: ["TypeScript", "React", "Go", "PostgreSQL"],
  risk_level: "medium",
  risk_reasons: ["Credentials file present in the source tree", "TLS verification disabled"],
  files: 20,
  folders: 9,
  total_size_bytes: 545_416,
};
