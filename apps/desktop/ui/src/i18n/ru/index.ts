import type { TranslationKey } from "../en";
import { diskRu } from "./disk";
import { inspectRu } from "./inspect";
import { systemActionsRu } from "./systemActions";
import { packExportRu } from "./packExport";
import { packResultRu } from "./packResult";
import { packSetupRu } from "./packSetup";
import { shellRu } from "./shell";
import { singleFileRu } from "./singleFile";
import { systemRu } from "./system";

export const RU_PARTS = [
  shellRu,
  packSetupRu,
  packExportRu,
  singleFileRu,
  packResultRu,
  systemRu,
  systemActionsRu,
  diskRu,
  inspectRu,
] as const;

export const ru: Record<TranslationKey, string> = {
  ...shellRu,
  ...packSetupRu,
  ...packExportRu,
  ...singleFileRu,
  ...packResultRu,
  ...systemRu,
  ...systemActionsRu,
  ...diskRu,
  ...inspectRu,
};
