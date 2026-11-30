// The Inventory module: one plan, then the questions one at a time, then one run reporting
// through `inventory:progress` and `inventory:finished`. Every question waits for its own
// timeout and then takes its default answer; the timer lives here, not in a component, so
// leaving the Questions slide does not stop the clock.
import { create } from "zustand";

import { cancelInventory, inventoryPlan, pickDirectory, startInventory } from "@/api/client";
import type {
  InventoryFinishedEvent,
  InventoryGroup,
  InventoryOptions,
  InventoryPlan,
  InventoryProgressEvent,
  InventoryQuestion,
  InventoryQuestionId,
  InventoryReport,
} from "@/api/types";
import { availableGroups, chosenSectionIds, sectionsNeedingAdmin } from "@/lib/inventory";
import { createRunChannel } from "@/lib/runChannel";
import { navigate } from "@/store/navigation";
import { eventFailure } from "@/lib/commandErrors";
import { pushToast, reportError } from "@/store/toasts";

export type InventoryPhase = "setup" | "asking" | "running" | "finished";

export interface InventoryState {
  plan: InventoryPlan | null;
  planLoading: boolean;
  planFailed: boolean;
  /** A folder the person chose; `null` means the default, the Desktop. */
  destination: string | null;
  groups: InventoryGroup[];
  phase: InventoryPhase;
  questionIndex: number;
  answers: Partial<Record<InventoryQuestionId, boolean>>;
  /** Epoch milliseconds at which the question on screen takes its default answer. */
  deadline: number | null;
  runStartedAt: number | null;
  cancelling: boolean;
  /** 1-based; 0 before the first section starts. */
  sectionIndex: number;
  sectionTotal: number;
  sectionId: string | null;
  sectionTitle: string | null;
  report: InventoryReport | null;
  /** The person said no to the question that asks whether to go on. */
  declined: boolean;
}

const initial: InventoryState = {
  plan: null,
  planLoading: false,
  planFailed: false,
  destination: null,
  groups: [],
  phase: "setup",
  questionIndex: 0,
  answers: {},
  deadline: null,
  runStartedAt: null,
  cancelling: false,
  sectionIndex: 0,
  sectionTotal: 0,
  sectionId: null,
  sectionTitle: null,
  report: null,
  declined: false,
};

export const useInventory = create<InventoryState>()(() => ({ ...initial }));

const channel = createRunChannel<InventoryProgressEvent, InventoryFinishedEvent>();
let countdown: ReturnType<typeof setTimeout> | null = null;

function stopCountdown(): void {
  if (countdown !== null) clearTimeout(countdown);
  countdown = null;
}

export function resetInventory(): void {
  stopCountdown();
  channel.reset();
  useInventory.setState({ ...initial });
}

/** The questions this run will ask, from the plan. */
export function pendingQuestions(state: InventoryState): InventoryQuestion[] {
  return state.plan?.questions ?? [];
}

export function currentQuestion(state: InventoryState): InventoryQuestion | null {
  if (state.phase !== "asking") return null;
  return pendingQuestions(state)[state.questionIndex] ?? null;
}

export async function loadInventoryPlan(): Promise<void> {
  const state = useInventory.getState();
  if (state.plan || state.planLoading) return;
  useInventory.setState({ planLoading: true, planFailed: false });
  try {
    const plan = await inventoryPlan();
    useInventory.setState({
      plan,
      groups: availableGroups(plan).map((entry) => entry.group),
    });
  } catch (error) {
    useInventory.setState({ planFailed: true });
    reportError("inventory.planFailed", error);
  } finally {
    useInventory.setState({ planLoading: false });
  }
}

export function toggleGroup(group: InventoryGroup): void {
  useInventory.setState((state) => ({
    groups: state.groups.includes(group)
      ? state.groups.filter((g) => g !== group)
      : [...state.groups, group],
  }));
}

export function selectGroups(all: boolean): void {
  const plan = useInventory.getState().plan;
  useInventory.setState({
    groups: all && plan ? availableGroups(plan).map((entry) => entry.group) : [],
  });
}

export async function chooseDestination(): Promise<void> {
  const chosen = await pickDirectory();
  if (chosen) useInventory.setState({ destination: chosen });
}

export function resetDestination(): void {
  useInventory.setState({ destination: null });
}

function present(index: number): void {
  const question = pendingQuestions(useInventory.getState())[index];
  stopCountdown();
  if (!question) {
    void launch();
    return;
  }
  const waitMs = question.timeout_secs * 1000;
  useInventory.setState({ questionIndex: index, deadline: Date.now() + waitMs });
  countdown = setTimeout(() => answerQuestion(question.default_answer), waitMs);
}

/** Begins the questions, or the run itself when the plan asks none. */
export function startFlow(): void {
  const state = useInventory.getState();
  if (!state.plan || state.groups.length === 0) return;
  if (state.phase === "asking" || state.phase === "running") return;
  useInventory.setState({
    phase: "asking",
    answers: {},
    declined: false,
    report: null,
    sectionIndex: 0,
    sectionTotal: 0,
    sectionId: null,
    sectionTitle: null,
  });
  if (pendingQuestions(useInventory.getState()).length > 0) navigate("inventory", "questions");
  present(0);
}

export function answerQuestion(answer: boolean): void {
  const state = useInventory.getState();
  const question = currentQuestion(state);
  if (!question) return;
  stopCountdown();
  useInventory.setState({ answers: { ...state.answers, [question.id]: answer } });
  if (question.id === "continue_without_admin" && !answer) {
    useInventory.setState({ phase: "setup", deadline: null, declined: true });
    navigate("inventory", "start");
    return;
  }
  present(state.questionIndex + 1);
}

function applyProgress(event: InventoryProgressEvent): void {
  useInventory.setState({
    sectionIndex: event.index,
    sectionTotal: event.total,
    sectionId: event.id,
    sectionTitle: event.title,
  });
}

function applyFinished(event: InventoryFinishedEvent): void {
  if (event.error !== null || event.result === null) {
    useInventory.setState({ phase: "setup", cancelling: false, runStartedAt: null });
    const failure = eventFailure(event);
    if (failure) reportError("inventory.failed", failure);
    else pushToast("danger", "inventory.failed");
    navigate("inventory", "start");
    return;
  }
  useInventory.setState({
    phase: "finished",
    cancelling: false,
    runStartedAt: null,
    report: event.result,
  });
  navigate("inventory", "result");
}

export function receiveInventoryProgress(event: InventoryProgressEvent): void {
  for (const accepted of channel.accept(event)) applyProgress(accepted);
}

export function receiveInventoryFinished(event: InventoryFinishedEvent): void {
  const accepted = channel.acceptFinal(event);
  if (accepted) applyFinished(accepted);
}

function optionsFrom(state: InventoryState): InventoryOptions {
  const plan = state.plan;
  const options: InventoryOptions = {
    include_secrets: state.answers.include_secrets ?? true,
    continue_without_admin: state.answers.continue_without_admin ?? true,
    sections: plan ? chosenSectionIds(plan, new Set(state.groups)) : [],
  };
  if (state.destination !== null) options.destination = state.destination;
  return options;
}

async function launch(): Promise<void> {
  const state = useInventory.getState();
  useInventory.setState({
    phase: "running",
    deadline: null,
    cancelling: false,
    runStartedAt: Date.now(),
  });
  navigate("inventory", "progress");
  channel.begin();
  try {
    const runId = await startInventory(optionsFrom(state));
    const adopted = channel.adopt(runId);
    for (const event of adopted.progress) applyProgress(event);
    if (adopted.final) applyFinished(adopted.final);
  } catch (error) {
    channel.reset();
    useInventory.setState({ phase: "setup", runStartedAt: null });
    reportError("inventory.failed", error);
    navigate("inventory", "start");
  }
}

export async function cancelRun(): Promise<void> {
  const runId = channel.runId;
  if (!runId) return;
  useInventory.setState({ cancelling: true });
  try {
    await cancelInventory(runId);
  } catch (error) {
    useInventory.setState({ cancelling: false });
    reportError("inventory.cancelFailed", error);
  }
}

/** How many of the chosen sections will be skipped for want of administrator rights. */
export function skippedSections(state: InventoryState): number {
  return state.plan ? sectionsNeedingAdmin(state.plan.sections, new Set(state.groups)) : 0;
}
