import type { AutostartEntry } from "../types";
import { call } from "./core";

export const listAutostart = (): Promise<AutostartEntry[]> => call("list_autostart");
