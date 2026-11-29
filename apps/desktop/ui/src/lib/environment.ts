import type { EnvVar, PathEntry } from "@/api/types";

/** A masked value is a placeholder, so only its name can be searched. */
export function filterVariables(variables: readonly EnvVar[], query: string): EnvVar[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return [...variables];
  return variables.filter(
    (variable) =>
      variable.name.toLowerCase().includes(needle) ||
      (!variable.masked && variable.value.toLowerCase().includes(needle)),
  );
}

export const hasPathProblem = (entry: PathEntry) => !entry.exists || entry.duplicate;
