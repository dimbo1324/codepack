import { FolderOpen } from "lucide-react";

import { useT } from "@/i18n/useT";
import { revealPath } from "@/store/reveal";

export function RevealButton({ path }: { path: string }) {
  const t = useT();
  const label = t("common.reveal", { path });
  return (
    <button
      type="button"
      className="btn btn-ghost btn-sm btn-icon"
      title={label}
      aria-label={label}
      onClick={() => revealPath(path)}
    >
      <FolderOpen className="size-3.5" aria-hidden />
    </button>
  );
}
