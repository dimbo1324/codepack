// What the single file would contain, before anything is written, and copying it to the
// clipboard. Both are plain calls to the backend with the options on screen; a reply for
// options or a project that are no longer current is never presented as current.
import { create } from "zustand";

import { copySingleFile, planSingleFile } from "@/api/client";
import type { ClipboardExport, PlannedFile, SingleFilePlan } from "@/api/types";
import { copyText } from "@/lib/clipboard";
import { planStamp } from "@/lib/singleFile";
import { pushToast, reportError } from "@/store/toasts";

import { useSession } from "./session";
import { singleFileOptions, type SingleFileState, useSingleFile } from "./singleFileRun";

export interface SingleFilePlanState {
  plan: SingleFilePlan | null;
  /** The fingerprint of the options the plan was built from. */
  stamp: string | null;
  loading: boolean;
  /** Size and tokens of every file any plan of this project has listed. */
  known: ReadonlyMap<string, PlannedFile>;
  copying: boolean;
  /** Text the clipboard refused, kept so a second click — a fresh gesture — can retry. */
  uncopied: { result: ClipboardExport; stamp: string } | null;
}

const initial: SingleFilePlanState = {
  plan: null,
  stamp: null,
  loading: false,
  known: new Map(),
  copying: false,
  uncopied: null,
};

export const useSingleFilePlan = create<SingleFilePlanState>()(() => ({ ...initial }));

/** Only the newest request may write; older replies are dropped. */
let latestPlan = 0;
let latestCopy = 0;

export function resetSingleFilePlan(): void {
  latestPlan += 1;
  latestCopy += 1;
  useSingleFilePlan.setState({ ...initial });
}

useSession.subscribe((state, previous) => {
  if (state.project !== previous.project) resetSingleFilePlan();
});

function currentJob(state: SingleFileState = useSingleFile.getState()) {
  const { project, config } = useSession.getState();
  if (!project || !config) return null;
  const options = singleFileOptions(state);
  return {
    job: { projectRoot: project.root, config, options },
    stamp: planStamp(project.root, config, options),
  };
}

/** The fingerprint of what would be asked for now, to compare a plan against. */
export function currentPlanStamp(state: SingleFileState): string | null {
  return currentJob(state)?.stamp ?? null;
}

export async function buildSingleFilePlan(): Promise<void> {
  const current = currentJob();
  if (!current) return;
  const request = ++latestPlan;
  useSingleFilePlan.setState({ loading: true });
  try {
    const plan = await planSingleFile(current.job);
    if (request !== latestPlan) return;
    useSingleFilePlan.setState((state) => ({
      plan,
      stamp: current.stamp,
      loading: false,
      known: new Map([
        ...state.known,
        ...plan.files.map((file) => [file.relative_path, file] as const),
      ]),
    }));
  } catch (error) {
    if (request !== latestPlan) return;
    useSingleFilePlan.setState({ loading: false });
    reportError("onefile.plan.failed", error);
  }
}

/** Ticking a file returns it to the plan's own choice; unticking forces it out. */
export function selectPlannedFile(path: string, selected: boolean): void {
  useSingleFile.setState((state) => {
    const overrides = { ...state.overrides };
    if (selected) delete overrides[path];
    else overrides[path] = false;
    return { overrides };
  });
}

export function selectAllPlannedFiles(): void {
  useSingleFile.setState({ overrides: {} });
}

async function place(result: ClipboardExport, stamp: string): Promise<void> {
  if (await copyText(result.text)) {
    useSingleFilePlan.setState({ uncopied: null });
    pushToast("success", "onefile.copy.done", {
      params: { tokens: result.estimated_tokens },
    });
  } else {
    useSingleFilePlan.setState({ uncopied: { result, stamp } });
    pushToast("warning", "onefile.copy.blocked");
  }
}

export async function copySingleFileToClipboard(): Promise<void> {
  const current = currentJob();
  if (!current || useSingleFilePlan.getState().copying) return;
  const request = ++latestCopy;
  useSingleFilePlan.setState({ copying: true, uncopied: null });
  try {
    const result = await copySingleFile(current.job);
    // The project changed meanwhile: its text must not land on the clipboard.
    if (request !== latestCopy) return;
    await place(result, current.stamp);
  } catch (error) {
    if (request === latestCopy) reportError("onefile.copy.failed", error);
  } finally {
    if (request === latestCopy) useSingleFilePlan.setState({ copying: false });
  }
}

export async function retryClipboard(): Promise<void> {
  const { uncopied } = useSingleFilePlan.getState();
  if (uncopied) await place(uncopied.result, uncopied.stamp);
}
