import { ArrowRight, Copy, FolderOpen, FolderPlus, Loader2 } from "lucide-react";

import { pickDirectory } from "@/api/client";
import { presetLabel, profileLabel } from "@/i18n/enums";
import { useT } from "@/i18n/useT";
import { copyText } from "@/lib/clipboard";
import { baseName } from "@/lib/paths";
import { navigate } from "@/store/navigation";
import { openProjectAt, useSession } from "@/store/pack/session";
import { useShell } from "@/store/shell";
import { pushToast } from "@/store/toasts";
import { HelpHint } from "@/ui/HelpHint";
import { Panel } from "@/ui/layout";

import { SlideActions } from "./Gate";

async function choose(): Promise<void> {
  const path = await pickDirectory();
  if (path) await openProjectAt(path);
}

export function ProjectSlide() {
  const t = useT();
  const project = useSession((state) => state.project);
  const opening = useSession((state) => state.opening);
  const configFile = useShell(
    (state) => state.appInfo?.project_config_file_name ?? ".homedeck.toml",
  );

  const copyRoot = async () => {
    if (!project) return;
    const copied = await copyText(project.root);
    pushToast(copied ? "success" : "danger", copied ? "common.copied" : "common.copyFailed");
  };

  if (!project) {
    return (
      <div className="flex flex-col gap-5">
        <button
          type="button"
          onClick={() => void choose()}
          disabled={opening}
          className="group flex flex-col items-center gap-3 rounded-[var(--radius-lg)] border border-dashed border-line-strong bg-surface-1 px-6 py-14 text-center transition-colors hover:border-accent hover:bg-accent-soft"
        >
          <span className="grid size-12 place-items-center rounded-[var(--radius-md)] border border-line bg-surface-2 text-accent">
            {opening ? (
              <Loader2 className="spin size-5" aria-hidden />
            ) : (
              <FolderPlus className="size-5" aria-hidden />
            )}
          </span>
          <span className="font-semibold">
            {opening ? t("project.opening") : t("project.choose")}
          </span>
          <span className="text-[length:var(--text-sm)] text-fg-3">{t("project.drop")}</span>
        </button>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-4">
      <SlideActions>
        <button
          type="button"
          className="btn btn-primary"
          onClick={() => navigate("pack", "settings")}
        >
          {t("project.continue")}
          <ArrowRight className="size-3.5" aria-hidden />
        </button>
      </SlideActions>
      <Panel
        title={baseName(project.root)}
        subtitle={<span className="num selectable">{project.root}</span>}
        actions={
          <>
            <button type="button" className="btn btn-sm" onClick={() => void copyRoot()}>
              <Copy className="size-3" aria-hidden />
              {t("common.copy")}
            </button>
            <button
              type="button"
              className="btn btn-sm"
              disabled={opening}
              onClick={() => void choose()}
            >
              <FolderOpen className="size-3" aria-hidden />
              {opening ? t("project.opening") : t("project.change")}
            </button>
          </>
        }
      >
        <p className="eyebrow flex items-center gap-1.5">
          {t("project.resolution")}
          <HelpHint topic="pack.resolution" about={t("project.resolution")} />
        </p>
        <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1.5 text-[length:var(--text-sm)]">
          <dt className="text-fg-3">{configFile}</dt>
          <dd className="num selectable min-w-0 truncate">
            {project.resolution.project_config ?? (
              <span className="font-sans text-fg-3">{t("project.configSource.none")}</span>
            )}
          </dd>
          <dt className="text-fg-3">{t("project.resolution.preset")}</dt>
          <dd>
            {project.resolution.preset
              ? presetLabel(t, project.resolution.preset)
              : t("common.none")}
          </dd>
          <dt className="text-fg-3">{t("project.resolution.profile")}</dt>
          <dd>
            {project.resolution.profile
              ? profileLabel(t, project.resolution.profile)
              : t("common.none")}
          </dd>
        </dl>
      </Panel>
    </div>
  );
}
