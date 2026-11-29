import type { EnvironmentReport } from "../types";
import { call } from "./core";

export const environmentReport = (): Promise<EnvironmentReport> => call("environment_report");
